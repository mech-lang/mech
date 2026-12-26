//! Each source sees only previously checked, decoded module interfaces.
//! Compilation and linking finish before the CLI creates any live grants.

use crate::cli::outcome::CliOutcome;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use mech_core::{GenericError, MResult, MechError};
use mech_engine::draft16::{
    Capability, Delivery, Host, Interface, Module, Operation, Program, State, Value,
};
use std::io::{self, Write};
use std::path::PathBuf;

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
        .arg(
            Arg::new("no-fold")
                .long("no-fold")
                .requires("run")
                .action(ArgAction::SetTrue)
                .help("Evaluate closed initializers again at execution"),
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
        execute(
            &program,
            entry.ok_or("missing entry module")?,
            output,
            !matches.get_flag("no-fold"),
        )?;
    }
    Ok(())
}

fn execute(
    program: &Program,
    entry: &str,
    output: &mut impl Write,
    reuse: bool,
) -> Result<(), String> {
    const STDOUT: &str = "cli/stdout";
    let mut host = Host::<Value>::default();
    host.bind(STDOUT, STDOUT, vec![Capability::write("line", "string")])?;
    host.grant(STDOUT, Operation::Write, "line", None)?;
    program.run_with_constant_reuse(entry, &mut host, &mut State::default(), reuse)?;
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
