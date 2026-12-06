use super::*;
use crate::native_artifact::{
    NativeExecutionPhase, NativeWorkMeter,
    compact_runtime::{Heap, NativeStatus, OwnerStorage, View},
};
use core::ffi::c_void;
use mech_core::ManagedMemoryBudget;
use mech_engine::native_artifact::NativeScalarKind;
type Error = CompactInvocationError;

impl LinkedCompactProgram {
    /// Inspect this argument list without charging either account or entering generated code.
    pub fn requirements(
        &self,
        inputs: &[CompactInput<'_>],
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
            6 | 7 => c
                .composition_work()
                .expect("validated composition work")
                .required(c.fixed_work(), inputs),
            _ => unreachable!("validated compact work policy"),
        }
        .ok_or(Error::ResourceOverflow)?;
        Ok(CompactInvocationRequirements {
            work,
            native_stack_bytes: c.native_stack_bytes(),
            uses_heap: c.uses_heap(),
        })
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
        let req = self.requirements(inputs)?;
        if req.native_stack_bytes > limits.max_native_stack_bytes {
            return Err(Error::StackLimit {
                required: req.native_stack_bytes,
                limit: limits.max_native_stack_bytes,
            });
        }
        work.check_memory_budget(memory)?;
        work.charge(NativeExecutionPhase::Setup, req.work)?;
        let staged = if req.uses_heap {
            self.with_heap(inputs, work, memory)?
        } else {
            work.bind_memory_budget(memory)?;
            let mut words = [0; 6];
            self.enter(core::ptr::null_mut(), inputs, &mut words)?;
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
        inputs: &[CompactInput<'_>],
        words: &mut View,
    ) -> Result<(), Error> {
        // SAFETY: the checked adapter reads exactly these typed records during the shared loan;
        // it cannot retain inputs. The fresh output and optional bounded heap are exclusive.
        let NativeStatus { status, origin } =
            unsafe { (self.entry)(heap, inputs.as_ptr().cast(), words.as_mut_ptr()) };
        if status == 0 {
            Ok(())
        } else {
            Err(Error::Native { status, origin })
        }
    }
    #[inline(never)]
    fn with_heap(
        &self,
        inputs: &[CompactInput<'_>],
        work: &mut NativeWorkMeter,
        memory: &ManagedMemoryBudget,
    ) -> Result<CompactOutput, Error> {
        let mut words = [0; 6];
        let mut storage = OwnerStorage::default();
        let mut heap = Heap::try_with_owner_storage_and_budget(&mut storage, memory)
            .map_err(|_| Error::SetupAllocation)?;
        work.bind_memory_budget(memory)?;
        self.enter((&mut heap as *mut Heap).cast(), inputs, &mut words)?;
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
        // Dropping the bounded heap discards every still-registered private owner before publication.
        drop(heap);
        Ok(result)
    }
}
