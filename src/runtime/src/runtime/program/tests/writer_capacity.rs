//! Exercise the live coordinator with small real record and byte budgets.
use super::*;
use crate::{
    BasicCapability, CapabilityId, InMemorySourceResolver, ResidentDurabilityPolicy::Retained,
    RuntimeBuilder,
};
use mech_engine::draft16::Optimizations;
use std::sync::Mutex;

#[derive(Clone, Debug, Default)]
struct Sink(Arc<Mutex<String>>);

use crate::{
    PreparedRuntimeEffect, RuntimeAfterCommitEffect, RuntimeEffectCost, RuntimeEffectMetadata,
    RuntimeEffectSource, RuntimeResourceProvider, RuntimeResourceWriteIntent,
    RuntimeResourceWritePreflightRequest, RuntimeResourceWriteRequest,
};

impl RuntimeResourceProvider for Sink {
    fn scheme(&self) -> &str {
        "cli"
    }
    fn base_uris(&self) -> Vec<String> {
        vec!["cli://cli/stdout".into()]
    }
    fn semantic_write_contract(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> Option<&'static mech_core::OperationContractDeclaration> {
        (intent == RuntimeResourceWriteIntent::Send).then(crate::compute_effect_contract)
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<mech_core::Value> {
        panic!("unexpected read")
    }
    fn preflight_write(&self, request: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        assert_eq!(request.path, "line");
        assert_eq!(request.intent, RuntimeResourceWriteIntent::Send);
        Ok(())
    }
    fn prepare_write(
        &self,
        request: RuntimeResourceWriteRequest,
    ) -> MResult<PreparedRuntimeEffect> {
        let mech_core::ValueData::String(text) = request.value.data() else {
            panic!("expected text")
        };
        Ok(PreparedRuntimeEffect::AfterCommit(Box::new(Line(
            self.clone(),
            format!("{text}\n"),
        ))))
    }
}

#[derive(Debug)]
struct Line(Sink, String);
impl RuntimeAfterCommitEffect for Line {
    fn metadata(&self) -> RuntimeEffectMetadata {
        RuntimeEffectMetadata::new(
            RuntimeEffectSource::ResourceProvider {
                scheme: "cli".into(),
            },
            "line",
        )
        .with_resource("cli://cli/stdout")
        .with_cost(RuntimeEffectCost {
            bytes: self.1.len() as u64,
            items: 1,
        })
    }
    fn deliver(&mut self) -> MResult<()> {
        self.0.0.lock().unwrap().push_str(&self.1);
        Ok(())
    }
}

fn writer_program(body: &str) -> String {
    include_str!("../../../../../../examples/draft16/replaceable.mec")
        .replace("~slot<limited>", "alternate(@o<logger>, s<string>) => (result<string>) :=\n  @o/line <- \"alternate\"\n  result := s.\n<+ alternate\n~slot<limited>")
        .replace("slot(@out, \"x\")",body)
}

fn exercise(source: &str, records: usize, bytes: usize, expected: Option<&str>, independent: bool) {
    exercise_targets(source, records, bytes, expected, independent, records == 1);
}

fn exercise_targets(
    source: &str,
    records: usize,
    bytes: usize,
    expected: Option<&str>,
    independent: bool,
    alternate: bool,
) {
    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = builder()
            .resource_provider(Box::new(Sink::default()))
            .source_resolver(InMemorySourceResolver::new().with_string(
                "./relay.mec",
                include_str!("../../../../../../examples/draft16/relay.mec"),
            ))
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let product = compiler.compile_source_artifact(source).unwrap();
        let artifact = product.artifact();
        let wire = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
        for graph in [
            artifact.clone(),
            decode_program_artifact_bytecode_v1(&wire).unwrap(),
        ] {
            let sink = Sink::default();
            let mut rt = builder()
                .resource_provider(Box::new(sink.clone()))
                .build()
                .unwrap();
            let subject = rt.runtime_context().unwrap().subject().to_owned();
            rt.grant_capability(Arc::new(BasicCapability::from_keys(
                CapabilityId(83),
                subject,
                "cli://cli/stdout/line",
                ["write"],
            )))
            .unwrap();
            let limits = ResidentExternalLimits {
                outbox_effects: records,
                outbox_bytes: bytes,
                ..Default::default()
            };
            let load = rt.install_resident_artifact(
                Arc::new(graph),
                Retained,
                InitialValueProjection::FirstPublishedOutput,
                limits,
            );
            if let Some(want) = expected {
                let info = load.unwrap().info;
                assert!(
                    info.effect_count >= records,
                    "physical sites must survive binding"
                );
                rt.select_callback("slot", "relay", "log").unwrap();
                if independent {
                    rt.select_callback("other", "relay", "log").unwrap();
                }
                rt.step_active_program().unwrap();
                assert_eq!(*sink.0.lock().unwrap(), want);
                if alternate {
                    rt.select_callback("slot", "main", "alternate").unwrap();
                    rt.step_active_program().unwrap();
                    assert_eq!(*sink.0.lock().unwrap(), format!("{want}alternate\n"));
                }
            } else {
                let error = match load {
                    Err(e) => e,
                    Ok(_) => {
                        rt.select_callback("slot", "relay", "log").unwrap();
                        if independent {
                            rt.select_callback("other", "relay", "log").unwrap();
                        }
                        rt.step_active_program().err().expect("insufficient outbox")
                    }
                };
                let diagnostic = format!("{error:?}").to_lowercase();
                assert!(
                    diagnostic.contains("outbox") || diagnostic.contains("capacity"),
                    "{diagnostic}"
                );
                assert_eq!(*sink.0.lock().unwrap(), "");
            }
        }
    }
}

#[test]
fn exclusive_targets_share_capacity_but_keep_distinct_sites() {
    let one = writer_program("slot(@out, \"x\")");
    exercise(&one, 1, 32 << 20, Some("x\n"), false);
    exercise(&one, 1, 1, None, false);
    let eight = writer_program(
        &(1..=8)
            .map(|i| format!("slot(@out, \"{i}\")"))
            .collect::<Vec<_>>()
            .join("\n  "),
    );
    exercise(&eight, 8, 32 << 20, Some("1\n2\n3\n4\n5\n6\n7\n8\n"), false);
    exercise(&eight, 7, 32 << 20, None, false);
}

#[test]
fn independent_selectors_and_changes_cannot_share_one_record() {
    let two = writer_program("slot(@out, \"a\")\n  other(@out, \"b\")")
        .replace("~> tick", "~other<limited> := echo\n~> tick");
    exercise(&two, 2, 32 << 20, Some("a\nb\n"), true);
    exercise(&two, 1, 32 << 20, None, true);
    exercise(&two, 2, 96 * 1024, None, true);
    let broad = writer_program("slot(@out, \"x\")").replace("slot<limited>", "slot<writer>");
    exercise(&broad, 1, 32 << 20, None, false);
    let changed = writer_program("slot(@out, \"a\")\n  slot = alternate\n  slot(@out, \"b\")");
    exercise(&changed, 2, 32 << 20, Some("a\nalternate\n"), false);
    exercise(&changed, 1, 32 << 20, None, false);
}

#[test]
fn counted_stages_reserve_the_product_of_calls_and_exclusive_writes() {
    let program = writer_program(r#""x" |3> slot(@out, _)"#);
    exercise(&program, 3, 256 * 1024, Some("x\nx\nx\n"), false);
    exercise(&program, 2, 256 * 1024, None, false);
    exercise(&program, 3, 96 * 1024, None, false);
    let two_slots = writer_program(
        r#""x" |2> slot(@out, _)
  "y" |2> other(@out, _)"#,
    )
    .replace("~> tick", "~other<limited> := echo\n~> tick");
    exercise(&two_slots, 4, 32 << 20, Some("x\nx\ny\ny\n"), true);
    exercise(&two_slots, 3, 32 << 20, None, true);
    let changed = writer_program(
        r#""x" |2> slot(@out, _)
  slot = alternate
  "y" |2> slot(@out, _)"#,
    );
    exercise(
        &changed,
        4,
        32 << 20,
        Some("x\nx\nalternate\nalternate\n"),
        false,
    );
    exercise(&changed, 3, 32 << 20, None, false);
}

#[test]
fn one_sender_fits_one_lane() {
    let one = include_str!("../../../../../../examples/draft16/replaceable.mec");
    exercise_targets(one, 1, 96 * 1024, Some("x\n"), false, false);
}

#[test]
fn exclusive_senders_fit_one_lane() {
    let one = writer_program("slot(@out, \"x\")");
    exercise(&one, 1, 96 * 1024, Some("x\n"), false);
}

#[test]
fn one_bounded_write_can_exceed_the_delivery_byte_budget() {
    let payload = "a".repeat(100 * 1024);
    let source = writer_program(&format!(r#"slot(@out, "{payload}")"#));
    // The two alternatives reserve one record and fit the 96 KiB estimate.
    // The chosen payload still has to pass the actual delivery byte limit.
    exercise(&source, 1, 96 * 1024, None, false);
    exercise(&source, 1, 256 * 1024, Some(&format!("{payload}\n")), false);
}
