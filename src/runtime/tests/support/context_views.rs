//! §7.3 and §11.6. The host deliberately grants more than the source view.
use mech_core::{MResult, ValueData};
use mech_engine::draft16::Optimizations;
use mech_runtime::{
    BasicCapability, CapabilityId, ResidentDurabilityPolicy::Retained, RuntimeBuilder,
};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
struct Arguments(Arc<Mutex<Vec<usize>>>);

impl mech_terminal::CliBackend for Arguments {
    fn argument(&self, index: usize) -> MResult<Option<std::ffi::OsString>> {
        self.0.lock().unwrap().push(index);
        Ok(Some(match index {
            1 => "north".into(),
            2 => "south".into(),
            _ => panic!("unexpected argument {index}"),
        }))
    }

    fn env_var(&self, _: &str) -> MResult<Option<String>> {
        panic!("no environment read")
    }

    fn write_stdout(&mut self, _: &str) -> MResult<()> {
        panic!("unexpected output")
    }

    fn write_stderr(&mut self, _: &str) -> MResult<()> {
        panic!("unexpected output")
    }
}

const VIEWS: &str = "@all := cli://cli/args{:read(*)}\n@first := @all{:read(1)}\n@same := @first\n";

fn cli(args: &Arguments) -> RuntimeBuilder {
    RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(mech_terminal::CliResourceProvider::new(
            args.clone(),
        )))
}

fn granted(args: &Arguments, options: Optimizations) -> mech_runtime::MechRuntime {
    let mut rt = cli(args).build().unwrap();
    rt.set_graph_optimizations(options);
    let subject = rt.runtime_context().unwrap().subject().to_owned();
    for (id, path) in [(1, "cli://cli/args/1"), (2, "cli://cli/args/2")] {
        rt.grant_capability(Arc::new(BasicCapability::from_keys(
            CapabilityId(id),
            subject.clone(),
            path,
            ["read"],
        )))
        .unwrap();
    }
    rt
}

#[test]
fn restricted_cli_views_survive_admission_and_decoding() {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for (expr, expected, observed) in [
            ("@first/1", "north", 1),
            ("@same/1", "north", 1),
            ("@all/2", "south", 2),
        ] {
            let source = format!("{VIEWS}item := {expr}\nitem");
            let planning = Arguments::default();
            let artifact = cli(&planning)
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options)
                .compile_source_artifact(&source)
                .unwrap();
            let bytes =
                mech_engine::encode_program_artifact_bytecode_v1(artifact.artifact()).unwrap();
            assert!(planning.0.lock().unwrap().is_empty());
            for route in ["source", "artifact", "bytecode"] {
                let args = Arguments::default();
                let mut rt = granted(&args, options);
                match route {
                    "source" => rt.load_source_program(&source, Retained),
                    "artifact" => rt.load_compiled_program(artifact.artifact().clone(), Retained),
                    _ => rt.load_bytecode_program(&bytes, Retained),
                }
                .unwrap_or_else(|e| panic!("{route} {expr}: {e:?}"));
                let value = rt.program_output_value().unwrap().unwrap();
                assert!(
                    matches!(value.value().data(), ValueData::String(s) if s.as_ref() == expected)
                );
                assert_eq!(args.0.lock().unwrap().as_slice(), &[observed]);
            }
        }
        for (tail, denied, operation) in [
            ("leaked := @first/2\n<+ leaked", "@first", ":read"),
            ("a := @all/2\nleaked := @same/2", "@same", ":read"),
            ("leaked := @same/2\na := @all/2", "@same", ":read"),
            ("@wide := @same{:read(*)}\na := @wide/2", "@same", "read"),
            (
                "@sink := @same{:write(1)}\n@sink/1 <- \"x\"",
                "@same",
                "write",
            ),
        ] {
            let source = format!("{VIEWS}{tail}");
            let args = Arguments::default();
            let mut rt = granted(&args, options);
            let error = rt
                .load_source_program(&source, Retained)
                .err()
                .expect("view denial");
            let msg = error.display_message();
            assert!(
                msg.contains(denied) && msg.contains(operation),
                "{tail}: {msg}"
            );
            if operation == ":read" {
                assert!(msg.contains("at 2"), "{msg}");
            }
            assert!(args.0.lock().unwrap().is_empty());
        }
    }
}
