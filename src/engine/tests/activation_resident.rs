#![cfg(all(feature = "source_default", feature = "resident-artifact"))]
//! Keep allocator instrumentation local to this test binary. Measure only
//! prepare through abort/publication on the calling thread, excluding setup,
//! diagnostics, and reading back the published result.
use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId};
use mech_engine::CanonicalSourceFrontend;
use mech_engine::resident::{ActivationFacts, activate};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};
#[path = "../../core/tests/support/allocation_probe.rs"]
mod allocation_probe;

#[global_allocator]
static ALLOCATOR: allocation_probe::ProbeAllocator = allocation_probe::ProbeAllocator;

#[test]
fn activation_trigger_commits_replacement_and_consumption_with_the_body() {
    exercise_arrivals(None);
}

#[test]
fn activation_trigger_review_identity_migration_retains_latest_tag() {
    exercise_arrivals(Some("a || b"));
}

#[test]
fn activation_trigger_followup_formatting_preserves_pending_choice() {
    exercise_arrivals(Some("a     ||    b"));
}

fn exercise_arrivals(choice: Option<&str>) {
    use mech_engine::ExecutableNodeBody;
    use mech_engine::resident::CapturedValueInput;
    let source = include_str!("fixtures/activation/c-latest.mec");
    let (_, body) = source.split_once("\n\n").unwrap();
    let source = format!("a := a-source<u64>\nb := b-source<u64>\nc := c-source<u64>\n{body}");
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0xC03), Revision(1), source.clone()).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean());
    let document = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let product = allocation_probe::window("C compile", || {
        CanonicalSourceFrontend.compile_document(&document).unwrap()
    });
    let result = product
        .document_outputs()
        .iter()
        .find(|output| output.kind == mech_engine::SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let artifact = allocation_probe::window("C emit", || product.compile_artifact().unwrap());
    let bytes = allocation_probe::window("C encode", || {
        mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap()
    });
    let decoded = allocation_probe::window("C decode", || {
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap()
    });
    assert_eq!(artifact.nodes(), decoded.nodes());
    let sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
    for mutation in 0..5 {
        let mut invalid = sections.clone();
        let mut wire: serde_json::Value = serde_json::from_slice(&invalid.nodes).unwrap();
        let tree = wire["nodes"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find_map(|node| node["body"].get_mut("Trigger"))
            .unwrap()
            .as_array_mut()
            .unwrap();
        match mutation {
            0 => tree[4]["Rendezvous"] = serde_json::json!(3),
            1 => tree[3] = serde_json::json!("And"),
            2 => tree[1]["Input"]["label"] = serde_json::json!("wrong"),
            3 => {
                tree.pop();
            }
            _ => tree[0]["Input"]["producer"][1] = serde_json::json!(""),
        }
        invalid.nodes = serde_json::to_vec(&wire).unwrap();
        assert!(
            mech_engine::decode_program_artifact_sections(&invalid).is_err(),
            "mutation {mutation}"
        );
    }
    for graph in [&artifact, &decoded] {
        assert_eq!(
            graph
                .nodes()
                .iter()
                .filter(|n| matches!(n.body, ExecutableNodeBody::Activation(_)))
                .count(),
            1
        );
        let triggers = graph
            .nodes()
            .iter()
            .filter_map(|n| {
                if let ExecutableNodeBody::Trigger(ops) = &n.body {
                    Some(ops)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(triggers.len(), 1);
        assert_eq!(
            triggers[0]
                .iter()
                .filter_map(|op| if let mech_engine::TriggerOp::Rendezvous(n) = op {
                    Some(*n)
                } else {
                    None
                })
                .sum::<u16>(),
            2
        );
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        #[cfg(feature = "native-artifact")]
        {
            use mech_engine::native_artifact::{
                NativeArtifactLoweringError as Error, lower_pure_native_artifact,
                lower_scalar_match_artifact,
            };
            for refusal in [
                lower_pure_native_artifact(graph, &catalog).err(),
                lower_scalar_match_artifact(graph, &catalog).err(),
            ] {
                eprintln!("C standalone {refusal:?}");
                assert!(matches!(
                    refusal,
                    Some(Error::UnsupportedProgram {
                        feature: "state or initializers"
                    })
                ));
            }
        }
        let mut engine = allocation_probe::window("C load", || {
            activate(
                ReactiveInstanceId::new(0xC03, 0),
                graph,
                &catalog,
                &ActivationFacts::default(),
            )
            .unwrap()
        });
        let schemas = std::sync::Arc::new(graph.schemas().clone());
        let number = |n: u64| {
            mech_core::snapshot::ValueDraft {
                schema: engine.plan.inputs[0].schema,
                shape_values: Box::new([]),
                data: mech_core::ValueDataDraft::U64(n),
            }
            .finalize(
                &mech_core::snapshot::SnapshotValidationContext::with_shared_schemas(&schemas),
            )
            .unwrap()
        };
        let values = [number(2), number(3), number(10)];
        let ports = ["a-source", "b-source", "c-source"].map(|name| {
            graph.inputs()[product
                .program()
                .inputs
                .iter()
                .position(|p| p.name == name)
                .unwrap()]
            .slot
        });
        let captures = ports
            .iter()
            .zip(&values)
            .map(|(&id, value)| CapturedValueInput {
                slot: engine
                    .plan
                    .inputs
                    .iter()
                    .find(|p| p.artifact_slot == id)
                    .unwrap()
                    .slot,
                value,
            })
            .collect::<Vec<_>>();
        engine
            .prepare_initial_turn_values(&captures)
            .unwrap()
            .publish()
            .unwrap();
        if let Some(choice) = choice {
            use mech_engine::__resident::{StateMigrationMapping, StateMigrationPolicy};
            let mapping = engine
                .plan
                .slots
                .iter()
                .filter(|s| s.role == mech_engine::SlotRole::State)
                .map(|s| StateMigrationMapping {
                    source: s.artifact_id,
                    target: s.artifact_id,
                })
                .collect::<Vec<_>>();
            assert!(!mapping.is_empty());
            engine
                .prepare_turn_values_with_activation_triggers(&captures, &[ports[0]])
                .unwrap()
                .publish()
                .unwrap();
            let mut candidate = allocation_probe::window("C restart", || {
                activate(
                    ReactiveInstanceId::new(0xC06, 0),
                    graph,
                    &catalog,
                    &ActivationFacts::default(),
                )
                .unwrap()
            });
            allocation_probe::window("C migrate", || {
                candidate
                    .migrate_compatible_state_from(&engine, &mapping)
                    .unwrap()
            });
            candidate
                .prepare_turn_values_with_activation_triggers(&captures, &[ports[2]])
                .unwrap()
                .publish()
                .unwrap();
            assert_eq!(
                candidate
                    .copied_output(result)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                mech_core::ValueDataDraft::U64(12)
            );
            let old = engine.published_state_hash();
            let incompatible =
                format!("a := a-source<u64>\nb := b-source<u64>\nc := c-source<u64>\n{body}")
                    .replace("a || b", "b || a");
            let parsed = parse_canonical_document(
                TextSnapshot::new(DocumentId(0xC03), Revision(2), incompatible).unwrap(),
                ParseConfig::default(),
            );
            let changed = CanonicalSourceFrontend
                .compile_document(&DocumentSyntax::cast(parsed.syntax()).unwrap())
                .unwrap()
                .compile_artifact()
                .unwrap();
            assert!(
                engine
                    .reactivate_with_state_map(
                        &changed,
                        &catalog,
                        &ActivationFacts::default(),
                        StateMigrationPolicy::PreserveCompatibleRejectIncompatible,
                        &mapping
                    )
                    .is_err()
            );
            assert_eq!(old, engine.published_state_hash());
            let mut edited_source = source.replace("a || b", choice);
            if choice != "a || b" {
                edited_source.insert_str(0, "\n\n\n");
            }
            let edited = compile_activation(&edited_source);
            let wire = mech_engine::encode_program_artifact_bytecode_v1(&edited).unwrap();
            let restored = mech_engine::decode_program_artifact_bytecode_v1(&wire).unwrap();
            engine
                .reactivate_with_state_map(
                    &restored,
                    &catalog,
                    &ActivationFacts::default(),
                    StateMigrationPolicy::PreserveCompatibleRejectIncompatible,
                    &mapping,
                )
                .unwrap();
            engine
                .prepare_turn_values_with_activation_triggers(&captures, &[ports[2]])
                .unwrap()
                .publish()
                .unwrap();
            assert_eq!(
                engine
                    .copied_output(result)
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap(),
                mech_core::ValueDataDraft::U64(12)
            );
            continue;
        }
        for (input, abort, expected, fires) in [
            (0, false, 0, 0),
            (1, true, 0, 0),
            (2, false, 12, 1),
            (0, false, 12, 0),
            (1, false, 12, 0),
            (2, true, 12, 1),
            (2, false, 30, 1),
            (2, false, 30, 0),
            (1, false, 30, 1),
        ] {
            let prior = engine.published_state_hash();
            let (candidate, allocations, bytes) = allocation_probe::measured_with_bytes(|| {
                let prepared = engine
                    .prepare_turn_values_with_activation_triggers(&captures, &[ports[input]])
                    .unwrap();
                let candidate = prepared.summary().state_hash;
                assert_ne!(
                    prior, candidate,
                    "a pending replacement changes the candidate state"
                );
                if abort {
                    prepared.abort()
                } else {
                    prepared.publish().unwrap();
                }
                candidate
            });
            assert_eq!(
                engine.published_state_hash(),
                if abort { prior } else { candidate }
            );
            let actual = engine
                .copied_output(result)
                .unwrap()
                .canonical_data_draft()
                .unwrap();
            assert_eq!(actual, mech_core::ValueDataDraft::U64(expected));
            assert_eq!(engine.take_activation_counts(), (fires, 0, 1));
            eprintln!(
                "C input={input} abort={abort} result={actual:?} firings={fires} guards=0 snapshots=1 allocations={allocations} requested_bytes={bytes}"
            );
        }

        // Exercise the coordinator's memory account independently of the
        // system allocation probe. At most one old tag and its replacement
        // can be owned by this instance while the rendezvous waits for c.
        use mech_engine::resident::{ResidentActivationOptions, activate_with_options};
        let budget = mech_core::ManagedMemoryBudget::new(16 * 1024 * 1024);
        let mut bounded = activate_with_options(
            ReactiveInstanceId::new(0xC04, 0),
            graph,
            &catalog,
            &ActivationFacts::default(),
            ResidentActivationOptions {
                memory_budget: Some(budget.clone()),
                ..Default::default()
            },
        )
        .unwrap();
        bounded
            .prepare_initial_turn_values(&captures)
            .unwrap()
            .publish()
            .unwrap();
        let base = budget.used_bytes();
        let mut held = None;
        let mut high = 0;
        for window in 0..4 {
            allocation_probe::window("C 64 steady replacements", || {
                for i in window * 64..(window + 1) * 64 {
                    // Successful even/odd replacements alternate between :a and :b.
                    // Abort an attempted replacement before each commit after the first.
                    let source = ports[i % 2];
                    if i > 0 {
                        let before = bounded.published_state_hash();
                        let candidate = bounded
                            .prepare_turn_values_with_activation_triggers(&captures, &[source])
                            .unwrap();
                        high = high.max(budget.used_bytes());
                        candidate.abort();
                        assert_eq!(bounded.published_state_hash(), before);
                        assert_eq!(
                            Some(budget.used_bytes()),
                            held,
                            "discarded tag still retained at {i}"
                        );
                    }
                    let candidate = bounded
                        .prepare_turn_values_with_activation_triggers(&captures, &[source])
                        .unwrap();
                    high = high.max(budget.used_bytes());
                    candidate.publish().unwrap();
                    let current = budget.used_bytes();
                    assert!(current > base);
                    assert_eq!(
                        *held.get_or_insert(current),
                        current,
                        "pending storage grew at {i}"
                    );
                }
            });
            eprintln!(
                "C pending window={window} slots=2 held={}",
                budget.used_bytes()
            );
        }
        assert_eq!(bounded.take_activation_counts().0, 0);
        let committed = bounded.published_state_hash();
        // Reject a replacement at the backing budget boundary without
        // consuming the older tag. Release the reservation for retry.
        let reservation = budget
            .reserve_capacity(budget.limit_bytes() - budget.used_bytes())
            .unwrap();
        assert!(
            bounded
                .prepare_turn_values_with_activation_triggers(&captures, &[ports[0]])
                .is_err()
        );
        assert_eq!(bounded.published_state_hash(), committed);
        drop(reservation);
        bounded
            .prepare_turn_values_with_activation_triggers(&captures, &[ports[2]])
            .unwrap()
            .publish()
            .unwrap();
        assert_eq!(
            bounded
                .copied_output(result)
                .unwrap()
                .canonical_data_draft()
                .unwrap(),
            mech_core::ValueDataDraft::U64(30)
        );
        let paired = budget.used_bytes();
        allocation_probe::window("C drop", || drop(bounded));
        assert_eq!(budget.used_bytes(), 0);
        eprintln!(
            "C memory baseline={base} held={} prepared_max={high} paired={paired} released=0 commits=256 aborts=255 refused=1",
            held.unwrap()
        );
    }
}

fn choice_source(n: usize, balanced: bool, kind: &str) -> String {
    fn group(names: &[String]) -> String {
        if let [one] = names {
            return one.clone();
        }
        let (left, right) = names.split_at(names.len() / 2);
        format!("({} || {})", group(left), group(right))
    }
    let names = (0..n).map(|i| format!("p{i}")).collect::<Vec<_>>();
    let mut source = String::new();
    for name in &names {
        source.push_str(&format!("{name} := {name}-source<{kind}>\n"));
    }
    source.push_str(&format!(
        "~out<u64> := 0u64\n~> {}\n  | * => {{ out = 1u64 }}\nout",
        if balanced {
            group(&names)
        } else {
            names.join(" || ")
        }
    ));
    source
}

#[test]
fn activation_trigger_review_choice_cost() {
    for (kind, n) in [
        ("u64", 4),
        ("u64", 8),
        ("u64", 12),
        ("u64", 16),
        ("u64", 32),
        ("[u64]:1,4", 16),
        ("[u64]:1,4", 32),
    ] {
        let balanced = n == 32;
        let source = choice_source(n, balanced, kind);
        let ((artifact, elapsed), allocations, bytes) =
            allocation_probe::window(&format!("choice compile {n} {kind}"), || {
                let start = std::time::Instant::now();
                let parsed = parse_canonical_document(
                    TextSnapshot::new(DocumentId(0xC99), Revision(1), source).unwrap(),
                    ParseConfig::default(),
                );
                assert!(parsed.is_strictly_clean());
                let document = DocumentSyntax::cast(parsed.syntax()).unwrap();
                let product = CanonicalSourceFrontend.compile_document(&document).unwrap();
                let artifact = product.compile_artifact().unwrap();
                let elapsed = start.elapsed();
                let (allocations, bytes) = allocation_probe::current_counts();
                ((artifact, elapsed), allocations, bytes)
            });
        let sections = mech_engine::encode_program_artifact_sections(&artifact).unwrap();
        // Revision 25 shares choices. It encodes a leaf in its individual
        // and simultaneous payloads, and once as a projection. Account for
        // the actual dimensions on each matrix leaf without relaxing the
        // scalar bound or budgeting a copy per path through the tree.
        let leaf = if kind == "u64" {
            0
        } else {
            let table: serde_json::Value = serde_json::from_slice(&sections.schemas).unwrap();
            let row = table["parts"]
                .as_array()
                .unwrap()
                .iter()
                .find(|part| part["Value"].get("Matrix").is_some())
                .expect("row schema");
            serde_json::to_vec(row).unwrap().len()
        };
        assert!(
            sections.schemas.len() <= 512 * n + leaf * (2 * n + 1),
            "expanded schema section: {n} {kind} {} bytes, row {leaf}",
            sections.schemas.len()
        );
        let header: serde_json::Value = serde_json::from_slice(&sections.nodes).unwrap();
        assert_eq!(header["revision"], 25);
        if n == 4 {
            let mut invalid = sections.clone();
            let mut old = header.clone();
            old["revision"] = serde_json::json!(24);
            invalid.nodes = serde_json::to_vec(&old).unwrap();
            assert!(mech_engine::decode_program_artifact_sections(&invalid).is_err());
            for mutation in 0..3 {
                let mut invalid = sections.clone();
                let mut table: serde_json::Value =
                    serde_json::from_slice(&invalid.schemas).unwrap();
                let parts = table["parts"].as_array_mut().unwrap();
                match mutation {
                    0 => parts[0] = serde_json::json!({"Tuple":[0]}),
                    1 => parts[0] = serde_json::json!({"Tuple":[99999999]}),
                    _ => {
                        for _ in 0..32 {
                            let id = parts.len() - 1;
                            parts.push(serde_json::json!({"Tuple":[id,id]}));
                        }
                    }
                }
                invalid.schemas = serde_json::to_vec(&table).unwrap();
                let err = mech_engine::decode_program_artifact_sections(&invalid).unwrap_err();
                assert!(
                    format!("{err:?}").contains("shared schema reference"),
                    "{err:?}"
                );
            }
        }
        let wire = allocation_probe::window("choice encode", || {
            mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap()
        });
        eprintln!(
            "activation choice producers={n} balanced={balanced} kind={kind} allocations={allocations} requested_bytes={bytes} compile_us={} schema_bytes={} wire_bytes={}",
            elapsed.as_micros(),
            sections.schemas.len(),
            wire.len()
        );
        let decoded = allocation_probe::window("choice decode", || {
            mech_engine::decode_program_artifact_bytecode_v1(&wire).unwrap()
        });
        assert_eq!(artifact.nodes(), decoded.nodes());
        allocation_probe::window("choice drop", || drop((decoded, wire, sections, artifact)));
    }
}

#[test]
fn activation_trigger_review_expansion_is_bounded_before_construction() {
    for (n, kind) in [(17, "u64"), (17, "[u64]:1,4"), (32, "u64")] {
        let parsed = parse_canonical_document(
            TextSnapshot::new(
                DocumentId(0xC98),
                Revision(1),
                choice_source(n, false, kind),
            )
            .unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.is_strictly_clean());
        let document = DocumentSyntax::cast(parsed.syntax()).unwrap();
        let err = CanonicalSourceFrontend
            .compile_document(&document)
            .err()
            .expect("unbounded expansion");
        assert!(
            format!("{err:?}").contains("activation-schema-limit"),
            "{err:?}"
        );
    }
}

fn compile_activation(source: &str) -> mech_engine::ProgramArtifact {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0xC03), Revision(3), source.to_owned()).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    CanonicalSourceFrontend
        .compile_document(&DocumentSyntax::cast(parsed.syntax()).unwrap())
        .unwrap()
        .compile_artifact()
        .unwrap()
}

#[test]
fn callback_selector_exchange_changes_the_contract_before_state_transfer() {
    use mech_engine::__resident::{StateMigrationMapping, StateMigrationPolicy as Policy};
    use mech_engine::resident::ResidentActivationError;
    use mech_engine::{decode_program_artifact_sections, encode_program_artifact_sections};
    use serde_json::Value;

    let definitions = r#"up(x<f64>) => <f64> := x + 11.0.
down(x<f64>) => <f64> := 22.0 / x.
<+ up
<+ down
~left<f64 => f64> := up
~right<f64 => f64> := down
"#;
    for (revision, body) in [
        (17, "answer := left(2.0) + right(4.0)\nanswer"),
        (18, "answer<m> := (left(2.0) + right(4.0)) * 1<m>\nanswer"),
    ] {
        let source = compile_activation(&format!("{definitions}{body}"));
        let mut wire = encode_program_artifact_sections(&source).unwrap();
        let original = decode_program_artifact_sections(&wire).unwrap();
        assert_eq!(source.revision(), original.revision());
        let graph: Value = serde_json::from_slice(&wire.nodes).unwrap();
        assert_eq!(graph["revision"], revision);
        // These sections describe a graph without committing a prior revision.
        // A different well-formed inventory is a new program, whose existing
        // selectors can never silently inherit the original live state.
        let mut slots: Vec<Value> = serde_json::from_slice(&wire.slots).unwrap();
        let mut selectors = slots
            .iter_mut()
            .enumerate()
            .filter(|(_, s)| s["callback"].is_object());
        let (i, a) = selectors.next().unwrap();
        let (j, b) = selectors.next().unwrap();
        assert!(selectors.next().is_none());
        assert_eq!(a["schema"], b["schema"]);
        std::mem::swap(&mut a["callback"], &mut b["callback"]);
        wire.slots = serde_json::to_vec(&slots).unwrap();
        let changed = decode_program_artifact_sections(&wire).unwrap();
        assert_ne!(changed.revision(), original.revision());
        let mapping = [i, j].map(|i| StateMigrationMapping {
            source: original.slots()[i].slot,
            target: changed.slots()[i].slot,
        });
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let facts = ActivationFacts::for_resource_values();
        let mut instance = activate(
            ReactiveInstanceId::new(0xC8, 0),
            &original,
            &catalog,
            &facts,
        )
        .unwrap();
        let prior = instance.published_state_hash();
        let result = instance.reactivate_with_state_map(
            &changed,
            &catalog,
            &facts,
            Policy::PreserveCompatibleRejectIncompatible,
            &mapping,
        );
        assert!(
            matches!(result, Err(ResidentActivationError::IncompatibleState { slot }) if slot == mapping[0].target),
            "{result:?}"
        );
        assert_eq!(instance.published_state_hash(), prior);
    }
}

#[test]
fn activation_trigger_followup_pending_unit_change_rejects_or_resets() {
    let source = "@feed := sensor://flight/events{:read(a<cm>), :read(b<m>)}\na := @feed/a\nb := @feed/b\n~total<m> := 0\n~> a, b\n  | (x,y) => { total = x + y }\ntotal";
    for edit in [
        source.replace("<cm>", "<m>"),
        source.replace("sensor://flight/events", "sensor://alternate/events"),
    ] {
        incompatible_pending_payload(["a", "b"], source, &edit);
    }
}

#[test]
fn activation_trigger_pending_derived_payload_keeps_its_scale() {
    let source = r#"@feed := sensor://flight/events{:read(raw<cm>), :read(b<m>)}
raw := @feed/raw
a<cm> := raw
b := @feed/b
~total<m> := 0
~> a, b
  | (x,y) => { total = x + y }
total"#;
    let edit = source.replace("a<cm> := raw", "a<m> := raw");
    incompatible_pending_payload(["raw", "b"], source, &edit);
    // A choice's physical enum schema does not carry the units of a leaf.
    let nested = source.replace(
        "~> a, b\n  | (x,y) => { total = x + y }",
        "~> (a || raw), b\n  | (:both((x,z)),y) => { total = x + y }\n  | * => { total = 0 }",
    );
    assert_ne!(nested, source);
    incompatible_pending_payload(
        ["raw", "b"],
        &nested,
        &nested.replace("a<cm> := raw", "a<m> := raw"),
    );
}

fn incompatible_pending_payload(paths: [&str; 2], source: &str, edit: &str) {
    use mech_core::snapshot::{F64Bits, ValueDraft};
    use mech_engine::__resident::{StateMigrationMapping, StateMigrationPolicy as Policy};
    use mech_engine::resident::CapturedValueInput;
    let decode = |a: &mech_engine::ProgramArtifact| {
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(a).unwrap();
        mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap()
    };
    let graph = compile_activation(source);
    let changed = compile_activation(edit);
    for (graph, changed) in [(decode(&graph), decode(&changed)), (graph, changed)] {
        let mut catalog = FunctionCatalogBuilder::new();
        mech_engine::install_intrinsic_resident(&mut catalog).unwrap();
        let catalog = catalog.build().unwrap();
        let mut engine = activate(
            ReactiveInstanceId::new(0xC07, 0),
            &graph,
            &catalog,
            &ActivationFacts::for_resource_values(),
        )
        .unwrap();
        let state = |artifact: &mech_engine::ProgramArtifact| {
            let mut states = artifact
                .slots()
                .iter()
                .filter(|s| s.role == mech_engine::SlotRole::State);
            let id = states.next().unwrap().slot;
            assert!(states.next().is_none());
            id
        };
        let mapping = [StateMigrationMapping {
            source: state(&graph),
            target: state(&changed),
        }];
        let send = |engine: &mut mech_engine::resident::ReactiveInstance, port: Option<usize>| {
            let inputs = &engine.plan.inputs;
            assert!((2..=3).contains(&inputs.len()));
            let active = if engine.plan.program_revision == graph.revision() {
                &graph
            } else {
                &changed
            };
            let path_of = |input: &mech_engine::resident::ActivatedInput| {
                let mech_engine::resident::ActivatedInputSource::Observation {
                    requirement, ..
                } = input.source
                else {
                    panic!("expected resource observation")
                };
                let Some(mech_core::ApplicationRequirement::Resource(req)) =
                    active.requirements().get(requirement)
                else {
                    panic!("expected resource requirement")
                };
                req.path.as_str()
            };
            let ports = paths.map(|path| {
                inputs
                    .iter()
                    .find(|p| path_of(p) == path)
                    .unwrap_or_else(|| panic!("missing observed path {path}"))
                    .artifact_slot
            });
            let values = inputs
                .iter()
                .map(|p| {
                    let n = if path_of(p) == paths[0] {
                        100.
                    } else if path_of(p) == paths[1] {
                        2.
                    } else {
                        4.
                    };
                    ValueDraft {
                        schema: p.schema,
                        shape_values: Box::new([]),
                        data: mech_core::ValueDataDraft::F64(F64Bits::from_f64(n)),
                    }
                    .finalize(&engine.plan.snapshot_validation_context())
                    .unwrap()
                })
                .collect::<Vec<_>>();
            let captures = values
                .iter()
                .zip(inputs)
                .map(|(value, p)| CapturedValueInput {
                    slot: p.slot,
                    value,
                })
                .collect::<Vec<_>>();
            if let Some(i) = port {
                engine
                    .prepare_turn_values_with_activation_triggers(&captures, &ports[i..=i])
                    .unwrap()
                    .publish()
                    .unwrap();
            } else {
                engine
                    .prepare_initial_turn_values(&captures)
                    .unwrap()
                    .publish()
                    .unwrap();
            }
        };
        send(&mut engine, None);
        send(&mut engine, Some(0));
        assert_eq!(engine.take_activation_counts().0, 0);
        let prior = engine.published_state_hash();
        assert!(
            engine
                .reactivate_with_state_map(
                    &changed,
                    &catalog,
                    &ActivationFacts::for_resource_values(),
                    Policy::PreserveCompatibleRejectIncompatible,
                    &mapping
                )
                .is_err(),
            "strict migration accepted an incompatible observation in {edit}"
        );
        assert_eq!(engine.published_state_hash(), prior);
        engine
            .reactivate_with_state_map(
                &changed,
                &catalog,
                &ActivationFacts::for_resource_values(),
                Policy::PreserveCompatibleResetIncompatible,
                &mapping,
            )
            .unwrap();
        send(&mut engine, Some(1));
        assert_eq!(
            engine.take_activation_counts().0,
            0,
            "unexpected early firing: {edit}"
        );
        send(&mut engine, Some(0));
        assert_eq!(engine.take_activation_counts().0, 1, "missed pair {edit}");
    }
}

#[test]
fn activation_trigger_followup_checked_backreference() {
    let source = r#"@feed := sensor://flight/events{:read(gps<m>), :read(imu<cm>)}
gps := @feed/gps
imu := @feed/imu
~hit<u64> := 0
~> gps || imu
  | :both((x,x)) => { hit = 1u64 }
  | * => { hit = 0u64 }
hit"#;
    let invalid = source.replace("imu<cm>", "imu<m/s^2>");
    let error = mech_engine::draft16::Module::compile("main", &invalid, &[])
        .err()
        .expect("a length and an acceleration cannot be compared");
    assert!(
        error.contains("dimension") || error.contains("unit"),
        "{error}"
    );
    compile_activation(source);
    compile_activation(&source.replace(":both((x,x)) =>", ":both((x,x)), x == x =>"));
}

#[test]
fn activation_trigger_followup_constant_and_step_are_independent() {
    compile_activation(
        "fixed<u64> := 7\n~count<u64> := 0\n~steps<u64> := 0\n~> fixed { count += 1u64 }\n~> tick { steps += 1u64 }\nanswer := count * 10u64 + steps\nanswer",
    );
}

#[test]
fn activation_trigger_followup_selected_block() {
    let source = include_str!("fixtures/activation/split-state.mec");
    compile_activation(source);
    compile_activation(&source.replace(
        "left = x\n      right = y",
        "sum := x + y\n      left = sum\n      right += y",
    ));
}

#[test]
fn activation_trigger_review_fixed_row_projections_retain_units() {
    let source = "@feed := sensor://flight/events{:read(gps<[m]:1,3>), :read(imu<[m/s^2]:1,3>)}\ngps := @feed/gps\nimu := @feed/imu\n~total<m> := 0\n~> gps || imu\n  | :gps([x | rest]) => { total = x + rest[1u64] }\n  | * => { total = 0 }\ntotal";
    compile_activation(source);
    for pattern in [":imu([x | rest])", ":both(([x | rest],[x | *]))"] {
        let invalid = source.replace(":gps([x | rest])", pattern);
        let error = mech_engine::draft16::Module::compile("main", &invalid, &[])
            .err()
            .expect("unit mismatch");
        assert!(
            error.contains("dimension") || error.contains("unit"),
            "{pattern}: {error}"
        );
    }
}

#[test]
fn activation_trigger_migration_checks_each_pending_identity() {
    let original = "@feed := sensor://flight/events{:read(a<f64>), :read(b<f64>)}\na := @feed/a\nb := @feed/b\n~total<f64> := 0\n~> a, b\n  | * => { total = 1.0 }\ntotal";
    for (reason, edit) in [
        ("order", original.replace("a, b\n", "b, a\n")),
        (
            "producer",
            original
                .replace("a := @feed/a", "new-a := @feed/a")
                .replace("~> a,", "~> new-a,"),
        ),
        (
            "schema",
            original.replace("~> a,", "flag := a > 0.0\n~> flag,"),
        ),
        (
            "shape",
            original.replace("~> a,", "pair := [a a]\n~> pair,"),
        ),
    ] {
        eprintln!("retained slot change {reason}");
        incompatible_pending_payload(["a", "b"], original, &edit);
    }
    let row = original.replace("~> a,", "pair := [a a]\n~> pair,");
    incompatible_pending_payload(["a", "b"], &row, &row.replace("[a a]", "[a a a]"));
    let choice = original
        .replace(":read(b<f64>)", ":read(b<f64>), :read(other<f64>)")
        .replace("~> a, b", "other := @feed/other\n~> (a || other), b");
    for edit in [
        choice.replace("(a || other), b", "a, (other || b)"),
        choice.replace("(a || other)", "(other || a)"),
    ] {
        incompatible_pending_payload(["a", "b"], &choice, &edit);
    }
}
