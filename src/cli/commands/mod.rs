#[cfg(feature = "build")]
pub(crate) mod build;
#[cfg(feature = "bundle_web")]
pub(crate) mod bundle_web;
#[cfg(feature = "formatter")]
pub(crate) mod format;
#[cfg(feature = "run")]
mod graph;
#[cfg(feature = "run")]
pub(crate) mod repl;
#[cfg(feature = "run")]
pub(crate) mod run;
#[cfg(feature = "serve")]
pub(crate) mod serve;

#[cfg(any(feature = "run", feature = "build"))]
fn float_intermediates_arg() -> clap::Arg {
    use clap::builder::{PossibleValuesParser, TypedValueParser};
    clap::Arg::new("float-intermediates")
        .long("float-intermediates")
        .value_name("MODE")
        .value_parser(PossibleValuesParser::new(["checked", "ieee"]).map(|mode| mode == "ieee"))
        .help("Override compiler.float-intermediates in mech.mcfg for source (default checked). IEEE permits nonfinite intermediate values and requires finite published results. Bytecode fixes this choice at build time.")
}
