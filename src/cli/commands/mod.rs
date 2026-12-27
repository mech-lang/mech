#[cfg(feature = "build")]
pub(crate) mod build;
#[cfg(feature = "bundle_web")]
pub(crate) mod bundle_web;
#[cfg(all(feature = "compiler", feature = "serde", not(feature = "no_std")))]
pub(crate) mod draft16;
#[cfg(feature = "formatter")]
pub(crate) mod format;
#[cfg(feature = "run")]
pub(crate) mod repl;
#[cfg(feature = "run")]
pub(crate) mod run;
#[cfg(feature = "serve")]
pub(crate) mod serve;

#[cfg(any(feature = "run", feature = "build"))]
fn draft16_graph_arg() -> clap::Arg {
    clap::Arg::new("draft16")
        .long("draft16")
        .action(clap::ArgAction::SetTrue)
        .help("Use the default Draft 16 graph compiler (accepted for compatibility)")
}

#[cfg(any(feature = "run", feature = "build"))]
fn legacy_types_arg() -> clap::Arg {
    clap::Arg::new("legacy-types")
        .long("legacy-types")
        .conflicts_with("draft16")
        .action(clap::ArgAction::SetTrue)
        .help("Compile source with the earlier type rules. Existing bytecode keeps its original semantics.")
}
