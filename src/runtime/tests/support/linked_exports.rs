//! Separate compilation, linking and execution exercise different boundaries.
//! Only the declared exports travel from a producer to its caller.
use super::*;
use mech_engine::draft16::{Bound, Interface, Kind, Module, Program, Recovery};

const DIRECT: &str = r#"+> relay/{log, emit}
+> @out := cli/stdout
answer := emit(log, @out, "hello")
answer"#;
const VIA_CLIENT: &str = r#"+> relay/{log}
+> client/{forward}
+> @out := cli/stdout
answer := forward(log, @out, "hello")
answer"#;

fn exported(module: &Module) -> Interface {
    let bytes = module.interface().encode().unwrap();
    let exported = Interface::decode(&bytes).unwrap();
    assert_eq!(&exported, module.interface());
    exported
}

#[test]
fn relay_and_client_are_checked_only_from_decoded_exports() {
    let relay = Module::compile("relay", RELAY, &[]).unwrap();
    let api = exported(&relay);
    assert_eq!(
        api.kinds.keys().map(String::as_str).collect::<Vec<_>>(),
        ["limited", "logger", "quiet", "writer"]
    );
    assert_eq!(
        api.values.keys().map(String::as_str).collect::<Vec<_>>(),
        ["emit", "log"]
    );
    let client = Module::compile("client", FORWARDER, std::slice::from_ref(&api)).unwrap();
    let surface = exported(&client);
    for (name, writes) in [
        ("forward", Bound::Unknown),
        ("record-line", Bound::Finite(1)),
        ("observe", Bound::ZERO),
    ] {
        let evidence = &surface.function(name).unwrap().summary;
        assert_eq!(evidence.writes, writes);
        if writes == Bound::ZERO {
            assert!(evidence.requires.is_empty());
            continue;
        }
        let [send] = evidence.requires.as_slice() else {
            panic!("expected one forwarded requirement for {name}")
        };
        assert_eq!(send.input, 1);
        assert_eq!(send.access.operation, ":write");
        assert_eq!(send.access.path, "line");
        assert_eq!(send.access.payload, Some(Kind::String));
        assert!(!send.assignment);
        assert_eq!(send.recovery, Recovery::Deferred);
    }
    // Check main with neither implementation and link only afterwards.
    let main = Module::compile("main", VIA_CLIENT, &[api, surface.clone()]).unwrap();
    let mut graph = Program::default();
    graph.link(relay).unwrap();
    graph.link(client).unwrap();
    graph.link(main).unwrap();

    for (pointer, message) in [
        ("/summary", "missing field `summary`"),
        ("/summary/requires", "missing typed path"),
        (
            "/summary/requires/0/access/payload",
            "invalid access evidence for line",
        ),
    ] {
        let mut wire = serde_json::to_value(&surface).unwrap();
        let function = &mut wire["values"]["forward"]["Function"];
        if pointer == "/summary" {
            function.as_object_mut().unwrap().remove("summary").unwrap();
        } else {
            *function.pointer_mut(pointer).unwrap() = if pointer.ends_with("payload") {
                serde_json::Value::Null
            } else {
                serde_json::json!([])
            };
        }
        let reason = Interface::decode(&serde_json::to_vec(&wire).unwrap()).unwrap_err();
        assert!(reason.contains(message), "{reason}");
    }
}

pub(crate) fn check(executor: &GraphNumericBackend, options: Optimizations) {
    for source in [DIRECT, VIA_CLIENT] {
        writer_routes(executor, options, source, true, |rt, sink, _| {
            let output = rt.program_output_value().unwrap().unwrap();
            assert_eq!(
                output.value().canonical_data_draft().unwrap(),
                mech_core::ValueDataDraft::String("hello".into())
            );
            assert_eq!(sink.0.lock().unwrap().concat(), "hello\n");
            let receipts = rt.drain_resident_evidence().unwrap().receipts;
            assert_eq!(receipts.len(), 1);
            assert_eq!(receipts[0].1.body.effect_count, 1);
        });
    }
}

#[test]
fn a_linked_relay_delivers_only_through_a_compatible_context() {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let executor = GraphNumericBackend::new(None, options.lanes, options.lanes);
        check(&executor, options);
        // This builder compiles a product without installing or running it.
        for (call, position) in [
            ("log(@args, \"hi\")", "argument 1 of log"),
            ("forward(log, @args, \"hi\")", "argument 2 of forward"),
        ] {
            let declarations = "+> relay/{log}\n+> client/{forward}\n";
            for (context, category) in [
                ("+> @args := cli/args", ":read(*<string>)"),
                (
                    "@args := sensor://station/sample{:write(line<u64>)}",
                    ":write(line<u64>)",
                ),
            ] {
                let program = format!("{declarations}{context}\n{call}");
                assert_compile_diagnostic(
                    &program,
                    options,
                    &["line 4", position, ":write(line<string>)", category],
                );
            }
        }
    }
}
