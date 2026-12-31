mod binding;
mod terminal;
pub use terminal::{CompactTerminal, CompactTerminalOutput};
#[cfg(feature = "canonical-native-program")]
pub(super) use terminal::{TERMINAL_CAPACITY, TERMINAL_SPAN};
#[cfg(test)]
mod collection_tests;
pub(in crate::native_artifact::program) mod collection_work;
pub(in crate::native_artifact::program) mod composition_work;
pub(in crate::native_artifact::program) mod contract;
mod invoke;
pub use invoke::{CompactByteInvocation, CompactByteLoan};
#[cfg(test)]
mod iteration_tests;
pub(in crate::native_artifact::program) mod production_work;
pub(in crate::native_artifact::program) mod iteration_work;
#[cfg(test)]
mod tests;

use crate::native_artifact::NativeExecutionError;
pub use crate::native_artifact::compact_runtime::{
    CompactByteContext, CompactOwnedBytes, CompactOwnedU16Row, CompactOwnedU32Row,
    CompactOwnedU64Row,
};
pub use binding::{LinkedCompactProgram, NativeCompactModule};
pub use contract::{CompactContract, CompactPort, CompactPortKind, CompactShape};
use core::marker::PhantomData;
pub use mech_engine::native_artifact::NativeScalarValue;

/// A typed scalar or a shared loan of an initialized unsigned row for one synchronous call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactInput<'a> {
    tag: u64,
    payload: [u64; 2],
    borrow: PhantomData<&'a ()>,
}

impl<'a> CompactInput<'a> {
    fn scalar(tag: CompactPortKind, value: NativeScalarValue) -> Self {
        Self {
            tag: tag as u64,
            payload: [value.to_bits(), 0],
            borrow: PhantomData,
        }
    }
    pub fn bool(value: bool) -> Self {
        Self::scalar(CompactPortKind::Bool, NativeScalarValue::Bool(value))
    }
    pub fn u64(value: u64) -> Self {
        Self::scalar(CompactPortKind::U64, NativeScalarValue::U64(value))
    }
    pub fn i64(value: i64) -> Self {
        Self::scalar(CompactPortKind::I64, NativeScalarValue::I64(value))
    }
    pub fn f64(value: f64) -> Self {
        Self::scalar(
            CompactPortKind::F64,
            NativeScalarValue::F64(mech_core::snapshot::F64Bits::from_bits(value.to_bits())),
        )
    }
    fn row<T>(tag: CompactPortKind, value: &'a [T]) -> Self {
        Self {
            tag: tag as u64,
            payload: [value.as_ptr() as u64, value.len() as u64],
            borrow: PhantomData,
        }
    }

    pub fn bytes(value: &'a [u8]) -> Self {
        Self::row(CompactPortKind::U8, value)
    }

    pub fn u16_row(value: &'a [u16]) -> Self {
        Self::row(CompactPortKind::U16Row, value)
    }

    pub fn u32_row(value: &'a [u32]) -> Self {
        Self::row(CompactPortKind::U32Row, value)
    }

    pub fn u64_row(value: &'a [u64]) -> Self {
        Self::row(CompactPortKind::U64Row, value)
    }
}

#[repr(C)]
struct RawArgument {
    tag: u64,
    payload: [u64; 2],
}
#[cfg(target_pointer_width = "64")]
const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<RawArgument>() == 24 && align_of::<RawArgument>() == 8);
    assert!(offset_of!(RawArgument, tag) == 0 && offset_of!(RawArgument, payload) == 8);
    assert!(size_of::<CompactInput>() == size_of::<RawArgument>());
    assert!(align_of::<CompactInput>() == align_of::<RawArgument>());
    assert!(offset_of!(CompactInput, tag) == offset_of!(RawArgument, tag));
    assert!(offset_of!(CompactInput, payload) == offset_of!(RawArgument, payload));
};

pub enum CompactOutput {
    Scalar(NativeScalarValue),
    Bytes(CompactOwnedBytes),
    U16Row(CompactOwnedU16Row),
    U32Row(CompactOwnedU32Row),
    U64Row(CompactOwnedU64Row),
}

/// Bounds generated frames. The host supplies stack for Rust, runtime helpers and the allocator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompactInvocationLimits {
    pub max_native_stack_bytes: u64,
}
impl Default for CompactInvocationLimits {
    fn default() -> Self {
        Self {
            max_native_stack_bytes: 64 * 1024,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompactInvocationRequirements {
    pub work: u64,
    pub native_stack_bytes: u64,
    pub uses_heap: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompactInvocationReport {
    pub work_charged: u64,
    pub native_stack_bytes: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompactLinkError {
    Header,
    Contract,
    Target,
    RuntimeAbi,
    Binding,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompactInvocationError {
    ArgumentCount {
        expected: usize,
        actual: usize,
    },
    ArgumentKind {
        index: usize,
        expected: CompactPortKind,
    },
    ArgumentShape {
        index: usize,
        columns: u64,
    },
    ResourceOverflow,
    StackLimit {
        required: u64,
        limit: u64,
    },
    Account(NativeExecutionError),
    SetupAllocation,
    InvalidResult,
    Native {
        status: u64,
        origin: u64,
    },
}
impl From<NativeExecutionError> for CompactInvocationError {
    fn from(error: NativeExecutionError) -> Self {
        Self::Account(error)
    }
}
