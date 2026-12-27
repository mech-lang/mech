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

fn rollback(executor: &GraphNumericBackend, options: Optimizations) {
    let source = CLIENT
        .replace("~> tick", "~d<m_u32> := 10\n~> tick")
        .replace("slot(@out, \"x\")", "slot(@out, \"x\")\n  d /= 2");
    let mut compiler = builder(Sink::default(), true)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options);
    let product = compiler.compile_source_artifact(&source).unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    for decoded in [false, true] {
        let sink = Sink::default();
        let mut rt = builder(sink.clone(), !decoded).build().unwrap();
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
            if decoded {
                rt.load_bytecode_program(&bytes, Retained)
            } else {
                rt.load_source_program(&source, Retained)
            }
            .unwrap();
            rt.select_callback("slot", "relay", "log").unwrap();
            rt.step_active_program().unwrap();
            for _ in 0..2 {
                assert!(rt.step_active_program().is_err());
                assert!(matches!(
                    rt.root_symbol_value("d").unwrap().value().data(),
                    mech_core::ValueData::U32(5)
                ));
                assert_eq!(sink.0.lock().unwrap().concat(), "x\n");
            }
        });
    }
}
