//! Real provider admission, replacement, receipts and delivery with an
//! independently linked writer. A decoded artifact never needs its sources.
use mech_core::MResult;
use mech_engine::{draft16::Optimizations, resident::GraphNumericBackend};
use mech_runtime::{
    BasicCapability, Capability, CapabilityDecision, CapabilityId, CapabilityRequest,
    InMemorySourceResolver, ResidentDurabilityPolicy::Retained, RuntimeBuilder,
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

#[derive(Debug)]
pub(super) struct MutableResidentCapability {
    pub(super) capability: BasicCapability,
    pub(super) enabled: Arc<AtomicBool>,
}

impl Capability for MutableResidentCapability {
    fn id(&self) -> CapabilityId {
        self.capability.id()
    }

    fn subject_key(&self) -> &str {
        self.capability.subject_key()
    }

    fn validate(&self) -> MResult<()> {
        self.capability.validate()
    }

    fn check(&self, request: &CapabilityRequest) -> MResult<CapabilityDecision> {
        self.preview_check(request)
    }

    fn preview_check(&self, request: &CapabilityRequest) -> MResult<CapabilityDecision> {
        if self.enabled.load(Ordering::SeqCst) {
            self.capability.preview_check(request)
        } else {
            Ok(CapabilityDecision::deny(
                "mutable resident test capability is disabled",
            ))
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Sink(pub(super) Arc<Mutex<Vec<String>>>);

impl mech_terminal::CliBackend for Sink {
    fn env_var(&self, _: &str) -> MResult<Option<String>> {
        Ok(None)
    }
    fn write_stdout(&mut self, text: &str) -> MResult<()> {
        self.0.lock().unwrap().push(text.to_owned());
        Ok(())
    }
    fn write_stderr(&mut self, _: &str) -> MResult<()> {
        panic!("unexpected provider")
    }
}

pub(super) const RELAY: &str = include_str!("../../../../examples/draft16/relay.mec");
pub(super) const FORWARDER: &str = include_str!("../../../../tests/fixtures/draft16/client.mec");
const GUARDS: &str = r#"checked(n<f64>) => <f64> :=
  allowed! := n > 0
  n.
factor(n<f64>) => <f64> := checked(n).
<+ factor"#;

#[path = "linked_exports.rs"]
pub(crate) mod linked_exports;

fn builder(sink: Sink, sources: bool) -> RuntimeBuilder {
    let b = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(mech_terminal::CliResourceProvider::new(sink)));
    if sources {
        b.source_resolver(
            InMemorySourceResolver::new()
                .with_string("./relay.mec", RELAY)
                .with_string("./client.mec", FORWARDER)
                .with_string("./batch.mec", write_evidence::BATCH)
                .with_string("./guards.mec", GUARDS),
        )
    } else {
        b
    }
}

#[path = "provider_mutations.rs"]
pub(crate) mod provider_mutations;

#[path = "scheduled_writes.rs"]
pub(crate) mod scheduled_writes;

#[path = "write_evidence.rs"]
pub(crate) mod write_evidence;

#[path = "host_callbacks.rs"]
pub(crate) mod host_callbacks;

const CLIENT: &str = include_str!("../../../../examples/draft16/replaceable.mec");

pub fn writers(executor: &GraphNumericBackend, options: Optimizations) {
    for neighbor in ["", "d<m> := 1\n"] {
        let program = format!(
            r#"+> @out := cli/stdout
{neighbor}<logger> := <@{{:write(line<string>)}}>
log(@o<logger>, s<string>) => (result<string>) :=
  @o/line <- s
  result := s.
log(@out, "hi")"#
        );
        writer_routes(executor, options, &program, true, |rt, sink, _| {
            assert_eq!(sink.0.lock().unwrap().concat(), "hi\n");
            let result = rt.program_output_value().unwrap().unwrap();
            assert_eq!(
                result.value().canonical_data_draft().unwrap(),
                mech_core::ValueDataDraft::String("hi".into())
            );
        });
    }
    // A root send executes on load. Selecting a different implementation
    // cannot replay that turn. The tick cases below drive subsequent calls.
    for (initial, expected) in [("log", "x\n"), ("echo", "")] {
        let root_call = format!(
            "{}~slot<limited> := {initial}\nslot(@out, \"x\")",
            CLIENT.split_once("~slot").unwrap().0
        );
        writer_routes(executor, options, &root_call, true, |rt, sink, _| {
            let output = || sink.0.lock().unwrap().concat();
            assert_eq!(output(), expected);
            let value = rt.program_output_value().unwrap().unwrap();
            assert_eq!(
                value.value().canonical_data_draft().unwrap(),
                mech_core::ValueDataDraft::String("x".into())
            );
            rt.select_callback("slot", "main", "echo").unwrap();
            rt.select_callback("slot", "relay", "log").unwrap();
            assert!(rt.select_callback("slot", "main", "twice").is_err());
            assert_eq!(output(), expected);
        });
    }
    limited_authority(executor, options);
    guarded_delivery(executor, options);
    rollback(executor, options);
    independent_arguments(executor, options);
    named_arguments(executor, options);
    composed_calls(executor, options);
    writer_substitutions(executor, options, RELAY, CLIENT);
}

#[test]
fn temporal_writer_slots_preserve_authority_and_delivery_counts() {
    let relay = RELAY
        .replace("(logger, string)", "(logger, string ~ :fixed)")
        .replace("x<string>", "x<string ~ :fixed>")
        .replace("message<string>", "message<string ~ :fixed>");
    let client = CLIENT.replace("s<string>", "s<string ~ :fixed>");
    crate::each_recovery_executor(|ex, opt| writer_substitutions(ex, opt, &relay, &client));
}

fn writer_substitutions(
    executor: &GraphNumericBackend,
    options: Optimizations,
    relay: &str,
    client: &str,
) {
    for (kind, call) in [
        ("limited", "slot(@out, \"x\")"),
        ("quiet", "slot(@out, \"x\")"),
        ("writer", "emit(slot, @out, \"x\")"),
    ] {
        let source = client
            .replace("slot<limited>", &format!("slot<{kind}>"))
            .replace("slot(@out, \"x\")", call);
        writer_routes_in(
            executor,
            options,
            &source,
            kind != "quiet",
            |sink, sources| {
                let host = builder(sink, false);
                if sources {
                    host.source_resolver(
                        InMemorySourceResolver::new().with_string("./relay.mec", relay),
                    )
                } else {
                    host
                }
            },
            |_| {},
            |rt, sink, enabled| {
                let output = || sink.0.lock().unwrap().concat();
                assert!(output().is_empty());
                rt.step_active_program().unwrap();
                assert!(output().is_empty());
                if kind == "quiet" {
                    assert!(rt.select_callback("slot", "relay", "log").is_err());
                    assert!(rt.select_callback("slot", "main", "twice").is_err());
                    rt.step_active_program().unwrap();
                    assert!(output().is_empty());
                    return;
                }
                rt.select_callback("slot", "relay", "log").unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(output(), "x\n");
                let replaced = rt.select_callback("slot", "main", "twice");
                assert_eq!(replaced.is_ok(), kind == "writer");
                assert_eq!(output(), "x\n");
                rt.step_active_program().unwrap();
                let expected = if kind == "writer" {
                    "x\naudit\nx\n"
                } else {
                    "x\nx\n"
                };
                assert_eq!(output(), expected);
                rt.select_callback("slot", "main", "echo").unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(output(), expected);
                let receipts = rt.drain_resident_evidence().unwrap().receipts;
                let counts = receipts
                    .iter()
                    .map(|r| r.1.body.effect_count)
                    .collect::<Vec<_>>();
                assert_eq!(counts, [0, 0, 1, if kind == "writer" { 2 } else { 1 }, 0]);
                enabled.store(false, Ordering::SeqCst);
                assert!(rt.select_callback("slot", "relay", "log").is_err());
                assert!(rt.step_active_program().is_err());
                assert_eq!(output(), expected);
                enabled.store(true, Ordering::SeqCst);
                // Failed selection retained echo. A new grant permits a fresh
                // replacement, without replaying the rejected turn.
                rt.step_active_program().unwrap();
                assert_eq!(output(), expected);
                rt.select_callback("slot", "relay", "log").unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(output(), format!("{expected}x\n"));
                let evidence = rt.drain_resident_evidence().unwrap();
                assert!(evidence.receipts.iter().map(|r| r.1.body.effect_count).eq([0, 1]));
            },
        );
    }
}

fn limited_authority(executor: &GraphNumericBackend, options: Optimizations) {
    let declarations = CLIENT.split_once("~slot").unwrap().0;
    for (path, payload, reason) in [
        ("other", "s", "does not permit :write at other"),
        ("line", "5u64", "string"),
    ] {
        let source = format!(
            "{declarations}bad(@dest<logger>, s<string>) => (result<string>) :=\n  @dest/{path} <- {payload}\n  result := s.\nslot<limited> := bad"
        );
        assert_compile_diagnostic(&source, options, &[reason]);
    }
    let read_only = format!(
        "{declarations}@readonly := sensor://station/sample{{:read(line<string>)}}\nslot<limited> := log\nslot(@readonly, \"x\")"
    );
    assert_compile_diagnostic(
        &read_only,
        options,
        &[
            "argument 1 of slot",
            ":write(line<string>)",
            ":read(line<string>)",
        ],
    );
    let active = CLIENT.replace("~slot<limited> := echo", "~slot<limited> := log");
    writer_routes(executor, options, &active, true, |rt, sink, enabled| {
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "x\n");
        enabled.store(false, Ordering::SeqCst);
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(
                format!("{error:?}").contains("AuthorizationDenied"),
                "{error:?}"
            );
            assert_eq!(sink.0.lock().unwrap().concat(), "x\n");
        }
        enabled.store(true, Ordering::SeqCst);
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "x\nx\n");
    });
}

fn writer_routes(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    requires_write: bool,
    check: impl Fn(&mut mech_runtime::MechRuntime, &Sink, &AtomicBool),
) {
    writer_routes_with_catalog(
        executor,
        options,
        source,
        requires_write,
        mech_stdlib::source_catalog(),
        |_| {},
        check,
    )
}

fn writer_routes_with_catalog(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    requires_write: bool,
    catalog: Arc<mech_core::FunctionCatalog>,
    before_load: impl Fn(&mut mech_runtime::MechRuntime),
    check: impl Fn(&mut mech_runtime::MechRuntime, &Sink, &AtomicBool),
) {
    let configured = |sink, sources| builder(sink, sources).function_catalog(catalog.clone());
    writer_routes_in(
        executor,
        options,
        source,
        requires_write,
        configured,
        before_load,
        check,
    )
}

fn writer_routes_in(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    requires_write: bool,
    configured: impl Fn(Sink, bool) -> RuntimeBuilder,
    before_load: impl Fn(&mut mech_runtime::MechRuntime),
    check: impl Fn(&mut mech_runtime::MechRuntime, &Sink, &AtomicBool),
) {
    let product = configured(Sink::default(), true)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact(source)
        .unwrap_or_else(|e| panic!("{source}: {e:?}"));
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    if requires_write {
        // A well-formed envelope with its grant list stripped must not
        // authorize a compiled graph, even when all its sites are dormant.
        let sections = mech_engine::encode_program_artifact_sections(product.artifact()).unwrap();
        let stripped = mech_core::write_bytecode_with_artifact(
            &mech_core::BytecodeProgram {
                register_count: 0,
                constants: Vec::new(),
                symbols: Default::default(),
                mutable_symbols: Default::default(),
                instructions: Vec::new(),
                dictionary: Default::default(),
                requirements: Vec::new(),
            },
            &sections,
        )
        .unwrap();
        assert!(matches!(
            mech_engine::decode_program_artifact_bytecode_v1(&stripped),
            Err(mech_engine::ArtifactBytecodeError::RequirementTableMismatch)
        ));
    }
    for route in ["source", "artifact", "bytecode"] {
        let load = |rt: &mut mech_runtime::MechRuntime| {
            rt.set_graph_optimizations(options);
            match route {
                "source" => rt.load_source_program(source, Retained),
                "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                _ => rt.load_bytecode_program(&bytes, Retained),
            }
        };
        executor.with(|| {
            let sink = Sink::default();
            let new_runtime = || configured(sink.clone(), route == "source").build().unwrap();
            let mut rt = new_runtime();
            let enabled = Arc::new(AtomicBool::new(true));
            if requires_write {
                let denial = load(&mut new_runtime()).err().expect("missing write grant");
                let reason = format!("{denial:?}").to_lowercase();
                assert!(
                    reason.contains("capability") || reason.contains("authority"),
                    "{route} {source}: {reason}"
                );
                assert!(sink.0.lock().unwrap().is_empty());
                let subject = rt.runtime_context().unwrap().subject().to_owned();
                rt.grant_capability(Arc::new(MutableResidentCapability {
                    capability: BasicCapability::from_keys(
                        CapabilityId(71),
                        subject,
                        "cli://cli/stdout/line",
                        ["write"],
                    ),
                    enabled: enabled.clone(),
                }))
                .unwrap();
            }
            before_load(&mut rt);
            let loaded = load(&mut rt).unwrap_or_else(|e| panic!("{route} {source}: {e:?}"));
            assert_eq!(
                loaded.info.program_revision,
                Some(product.artifact().revision())
            );
            check(&mut rt, &sink, &enabled);
        });
    }
}

#[test]
fn a_failed_float_turn_does_not_deliver_the_staged_line() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        typed_turn_after_readback(&GraphNumericBackend::new(None, opt.lanes, opt.lanes), opt);
    }
}

/// Exercise the production graph and real provider staging. The measured
/// f32 row checks storage. The f64 row and sample exercise device dispatch.
pub fn typed_turn_after_readback(executor: &GraphNumericBackend, options: Optimizations) {
    let source = r#"+> @out := cli/stdout
three(n<f64>) => <f64> := 3.0.
maximum(n<f64>) => <f64> := 1.7976931348623157e308.
negative(n<f64>) => <f64> := -0.0.
<+ three
<+ maximum
<+ negative
~signal<f64 => f64> := three
~row<[m_f32]:1,3> := [1 2 3]
~scaled<[m_f32]:1,3> := [0 0 0]
~lanes<[f64]:1,3> := [1 2 3]
~result<f64> := 0.0
~> tick {
  scaled = row * 2
  lanes = lanes * 2.0
  @out/line <- "ok"
  result = signal(0.0) * 2.0
}
result"#;
    writer_routes(executor, options, source, true, |rt, sink, _| {
        for (name, expected, last, count) in [
            ("three", 6.0_f64, 6.0_f64, 1),
            ("maximum", 6.0, 6.0, 1),
            ("negative", -0.0, 12.0, 2),
        ] {
            rt.select_callback("signal", "main", name).unwrap();
            executor.reset_stats();
            let turn = rt.step_active_program();
            if name == "maximum" {
                let error = turn.err().expect("overflow must abort before delivery");
                assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
            } else {
                turn.unwrap();
                if executor.name() == "gpu" {
                    let stats = executor.stats();
                    assert_eq!(stats.dispatched_lanes, 4, "{stats:?}");
                    assert_eq!(stats.dispatched_kernels, if options.lanes { 2 } else { 4 });
                    assert_eq!(stats.device_readbacks, stats.dispatched_kernels);
                }
            }
            assert_eq!(
                sink.0.lock().unwrap().concat(),
                "ok
"
                .repeat(count)
            );
            let read = |key: &str| {
                rt.root_symbol_value(key)
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap()
            };
            use mech_core::ValueDataDraft as Data;
            assert!(matches!(read("result"), Data::F64(v) if v.bits() == expected.to_bits()));
            assert!(
                matches!(read("scaled"), Data::Matrix(v) if matches!(v[2], Data::F32(x) if x.to_f32() == 6.0))
            );
            assert!(
                matches!(read("lanes"), Data::Matrix(v) if matches!(v[2], Data::F64(x) if x.to_f64() == last))
            );
        }
    });
}

// Force two different failure modes to be possible at the same visit.
// A zero divisor must reach the invariant after staging the first intent.
fn guarded_delivery(executor: &GraphNumericBackend, options: Optimizations) {
    let helpers = r#"positive(n<f64>) => <bool> := n > 0.
enabled(ok<bool>) => <bool>
  ├ * if ok => true
  └ * => false.
zero(n<f64>) => <f64> := 0.
two(n<f64>) => <f64> := 2.
<+ zero
<+ two
~denominator<f64 => f64> := two
~distance<m> := 20
"#;
    for (imports, check, divisor) in [
        ("", "slot(@out, \"x\")\n  allowed! := n > 0", "n"),
        (
            "",
            "slot(@out, \"x\")\n  allowed! := enabled(positive(n))",
            "n",
        ),
        (
            "",
            "slot(@out, \"x\")\n  ok := n > 0\n  allowed! := ok == true",
            "n",
        ),
        (
            "",
            "slot(@out, \"x\")\n  ok := n > 0\n  allowed! := ok",
            "n",
        ),
        (
            "",
            "ok := n > 0\n  slot(@out, \"x\")\n  allowed! := ok",
            "n",
        ),
        ("+> guards/{factor}\n", "slot(@out, \"x\")", "factor(n)"),
    ] {
        let body = format!(
            "sanity! := true\n  n := denominator(0)\n  {check}\n  distance /= {divisor}\n  slot(@out, \"done\")"
        );
        let source = format!("{imports}{CLIENT}")
            .replace("~> tick", &format!("{helpers}~> tick"))
            .replace("slot(@out, \"x\")", &body);
        writer_routes(executor, options, &source, true, |rt, sink, _| {
            let check = |rt: &mech_runtime::MechRuntime, expected: f64, sent: &str| {
                assert!(
                    matches!(rt.root_symbol_value("distance").unwrap().value().data(),
                    mech_core::ValueData::F64(v) if v.to_f64().to_bits()==expected.to_bits())
                );
                assert_eq!(sink.0.lock().unwrap().concat(), sent);
            };
            rt.select_callback("slot", "relay", "log").unwrap();
            rt.step_active_program().unwrap();
            check(rt, 10., "x\ndone\n");
            rt.select_callback("denominator", "main", "zero").unwrap();
            for _ in 0..2 {
                executor.reset_stats();
                let error = rt.step_active_program().err().expect("guard failure");
                assert_eq!(executor.stats().calls[3], 0, "continued past the guard");
                assert!(
                    format!("{error:?}").contains("LexicalIntegrity"),
                    "{error:?}"
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
                check(rt, 10., "x\ndone\n");
            }
            rt.select_callback("denominator", "main", "two").unwrap();
            rt.step_active_program().unwrap();
            check(rt, 5., "x\ndone\nx\ndone\n");
        });
    }
    let rejected = builder(Sink::default(), true)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact("d<m> := 1\n~> tick { sanity! := false }")
        .err()
        .expect("statically false invariant");
    assert!(
        rejected
            .display_message()
            .contains("invariant sanity failed"),
        "{rejected:?}"
    );
}

fn rollback(executor: &GraphNumericBackend, options: Optimizations) {
    for (body, prefix) in [
        ("slot(@out, \"x\")\n  d /= 2", 1),
        ("d /= 2\n  slot(@out, \"x\")", 0),
    ] {
        for live in [false, true] {
            let helper = if live {
                "one(x<u32>) => <u32> := 1.\ntwo(x<u32>) => <u32> := 2.\n<+ one\n<+ two\n~divisor<u32 => u32> := two\n"
            } else {
                ""
            };
            let body = if live {
                body.replace("/= 2", "/= divisor(0u32)")
            } else {
                body.to_owned()
            };
            let source = CLIENT
                .replace("~> tick", &format!("{helper}~d<m_u32> := 10\n~> tick"))
                .replace("slot(@out, \"x\")", &body);
            writer_routes(executor, options, &source, true, |rt, sink, _| {
                let committed = |rt: &mech_runtime::MechRuntime| {
                    assert!(matches!(
                        rt.root_symbol_value("d").unwrap().value().data(),
                        mech_core::ValueData::U32(5)
                    ))
                };
                rt.select_callback("slot", "relay", "log").unwrap();
                rt.step_active_program().unwrap();
                committed(rt);
                for _ in 0..if live { 1 } else { 2 } {
                    let err = rt.step_active_program().err().expect("fractional store");
                    assert_eq!(
                        rt.resident_staged_effect_count(),
                        Some(prefix),
                        "{source}: {err:?}"
                    );
                    assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                    committed(rt);
                    assert_eq!(sink.0.lock().unwrap().concat(), "x\n");
                }
                if live {
                    rt.select_callback("divisor", "main", "one").unwrap();
                    rt.step_active_program().unwrap();
                    committed(rt);
                    assert_eq!(sink.0.lock().unwrap().concat(), "x\nx\n");
                }
            });
        }
    }
    let silent = CLIENT.replace(", log, emit", ", emit");
    writer_routes(executor, options, &silent, true, |rt, sink, _| {
        rt.step_active_program().unwrap();
        assert_eq!(rt.resident_staged_effect_count(), Some(0));
        assert!(sink.0.lock().unwrap().is_empty());
    });
}

fn independent_arguments(executor: &GraphNumericBackend, options: Optimizations) {
    let source = CLIENT
        .replace(
            "~slot<limited>",
            r#"banner := "audit"
report(@dest<logger>, s<string>) => (out<string>) :=
  @dest/line <- banner
  out := s.
<+ report
both(f<limited>, g<limited>, @dest<logger>, banner<string>) => (out<string>) :=
  first := f(@dest, banner)
  out := g(@dest, first).
~second<limited> := echo
~slot<limited>"#,
        )
        .replace("slot(@out, \"x\")", "both(slot, second, @out, \"x\")");
    writer_routes(executor, options, &source, true, |rt, sink, _| {
        rt.select_callback("slot", "relay", "log").unwrap();
        rt.select_callback("second", "main", "report").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "x\naudit\n");
        rt.select_callback("slot", "main", "echo").unwrap();
        assert!(rt.select_callback("second", "main", "twice").is_err());
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "x\naudit\naudit\n");
    });
}

pub fn named_arguments(executor: &GraphNumericBackend, options: Optimizations) {
    // The second parameter is computed first. Its effect must precede
    // the first parameter's effect, while the body still reads a = "A".
    let ordered = r#"+> relay/{log}
+> @out := cli/stdout
first(a<string>, b<string>) => <string> := a.
~> tick {
  log(@out, first(b: log(@out,"B"), a: log(@out,"A")))
}"#;
    writer_routes(executor, options, ordered, true, |rt, sink, _| {
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "B\nA\nA\n");
    });
}

fn composed_calls(executor: &GraphNumericBackend, options: Optimizations) {
    let reordered = r#"+> relay/{<logger>}
+> @out := cli/stdout
<consumer> := <(string, logger, string) => string>
<choose> := <writes-at-most(consumer, 1)>
left(a<string>, @dest<logger>, b<string>) => (s<string>) :=
  @dest/line <- a
  s := b.
right(a<string>, @dest<logger>, b<string>) => (s<string>) :=
  @dest/line <- b
  s := a.
<+ left
<+ right
~choose-one<choose> := left
~> tick {
  choose-one("a", @out, "b")
}"#;
    writer_routes(executor, options, reordered, true, |rt, sink, _| {
        rt.step_active_program().unwrap();
        rt.select_callback("choose-one", "main", "right").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "a\nb\n");
    });
    for (body, silent, logging) in [
        (r#"log(@out, "first")"#, "first\n", "first\n"),
        (
            r#"tag := "x"
  emit(log, @out, slot(@out, tag))"#,
            "x\n",
            "x\nx\n",
        ),
        (
            r#"first := slot(@out, "first")
  log(@out, "middle")
  slot(@out, first)"#,
            "middle\n",
            "first\nmiddle\nfirst\n",
        ),
    ] {
        let source = CLIENT.replace(r#"slot(@out, "x")"#, body);
        writer_routes(executor, options, &source, true, |rt, sink, _| {
            assert!(sink.0.lock().unwrap().is_empty());
            rt.step_active_program().unwrap();
            assert_eq!(sink.0.lock().unwrap().concat(), silent);
            rt.select_callback("slot", "relay", "log").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(
                sink.0.lock().unwrap().concat(),
                format!("{silent}{logging}")
            );
        });
    }
}

#[test]
fn source_context_obligations_precede_host_access() {
    use mech_runtime::ResidentDurabilityPolicy::Retained;
    let cli = || builder(Sink::default(), false);
    for prefix in ["", "d<m> := 1\n"] {
        for (source, reason) in [
            (
                "@out := cli://cli/stdout{:write(line)}\nbad(x<string>) => <string> :=\n  @out/line <- x\n  x.\nbad(\"hi\")",
                "@out",
            ),
            (
                "@out := cli://cli/stdout{:write(line)}\nbad(x<string>) => (s<string>) :=\n  @out/line <- x\n  s := x.\n1",
                "@out",
            ),
            (
                "@all := cli://cli/args{:read(*)}\n@one := @all{:read(1)}\narg := @one/2",
                "@one",
            ),
            (
                "@all := cli://cli/args{:read(*)}\n@one := @all{:read(1)}\n@wide := @one{:read(*)}\narg := @wide/1",
                "@one",
            ),
            (
                "@out := cli://cli/args{:read(*)}\n@out/line <- \"hi\"",
                "@out",
            ),
        ] {
            let program = format!("{prefix}{source}");
            let e = cli()
                .build_compiler()
                .unwrap()
                .compile_source_artifact(&program)
                .err()
                .expect("implicit capture or invalid view");
            let message = format!("{e:?}");
            assert!(
                message.contains("CanonicalProgramCompilationError")
                    && message.contains(reason)
                    && (message.contains("context")
                        || message.contains("permit")
                        || message.contains("authorize")
                        || message.contains("unknown name @out"))
                    && !message.contains("unsupported-checked-call"),
                "{program}: {message}"
            );
        }
    }
    // Both spellings resolve to the same provider and address. A sibling's
    // authority cannot widen this binding, even when planning a send.
    for source in [
        "@wide := cli://cli/stdout{:write(*)}\n@restricted := cli://cli/stdout{:read(*)}\n@restricted/line <- \"hidden\"",
        "@wide := cli://cli/stdout{:write(*)}\n@restricted := @wide{:write(items/*)}\n@restricted/items-other/key <- \"hidden\"",
        "@wide := cli://cli/stdout{:write(*)}\n@restricted := @wide{:write(items/*)}\n@restricted/line = \"hidden\"",
        "@wide := cli://cli/stdout{:write(*)}\n@restricted := @wide{:write(items/*)}\n@alias := @restricted\n@alias/line <- \"hidden\"",
    ] {
        let mut rt = cli().build().unwrap();
        let err = rt
            .load_source_program(source, Retained)
            .err()
            .expect("out-of-view write");
        let msg = format!("{err:?}");
        assert!(
            msg.contains("CanonicalProgramCompilationError") && msg.contains("does not permit"),
            "{source}: {msg}"
        );
    }
}

// A checked call's effect contract is independent of its result type.
pub fn checked_writer_expressions(executor: &GraphNumericBackend, options: Optimizations) {
    pure_text_from_a_quantity_uses_checked_arguments(executor, options);
    a_send_can_return_a_quantity_to_an_expression(executor, options);
    a_selected_writer_returns_a_quantity_and_checks_only_the_active_body(executor, options);
    write_limit_bindings(executor, options);
    checked_prefix_before_failure(executor, options);
    exclusive_arms_and_failed_guards_account_for_writes(executor, options);
    nested_selections_preserve_the_outer_predicate(executor, options);
    nested_limits_and_widening_have_public_contracts(executor, options);
    effectful_result_arms_keep_unselected_checks_dormant(executor, options);
    anonymous_arguments_require_a_concrete_slot(executor, options);
    quiet_forwarding_can_run_inside_a_comprehension(executor, options);
}

fn pure_text_from_a_quantity_uses_checked_arguments(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let source = r#"describe(x<m>) => <string>
  ├ * if x > 1<m> => "far"
  └ * => "near".
describe(150<cm>)"#;
    writer_routes(executor, options, source, false, |rt, sink, _| {
        let value = rt.program_output_value().unwrap().unwrap();
        assert_eq!(
            value.value().canonical_data_draft().unwrap(),
            mech_core::ValueDataDraft::String("far".into())
        );
        assert!(sink.0.lock().unwrap().is_empty());
    });
}

const REPORT: &str = r#"+> relay/{<logger>}
+> @out := cli/stdout
report(@dest<logger>, label<string>, x<m_u32>) => (result<m_u32>) :=
  @dest/line <- label
  result := x + 1<m_u32>.
"#;

fn a_send_can_return_a_quantity_to_an_expression(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let source =
        format!("{REPORT}answer<m_u32> := report(@out, \"observed\", 6<m_u32>) + 2<m_u32>\nanswer");
    writer_routes(executor, options, &source, true, |rt, sink, _| {
        assert_eq!(sink.0.lock().unwrap().concat(), "observed\n");
        let result = rt.program_output_value().unwrap().unwrap();
        assert!(matches!(
            result.value().data(),
            mech_core::ValueData::U32(9)
        ));
    });
}

#[test]
fn lexical_writer_captures_the_selector_before_a_local_edit() {
    let source = format!(
        r#"{REPORT}<reporter> := <(logger, string, m_u32) => m_u32>
<single> := <writes-at-most(reporter, 1)>
halve(@dest<logger>, label<string>, x<m_u32>) => (result<m_u32>) :=
  @dest/line <- "half"
  result := x / 2.
~first<bool> := true
~d<m_u32> := 5
~> tick {{
  saved<single> := (first? | true => report | false => halve)
  first = false
  d = saved(@out, "first", d)
}}
d"#
    );
    crate::each_recovery_executor(|executor, options| {
        writer_routes(executor, options, &source, true, |rt, sink, _| {
            assert!(rt.select_callback("saved", "main", "halve").is_err());
            // The unchosen half of five would both stage and fail.
            for (expected, text) in [(6, "first\n"), (3, "first\nhalf\n")] {
                rt.step_active_program().unwrap();
                assert!(
                    matches!(rt.root_symbol_value("d").unwrap().value().data(), mech_core::ValueData::U32(n) if *n == expected)
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
                assert_eq!(sink.0.lock().unwrap().concat(), text);
            }
            let error = rt.step_active_program().unwrap_err();
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(sink.0.lock().unwrap().concat(), "first\nhalf\n");
            assert!(matches!(
                rt.root_symbol_value("d").unwrap().value().data(),
                mech_core::ValueData::U32(3)
            ));
        });
    });
}

fn a_selected_writer_returns_a_quantity_and_checks_only_the_active_body(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let source = format!(
        r#"{REPORT}<reporter> := <(logger, string, m_u32) => m_u32>
<single> := <writes-at-most(reporter, 1)>
silent(@dest<logger>, label<string>, x<m_u32>) => <m_u32> := x.
halve(@dest<logger>, label<string>, x<m_u32>) => (result<m_u32>) :=
  @dest/line <- label
  result := x / 2.
sends-two(@dest<logger>, label<string>, x<m_u32>) => (result<m_u32>) :=
  @dest/line <- "unexpected"
  @dest/line <- label
  result := x.
forward(f<single>, @dest<logger>, x<m_u32>) => <m_u32> := f(@dest, "step", x).
<+ silent
<+ report
<+ halve
<+ sends-two
~slot<single> := silent
~d<m_u32> := 5
~> tick {{
  before := d
  d = forward(slot, @out, before)
}}
d"#
    );
    writer_routes(executor, options, &source, true, |rt, sink, _| {
        let state = |rt: &mech_runtime::MechRuntime, expected| {
            assert!(
                matches!(rt.root_symbol_value("d").unwrap().value().data(), mech_core::ValueData::U32(n) if *n == expected)
            );
        };
        rt.step_active_program().unwrap();
        state(rt, 5);
        assert!(sink.0.lock().unwrap().is_empty());
        rt.select_callback("slot", "main", "halve").unwrap();
        for _ in 0..2 {
            let failure = rt.step_active_program().unwrap_err();
            assert!(format!("{failure:?}").contains("Arithmetic"), "{failure:?}");
            assert_eq!(rt.resident_staged_effect_count(), Some(1));
            assert!(sink.0.lock().unwrap().is_empty());
            state(rt, 5);
        }
        rt.select_callback("slot", "main", "report").unwrap();
        assert!(rt.select_callback("slot", "main", "sends-two").is_err());
        rt.step_active_program().unwrap();
        state(rt, 6);
        assert_eq!(sink.0.lock().unwrap().concat(), "step\n");
        rt.select_callback("slot", "main", "halve").unwrap();
        rt.step_active_program().unwrap();
        state(rt, 3);
        assert_eq!(sink.0.lock().unwrap().concat(), "step\nstep\n");
    });
}

fn rejected_write_limit(source: &str, options: Optimizations, bound: u64, actual: u64) {
    assert_compile_diagnostic(
        source,
        options,
        &[
            &format!("write limit {bound} exceeded"),
            &format!("bound {actual}"),
        ],
    );
}

// §11.9.2. Bind once and use the declared contract at the next binding.
fn write_limit_bindings(executor: &GraphNumericBackend, options: Optimizations) {
    let declarations = CLIENT.split_once("~slot").unwrap().0;
    let ok = format!(
        r#"{declarations}silent<quiet> := echo
one<limited> := log
also-valid<limited> := silent
"#
    );
    for (binding, bound, actual) in [
        ("too-many<limited> := twice", 1, 2),
        ("may-write<quiet> := one", 0, 1),
        ("loud<quiet> := twice", 0, 2),
    ] {
        rejected_write_limit(&format!("{ok}{binding}"), options, bound, actual);
    }
    let program = format!(
        r#"{ok}first<writer> := echo
second<writer> := log
third<writer> := twice
first(@out, "silent")
second(@out, "y")
third(@out, "x")
one(@out, also-valid(@out, "z"))"#
    );
    writer_routes(executor, options, &program, true, |rt, sink, _| {
        assert_eq!(sink.0.lock().unwrap().concat(), "y\naudit\nx\nz\n");
        assert_eq!(
            rt.drain_resident_evidence().unwrap().receipts[0]
                .1
                .body
                .effect_count,
            4
        );
    });
}

// Send sites after a failing operation do not count as staged, and failed
// prefixes never become deliveries. A new selection must recover in order.
fn checked_prefix_before_failure(executor: &GraphNumericBackend, options: Optimizations) {
    let source = format!(
        r#"{REPORT}<reporter> := <(logger, string, m_u32) => m_u32>
<single> := <writes-at-most(reporter, 1)>
before(@dest<logger>, label<string>, x<m_u32>) => (r<m_u32>) :=
  @dest/line <- "audit"
  @dest/line <- label
  r := x / 2.
after(@dest<logger>, label<string>, x<m_u32>) => (r<m_u32>) :=
  half<m_u32> := x / 2
  @dest/line <- "audit"
  @dest/line <- label
  r := half.
<+ report
<+ before
<+ after
~slot<reporter> := before
~d<m_u32> := 5
~> tick {{
  d = slot(@out, "message", d)
}}
d"#
    );
    rejected_write_limit(
        &source.replace("slot<reporter>", "slot<single>"),
        options,
        1,
        2,
    );
    writer_routes(executor, options, &source, true, |rt, sink, _| {
        let state = |rt: &mech_runtime::MechRuntime| match rt
            .root_symbol_value("d")
            .unwrap()
            .value()
            .data()
        {
            mech_core::ValueData::U32(n) => *n,
            data => panic!("expected m_u32, got {data:?}"),
        };
        for (target, staged) in [("before", 2), ("after", 0)] {
            rt.select_callback("slot", "main", target).unwrap();
            for _ in 0..2 {
                let e = rt.step_active_program().unwrap_err();
                assert!(format!("{e:?}").contains("Arithmetic"), "{e:?}");
                assert_eq!(rt.resident_staged_effect_count(), Some(staged), "{target}");
                assert!(sink.0.lock().unwrap().is_empty());
                assert_eq!(state(rt), 5);
            }
        }
        rt.select_callback("slot", "main", "report").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(state(rt), 6);
        rt.select_callback("slot", "main", "before").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(state(rt), 3);
        assert_eq!(sink.0.lock().unwrap().concat(), "message\naudit\nmessage\n");
    });
}

const BRANCHES: &str = r#"+> relay/{<logger>, <writer>, <limited>, log}
+> @out := cli/stdout
nested(@dest<logger>, s<string>) => <string> := log(@dest, log(@dest, s)).
check(@dest<logger>, s<string>) => (b<bool>) :=
  @dest/line <- "guard"
  b := false.
choose(@dest<logger>, s<string>) => <string>
  ├ (*, *) if check(@dest, s) => s
  └ (*, *) => log(@dest, s).
either(@dest<logger>, s<string>) => <string>
  ├ (*, "x") => log(@dest, "first")
  └ (*, *) => log(@dest, s).
"#;

fn exclusive_arms_and_failed_guards_account_for_writes(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    for target in ["nested", "choose"] {
        rejected_write_limit(
            &format!("{BRANCHES}invalid<limited> := {target}"),
            options,
            1,
            2,
        );
    }
    let source = format!(
        r#"{BRANCHES}send<limited> := either
first := send(@out, "x")
second := send(@out, "else")
third := choose(@out, "last")
fourth := nested(@out, "two")
fourth"#
    );
    writer_routes(executor, options, &source, true, |rt, sink, _| {
        assert_eq!(
            sink.0.lock().unwrap().concat(),
            "first\nelse\nguard\nlast\ntwo\ntwo\n"
        );
        assert_eq!(
            rt.drain_resident_evidence().unwrap().receipts[0]
                .1
                .body
                .effect_count,
            6
        );
    });
}

fn nested_selections_preserve_the_outer_predicate(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let source = format!(
        r#"{}<dispatch> := <(limited, logger, string) => string>
<once> := <writes-at-most(dispatch, 1)>
forward(f<limited>, @o<logger>, s<string>) => <string> := f(@o, s).
bypass(f<limited>, @o<logger>, s<string>) => <string> := log(@o, "bypass").
<+ forward
<+ bypass
~outer<once> := forward
~inner<limited> := log
~> tick {{
  outer(inner, @out, "inner")
}}"#,
        CLIENT.split_once("~slot").unwrap().0
    );
    writer_routes(executor, options, &source, true, |rt, sink, _| {
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "inner\n");
        rt.select_callback("outer", "main", "bypass").unwrap();
        rt.step_active_program().unwrap();
        rt.select_callback("inner", "main", "echo").unwrap();
        rt.step_active_program().unwrap();
        rt.select_callback("outer", "main", "forward").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(sink.0.lock().unwrap().concat(), "inner\nbypass\nbypass\n");
    });
}

fn refused(source: &str, options: Optimizations) -> String {
    let e = builder(Sink::default(), true)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact(source)
        .err()
        .expect("invalid program must be rejected before activation");
    let detail = format!("{e:?}");
    assert!(
        detail.contains("CanonicalProgramCompilationError") && !detail.contains("unsupported"),
        "{source}\n{detail}"
    );
    detail
}

fn assert_compile_diagnostic(source: &str, options: Optimizations, fragments: &[&str]) {
    let detail = refused(source, options);
    assert!(
        fragments.iter().all(|fragment| detail.contains(fragment)),
        "{source}\n{detail}"
    );
}

fn nested_limits_and_widening_have_public_contracts(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let declarations = CLIENT.split_once("~slot").unwrap().0;
    let source = format!(
        r#"{declarations}<silent-slot> := <writes-at-most(limited, 0)>
<tighter> := <writes-at-most(limited, 7)>
still<silent-slot> := echo
silent<quiet> := still
via<tighter> := log
one<limited> := via
forward(f<writer>, @dest<logger>, s<string>) => <string> :=
  emit(f, @dest, s).
record-line(f<limited>, @dest<logger>, s<string>) => <string> :=
  f(@dest, s).
observe(f<quiet>, @dest<logger>, s<string>) => <string> :=
  f(@dest, s).
broad<writer> := log
"#
    );
    let calls = format!(
        r#"{source}a := observe(echo, @out, "a")
b := record-line(echo, @out, "b")
c := record-line(log, @out, "c")
d := forward(echo, @out, "d")
e := forward(log, @out, "e")
f := forward(twice, @out, "x")
g := one(@out, silent(@out, "g"))
h := broad(@out, "h")
h"#
    );
    writer_routes(executor, options, &calls, true, |rt, sink, _| {
        assert_eq!(sink.0.lock().unwrap().concat(), "c\ne\naudit\nx\ng\nh\n");
        let v = rt.program_output_value().unwrap().unwrap();
        assert_eq!(
            v.value().canonical_data_draft().unwrap(),
            mech_core::ValueDataDraft::String("h".into())
        );
    });
    for (binding, expected, actual) in [
        ("wrong<silent-slot> := log", 0, 1),
        ("wrong<tighter> := twice", 1, 2),
        ("observe(log, @out, \"x\")", 0, 1),
        ("observe(twice, @out, \"x\")", 0, 2),
        ("record-line(twice, @out, \"x\")", 1, 2),
    ] {
        rejected_write_limit(&format!("{source}{binding}"), options, expected, actual);
    }
    assert_compile_diagnostic(
        &format!("{source}bad<limited> := broad"),
        options,
        &["write limit 1 exceeded", "bound unknown"],
    );
    for f in ["forward", "record-line"] {
        assert_compile_diagnostic(
            &format!(r#"{source}answers := [{f}(echo, @out, "x") | j <- 1..=3]"#),
            options,
            &["external writes forbidden in a comprehension"],
        );
    }
    for (n, reason) in [
        ("-1", "integer literal"),
        ("1.5", "integer literal"),
        ("n", "integer literal"),
        ("18446744073709551616", "write bound must fit u64"),
    ] {
        let code = format!(
            "{declarations}~n<u64> := 2\n<bad> := <writes-at-most(writer, {n})>\nslot<bad> := log"
        );
        assert_compile_diagnostic(&code, options, &[reason]);
    }
}

fn effectful_result_arms_keep_unselected_checks_dormant(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let source = format!(
        r#"{REPORT}halve(@o<logger>, x<m_u32>) => (r<m_u32>) :=
  @o/line <- "halve"
  r := x / 2.
apply(@dest<logger>, x<m_u32>) => <m_u32>
  ├ (*, *) if x == 6<m_u32> => halve(@dest, x)
  └ (*, *) => report(@dest, "increase", x).
~d<m_u32> := 5
~> tick {{ d = apply(@out, d) }}
d"#
    );
    writer_routes(executor, options, &source, true, |rt, sink, _| {
        for expected in [6, 3, 4] {
            rt.step_active_program().unwrap();
            assert!(
                matches!(rt.root_symbol_value("d").unwrap().value().data(), mech_core::ValueData::U32(n) if *n == expected)
            );
        }
        assert_eq!(
            sink.0.lock().unwrap().concat(),
            "increase\nhalve\nincrease\n"
        );
    });
}

fn anonymous_arguments_require_a_concrete_slot(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let program = r#"<unary> := <f64 => f64>
apply(f<unary>, x<f64>) => <f64> := f(x).
apply(x => x + 6, 3)"#;
    writer_routes(executor, options, program, false, |rt, sink, _| {
        assert_eq!(
            rt.program_output_value()
                .unwrap()
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(9.0))
        );
        assert!(sink.0.lock().unwrap().is_empty());
    });
    assert_compile_diagnostic(
        "<unary> := <f64 => f64>\nfree := x => x + 6",
        options,
        &["a lambda needs an expected function signature"],
    );
}

fn quiet_forwarding_can_run_inside_a_comprehension(
    executor: &GraphNumericBackend,
    options: Optimizations,
) {
    let program = format!(
        r#"{}observe(f<quiet>, @dest<logger>, msg<string>) => <string> := f(@dest, msg).
results := [observe(echo, @out, item) | item <- ["one" "two"]]
results[2]"#,
        CLIENT.split_once("~slot").unwrap().0
    );
    writer_routes(executor, options, &program, false, |rt, sink, _| {
        assert_eq!(
            rt.program_output_value()
                .unwrap()
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::String("two".into())
        );
        assert!(sink.0.lock().unwrap().is_empty());
    });
}

#[test]
fn live_interval_checks_keep_the_staged_prefix_private() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let executor = GraphNumericBackend::new(
            Some(Box::new(mech_engine::resident::ResidentBackend::default())),
            opt.lanes,
            opt.lanes,
        );
        retained_interval_writes(&executor, opt);
    }
}

pub fn retained_interval_writes(executor: &GraphNumericBackend, options: Optimizations) {
    let state = r#"shrink(x<u64>) => <u64> := x - 1u64.
hold(x<u64>) => <u64> := x.
<+ shrink
<+ hold
~step<u64 => u64> := shrink
~w<u64> := 4
~v<u64:1..=w> := 3"#;
    for (body, staged) in [
        ("w = step(w)\n  seen := v\n  slot(@out, \"x\")", 0),
        ("slot(@out, \"x\")\n  w = step(w)\n  seen := v", 1),
        ("slot(@out, \"x\")\n  w = step(w)", 1),
    ] {
        let source = CLIENT
            .replace("slot(@out, \"x\")", body)
            .replace("~> tick", &format!("{state}\n~> tick"));
        writer_routes(executor, options, &source, true, |rt, sink, _| {
            rt.select_callback("slot", "relay", "log").unwrap();
            rt.step_active_program().unwrap();
            for _ in 0..2 {
                let error = rt.step_active_program().unwrap_err();
                assert!(
                    format!("{error:?}").contains("LexicalIntegrity"),
                    "{error:?}"
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(staged), "{source}");
                assert_eq!(sink.0.lock().unwrap().concat(), "x\n");
                for key in ["w", "v"] {
                    assert!(matches!(
                        rt.root_symbol_value(key).unwrap().value().data(),
                        mech_core::ValueData::U64(3)
                    ));
                }
            }
            rt.select_callback("step", "main", "hold").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(sink.0.lock().unwrap().concat(), "x\nx\n");
        });
    }
}
