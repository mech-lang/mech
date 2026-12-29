//! Evidence carried over a state-machine transition must still describe
//! the value actually indexed when the continuation resumes.
use super::*;

const MACHINE: &str = r#"#Window(row<[u64]>, index<u64>) => <u64>
  | :Start(row<[u64]>, index<u64>)
  | :Saved(row<[u64]>, index<u64>)
  | :Ready(row<[u64]>, index<u64>).
#Window(row, index) -> :Start(row, index)
  :Start(x, i) ~> :Saved(x, i)
  :Saved(x, i) ~> :Ready(x, i)
  :Ready(x, i) => x[i]."#;
const ROW: &str = "[1u64 2u64 3u64 4u64 5u64 6u64 7u64 8u64 9u64 10u64]";

#[test]
fn a_suspended_row_keeps_its_position_witness() {
    cpu(held_row);
}

pub fn held_row(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        let source = format!("{prefix}{MACHINE}\n#Window({ROW}, 8u64)\n");
        on_declared(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(8)));
    }
}

#[test]
fn a_function_cannot_suspend_by_calling_a_machine() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}{MACHINE}\nbad(i<u64>) => <u64> := #Window({ROW}, i).\nbad(8u64)\n"
            );
            rejects(opt, &source, "cannot suspend inside a function");
            rejects(
                opt,
                &source.replace("bad(8u64)", "8u64"),
                "cannot suspend inside a function",
            );
        }
    }
}

#[test]
fn an_index_must_still_fit_the_row_on_resume() {
    cpu(changed_row);
}

pub fn changed_row(ex: &GraphNumericBackend, opt: Optimizations) {
    let machine = MACHINE.replace(
        "~> :Ready(x, i)",
        "~> :Ready([1u64 2u64 3u64 4u64 5u64], i)",
    );
    for prefix in ["", "tag<m> := 1\n"] {
        let good = format!("{prefix}{machine}\n#Window({ROW}, 5u64)\n");
        on_declared(ex, opt, &good, |rt| assert_eq!(output(rt), Data::U64(5)));
        let source = format!("{prefix}{machine}\n#Window({ROW}, 8u64)\n");
        let compiled = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&source)
            .unwrap();
        let artifact = compiled.artifact();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
        for route in [Route::Source, Route::Artifact, Route::Bytecode] {
            let mut rt = builder().build().unwrap();
            rt.set_graph_optimizations(opt);
            ex.with(|| {
                let error = match route {
                    Route::Source => rt.load_source_program(&source, Retained),
                    Route::Artifact => rt.load_compiled_program(artifact.clone(), Retained),
                    Route::Bytecode => rt.load_bytecode_program(&bytes, Retained),
                }
                .unwrap_err();
                let diagnostic = format!("{error:?}");
                assert!(
                    diagnostic.contains("ActivationFailure: resident continuation failed")
                        && diagnostic.contains("IndexOutOfRange { index: 8, upper_bound: 5 }"),
                    "{route:?} {error:?}"
                );
                assert!(rt.program_output_value().unwrap().is_none());
                let loaded = rt.load_source_program(&good, Retained).unwrap();
                assert_eq!(
                    loaded.initial_value.value().canonical_data_draft().unwrap(),
                    Data::U64(5)
                );
            });
        }
    }
}

#[test]
fn a_synchronous_machine_is_legal_inside_a_function() {
    let machine = MACHINE.replace("~>", "->");
    cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}{machine}\nread(i<u64>) => <u64> := #Window(index: i, row: {ROW}).\nread(8u64)\n"
            );
            on_declared(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(8)));
        }
    });
}

#[test]
fn a_machine_resolves_declared_aliases_before_its_arguments() {
    let machine = MACHINE.replace("<[u64]>", "<samples>");
    cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}<samples> := <[u64]>\n{machine}\n#Window(index: 8u64, row: {ROW})\n"
            );
            on_declared(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(8)));
        }
    });
}
