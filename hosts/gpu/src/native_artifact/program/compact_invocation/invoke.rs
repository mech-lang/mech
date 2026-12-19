use super::*;
use crate::native_artifact::{
    NativeExecutionPhase, NativeWorkMeter,
    compact_runtime::{
        Heap, NativeStatus, OwnerStorage, View,
        invocation_abi::{BYTE_PAIR_CAPACITY_OFFSET, BYTE_PAIR_PACKET_BYTES},
    },
};
use core::ffi::c_void;
use mech_core::ManagedMemoryBudget;
use mech_engine::native_artifact::NativeScalarKind;
type Error = CompactInvocationError;

#[derive(Clone, Copy)]
enum Memory<'a> {
    Caller(&'a ManagedMemoryBudget),
    Context(&'a CompactByteContext),
}

impl<'a> Memory<'a> {
    fn budget(self) -> &'a ManagedMemoryBudget {
        match self {
            Self::Caller(memory) => memory,
            Self::Context(context) => context.budget(),
        }
    }
}

impl LinkedCompactProgram {
    /// Inspect this argument list without charging either account or entering generated code.
    pub fn requirements(
        &self,
        inputs: &[CompactInput<'_>],
    ) -> Result<CompactInvocationRequirements, Error> {
        self.checked_requirements(inputs, None)
    }

    fn checked_requirements(
        &self,
        inputs: &[CompactInput<'_>],
        evaluator: Option<binding::ByteWork>,
    ) -> Result<CompactInvocationRequirements, Error> {
        let c = self.contract;
        if c.input_count() != inputs.len() {
            return Err(Error::ArgumentCount {
                expected: c.input_count(),
                actual: inputs.len(),
            });
        }
        let mut longest = 0;
        for (index, (port, input)) in c.inputs().zip(inputs).enumerate() {
            if input.tag != port.kind as u64 {
                return Err(Error::ArgumentKind {
                    index,
                    expected: port.kind,
                });
            }
            if let Some(shape) = port.shape {
                let columns = input.payload[1];
                if !shape.accepts(1, columns) {
                    return Err(Error::ArgumentShape { index, columns });
                }
                longest = longest.max(columns);
            }
        }
        let work = match c.work_policy_version() {
            1 => {
                let sites = c.append_site_count();
                let extent = longest.checked_add(sites).ok_or(Error::ResourceOverflow)?;
                sites
                    .checked_mul(2)
                    .and_then(|v| v.checked_mul(extent))
                    .and_then(|v| v.checked_add(c.fixed_work()))
            }
            2 | 3 => {
                let bound = c.iteration_work().expect("validated iteration work");
                let length = inputs[bound.payload_port].payload[1];
                let prefix = bound
                    .prefix_port
                    .map_or(0, |index| inputs[index].payload[1]);
                bound.required(c.fixed_work(), length, prefix)
            }
            4 | 5 => {
                let bound = c.collection_work().expect("validated collection work");
                bound.required(c.fixed_work(), bound.extent.visits(inputs))
            }
            6..=8 => c
                .composition_work()
                .expect("validated composition work")
                .required(c.fixed_work(), inputs),
            9 => self.production_required(inputs, evaluator),
            _ => unreachable!("validated compact work policy"),
        }
        .ok_or(Error::ResourceOverflow)?;
        Ok(CompactInvocationRequirements {
            work,
            native_stack_bytes: c.native_stack_bytes(),
            uses_heap: c.uses_heap(),
        })
    }

    fn production_required(&self, inputs: &[CompactInput<'_>], evaluator: Option<binding::ByteWork>) -> Option<u64> {
        let c = self.contract;
        let evaluate = || {
            if let Some(function) = evaluator && let [a, b] = inputs {
                let work = function(a.payload[1], b.payload[1]);
                return (work != 0).then_some(work);
            }
            c.production_work()
                .expect("validated production work")
                .required(c.fixed_work(), inputs)
        };
        // The contract can depend on initialized lengths in both ports.
        // Addresses, contents and spare capacity do not enter its expression.
        // The normal loan, work, stack and memory checks still run on a hit.
        if self.capacity_aware && let [input, prefix] = inputs {
            let lengths = [input.payload[1], prefix.payload[1]];
            if let Ok(cache) = self.last_byte_work.try_lock()
                && let Some((previous, required)) = *cache
                && previous == lengths
            {
                return Some(required);
            }
            let required = evaluate()?;
            if let Ok(mut cache) = self.last_byte_work.try_lock() {
                *cache = Some((lengths, required));
            }
            return Some(required);
        }
        evaluate()
    }

    /// Prepay one finite invocation. A returned failure preserves the previous output.
    pub fn invoke_into(
        &self,
        inputs: &[CompactInput<'_>],
        work: &mut NativeWorkMeter,
        memory: &ManagedMemoryBudget,
        limits: CompactInvocationLimits,
        output: &mut Option<CompactOutput>,
    ) -> Result<CompactInvocationReport, Error> {
        if self.capacity_aware {
            let [input, prefix] = inputs else {
                return Err(Error::ArgumentCount {
                    expected: 2,
                    actual: inputs.len(),
                });
            };
            let packet = CapacityPacket {
                inputs: [*input, *prefix],
                capacities: [input.payload[1], prefix.payload[1]],
            };
            return self.invoke_prepared(
                inputs,
                core::ptr::from_ref(&packet).cast(),
                work,
                Memory::Caller(memory),
                limits,
                output,
            );
        }
        self.invoke_prepared(inputs, inputs.as_ptr(), work, Memory::Caller(memory), limits, output)
    }

    fn invoke_prepared(
        &self,
        inputs: &[CompactInput<'_>],
        transport: *const CompactInput<'_>,
        work: &mut NativeWorkMeter,
        memory: Memory<'_>,
        limits: CompactInvocationLimits,
        output: &mut Option<CompactOutput>,
    ) -> Result<CompactInvocationReport, Error> {
        // Public inspection and a refused stack limit use the portable
        // evaluator. Preserve argument/overflow precedence without entering
        // generated code when the native stack cannot be admitted.
        let evaluator = self.byte_work.filter(|_| {
            self.contract.native_stack_bytes() <= limits.max_native_stack_bytes
        });
        let req = self.checked_requirements(inputs, evaluator)?;
        if req.native_stack_bytes > limits.max_native_stack_bytes {
            return Err(Error::StackLimit {
                required: req.native_stack_bytes,
                limit: limits.max_native_stack_bytes,
            });
        }
        work.check_memory_budget(memory.budget())?;
        work.charge(NativeExecutionPhase::Setup, req.work)?;
        let staged = if req.uses_heap {
            self.with_heap(transport, work, memory)?
        } else {
            work.bind_memory_budget(memory.budget())?;
            let mut words = [0; 6];
            self.enter(core::ptr::null_mut(), transport, &mut words)?;
            self.scalar(words[0])?
        };
        *output = Some(staged);
        Ok(CompactInvocationReport {
            work_charged: req.work,
            native_stack_bytes: req.native_stack_bytes,
        })
    }
    fn scalar(&self, word: u64) -> Result<CompactOutput, Error> {
        let kind = match self.contract.output().kind {
            CompactPortKind::Bool => NativeScalarKind::Bool,
            CompactPortKind::I64 => NativeScalarKind::I64,
            CompactPortKind::U64 => NativeScalarKind::U64,
            CompactPortKind::F64 => NativeScalarKind::F64,
            _ => return Err(Error::InvalidResult),
        };
        NativeScalarValue::from_bits(kind, word)
            .map(CompactOutput::Scalar)
            .ok_or(Error::InvalidResult)
    }
    fn enter(
        &self,
        heap: *mut c_void,
        transport: *const CompactInput<'_>,
        words: &mut View,
    ) -> Result<(), Error> {
        // SAFETY: the checked adapter reads exactly these typed records during the shared loan;
        // it cannot retain inputs. The fresh output and optional bounded heap are exclusive.
        let NativeStatus { status, origin } =
            unsafe { (self.entry)(heap, transport.cast(), words.as_mut_ptr()) };
        if status == 0 {
            Ok(())
        } else {
            Err(Error::Native { status, origin })
        }
    }
    #[inline(never)]
    fn with_heap(
        &self,
        transport: *const CompactInput<'_>,
        work: &mut NativeWorkMeter,
        memory: Memory<'_>,
    ) -> Result<CompactOutput, Error> {
        let mut words = [0; 6];
        let mut storage = OwnerStorage::default();
        // A version-two binding validates both loans and a U8 result. With
        // production admission, zeroed numeric rows are private scratch and
        // cannot escape into a typed allocation returned to the caller.
        let private_numeric_scratch = self.capacity_aware && self.contract.work_policy_version() == 9;
        let mut heap = match memory {
            Memory::Caller(budget) => Heap::try_with_private_scratch(&mut storage, budget, private_numeric_scratch),
            Memory::Context(context) => context.checkout(&mut storage, private_numeric_scratch),
        }.map_err(|_| Error::SetupAllocation)?;
        work.bind_memory_budget(memory.budget())?;
        self.enter((&mut heap as *mut Heap).cast(), transport, &mut words)?;
        let port = self.contract.output();
        let result = if let Some(shape) = port.shape {
            if !shape.accepts(words[3], words[4]) || words[1] != words[4] {
                return Err(Error::InvalidResult);
            }
            // SAFETY: the bound object produced this view in this live exclusive heap.
            // The validated output kind selects the backing layout checked in transfer.
            unsafe {
                match port.kind {
                    CompactPortKind::U8 => heap.take_u8_owned(words).map(CompactOutput::Bytes),
                    CompactPortKind::U16Row => {
                        heap.take_u16_owned(words).map(CompactOutput::U16Row)
                    }
                    CompactPortKind::U32Row => {
                        heap.take_u32_owned(words).map(CompactOutput::U32Row)
                    }
                    CompactPortKind::U64Row => {
                        heap.take_u64_owned(words).map(CompactOutput::U64Row)
                    }
                    _ => return Err(Error::InvalidResult),
                }
            }
            .map_err(|_| Error::InvalidResult)?
        } else {
            self.scalar(words[0])?
        };
        // Only a successful transaction can publish an empty registry.
        // Every failure drops the heap and releases its infrastructure.
        if let Memory::Context(context) = memory {
            context.recycle(heap);
        }
        Ok(result)
    }
}

/// A shared initialized byte prefix and the actual capacity of its allocation.
#[derive(Clone, Copy)]
pub struct CompactByteLoan<'a> {
    input: CompactInput<'a>,
    capacity: u64,
}

impl<'a> CompactByteLoan<'a> {
    /// # Safety
    /// The allocation containing the slice must have at least `capacity` bytes
    /// starting at its first byte. Only the initialized slice may be read.
    pub unsafe fn new(bytes: &'a [u8], capacity: usize) -> Option<Self> {
        (bytes.len() <= capacity && capacity <= isize::MAX as usize).then_some(Self {
            input: CompactInput::bytes(bytes),
            capacity: capacity as u64,
        })
    }
}

#[repr(C)]
struct CapacityPacket<'a> {
    inputs: [CompactInput<'a>; 2],
    capacities: [u64; 2],
}
const _: () = {
    assert!(core::mem::size_of::<CapacityPacket>() == BYTE_PAIR_PACKET_BYTES);
    assert!(core::mem::offset_of!(CapacityPacket, capacities) == BYTE_PAIR_CAPACITY_OFFSET);
};

/// The capacity-aware invocation API of a bound static-library module.
pub struct CompactByteInvocation<'a>(&'a LinkedCompactProgram);

impl LinkedCompactProgram {
    pub fn byte_loans(&self) -> Option<CompactByteInvocation<'_>> {
        self.capacity_aware.then_some(CompactByteInvocation(self))
    }
}

impl CompactByteInvocation<'_> {
    /// Capacity determines the backing reservation. The work policy continues
    /// to count initialized bytes and does not read or initialize unused space.
    pub fn invoke_into(
        &self,
        loans: [CompactByteLoan<'_>; 2],
        work: &mut NativeWorkMeter,
        memory: &ManagedMemoryBudget,
        limits: CompactInvocationLimits,
        output: &mut Option<CompactOutput>,
    ) -> Result<CompactInvocationReport, Error> {
        self.invoke(loans, work, Memory::Caller(memory), limits, output)
    }

    /// Share a live-memory account and reuse one idle owner registry.
    pub fn invoke_in_context(
        &self,
        loans: [CompactByteLoan<'_>; 2],
        work: &mut NativeWorkMeter,
        context: &CompactByteContext,
        limits: CompactInvocationLimits,
        output: &mut Option<CompactOutput>,
    ) -> Result<CompactInvocationReport, Error> {
        self.invoke(loans, work, Memory::Context(context), limits, output)
    }

    fn invoke(
        &self,
        loans: [CompactByteLoan<'_>; 2],
        work: &mut NativeWorkMeter,
        memory: Memory<'_>,
        limits: CompactInvocationLimits,
        output: &mut Option<CompactOutput>,
    ) -> Result<CompactInvocationReport, Error> {
        let packet = CapacityPacket {
            inputs: loans.map(|loan| loan.input),
            capacities: loans.map(|loan| loan.capacity),
        };
        self.0.invoke_prepared(
            &packet.inputs,
            core::ptr::from_ref(&packet).cast(),
            work,
            memory,
            limits,
            output,
        )
    }
}
