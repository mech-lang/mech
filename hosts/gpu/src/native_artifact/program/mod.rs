//! Canonical managed-program owners.
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod compiled_module;
#[cfg(feature = "canonical-native-program-runtime")]
mod packed_liveness;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod prepare;
pub(in crate::native_artifact) mod protocol;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod application;
#[cfg(feature = "canonical-native-program")]
mod compilation;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod compilation_report;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod compiler;
#[cfg(any(
    feature = "canonical-native",
    feature = "canonical-native-program-runtime"
))]
#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact) struct NativeCodeFootprint {
    pub stack_bytes: u64,
    pub code_bytes: u64,
}

#[cfg(feature = "canonical-native")]
pub(in crate::native_artifact) mod footprint;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod image;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod limits;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod linked;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod runtime;

#[cfg(feature = "canonical-native")]
pub(in crate::native_artifact) mod codegen;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod compact;
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod thin;
#[cfg(feature = "canonical-native-program-runtime")]
pub(in crate::native_artifact) mod compact_invocation;
