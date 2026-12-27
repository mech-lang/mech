//! Numeric executor policy for checked resident operations.
use clap::{Arg, ArgAction};
use mech_engine::draft16::NumericBackend;

pub(super) const BACKENDS: [&str; 4] = ["interpreter", "resident", "native", "gpu"];

const DEFAULT_BACKEND: &str = "resident";

pub(super) fn select_backend(
    requested: Option<&str>,
) -> Result<Option<Box<dyn NumericBackend>>, String> {
    match requested.unwrap_or(DEFAULT_BACKEND) {
        "interpreter" => Ok(None),
        "resident" => Ok(Some(Box::new(
            mech_engine::resident::ResidentBackend::default(),
        ))),
        #[cfg(feature = "draft16-native")]
        "native" => Ok(Some(Box::new(
            mech_gpu::draft16_native::NativeBackend::new()?,
        ))),
        #[cfg(not(feature = "draft16-native"))]
        "native" => {
            Err("native backend unavailable. Rebuild Mech with --features draft16-native".into())
        }
        #[cfg(feature = "draft16-gpu")]
        "gpu" => Ok(Some(Box::new(mech_gpu::draft16_gpu::GpuBackend::new()?))),
        #[cfg(not(feature = "draft16-gpu"))]
        "gpu" => Err("GPU backend unavailable. Rebuild Mech with --features draft16-gpu".into()),
        name => Err(format!("unknown numeric backend `{name}`")),
    }
}

pub(super) fn no_opt_arg() -> Arg {
    Arg::new("no-opt")
        .long("no-opt")
        .action(ArgAction::SetTrue)
        .help("Disable optional type-driven rewrites and numeric backend optimizations")
}
