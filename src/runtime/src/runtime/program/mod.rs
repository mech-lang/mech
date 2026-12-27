//! Compilation, activation, execution, and observation of resident programs.
//!
//! Compiler state is ephemeral and owned by [`ProgramCompiler`]. Live program
//! state is owned by [`MechRuntime`](crate::runtime::MechRuntime) through the
//! resident session types below. The engine's resident executor remains a
//! separate lower-level component.

#[cfg(all(feature = "resident-routing-source", feature = "serde"))]
mod bundle;
#[cfg(feature = "resident-routing-source")]
mod compiler;
#[cfg(feature = "resident-routing")]
mod diagnostics;
#[cfg(all(
    feature = "compiler",
    feature = "resident-routing-source",
    not(feature = "no_std")
))]
pub(crate) mod draft16;
#[cfg(all(
    feature = "compiler",
    feature = "resident-routing-source",
    not(feature = "no_std")
))]
mod draft16_value;
mod drivers;
#[cfg(feature = "canonical-native-resources")]
mod execution_info;
#[cfg(feature = "canonical-native-resources")]
pub use execution_info::{RuntimeProgramExecutionInfo, RuntimeProgramRoute};
#[cfg(feature = "resident-external")]
pub mod external;
#[cfg(feature = "resident-routing")]
mod input;
#[cfg(feature = "resident-routing")]
mod loading;
mod query;
#[cfg(feature = "canonical-native-resources")]
mod route_failure;
#[cfg(feature = "canonical-native-resources")]
pub(crate) use route_failure::route_failure;
#[cfg(feature = "canonical-native-resources")]
pub use route_failure::{ResidentRouteFailure, ResidentRouteFailureClass};
#[cfg(feature = "resident-routing")]
mod session;
#[cfg(feature = "resident-routing")]
mod value;

#[cfg(all(test, feature = "resident-routing-source"))]
mod tests;

#[cfg(all(test, feature = "resident-routing"))]
mod artifact_tests;

#[cfg(test)]
mod query_tests;

#[cfg(all(feature = "resident-routing-source", feature = "serde"))]
pub use bundle::{
    CANONICAL_PROGRAM_BUNDLE_VERSION, CanonicalDependencySource, CanonicalProgramBundle,
};
#[cfg(feature = "resident-routing-source")]
pub(crate) use compiler::ProgramCompilerView;
#[cfg(feature = "resident-routing-source")]
pub use compiler::{
    CanonicalCompilationSource, CanonicalCompilationSources, ExecutableProgram, ProgramCompiler,
    RetainedCanonicalCompilation,
};
#[cfg(feature = "compute")]
pub use compiler::{ComputeRegionCompilation, MixedProgramCompilation};
#[cfg(feature = "resident-external")]
pub use external::*;
#[cfg(feature = "resident-routing")]
pub use input::*;
#[cfg(feature = "resident-routing")]
pub use session::*;
#[cfg(feature = "resident-routing")]
pub(crate) use value::output_value;

#[cfg(feature = "resident-routing")]
use std::sync::Arc;

#[cfg(feature = "resident-routing")]
use mech_engine::{ProgramArtifact, resident::ReactiveInstance};

#[cfg(feature = "resident-routing")]
use crate::RuntimeHostInputSource;
#[cfg(feature = "resident-routing")]
use external::ResidentAdmissionProof;

#[cfg(feature = "resident-routing")]
pub(crate) enum ActiveProgramExecution {
    None,
    #[cfg(all(
        feature = "compiler",
        feature = "resident-routing-source",
        not(feature = "no_std")
    ))]
    Platform(Box<draft16::Session>),
    ResidentPure(ResidentPureExecution),
    ResidentExternal(ResidentExternalExecution),
}

#[cfg(feature = "resident-routing")]
pub(crate) struct ResidentPureExecution {
    pub(crate) artifact: Arc<ProgramArtifact>,
    pub(crate) instance: ReactiveInstance,
}

#[cfg(feature = "resident-routing")]
pub(crate) struct ResidentExternalExecution {
    pub(crate) artifact: Arc<ProgramArtifact>,
    pub(crate) coordinator: external::ResidentExternalCoordinator,
    pub(crate) trigger_sources: Box<[RuntimeHostInputSource]>,
    pub(crate) input_sources: Box<[RuntimeHostInputSource]>,
    pub(crate) grants: ResidentAdmissionProof,
}

#[cfg(feature = "resident-routing")]
impl Default for ActiveProgramExecution {
    fn default() -> Self {
        Self::None
    }
}

/// Source semantics are independent of execution policy. Full source builds
/// use Draft 16. Reduced builds retain the subset compiled into them.
/// Only the two graph modes produce portable artifacts.
#[cfg(feature = "resident-routing-source")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SourceMode {
    #[cfg_attr(not(all(feature = "compiler", not(feature = "no_std"))), default)]
    Canonical,
    #[cfg_attr(all(feature = "compiler", not(feature = "no_std")), default)]
    Draft16,
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    Reference,
}
