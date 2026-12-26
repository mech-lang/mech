//! Each source sees only previously checked, decoded module interfaces.
//! Compilation and linking finish before the CLI creates any live grants.

use crate::cli::outcome::CliOutcome;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use mech_core::{GenericError, MResult, MechError, type_system::turn::StagingStats};
#[cfg(not(feature = "run"))]
use mech_engine::draft16::{Capability, Delivery, Host, Operation, State, Value};
use mech_engine::draft16::{ExecutionStats, Interface, Module, NumericBackend, Program};
use std::io::{self, Write};
use std::path::PathBuf;

pub(super) const BACKENDS: [&str; 4] = ["interpreter", "resident", "native", "gpu"];

// The compiler-only product can check and interpret without linking the
// resident executor. Explicit choices must never silently change backend.
#[cfg(feature = "run")]
const DEFAULT_BACKEND: &str = "resident";
#[cfg(not(feature = "run"))]
const DEFAULT_BACKEND: &str = "interpreter";

pub(super) fn select_backend(
    requested: Option<&str>,
) -> Result<Option<Box<dyn NumericBackend>>, String> {
    match requested.unwrap_or(DEFAULT_BACKEND) {
        "interpreter" => Ok(None),
        #[cfg(feature = "run")]
        "resident" => Ok(Some(Box::new(
            mech_engine::resident::ResidentBackend::default(),
        ))),
        #[cfg(not(feature = "run"))]
        "resident" => Err("resident backend unavailable. Rebuild Mech with --features run".into()),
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
        name => Err(format!("unknown Draft 16 backend `{name}`")),
    }
}

pub(super) fn no_opt_arg() -> Arg {
    Arg::new("no-opt")
        .long("no-opt")
        .action(ArgAction::SetTrue)
        .help("Disable type-directed passes and numeric backend optimizations")
}

pub(super) fn add_runtime_info(
    info: &mut serde_json::Value,
    backend: &str,
    optimized: bool,
    stats: ExecutionStats,
) {
    info["route"] = "draft16".into();
    info["routing_policy"] = "draft16".into();
    info["backend"] = backend.into();
    info["optimized"] = optimized.into();
    info["dispatched_kernels"] = stats.dispatched_kernels.into();
    info["dispatched_lanes"] = stats.dispatched_lanes.into();
    info["host_lanes"] = stats.host_lanes.into();
    info["binary_plans"] = stats.binary_plans.into();
    info["hoisted_lanes"] = stats.hoisted_lanes.into();
    info["folded_initializers"] = stats.folded_initializers.into();
    info["tagged_products"] = stats.tagged_products.into();
    info["filter_emitted"] = stats.filter_emitted.into();
    info["filter_reserved"] = stats.filter_reserved.into();
    info["filter_growths"] = stats.filter_growths.into();
    info["history_bytes_shared"] = stats.history_bytes_shared.into();
    info["history_bytes_copied"] = stats.history_bytes_copied.into();
}

pub(super) fn add_staging_info(info: &mut serde_json::Value, stats: StagingStats) {
    info["staged_actions"] = stats.staged_actions.into();
    info["reserved_slots"] = stats.reserved_slots.into();
    info["queue_growths"] = stats.capacity_growths.into();
    info["commit_moves"] = stats.commit_moves.into();
}

pub(crate) fn command() -> Command {
    Command::new("check")
        .about("Check Draft 16 Mech modules in dependency order")
        .arg(
            Arg::new("sources")
                .value_name("FILE")
                .value_parser(value_parser!(PathBuf))
                .required(true)
                .num_args(1..)
                .help("Mech sources, dependencies first. Each file stem names its module"),
        )
        .arg(no_opt_arg().visible_alias("no-fold").requires("run"))
        .arg(
            Arg::new("backend")
                .long("backend")
                .value_name("BACKEND")
                .value_parser(BACKENDS)
                .requires("run")
                .help("Select the Draft 16 numeric backend"),
        )
        .arg(
            Arg::new("runtime-info")
                .long("runtime-info")
                .requires("run")
                .action(ArgAction::SetTrue)
                .help("Print the selected backend and execution counts as JSON"),
        )
        .arg(
            Arg::new("run")
                .long("run")
                .action(ArgAction::SetTrue)
                .help("Run the final module with permission to send string lines to cli/stdout"),
        )
}

pub(crate) fn run(matches: &ArgMatches, quiet: bool) -> MResult<CliOutcome> {
    check(matches, quiet, &mut io::stdout().lock())
        .map_err(|msg| MechError::new(GenericError { msg }, None))?;
    Ok(CliOutcome::success())
}

fn check(matches: &ArgMatches, quiet: bool, output: &mut impl Write) -> Result<(), String> {
    let mut program = Program::default();
    let mut interfaces = Vec::new();
    let mut entry = None;
    for path in matches
        .get_many::<PathBuf>("sources")
        .ok_or("missing Mech source")?
    {
        let name = path
            .file_stem()
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("invalid module name in {}", path.display()))?;
        let source =
            std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let module = Module::compile(name, &source, &interfaces)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let interface = Interface::decode(&module.interface().encode()?)?;
        let writes = module.writes();
        program.link(module)?;
        if !quiet {
            eprintln!(
                "Checked {name} ({} exported kinds, {} exported values, top-level write bound {writes})",
                interface.kinds.len(),
                interface.values.len()
            );
        }
        interfaces.push(interface);
        entry = Some(name);
    }
    if matches.get_flag("run") {
        let requested = matches.get_one::<String>("backend").map(String::as_str);
        let optimized = !matches.get_flag("no-opt");
        let (backend, stats, staging) = execute(
            program,
            entry.ok_or("missing entry module")?,
            select_backend(requested)?,
            optimized,
            output,
        )?;
        if matches.get_flag("runtime-info") {
            let mut info = serde_json::json!({});
            add_runtime_info(&mut info, backend, optimized, stats);
            add_staging_info(&mut info, staging);
            writeln!(output, "MECH_RUNTIME_INFO {info}").map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

type Execution = (&'static str, ExecutionStats, StagingStats);

// Use the same admission, activation, and delivery machinery as 'mech run'.
// The check command's only grant is stdout/line.
#[cfg(feature = "run")]
fn execute(
    program: Program,
    entry: &str,
    backend: Option<Box<dyn NumericBackend>>,
    optimized: bool,
    output: &mut impl Write,
) -> Result<Execution, String> {
    use mech_runtime::{
        BasicCapability, CapabilityId, ExecutableProgram, ResidentDurabilityPolicy, RuntimeBuilder,
    };
    use std::sync::{Arc, Mutex};
    #[derive(Clone, Debug, Default)]
    struct Output(Arc<Mutex<Vec<u8>>>);
    impl mech_terminal::CliBackend for Output {
        fn env_var(&self, _: &str) -> MResult<Option<String>> {
            Ok(None)
        }
        fn write_stdout(&mut self, text: &str) -> MResult<()> {
            self.0.lock().unwrap().extend_from_slice(text.as_bytes());
            Ok(())
        }
        fn write_stderr(&mut self, _: &str) -> MResult<()> {
            Err(MechError::new(
                GenericError {
                    msg: "stderr is unavailable in check".into(),
                },
                None,
            ))
        }
    }
    let sink = Output::default();
    let mut runtime = RuntimeBuilder::new()
        .resource_provider(Box::new(mech_terminal::CliResourceProvider::new(
            sink.clone(),
        )))
        .build()
        .map_err(|e| format!("{e:?}"))?;
    let subject = runtime
        .runtime_context()
        .map_err(|e| format!("{e:?}"))?
        .subject()
        .to_owned();
    runtime
        .grant_capability(Arc::new(BasicCapability::from_keys(
            CapabilityId(1),
            subject,
            "cli://cli/stdout/line",
            ["write"],
        )))
        .map_err(|e| format!("{e:?}"))?;
    runtime.configure_platform(backend, optimized);
    let product =
        ExecutableProgram::from_linked_modules(program, entry).map_err(|e| format!("{e:?}"))?;
    runtime
        .load_executable(product, ResidentDurabilityPolicy::Volatile)
        .map_err(|e| format!("{e:?}"))?;
    output
        .write_all(&sink.0.lock().unwrap())
        .and_then(|_| output.flush())
        .map_err(|e| e.to_string())?;
    let (backend, stats) = runtime.platform_stats().ok_or("missing execution stats")?;
    Ok((
        backend,
        stats,
        runtime
            .platform_staging_stats()
            .ok_or("missing staging stats")?,
    ))
}

// Minimal compiler-only builds have no resident host. They use the same
// checked engine product and the in-memory turn host.
#[cfg(not(feature = "run"))]
fn execute(
    mut program: Program,
    entry: &str,
    backend: Option<Box<dyn NumericBackend>>,
    optimized: bool,
    output: &mut impl Write,
) -> Result<Execution, String> {
    if let Some(backend) = backend {
        program.set_boxed_backend(backend);
    }
    program.set_optimized(optimized);
    const STDOUT: &str = "cli/stdout";
    let mut host = Host::<Value>::default();
    host.bind(STDOUT, STDOUT, vec![Capability::write("line", "string")])?;
    host.grant(STDOUT, Operation::Write, "line", None)?;
    program.run(entry, &mut host, &mut State::default())?;
    while let Some(status) = host.dispatch(|intent| {
        let Some(line) = intent.payload.text() else {
            return Delivery::Failed;
        };
        // A partial write might already be visible. Never resend that intent.
        match writeln!(output, "{line}").and_then(|_| output.flush()) {
            Ok(()) => Delivery::Delivered,
            Err(_) => Delivery::Uncertain,
        }
    })? {
        if status != Delivery::Delivered {
            return Err(format!("stdout delivery after commit was {status:?}"));
        }
    }
    Ok((
        program.backend_name(),
        program.execution_stats(),
        host.staging_stats(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_run_reports_actual_execution_and_preserves_no_fold() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("main.mec");
        std::fs::write(&path, "x<f64> := 3\n~y<f64> := 4\nresult := x + y\n").unwrap();
        for flag in [None, Some("--no-opt"), Some("--no-fold")] {
            for backend in [None, Some("interpreter")] {
                let mut argv = vec!["check", "--run", "--runtime-info"];
                if let Some(name) = backend {
                    argv.extend(["--backend", name]);
                }
                argv.extend(flag);
                argv.push(path.to_str().unwrap());
                let matches = command().try_get_matches_from(argv).unwrap();
                let mut out = vec![];
                check(&matches, true, &mut out).unwrap();
                let message = std::str::from_utf8(&out).unwrap();
                let info: serde_json::Value =
                    serde_json::from_str(message.strip_prefix("MECH_RUNTIME_INFO ").unwrap())
                        .unwrap();
                let expected = backend.unwrap_or(DEFAULT_BACKEND);
                assert_eq!(info["backend"], expected);
                assert_eq!(info["optimized"], flag.is_none());
                assert_eq!(info["folded_initializers"], usize::from(flag.is_none()));
                assert_eq!(
                    info["dispatched_lanes"],
                    usize::from(expected == "resident")
                );
                assert_eq!(info["host_lanes"], usize::from(expected == "interpreter"));
            }
        }
    }

    #[test]
    fn backend_selection_requires_execution_and_never_substitutes() {
        for backend in BACKENDS {
            assert!(
                command()
                    .try_get_matches_from(["check", "--backend", backend, "main.mec"])
                    .is_err()
            );
        }
        assert!(select_backend(Some("cpu-scalar")).is_err());
        #[cfg(not(feature = "run"))]
        assert!(select_backend(Some("resident")).is_err());
        #[cfg(not(feature = "draft16-native"))]
        assert!(select_backend(Some("native")).is_err());
        #[cfg(not(feature = "draft16-gpu"))]
        assert!(select_backend(Some("gpu")).is_err());
    }

    #[test]
    fn only_run_delivers_ordered_lines_from_the_last_module() {
        let dir = tempfile::tempdir().unwrap();
        let relay = dir.path().join("relay.mec");
        let client = dir.path().join("client.mec");
        std::fs::write(
            &relay,
            r#"
<logger> := <@{:write(line<string>)}>
log(@o<logger>, x<string>) => (y<string>) :=
  @o/line <- x
  y := x.
<+ log
"#,
        )
        .unwrap();
        std::fs::write(
            &client,
            r#"
+> relay/log
+> @out := cli/stdout
log(@out, "first")
log(@out, "second")
"#,
        )
        .unwrap();

        for run in [false, true] {
            let mut argv = vec!["mech", "check"];
            if run {
                argv.push("--run");
            }
            argv.extend([relay.to_str().unwrap(), client.to_str().unwrap()]);
            let cli = crate::cli::app::build_cli()
                .try_get_matches_from(argv)
                .unwrap();
            let mut out = vec![];
            check(cli.subcommand_matches("check").unwrap(), true, &mut out).unwrap();
            assert_eq!(
                String::from_utf8(out).unwrap(),
                if run { "first\nsecond\n" } else { "" }
            );
        }
    }

    #[test]
    fn a_failed_check_writes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("broken.mec");
        std::fs::write(
            &path,
            r#"+> @out := cli/stdout
@out/line <- "premature"
<bad> := <writes-at-most(string,1)>
"#,
        )
        .unwrap();
        let args = command()
            .try_get_matches_from(["check", "--run", path.to_str().unwrap()])
            .unwrap();
        let mut out = vec![];
        assert!(
            check(&args, true, &mut out)
                .unwrap_err()
                .contains("writes-at-most")
        );
        assert!(out.is_empty());
    }
}
