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
struct MutableResidentCapability {
    capability: BasicCapability,
    enabled: Arc<AtomicBool>,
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
struct Sink(Arc<Mutex<Vec<String>>>);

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

fn builder(sink: Sink, sources: bool) -> RuntimeBuilder {
    let b = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(mech_terminal::CliResourceProvider::new(sink)));
    if sources {
        b.source_resolver(InMemorySourceResolver::new().with_string(
            "./relay.mec",
            include_str!("../../../../examples/draft16/relay.mec"),
        ))
    } else {
        b
    }
}

const CLIENT: &str = include_str!("../../../../examples/draft16/replaceable.mec");

pub fn writers(executor: &GraphNumericBackend, options: Optimizations) {
    rollback(executor, options);
    independent_arguments(executor, options);
    for (kind, call) in [
        ("limited", "slot(@out, \"x\")"),
        ("quiet", "slot(@out, \"x\")"),
        ("writer", "emit(slot, @out, \"x\")"),
    ] {
        let source = CLIENT
            .replace("slot<limited>", &format!("slot<{kind}>"))
            .replace("slot(@out, \"x\")", call);
        let mut compiler = builder(Sink::default(), true)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let product = compiler
            .compile_source_artifact(&source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        if kind != "quiet" {
            let mut denied = builder(Sink::default(), false).build().unwrap();
            assert!(denied.load_bytecode_program(&bytes, Retained).is_err());
        }
        for decoded in [false, true] {
            let sink = Sink::default();
            let mut rt = builder(sink.clone(), !decoded).build().unwrap();
            rt.set_graph_optimizations(options);
            let id = CapabilityId(71);
            let enabled = Arc::new(AtomicBool::new(true));
            if kind != "quiet" {
                let subject = rt.runtime_context().unwrap().subject().to_owned();
                rt.grant_capability(Arc::new(MutableResidentCapability {
                    capability: BasicCapability::from_keys(
                        id,
                        subject,
                        "cli://cli/stdout/line",
                        ["write"],
                    ),
                    enabled: enabled.clone(),
                }))
                .unwrap();
            }
            executor.with(|| {
                if decoded {
                    rt.load_bytecode_program(&bytes, Retained)
                } else {
                    rt.load_source_program(&source, Retained)
                }
                .unwrap_or_else(|e| panic!("{kind} decoded={decoded}: {e:?}"));
                let output = || sink.0.lock().unwrap().concat();
                assert!(output().is_empty());
                rt.step_active_program().unwrap();
                assert!(output().is_empty());
                if kind == "quiet" {
                    assert!(rt.select_callback("slot", "relay", "log").is_err());
                    assert!(rt.select_callback("slot", "main", "twice").is_err());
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
            });
        }
    }
}

fn writer_routes(
    executor: &GraphNumericBackend,
    options: Optimizations,
    source: &str,
    check: impl Fn(&mut mech_runtime::MechRuntime, &Sink),
) {
    let product = builder(Sink::default(), true)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact(source)
        .unwrap_or_else(|e| panic!("{source}: {e:?}"));
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    for route in ["source", "artifact", "bytecode"] {
        let sink = Sink::default();
        let mut rt = builder(sink.clone(), route == "source").build().unwrap();
        rt.set_graph_optimizations(options);
        let subject = rt.runtime_context().unwrap().subject().to_owned();
        rt.grant_capability(Arc::new(BasicCapability::from_keys(
            CapabilityId(83),
            subject,
            "cli://cli/stdout/line",
            ["write"],
        )))
        .unwrap();
        executor.with(|| {
            match route {
                "source" => rt.load_source_program(source, Retained),
                "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                _ => rt.load_bytecode_program(&bytes, Retained),
            }
            .unwrap_or_else(|e| panic!("{route} {source}: {e:?}"));
            check(&mut rt, &sink);
        });
    }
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
            writer_routes(executor, options, &source, |rt, sink| {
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
    writer_routes(executor, options, &silent, |rt, sink| {
        rt.step_active_program().unwrap();
        assert_eq!(rt.resident_staged_effect_count(), Some(0));
        assert!(sink.0.lock().unwrap().is_empty());
    });
    let mut denied = builder(Sink::default(), true).build().unwrap();
    denied.set_graph_optimizations(options);
    let err = denied
        .load_source_program(&silent, Retained)
        .err()
        .expect("missing write grant");
    let reason = format!("{err:?}").to_lowercase();
    assert!(
        reason.contains("capability") || reason.contains("authority"),
        "{reason}"
    );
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
    writer_routes(executor, options, &source, |rt, sink| {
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
