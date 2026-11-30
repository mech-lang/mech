//! Compiler-only native emission shared across strategy owners.
pub(in crate::native_artifact) mod backend;
pub(in crate::native_artifact) mod common;
pub(in crate::native_artifact) mod control;

pub(in crate::native_artifact) mod compilation_inputs;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod compilation_policy;

#[cfg(feature = "canonical-native")]
pub(in crate::native_artifact) mod options;

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) mod route_work;
