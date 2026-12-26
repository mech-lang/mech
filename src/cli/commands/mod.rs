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
        .help("Enable supported Draft 16 extensions in the ordinary graph compiler")
}
