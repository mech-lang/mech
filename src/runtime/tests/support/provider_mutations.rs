//! §7.5 and §11.9.2. An assignment changes a subsequent observation.
//! A send captures its own value and never changes the observation.
use super::*;
use crate::parity::review_composition::cpu;
use crate::parity::sample_feed::{SampleFeed, one};
use RuntimeResourceWriteIntent::{Assign, Send};
use mech_core::{OperationContractDeclaration, Value, ValueCell, ValueData};
use mech_runtime::{
    MechRuntime, PreparedRuntimeEffect, RuntimeAfterCommitEffect, RuntimeEffectCost,
    RuntimeEffectMetadata, RuntimeEffectSource, RuntimeResourceProvider,
    RuntimeResourceReadRequest, RuntimeResourceWriteIntent, RuntimeResourceWritePreflightRequest,
    RuntimeResourceWriteRequest, compute_effect_contract, resource_observation_contract,
};

const BASE: &str = "sensor://controls/panel";
const INPUT: SampleFeed = SampleFeed {
    base: BASE,
    fields: &["level"],
};
const PORTS: &str =
    "@panel := sensor://controls/panel{:read(level<m>), :write(level<m>), :write(event<m>)}\n";

#[derive(Default, Debug)]
struct Trace {
    reads: usize,
    level: f64,
    delivered: Vec<(RuntimeResourceWriteIntent, String, f64)>,
}

#[derive(Clone, Debug, Default)]
struct Panel {
    trace: Arc<Mutex<Trace>>,
    driven: bool,
    sends_only: bool,
    level_write: Arc<AtomicBool>,
}

impl RuntimeResourceProvider for Panel {
    fn scheme(&self) -> &str {
        "sensor"
    }
    fn base_uris(&self) -> Vec<String> {
        vec![BASE.into()]
    }
    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(resource_observation_contract())
    }
    fn semantic_write_contract(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> Option<&'static OperationContractDeclaration> {
        (!self.sends_only || intent == Send).then(compute_effect_contract)
    }
    fn observation_requires_input_driver(&self, _: &RuntimeResourceReadRequest) -> bool {
        self.driven
    }
    fn plan_read(&self, req: RuntimeResourceReadRequest) -> MResult<Value> {
        assert_eq!(req.path, "level");
        ValueCell::from_exact(0f64)?.snapshot()
    }
    fn read(&self, req: RuntimeResourceReadRequest) -> MResult<Value> {
        assert_eq!(req.path, "level");
        let mut state = self.trace.lock().unwrap();
        state.reads += 1;
        ValueCell::from_exact(state.level)?.snapshot()
    }
    fn preflight_write(&self, req: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        assert!(req.path == "level" || (req.path == "event" && req.intent == Send));
        Ok(())
    }
    fn prepare_write(&self, req: RuntimeResourceWriteRequest) -> MResult<PreparedRuntimeEffect> {
        let ValueData::F64(v) = req.value.data() else {
            panic!("expected a binary64 payload")
        };
        Ok(PreparedRuntimeEffect::AfterCommit(Box::new(Delivery(
            self.clone(),
            req.intent,
            req.path,
            v.to_f64(),
        ))))
    }
}

#[derive(Debug)]
struct Delivery(Panel, RuntimeResourceWriteIntent, String, f64);
impl RuntimeAfterCommitEffect for Delivery {
    fn metadata(&self) -> RuntimeEffectMetadata {
        RuntimeEffectMetadata::new(
            RuntimeEffectSource::ResourceProvider {
                scheme: "sensor".into(),
            },
            self.2.clone(),
        )
        .with_resource(BASE)
        .with_cost(RuntimeEffectCost { bytes: 8, items: 1 })
    }
    fn deliver(&mut self) -> MResult<()> {
        let mut state = self.0.trace.lock().unwrap();
        state.delivered.push((self.1, self.2.clone(), self.3));
        if self.1 == Assign {
            state.level = self.3;
        }
        Ok(())
    }
}

fn authorize(rt: &mut MechRuntime, panel: &Panel, assignment: bool) {
    panel.level_write.store(true, Ordering::SeqCst);
    let subject = rt.runtime_context().unwrap().subject().to_owned();
    for (id, path, mode) in [
        (31, "level", "read"),
        (32, "level", "write"),
        (33, "event", "write"),
    ] {
        if !assignment && path == "level" && mode == "write" {
            continue;
        }
        let capability = BasicCapability::from_keys(
            CapabilityId(id),
            subject.clone(),
            format!("{BASE}/{path}"),
            [mode],
        );
        if path == "level" && mode == "write" {
            rt.grant_capability(Arc::new(MutableResidentCapability {
                capability,
                enabled: panel.level_write.clone(),
            }))
            .unwrap();
        } else {
            rt.grant_capability(Arc::new(capability)).unwrap();
        }
    }
}

fn routes(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    program: &str,
    check: impl Fn(&mut MechRuntime, &Panel),
) {
    run(ex, opt, program, false, &[], check)
}

fn run(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    program: &str,
    driven: bool,
    imports: &[(&str, &str)],
    check: impl Fn(&mut MechRuntime, &Panel),
) {
    let build = |mut panel: Panel, source: bool| {
        panel.driven = driven;
        let builder = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .resource_provider(Box::new(panel));
        let builder = if source && !imports.is_empty() {
            let resolver = imports
                .iter()
                .fold(InMemorySourceResolver::new(), |r, &(uri, body)| {
                    r.with_string(uri, body)
                });
            builder.source_resolver(resolver)
        } else {
            builder
        };
        if driven {
            builder.input_driver(INPUT)
        } else {
            builder
        }
    };
    let product = build(Panel::default(), true)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(program)
        .unwrap_or_else(|e| panic!("compile {program} {e:?}"));
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    for route in ["source", "artifact", "decoded"] {
        ex.with(|| {
            let panel = Panel::default();
            panel.trace.lock().unwrap().level = 3.;
            let mut rt = build(panel.clone(), route == "source").build().unwrap();
            rt.set_graph_optimizations(opt);
            authorize(&mut rt, &panel, true);
            ex.reset_stats();
            match route {
                "source" => rt.load_source_program(program, Retained),
                "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                _ => rt.load_bytecode_program(&bytes, Retained),
            }
            .unwrap_or_else(|e| panic!("load {route} {program} {e:?}"));
            check(&mut rt, &panel)
        });
    }
}

fn value(rt: &MechRuntime) -> f64 {
    let result = rt.program_output_value().unwrap().unwrap();
    let ValueData::F64(x) = result.value().data() else {
        panic!("missing binary64 output")
    };
    x.to_f64()
}

#[test]
fn send_leaves_the_previous_observation_in_place() {
    cpu(control)
}

fn control(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = format!("{PORTS}@panel/level <- 12<m>\n@panel/level");
    routes(ex, opt, &program, |rt, p| {
        assert_eq!(value(rt), 3.);
        let s = p.trace.lock().unwrap();
        assert_eq!(s.reads, 1);
        assert_eq!(s.delivered, [(Send, "level".into(), 12.)]);
    })
}

#[test]
fn assignment_and_send_retain_separate_paths_and_intents() {
    cpu(ordered)
}
pub(crate) fn ordered(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = format!("{PORTS}@panel/event <- 4<m>\n@panel/level = 7<m>\n@panel/level");
    routes(ex, opt, &program, |rt, p| {
        assert_eq!(value(rt), 7.);
        let s = p.trace.lock().unwrap();
        assert_eq!(s.reads, 1);
        assert_eq!(
            s.delivered,
            [(Send, "event".into(), 4.), (Assign, "level".into(), 7.)]
        );
    });
    for (f, expected, actions) in [
        (
            "both",
            4.,
            vec![(Send, "event".into(), 4.), (Assign, "level".into(), 4.)],
        ),
        (
            "twice",
            8.,
            vec![(Assign, "level".into(), 4.), (Assign, "level".into(), 8.)],
        ),
    ] {
        let program = format!("{PORTS}{MUTATIONS}y := {f}(@panel,4<m>)\ny + @panel/level");
        routes(ex, opt, &program, |rt, p| {
            assert_eq!(value(rt), expected * 2.);
            let s = p.trace.lock().unwrap();
            assert_eq!(s.reads, 1);
            assert_eq!(s.delivered, actions);
        });
    }
    let program = format!(
        "{PORTS}@panel/level = @panel/level + 1<m>\n@panel/level = @panel/level + 2<m>\n@panel/level"
    );
    routes(ex, opt, &program, |rt, p| {
        assert_eq!(value(rt), 6.);
        let s = p.trace.lock().unwrap();
        assert_eq!(s.reads, 1);
        assert_eq!(
            s.delivered,
            [(Assign, "level".into(), 4.), (Assign, "level".into(), 6.)]
        );
    });
}

const MUTATIONS: &str = r#"<panel> := <@{:read(level<m>), :write(level<m>), :write(event<m>)}>
both(@p<panel>, x<m>) => (result<m>) :=
  @p/event <- x
  @p/level = x
  result := (@p/level).
twice(@p<panel>, x<m>) => (result<m>) :=
  @p/level = x
  @p/level = @p/level + x
  result := (@p/level).
<+ both
<+ twice
"#;

#[test]
fn repeated_assignments_count_occurrences_separately_from_permissions() {
    use mech_engine::draft16::{Bound, Interface, Module};
    let interface = Module::compile("controls", MUTATIONS, &[])
        .unwrap()
        .interface()
        .encode()
        .unwrap();
    let decoded = Interface::decode(&interface).unwrap();
    for name in ["both", "twice"] {
        let summary = &decoded.function(name).unwrap().summary;
        assert_eq!(summary.writes, Bound::Finite(2));
        let writes = summary
            .requires
            .iter()
            .filter(|a| a.access.operation == ":write")
            .map(|a| (a.access.path.as_str(), a.assignment))
            .collect::<Vec<_>>();
        assert!(writes.contains(&("level", true)));
        assert_eq!(writes.len(), if name == "both" { 2 } else { 1 });
        assert_eq!(writes.contains(&("event", false)), name == "both");
    }
}

fn controls() -> String {
    format!(
        r#"{MUTATIONS}measure(@p<panel>) => <m> := (@p/level).
<+ measure"#
    )
}

const FORWARD: &str = "+> controls/{both, measure}\n<panel> := <@{:read(level<m>), :write(level<m>), :write(event<m>)}>\nforward(x<m>, @p<panel>) => <m> := both(@p, x) + measure(@p).\n<+ forward";

#[test]
fn forwarded_provider_actions_bind_the_actual_context_after_decode() {
    cpu(forwarded)
}

pub(crate) fn forwarded(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = controls();
    let imports = [
        ("./controls.mec", source.as_str()),
        ("./client.mec", FORWARD),
    ];
    let program = format!("+> client/{{forward}}\n{PORTS}out := forward(4<m>, @panel)\nout");
    run(ex, opt, &program, false, &imports, |rt, panel| {
        // The sample initially holds 3 m. Both the result of the assignment
        // and the subsequent, separately compiled observation must see 4 m.
        assert_eq!(value(rt), 8.);
        let s = panel.trace.lock().unwrap();
        assert_eq!(s.reads, 1);
        assert_eq!(
            s.delivered,
            [(Send, "event".into(), 4.), (Assign, "level".into(), 4.)]
        );
        crate::parity::assert_float_dispatch(ex);
    });
}

/// A second write path must not make a missing first path admissible.
/// Keep the original client and the changed interfaces independent.
#[test]
fn a_decoded_summary_must_preserve_each_provider_obligation() {
    use mech_engine::draft16::{Interface, Module, Program};
    let source = controls();
    let declaring = || Module::compile("controls", &source, &[]).unwrap();
    let module = declaring();
    let bytes = module.interface().encode().unwrap();
    let api = Interface::decode(&bytes).unwrap();
    let forward = FORWARD;
    let client = |api| Module::compile("client", forward, &[api]);
    let checked = client(api.clone()).unwrap();
    let call = checked.interface().function("forward").unwrap();
    assert!(call.summary.may_fail);
    assert_eq!(call.summary.requires.len(), 3);
    assert!(call.summary.requires.iter().all(|r| r.input == 1));
    let mut program = Program::default();
    program.link(module).unwrap();
    program.link(checked).unwrap();

    let mut accepted = Vec::new();
    for change in [
        "only read",
        "read alongside writes",
        "one of two writes",
        "assignment",
        "failure",
    ] {
        let mut wire = serde_json::to_value(&api).unwrap();
        let name = if change == "only read" {
            "measure"
        } else {
            "both"
        };
        let summary = &mut wire["values"][name]["Function"]["summary"];
        let requires = summary["requires"].as_array_mut().unwrap();
        match change {
            "failure" => summary["may_fail"] = false.into(),
            "assignment" => {
                let assignment = requires
                    .iter_mut()
                    .find(|r| r["assignment"] == true)
                    .unwrap();
                assignment["assignment"] = false.into();
            }
            "one of two writes" => requires.retain(|r| r["access"]["path"] != "event"),
            _ => requires.retain(|r| r["access"]["operation"] != ":read"),
        }
        let data = serde_json::to_vec(&wire).unwrap();
        match Interface::decode(&data) {
            Ok(incomplete) => {
                let mut loader = Program::default();
                loader.link(declaring()).unwrap();
                let stage = match client(incomplete) {
                    Ok(m) => {
                        if loader.link(m).is_ok() {
                            "linked"
                        } else {
                            "checked"
                        }
                    }
                    Err(_) => "decoded",
                };
                accepted.push((change, stage));
            }
            Err(message) => assert!(message.contains("obligation"), "{change}: {message}"),
        }
    }
    assert!(
        accepted.is_empty(),
        "incomplete interfaces admitted: {accepted:?}"
    );
}

#[test]
fn decoded_call_ports_bind_the_grant_and_recovery_to_each_input() {
    use mech_engine::draft16::{Interface, Module};
    let module = Module::compile("controls", MUTATIONS, &[]).unwrap();
    let bytes = module.interface().encode().unwrap();
    let wire = serde_json::from_slice::<serde_json::Value>(&bytes).unwrap();
    let both = &wire["values"]["both"]["Function"]["summary"];
    let plan = &both["obligations"];
    assert_eq!(plan["schedule"], "InTurn");
    assert_eq!(plan["result"], "Copy");
    assert_eq!(plan["inputs"], serde_json::json!(["Read", "Read"]));
    let ports = plan["ports"].as_array().unwrap();
    assert_eq!(ports.len(), 3);
    for (port, requirement) in ports.iter().zip(both["requires"].as_array().unwrap()) {
        let (action, clause) = match (
            requirement["access"]["operation"].as_str().unwrap(),
            requirement["access"]["path"].as_str().unwrap(),
        ) {
            (":read", "level") => ("Sample", 0),
            (":write", "event") => ("Send", 2),
            (":write", "level") => ("Assign", 1),
            _ => panic!("unrecognized obligation"),
        };
        assert_eq!(port["action"], action);
        assert_eq!(port["input"], 0);
        assert_eq!(port["clause"], clause);
    }
    for change in [
        "required field",
        "inputs",
        "schedule",
        "grant",
        "protocol",
        "result",
        "version",
    ] {
        let mut candidate = wire.clone();
        let summary = &mut candidate["values"]["both"]["Function"]["summary"];
        let plan = &mut summary["obligations"];
        match change {
            "required field" => {
                summary.as_object_mut().unwrap().remove("obligations");
            }
            "inputs" => plan["inputs"][1] = "Consume".into(),
            "schedule" => plan["schedule"] = "Pure".into(),
            "grant" => plan["ports"][0]["clause"] = 1.into(),
            "protocol" => plan["ports"][0]["action"] = "Take".into(),
            "result" => plan["result"] = "Owner".into(),
            "version" => candidate["version"] = 16.into(),
            _ => unreachable!(),
        }
        let bad = serde_json::to_vec(&candidate).unwrap();
        let error = Interface::decode(&bad).expect_err(change);
        assert!(
            error.contains(if change == "version" {
                "recompile"
            } else {
                "obligations"
            }),
            "{change}: {error}"
        );
    }
}

#[test]
fn consuming_provider_contracts_require_isolation_even_through_forwarding() {
    use mech_engine::draft16::{Bound, Interface, Module, Recovery};
    let source = r#"<queue> := <@{:consume(next<u64>)}>
<take> := <writes-at-most((@q<queue>) => u64, 1)>
pop(f<take>, @source<queue>) => <u64> := f(@source).
<+ pop"#;
    let producer = Module::compile("queue", source, &[]).unwrap();
    let bytes = producer.interface().encode().unwrap();
    let public = Interface::decode(&bytes).unwrap();
    let summary = &public.function("pop").unwrap().summary;
    assert_eq!(summary.writes, Bound::Finite(1));
    let [req] = summary.requires.as_slice() else {
        panic!("expected one take")
    };
    assert_eq!((req.input, req.access.path.as_str()), (1, "next"));
    assert_eq!(req.recovery, Recovery::Prepared);
    let wire: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let evidence = &wire["values"]["pop"]["Function"]["summary"]["obligations"];
    assert_eq!(evidence["ports"][0]["action"], "Take");
    assert_eq!(evidence["schedule"], "Isolated");
    for (pointer, replacement) in [
        ("/obligations/schedule", "InTurn"),
        ("/obligations/ports/0/action", "Sample"),
        ("/requires/0/recovery", "Observe"),
        ("/requires/0/access/operation", ":read"),
    ] {
        let mut changed = wire.clone();
        *changed["values"]["pop"]["Function"]["summary"]
            .pointer_mut(pointer)
            .unwrap() = replacement.into();
        let error = Interface::decode(&serde_json::to_vec(&changed).unwrap()).expect_err(pointer);
        let diagnostic = match pointer {
            "/requires/0/recovery" => "Take requires Prepared recovery",
            "/requires/0/access/operation" => "invalid access evidence for next",
            _ => "obligations",
        };
        assert!(error.contains(diagnostic), "{pointer}: {error}");
    }
}

#[test]
fn version_sixteen_type_only_exports_need_no_call_evidence() {
    use mech_engine::draft16::{Interface, Module};
    let module = Module::compile("tags", "<tag> ::= <u8>\n<+ tag", &[]).unwrap();
    let mut wire = serde_json::to_value(module.interface()).unwrap();
    wire["version"] = 16.into();
    let decoded = Interface::decode(&serde_json::to_vec(&wire).unwrap()).unwrap();
    Module::compile("consumer", "+> tags/{tag}\nitem := tag(1u8)", &[decoded]).unwrap();
}

const CHOICE: &str = r#"choose(@p<panel>, x<u8>) => <m>
  ├ (*, 0u8) => both(@p, 7<m>)
  └ (*, *) => (@p/level).
"#;

#[test]
fn assignments_obey_guard_order_and_leave_earlier_bindings_unchanged() {
    cpu(guards)
}

pub(crate) fn guards(ex: &GraphNumericBackend, opt: Optimizations) {
    for (choice, expected, delivered) in [
        (
            0,
            17.,
            vec![(Send, "event".into(), 7.), (Assign, "level".into(), 7.)],
        ),
        (1, 9., vec![]),
    ] {
        let program = format!(
            "{PORTS}{MUTATIONS}{CHOICE}old := @panel/level\ny := choose(@panel,{choice}u8)\nold + y + @panel/level"
        );
        routes(ex, opt, &program, |rt, p| {
            assert_eq!(value(rt), expected);
            let s = p.trace.lock().unwrap();
            assert_eq!(s.reads, 1);
            assert_eq!(s.delivered, delivered);
        });
    }
}

#[test]
fn a_failed_update_discards_staged_samples_and_every_delivery() {
    cpu(retry)
}

pub(crate) fn retry(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = format!(
        r#"{PORTS}@reader := @panel{{:read(level<m>)}}
half(x<u32>) => <u32> := 2u32.
once(x<u32>) => <u32> := 1u32.
<+ half
<+ once
~divisor<u32 => u32> := half
~d<m_u32> := 10
~seen<m> := 0
~> sample {{
  @panel/level = @panel/level + 2<m>
  seen = @reader/level
  @panel/event <- seen
  d /= divisor(0u32)
}}
seen"#
    );
    run(ex, opt, &program, true, &[], |rt, p| {
        let advance = |rt: &mut MechRuntime| {
            let observed = p.trace.lock().unwrap().level;
            one(INPUT, rt, observed)
        };
        let delivered = |v| {
            [
                (Assign, "level".to_owned(), v),
                (Send, "event".to_owned(), v),
            ]
        };
        advance(rt).unwrap();
        assert_eq!(value(rt), 5.);
        let committed = rt.root_symbol_value("d").unwrap();
        for _ in 0..2 {
            let error = advance(rt).unwrap_err();
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(rt.resident_staged_effect_count(), Some(2));
            assert_eq!(value(rt), 5.);
            assert_eq!(rt.root_symbol_value("d").unwrap(), committed);
            let state = p.trace.lock().unwrap();
            assert_eq!(state.level, 5.);
            assert_eq!(state.delivered, delivered(5.));
        }
        rt.select_callback("divisor", "main", "once").unwrap();
        // The read alias and the send grant stay live. Neither can
        // substitute for the revoked assignment on the underlying path.
        p.level_write.store(false, Ordering::SeqCst);
        let denied = advance(rt).unwrap_err();
        let msg = format!("{denied:?}").to_lowercase();
        assert!(
            msg.contains("capability") || msg.contains("denied"),
            "{denied:?}"
        );
        assert_eq!(rt.root_symbol_value("d").unwrap(), committed);
        assert_eq!(value(rt), 5.);
        assert_eq!(p.trace.lock().unwrap().delivered, delivered(5.));
        p.level_write.store(true, Ordering::SeqCst);
        advance(rt).unwrap();
        assert_eq!(value(rt), 7.);
        let state = p.trace.lock().unwrap();
        assert_eq!(state.level, 7.);
        assert_eq!(state.delivered, [delivered(5.), delivered(7.)].concat());
    });
}

#[test]
fn bytecode_cannot_exchange_a_send_and_an_assignment() {
    for (op, from, to) in [("<-", "send", "assign"), ("=", "assign", "send")] {
        let program = format!("{PORTS}@panel/level {op} 3<m>\n3<m>");
        let product = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .resource_provider(Box::new(Panel::default()))
            .build_compiler()
            .unwrap()
            .compile_source_artifact(&program)
            .unwrap();
        let mut sections =
            mech_engine::encode_program_artifact_sections(product.artifact()).unwrap();
        mech_engine::decode_program_artifact_sections(&sections).unwrap();
        let src = String::from_utf8(sections.operations).unwrap();
        let altered = src.replace(&format!("\"{from}\""), &format!("\"{to}\""));
        assert_ne!(src, altered);
        sections.operations = altered.into_bytes();
        let error = mech_engine::decode_program_artifact_sections(&sections).unwrap_err();
        assert!(
            matches!(
                error,
                mech_engine::ArtifactBytecodeError::Artifact(
                    mech_engine::ArtifactBuildError::ApplicationRequirementInteractionMismatch { .. }
                )
            ),
            "{from} {error:?}"
        );
    }
}

#[test]
fn named_observations_are_snapshots_across_aliases_and_assignments() {
    cpu(aliases)
}
pub(crate) fn aliases(ex: &GraphNumericBackend, opt: Optimizations) {
    for (view, extra) in [
        (":read(level), :write(level)", ""),
        (":read(level), :write(level)", "d<m> := 1\n"),
        (":read(level<f64>), :write(level<f64>)", ""),
        (":read(level<f64>), :write(level<f64>)", "d<m> := 1\n"),
    ] {
        for (aliases, read) in [
            ("", "@panel"),
            ("@reader := @panel{:read(level)}\n", "@reader"),
        ] {
            let program = format!(
                "@panel := {BASE}{{{view}}}\n{extra}{aliases}before := {read}/level\n@panel/level = 7.0\n@panel/level <- 11.0\nafter := {read}/level\nbefore + after"
            );
            routes(ex, opt, &program, |rt, p| {
                assert_eq!(value(rt), 10., "{program}");
                let state = p.trace.lock().unwrap();
                assert_eq!(state.reads, 1);
                assert_eq!(state.level, 7.);
                assert_eq!(
                    state.delivered,
                    [(Assign, "level".into(), 7.), (Send, "level".into(), 11.)]
                );
            });
        }
    }
}

#[test]
fn a_conditional_assignment_needs_its_own_protocol_and_grant() {
    // Never selects the mutating arm. Its requirements must still be admitted.
    let program = format!("{PORTS}{MUTATIONS}{CHOICE}choose(@panel, 1u8)");
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let product = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .resource_provider(Box::new(Panel::default()))
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&program)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "decoded"] {
            for sends_only in [true, false] {
                let panel = Panel {
                    sends_only,
                    ..Panel::default()
                };
                let mut rt = RuntimeBuilder::new()
                    .function_catalog(mech_stdlib::source_catalog())
                    .resource_provider(Box::new(panel.clone()))
                    .build()
                    .unwrap();
                rt.set_graph_optimizations(opt);
                authorize(&mut rt, &panel, sends_only);
                let result = match route {
                    "source" => rt.load_source_program(&program, Retained),
                    "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                    _ => rt.load_bytecode_program(&bytes, Retained),
                };
                let msg = format!(
                    "{:?}",
                    result
                        .err()
                        .unwrap_or_else(|| panic!("admitted {route} sends-only={sends_only}"))
                );
                if sends_only {
                    assert!(
                        msg.contains("provider contract")
                            || msg.contains("ProviderContractMismatch"),
                        "{route} {msg}"
                    );
                } else {
                    assert!(
                        msg.contains("Capability") || msg.contains("denied"),
                        "{route} {msg}"
                    );
                }
                let trace = panel.trace.lock().unwrap();
                assert_eq!(trace.reads, 0);
                assert!(trace.delivered.is_empty());
            }
        }
    }
}

#[test]
fn assignment_cannot_retag_a_later_observation() {
    let program = format!(
        "@panel := {BASE}{{:read(level<m>), :write(level<cm>)}}\n@panel/level = 700<cm>\n@panel/level"
    );
    let mut compiler = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(Panel::default()))
        .build_compiler()
        .unwrap();
    let error = compiler
        .compile_source_artifact(&program)
        .err()
        .expect("incompatible read and write");
    assert!(
        format!("{error:?}").contains("context-payload"),
        "{error:?}"
    );
}

#[test]
fn repeated_reads_and_sends_share_one_sample_and_capture_each_payload() {
    cpu(captures)
}

pub(crate) fn captures(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = format!(
        r#"{PORTS}@reader := @panel{{:read(level<m>)}}
@panel/event <- @reader/level
@panel/level = @panel/level + 4<m>
@panel/event <- @reader/level
@panel/level = @reader/level + 1<m>
@reader/level"#
    );
    routes(ex, opt, &program, |rt, p| {
        assert_eq!(value(rt), 8.);
        // Both additions consume the current sample. Staging and
        // delivering the four intents remain coordinator operations.
        let stats = ex.stats();
        assert_eq!(stats.calls, [2, 0, 0, 0], "{} {stats:?}", ex.name());
        if ex.name() == "interpreter" {
            assert_eq!(stats.host_lanes, 2);
        } else {
            assert_eq!(stats.dispatched_lanes, 2, "{} {stats:?}", ex.name());
        }
        let trace = p.trace.lock().unwrap();
        assert_eq!(trace.reads, 1);
        assert_eq!(
            trace.delivered,
            [
                (Send, "event".into(), 3.),
                (Assign, "level".into(), 7.),
                (Send, "event".into(), 7.),
                (Assign, "level".into(), 8.),
            ]
        );
        assert_eq!(trace.level, 8.);
    });
}

#[test]
fn inferred_actions_observations_and_failure_cross_the_recursive_group() {
    use mech_engine::draft16::{Bound, Interface, Module};
    let source = format!(
        r#"{MUTATIONS}entry(@p<panel>, n<u8>) => <m> := branch(@p, n).
branch(@p<panel>, n<u8>) => <m>
  ├ (*, 0u8) => both(@p, 4<m>)
  └ (*, *) => entry(@p, n - 1u8).
<+ entry
<+ branch"#
    );
    let interface = Module::compile("controls", &source, &[])
        .unwrap()
        .interface()
        .encode()
        .unwrap();
    let decoded = Interface::decode(&interface).unwrap();
    for name in ["entry", "branch"] {
        let summary = &decoded.function(name).unwrap().summary;
        assert!(summary.may_fail);
        assert_eq!(summary.writes, Bound::Unknown);
        let mut operations = summary
            .requires
            .iter()
            .map(|r| {
                (
                    r.input,
                    r.access.operation.as_str(),
                    r.access.path.as_str(),
                    r.assignment,
                )
            })
            .collect::<Vec<_>>();
        operations.sort();
        assert_eq!(
            operations,
            [
                (0, ":read", "level", false),
                (0, ":write", "event", false),
                (0, ":write", "level", true)
            ]
        );
    }
}

#[test]
fn nonfinite_provider_observations_never_reach_arithmetic_or_delivery() {
    let program = format!("{PORTS}@panel/event <- 4<m>\n@panel/level / 2.0");
    let build = |panel: &Panel| {
        RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .resource_provider(Box::new(panel.clone()))
    };
    crate::each_recovery_executor(|ex, opt| {
        let product = build(&Panel::default())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&program)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for route in ["source", "artifact", "decoded"] {
            ex.with(|| {
                let panel = Panel::default();
                let mut rt = build(&panel).build().unwrap();
                rt.set_graph_optimizations(opt);
                authorize(&mut rt, &panel, true);
                // The planning value is always finite. Each load performs
                // a new driverless read with the current provider sample.
                let load = |rt: &mut MechRuntime| match route {
                    "source" => rt.load_source_program(&program, Retained),
                    "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                    _ => rt.load_bytecode_program(&bytes, Retained),
                };
                for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                    panel.trace.lock().unwrap().level = bad;
                    ex.reset_stats();
                    assert!(load(&mut rt).is_err(), "{route} {bad}");
                    assert_eq!(ex.stats().calls, [0; 4]);
                    assert!(rt.program_output_value().unwrap().is_none());
                    assert!(panel.trace.lock().unwrap().delivered.is_empty());
                }
                panel.trace.lock().unwrap().level = -0.0;
                load(&mut rt).unwrap();
                assert_eq!(value(&rt).to_bits(), (-0.0f64).to_bits());
                assert_eq!(ex.stats().calls, [0, 0, 0, 1]);
                let s = panel.trace.lock().unwrap();
                assert_eq!(s.reads, 4);
                assert_eq!(s.delivered.len(), 1);
            });
        }
    });
}
