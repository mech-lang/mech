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

// Exercise nominal origin, opaque storage, generic specialization, a measured
// result and an ordered external effect in the same client.
const SENSOR: &str = r#"<packet!> ::= <{raw<ft>}>
pack(x<ft>) => <packet> := packet({raw: x}).
pass(p<packet!>) => <packet> := p.
measure(p<packet>) => <m> := p.raw.
same(x<*T>) => <T> := x.
<+ <packet>
<+ pack
<+ pass
<+ measure
<+ same"#;
const MIRROR: &str = r#"+> sensor/{<packet>, pack, pass, measure, same}
<+ <packet>
<+ pack
<+ pass
<+ measure
<+ same"#;

#[test]
fn a_decoded_transfer_cannot_be_downgraded_to_an_observation() {
    let module = Module::compile("sensor", SENSOR, &[]).unwrap();
    let api = exported(&module);
    let first = &api.function("pass").unwrap().signature.inputs[0];
    assert!(first.consume && first.kind.affine());
    let mut wire = serde_json::to_value(&api).unwrap();
    wire["values"]["pass"]["Function"]["signature"]["inputs"][0]["consume"] = false.into();
    let error = Interface::decode(&serde_json::to_vec(&wire).unwrap())
        .expect_err("decoded an owner transfer as an observation");
    assert!(error.contains("obligation"), "{error}");
}

fn combined_builder(sink: Sink, sources: bool) -> RuntimeBuilder {
    let host = builder(sink, false);
    if sources {
        host.source_resolver(
            InMemorySourceResolver::new()
                .with_string("./sensor.mec", SENSOR)
                .with_string("./mirror.mec", MIRROR)
                .with_string("./relay.mec", RELAY),
        )
    } else {
        host
    }
}

fn imports(home: &str, first: bool) -> String {
    let measurements = format!("+> {home}/{{<packet>, pack, pass, measure, same}}");
    let logger = "+> relay/{log}";
    if first {
        format!("{measurements}\n{logger}")
    } else {
        format!("{logger}\n{measurements}")
    }
}

#[test]
fn import_order_preserves_the_failing_expression_and_owner() {
    let origin = Module::compile("sensor", SENSOR, &[]).unwrap();
    let proxy = Module::compile("mirror", MIRROR, &[exported(&origin)]).unwrap();
    let logger = Module::compile("relay", RELAY, &[]).unwrap();
    for home in ["sensor", "mirror"] {
        let kinds = exported(if home == "sensor" { &origin } else { &proxy });
        for first in [true, false] {
            let prefix = imports(home, first);
            let source =
                format!("{prefix}\n<sample> := <packet>\na<sample> := pack(3<ft>)\nb := pass(a)");
            let apis = if first {
                [kinds.clone(), exported(&logger)]
            } else {
                [exported(&logger), kinds.clone()]
            };
            Module::compile("client", &format!("{source}\nsame(measure(b))"), &apis).unwrap();
            for (bad, reason, byte) in [
                ("measure(a)", "stale owner a", 11),
                ("packet(3<ft>)", "inaccessible constructor packet", 11),
                ("measure(b) + 1<s>", "dimension", 22),
                ("measure(b)    + 1<s>", "dimension", 25),
                ("measure(b) + measure(a)", "stale owner a", 24),
            ] {
                let invalid = format!("{source}\nfailed := {bad}");
                let diagnostic = Module::compile("client", &invalid, &apis).unwrap_err();
                assert!(
                    diagnostic.contains(reason)
                        && diagnostic.contains(&format!("line 6, byte {byte}")),
                    "{invalid}: {diagnostic}"
                );
                for opt in [Optimizations::NONE, Optimizations::ALL] {
                    let error = combined_builder(Sink::default(), true)
                        .build_compiler()
                        .unwrap()
                        .with_graph_optimizations(opt)
                        .compile_source_artifact(&invalid)
                        .err()
                        .expect("bad source was accepted");
                    let msg = format!("{error:?}");
                    assert!(
                        msg.contains("CanonicalProgramCompilationError")
                            && msg.contains(&format!("line 6, byte {byte}"))
                            && msg.contains("binding failed")
                            && msg.contains(reason)
                            && !msg.contains("unsupported"),
                        "{invalid}: {msg}"
                    );
                }
            }
        }
    }
}

#[test]
fn direct_and_reexported_owners_survive_failed_writes() {
    crate::parity::review_composition::cpu(owners);
}

pub(crate) fn owners(ex: &GraphNumericBackend, opt: Optimizations) {
    for home in ["sensor", "mirror"] {
        for first in [true, false] {
            let source = format!(
                r#"{}
+> @out := cli/stdout
<sample> := <packet>
a<sample> := pack(3<ft>)
b := pass(a)
one(x<u32>) => <u32> := 1.
two(x<u32>) => <u32> := 2.
<+ one
<+ two
~divisor<u32 => u32> := two
~d<m_u32> := 10
~> tick {{
  log(@out, "step")
  d /= divisor(0u32)
}}
distance<m> := same(measure(b))
distance"#,
                imports(home, first)
            );
            writer_routes_in(
                ex,
                opt,
                &source,
                true,
                combined_builder,
                |_| {},
                |rt, sink, _| {
                    let check = |rt: &mech_runtime::MechRuntime, d: u32, delivered: &str| {
                        let actual = rt
                            .program_output_value()
                            .unwrap()
                            .unwrap()
                            .value()
                            .canonical_data_draft()
                            .unwrap();
                        assert_eq!(
                            actual,
                            mech_core::ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(
                                f64::from_bits(0x3fed42c3c9eecbfb)
                            ))
                        );
                        assert!(
                            matches!(rt.root_symbol_value("d").unwrap().value().data(),mech_core::ValueData::U32(n) if *n == d)
                        );
                        assert_eq!(sink.0.lock().unwrap().concat(), delivered);
                    };
                    check(rt, 10, "");
                    rt.step_active_program().unwrap();
                    check(rt, 5, "step\n");
                    for _ in 0..2 {
                        let err = rt.step_active_program().unwrap_err();
                        assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                        assert_eq!(rt.resident_staged_effect_count(), Some(1));
                        check(rt, 5, "step\n");
                    }
                    rt.select_callback("divisor", "main", "one").unwrap();
                    rt.step_active_program().unwrap();
                    check(rt, 5, "step\nstep\n");
                },
            );
        }
    }
}
