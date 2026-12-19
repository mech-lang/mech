//! One caller-visible backing for a source-proved, scalar-only append.
//! The normal adapter handles every miss, including a retained result or
//! concurrent call. No contents or output values are cached.
use super::{CompactByteContext, CompactContract, LinkedCompactProgram};
use crate::native_artifact::{NativeExecutionPhase, NativeWorkMeter};
use mech_core::ManagedMemoryReservation;
use std::{
    cell::UnsafeCell,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

// One cache line of payload. The bound enters work and memory admission,
// never recognition of a source predicate or a source literal.
pub(in crate::native_artifact::program) const TERMINAL_CAPACITY: usize = 64;
pub(in crate::native_artifact::program) const TERMINAL_SPAN: u64 = 1 << 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Append {
    word: u64,
    descriptor: u64,
}
pub(super) type Projection = extern "C" fn(u64, u64, u64) -> Append;

#[derive(Clone, Copy)]
pub(super) struct Admission {
    projection: Projection,
    prefix: usize,
    work: u64,
}

impl Admission {
    pub(super) fn new(
        contract: CompactContract<'_>,
        projection: Projection,
        prefix: usize,
    ) -> Option<Self> {
        let max = TERMINAL_CAPACITY as u64;
        if !contract.byte_pair() || prefix >= 2 || !contract.uses_heap() {
            return None;
        }
        // A shape accepting both ends admits every length between them.
        for port in contract.inputs().chain([contract.output()]) {
            let shape = port.shape?;
            if !shape.accepts(1, 0) || !shape.accepts(1, max) {
                return None;
            }
        }
        let work = contract
            .production_work()?
            .rectangle(contract.fixed_work(), [max; 2])?;
        Some(Self {
            projection,
            prefix,
            work,
        })
    }
}

struct Storage {
    busy: AtomicBool,
    bytes: UnsafeCell<[u8; TERMINAL_CAPACITY]>,
    _reservation: ManagedMemoryReservation,
}

// SAFETY: only a successful acquire may write the payload. The sole
// non-cloneable output retains that lease until its last read is over.
unsafe impl Sync for Storage {}

/// A prepared, independently metered shortcut for a static byte library.
/// Its work and stack limits are immutable for the context lifetime.
pub struct CompactTerminal {
    storage: Arc<Storage>,
    admission: Admission,
    limit: u64,
}

/// Exclusive lease with the same lifetime semantics as an owned result.
pub struct CompactTerminalOutput {
    storage: Arc<Storage>,
    len: usize,
    capacity: usize,
}

impl CompactTerminalOutput {
    #[inline]
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: the output owns the lease. Its initialized prefix cannot
        // be touched by another acquisition before this shared borrow ends.
        unsafe { &(&*self.storage.bytes.get())[..self.len] }
    }
    #[inline]
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

impl Drop for CompactTerminalOutput {
    #[inline]
    fn drop(&mut self) {
        self.storage.busy.store(false, Ordering::Release);
    }
}

impl LinkedCompactProgram {
    pub fn prepare_terminal(
        &self,
        memory: &CompactByteContext,
        work: u64,
        stack: u64,
    ) -> Option<CompactTerminal> {
        let admission = self.terminal?;
        if self.contract.native_stack_bytes() > stack || admission.work > work {
            return None;
        }
        // Charge both reference counts and all backing before allocation.
        let allocation = size_of::<Storage>() + 2 * size_of::<usize>();
        let reservation = memory.budget().reserve_capacity(allocation as u64).ok()?;
        Some(CompactTerminal {
            storage: Arc::new(Storage {
                busy: AtomicBool::new(false),
                bytes: UnsafeCell::new([0; TERMINAL_CAPACITY]),
                _reservation: reservation,
            }),
            admission,
            limit: work,
        })
    }
}

impl CompactTerminal {
    /// Execute only a fully prepaid terminal trace. The projection receives
    /// initialized lengths and available capacity. It cannot touch payloads.
    /// A declined projection is included in the ordinary adapter work bound.
    #[inline]
    pub fn try_append(&self, rows: [(&[u8], usize); 2]) -> Option<CompactTerminalOutput> {
        let Admission {
            prefix,
            projection,
            work,
        } = self.admission;
        let (initial, capacity) = rows[prefix];
        let (span, extent) = rows[1 - prefix];
        if capacity > TERMINAL_CAPACITY || span.len() > TERMINAL_CAPACITY || span.len() > extent {
            return None;
        }
        let room = capacity.checked_sub(initial.len())?;
        // A fresh per-call account is never reused by another invocation.
        // The work maximum covers every node, all selected code and copies.
        let mut meter = NativeWorkMeter::new(self.limit).ok()?;
        meter.charge(NativeExecutionPhase::Setup, work).ok()?;
        let append = projection(span.len() as u64, initial.len() as u64, room as u64);
        let width = append.descriptor & !TERMINAL_SPAN;
        let span = if append.descriptor & TERMINAL_SPAN == 0 {
            &[]
        } else {
            span
        };
        if !(1..=8).contains(&width) || width as usize + span.len() > room {
            return None;
        }
        let width = width as usize;
        let start = initial.len();
        let split = start + width;
        let len = split + span.len();
        if self.storage.busy.swap(true, Ordering::Acquire) {
            return None;
        }
        let output = CompactTerminalOutput {
            storage: self.storage.clone(),
            len,
            capacity,
        };
        // SAFETY: this acquire owns the only mutable access. Source slices
        // cannot borrow the same backing because its live lease would have
        // refused acquisition. Every destination range fits by the room test.
        let bytes = unsafe { &mut *self.storage.bytes.get() };
        use crate::native_artifact::compact_runtime::copy_bytes;
        copy_bytes(&mut bytes[..start], initial);
        copy_bytes(
            &mut bytes[start..split],
            &append.word.to_le_bytes()[..width],
        );
        copy_bytes(&mut bytes[split..len], span);
        Some(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_artifact::program::compact_invocation::{
        CompactPortKind,
        production_work::{Op, WorkDag},
        tests::production_byte_probe,
    };

    extern "C" fn frame(n: u64, used: u64, _room: u64) -> Append {
        Append {
            word: n | used << 8,
            descriptor: TERMINAL_SPAN | 2,
        }
    }

    fn program(scale: u64) -> LinkedCompactProgram {
        use super::super::production_work::tests::{ROW, encoding};
        let mut dag = WorkDag::default();
        let n = dag.row_length(0, CompactPortKind::U8).unwrap();
        let used = dag.row_length(1, CompactPortKind::U8).unwrap();
        let sum = dag.binary(Op::Add, n, used).unwrap();
        let factor = dag.constant(scale);
        let root = dag.binary(Op::Multiply, sum, factor).unwrap();
        let mut second = ROW;
        second[1] = 6;
        let bytes = encoding(&dag, root, 29, &[ROW, second], ROW);
        let contract = CompactContract::parse(Box::leak(bytes.into_boxed_slice())).unwrap();
        LinkedCompactProgram {
            contract,
            terminal: Admission::new(contract, frame, 1),
            entry: production_byte_probe,
            byte_work: None,
            capacity_aware: true,
            last_byte_work: Default::default(),
        }
    }

    #[test]
    fn upper_corner_includes_both_lengths_and_refuses_overflow_or_insufficient_limits() {
        let program = program(7);
        let work = program.contract.fixed_work() + 7 * (2 * TERMINAL_CAPACITY as u64);
        let stack = program.contract.native_stack_bytes();
        let context = CompactByteContext::new(8192);
        assert_eq!(program.terminal.unwrap().work, work);
        assert!(
            program
                .prepare_terminal(&context, work - 1, stack)
                .is_none()
        );
        assert!(
            program
                .prepare_terminal(&context, work, stack - 1)
                .is_none()
        );
        assert!(
            program
                .prepare_terminal(&CompactByteContext::new(1), work, stack)
                .is_none()
        );
        assert!(program.prepare_terminal(&context, work, stack).is_some());
        assert_eq!(context.budget().used_bytes(), 0);
        assert!(self::program(u64::MAX).terminal.is_none());
    }

    #[test]
    fn leased_backing_is_charged_until_last_result_and_never_reused_while_readable() {
        let context = CompactByteContext::new(8192);
        let budget = context.budget().clone();
        let terminal = program(7)
            .prepare_terminal(&context, u64::MAX, u64::MAX)
            .unwrap();
        let charge = budget.used_bytes();
        assert!(charge >= TERMINAL_CAPACITY as u64);
        assert!(terminal.try_append([(&[1], 1), (&[2], 3)]).is_none());
        assert!(
            terminal
                .try_append([(&[1], 1), (&[2], TERMINAL_CAPACITY + 1)])
                .is_none()
        );
        let input = [(&[1, 7, 4][..], 3), (&[9, 8][..], 7)];
        let first = terminal.try_append(input).unwrap();
        assert_eq!(first.as_slice(), &[9, 8, 3, 2, 1, 7, 4]);
        std::thread::scope(|scope| {
            scope.spawn(|| assert!(terminal.try_append(input).is_none()));
        });
        drop(first);
        let last = terminal.try_append([(&[3], 1), (&[], 3)]).unwrap();
        drop(terminal);
        drop(context);
        assert_eq!(budget.used_bytes(), charge);
        assert_eq!(last.as_slice(), &[1, 0, 3]);
        drop(last);
        assert_eq!(budget.used_bytes(), 0);
    }
}
