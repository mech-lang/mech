//! Production execution and ordinary portable artifacts share a coordinator.
#![cfg(all(
    feature = "full_compiler",
    feature = "resident-routing-source",
    not(feature = "no_std")
))]

#[path = "../../core/tests/support/allocation_probe.rs"]
mod allocation_probe;
#[global_allocator]
static ALLOCATOR: allocation_probe::ProbeAllocator = allocation_probe::ProbeAllocator;

use parity::review_composition::cpu as each_recovery_executor;

#[path = "support/decision_recovery.rs"]
mod decision_recovery;

#[path = "support/queue.rs"]
mod queue;

#[path = "support/clock_scene.rs"]
mod clock_scene;

#[path = "support/context_views.rs"]
mod context_views;

#[test]
fn closed_relay_uses_the_resident_coordinator_and_rechecks_grants_after_decode() {
    use mech_core::MResult;
    use mech_runtime::{
        BasicCapability, CapabilityId, InMemorySourceResolver, ResidentDurabilityPolicy::Retained,
        RuntimeBuilder,
    };
    use std::sync::Arc;
    use std::sync::Mutex;
    #[derive(Clone, Debug, Default)]
    struct Sink(Arc<Mutex<String>>);
    impl mech_terminal::CliBackend for Sink {
        fn env_var(&self, _: &str) -> MResult<Option<String>> {
            Ok(None)
        }
        fn write_stdout(&mut self, text: &str) -> MResult<()> {
            self.0.lock().unwrap().push_str(text);
            Ok(())
        }
        fn write_stderr(&mut self, _: &str) -> MResult<()> {
            panic!("relay has no stderr requirement")
        }
    }
    let builder = |sink: Sink| {
        let resolver = InMemorySourceResolver::new().with_string(
            "./relay.mec",
            include_str!("../../../examples/draft16/relay.mec"),
        );
        RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .source_resolver(resolver)
            .resource_provider(Box::new(mech_terminal::CliResourceProvider::new(sink)))
    };
    let build = |grant: bool| {
        let sink = Sink::default();
        let mut runtime = builder(sink.clone()).build().unwrap();
        if grant {
            let subject = runtime.runtime_context().unwrap().subject().to_owned();
            runtime
                .grant_capability(Arc::new(BasicCapability::from_keys(
                    CapabilityId(1),
                    subject,
                    "cli://cli/stdout/line",
                    ["write"],
                )))
                .unwrap();
        }
        (runtime, sink)
    };
    let (mut source, original) = build(true);
    let client = include_str!("../../../examples/draft16/client.mec");
    source.load_source_program(client, Retained).unwrap();
    let mut compiler = builder(Sink::default()).build_compiler().unwrap();
    let product = compiler.compile_source_artifact(client).unwrap();
    let revision = product.artifact().revision();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    let (mut denied, empty) = build(false);
    assert!(denied.load_bytecode_program(&bytes, Retained).is_err());
    assert!(empty.0.lock().unwrap().is_empty());
    let (mut decoded, replay) = build(true);
    decoded.load_bytecode_program(&bytes, Retained).unwrap();
    for (mut runtime, sink) in [(source, original), (decoded, replay)] {
        assert_eq!(&*sink.0.lock().unwrap(), "hello\naudit\nx\n");
        let evidence = runtime.drain_resident_evidence().unwrap();
        assert_eq!(evidence.receipts.len(), 1);
        let body = &evidence.receipts[0].1.body;
        assert_eq!(body.program_revision, revision);
        assert_eq!(body.effect_count, 3);
    }
}

#[test]
fn scalar_call_and_store_boundaries_are_selected_before_encoding() {
    use mech_core::ValueData;
    use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};
    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    let mut compiler = builder().build_compiler().unwrap();
    for (source, reason) in [
        ("x := 1.0 / 0.0", "nonzero divisor"),
        ("x := 0.0 / 0.0", "nonzero divisor"),
        ("take(x<f64>) => <f64> := x.\nv := take(5u64)", "losslessly"),
        (
            "take(x<f64>) => <f64> := x.\nn<u64> := 5\nv := take(n)",
            "losslessly",
        ),
        (
            "take(x<f32>) => <f32> := x.\nn<f64> := 0.0\nv := take(n)",
            "losslessly",
        ),
    ] {
        let err = compiler
            .compile_source_artifact(source)
            .err()
            .unwrap_or_else(|| panic!("accepted {source}"));
        assert!(err.display_message().contains(reason), "{source}: {err:?}");
    }
    for (source, expected) in [
        ("plain := 1 / 2", 0.5),
        ("tag<u8> := 1\nplain := 1 / 2", 0.5),
        ("take(x<f64>) => <f64> := x.\nr := take(5u32)", 5.0),
        (
            "take(x<f64>) => <f64> := x.\nn<u64> := 9007199254740993\nrounded<f64> := n\nr := take(rounded)",
            9007199254740992.0,
        ),
        (
            "h(x<u64>) => <f64> := x.\ntake(x<f64>) => <f64> := x.\nr := take(h(9007199254740993u64))",
            9007199254740992.0,
        ),
    ] {
        let product = compiler.compile_source_artifact(source).unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decoded in [false, true] {
            let mut runtime = builder().build().unwrap();
            let loaded = if decoded {
                runtime.load_bytecode_program(&bytes, Retained)
            } else {
                runtime.load_source_program(source, Retained)
            }
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
            assert_eq!(
                loaded.info.program_revision,
                Some(product.artifact().revision())
            );
            let value = loaded.initial_value.value();
            assert!(
                matches!(value.data(),ValueData::F64(x) if x.to_f64()==expected),
                "{source}: {value:?}"
            );
        }
    }
}

#[test]
fn rectangular_quantity_addition_decodes_as_one_ordinary_matrix_operation() {
    use mech_core::{ValueData, snapshot::SequenceView};
    use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};
    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    let mut compiler = builder().build_compiler().unwrap();
    let mut operation = None;
    for element in ["f64", "m_f64"] {
        let source = include_str!("../../../examples/draft16/matrix.mec").replace("m_f64", element);
        let product = compiler.compile_source_artifact(&source).unwrap();
        let artifact = product.artifact();
        assert_eq!(artifact.nodes().len(), 1);
        let node = artifact.nodes()[0].as_operation().unwrap();
        assert_eq!(
            &*operation.get_or_insert(node.operation.clone()),
            node.operation
        );
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
        for decoded in [false, true] {
            let mut runtime = builder().build().unwrap();
            let loaded = if decoded {
                runtime.load_bytecode_program(&bytes, Retained)
            } else {
                runtime.load_source_program(&source, Retained)
            }
            .unwrap();
            assert_eq!(loaded.info.program_revision, Some(artifact.revision()));
            let ValueData::Matrix(matrix) = loaded.initial_value.value().data() else {
                panic!("missing matrix result for {element}")
            };
            let values: Vec<_> = match matrix.elements() {
                SequenceView::F64(cells) => cells.iter().map(|n| n.to_f64()).collect(),
                SequenceView::Values(cells) => cells
                    .iter()
                    .map(|cell| match cell {
                        ValueData::F64(n) => n.to_f64(),
                        other => panic!("wrong matrix element {other:?}"),
                    })
                    .collect(),
                other => panic!("wrong storage for {element}: {other:?}"),
            };
            assert_eq!(values, [11., 22., 33., 44., 55., 66.]);
        }
    }
}

#[test]
fn float_overflow_is_checked_in_arithmetic_and_compound_stores() {
    use mech_core::ValueData;
    use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};
    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    let mut compiler = builder().build_compiler().unwrap();
    for source in [
        "x := 1.0e309",
        "+> math\nx := math/sqrt(-1.0)",
        "x := matrix/dot([1.0e308 1.0], [2.0 1.0])",
        "a<[f32]:1,2> := [3.0e38 3.0e38]\nb<[f32]:1,2> := [1.0 1.0]\nx := matrix/dot(a, b)",
        "x := 1.0e308 * 2.0",
        "x := [1.0 1.0e308] * 2.0",
        "x := math/mul(1.0e308, 2.0)",
        "x := 1.0e308 + 1.0e308",
        "x := (1.0e308 * 0.5) * 4.0",
        "x := 1.0e308 / 0.25",
        "a<f32> := 3.0e38\nb<f32> := 2.0\nx := a * b",
    ] {
        let error = compiler
            .compile_source_artifact(source)
            .err()
            .unwrap_or_else(|| panic!("accepted {source}"));
        assert!(
            error.display_message().contains("non-finite"),
            "{source}: {error:?}"
        );
    }
    for update in ["x *= 2.0", "x += x", "x = x * 2.0", "x /= 0.5"] {
        let source = format!("~x<f64> := 5.0e307\n~> tick {{ {update} }}\nx\n");
        let product = compiler
            .compile_source_artifact(&source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decoded in [false, true] {
            let mut runtime = builder().build().unwrap();
            if decoded {
                runtime.load_bytecode_program(&bytes, Retained).unwrap();
            } else {
                runtime
                    .load_interactive_source_program(&source, Retained)
                    .unwrap();
            }
            runtime.step_active_program().unwrap();
            for _ in 0..2 {
                assert!(
                    runtime.step_active_program().is_err(),
                    "{source} decoded={decoded}"
                );
                let x = runtime.program_output_value().unwrap().unwrap();
                assert!(
                    matches!(x.value().data(), ValueData::F64(n) if n.to_f64() == 1.0e308),
                    "{source}: {x:?}"
                );
            }
        }
    }
}

#[test]
fn selected_compound_overflow_preserves_every_cell() {
    use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};
    use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};
    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    let mut compiler = builder().build_compiler().unwrap();
    let source = "~x<[f64]:1,2> := [5.0e307 1.0]\n~> tick { x[1] *= 2.0 }\nx\n";
    let product = compiler.compile_source_artifact(source).unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    for decoded in [false, true] {
        let mut runtime = builder().build().unwrap();
        if decoded {
            runtime.load_bytecode_program(&bytes, Retained).unwrap();
        } else {
            runtime.load_source_program(source, Retained).unwrap();
        }
        runtime.step_active_program().unwrap();
        assert!(runtime.step_active_program().is_err());
        let value = runtime.program_output_value().unwrap().unwrap();
        let expected = Data::Matrix(
            [1.0e308, 1.0]
                .into_iter()
                .map(|x| Data::F64(F64Bits::from_f64(x)))
                .collect(),
        );
        assert_eq!(value.value().canonical_data_draft().unwrap(), expected);
    }
}

#[test]
fn floating_catalog_results_fail_before_publication_even_outside_basic_arithmetic() {
    use mech_core::ValueData;
    use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};
    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    let mut compiler = builder().build_compiler().unwrap();
    for (init, expression, first) in [
        ("4.0", "math/sqrt(x) - 3.0", -1.0),
        ("5.0e307", "matrix/dot([x 0.0], [2.0 1.0])", 1.0e308),
        ("5.0e307", "[x 0.0] · [2.0 1.0]", 1.0e308),
    ] {
        let source = format!("+> math\n~x<f64> := {init}\n~> tick {{ x = {expression} }}\nx\n");
        let product = compiler
            .compile_source_artifact(&source)
            .unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        for decoded in [false, true] {
            let mut runtime = builder().build().unwrap();
            if decoded {
                runtime.load_bytecode_program(&bytes, Retained).unwrap();
            } else {
                runtime
                    .load_interactive_source_program(&source, Retained)
                    .unwrap();
            }
            runtime.step_active_program().unwrap();
            for _ in 0..2 {
                assert!(
                    runtime.step_active_program().is_err(),
                    "{source} decoded={decoded}"
                );
                let prior = runtime.program_output_value().unwrap().unwrap();
                assert!(matches!(prior.value().data(), ValueData::F64(n) if n.to_f64() == first));
            }
        }
    }
}

#[test]
fn shared_expressions_have_one_meaning_in_source_compiled_and_decoded_programs() {
    use mech_engine::draft16::Optimizations;
    use mech_runtime::{ResidentDurabilityPolicy::Retained, RuntimeBuilder};

    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    use mech_core::ValueDataDraft::{Bool, F64, Matrix};
    let real = |x| F64(mech_core::snapshot::F64Bits::from_f64(x));
    for (source, expected) in [
        ("plain := 1 / 2", real(0.5)),
        ("n<u32> := 5\nn / 2", mech_core::ValueDataDraft::U32(2)),
        ("unit<m> := 1\nn<u32> := 5\nn / 2", mech_core::ValueDataDraft::U32(2)),
        ("+> sequence\nunit<m> := 1\nplain := 1 / 2", real(0.5)),
        ("tag<u8> := 1\nplain := 1 / 2", real(0.5)),
        ("same := \"a\" == \"a\"", Bool(true)),
        (
            "values := [8 -11 -3]",
            Matrix(Box::new([real(8.), real(-11.), real(-3.)])),
        ),
        ("values := [8 - 11 - 3]", Matrix(Box::new([real(-6.)]))),
    ] {
        for options in [Optimizations::NONE, Optimizations::ALL] {
            let mut compiler = builder()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let product = compiler.compile_source_artifact(source).unwrap();
            let bytes =
                mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
            for route in ["source", "compiled", "decoded"] {
                let mut instance = builder().build().unwrap();
                instance.set_graph_optimizations(options);
                let loaded = match route {
                    "source" => instance.load_source_program(source, Retained),
                    "compiled" => {
                        instance.load_compiled_program(product.artifact().clone(), Retained)
                    }
                    _ => instance.load_bytecode_program(&bytes, Retained),
                }
                .unwrap_or_else(|error| panic!("{source}, {route}: {error:?}"));
                assert_eq!(
                    loaded.info.program_revision,
                    Some(product.artifact().revision())
                );
                let actual = loaded.initial_value;
                if let Matrix(cells) = &expected {
                    let v = actual.value();
                    let schemas = v.schemas().unwrap();
                    let mech_core::SchemaBody::Matrix { dimensions, .. } =
                        schemas.get(v.schema()).unwrap().body()
                    else { panic!("lost matrix axes for {source}") };
                    let axes: Vec<_> = dimensions.iter()
                        .map(|d| v.shape().resolve_dimension(d).unwrap())
                        .collect();
                    assert_eq!(axes, [1, cells.len() as u64], "{source}, {route}");
                }
                assert_eq!(
                    actual.value().canonical_data_draft().unwrap(),
                    expected,
                    "{source}, {route}"
                );
            }
        }
    }
}

#[path = "support/typed_physics.rs"]
mod typed_physics;

#[path = "support/draft16_parity.rs"]
mod parity;

#[test]
fn typed_physics_matches_the_pairwise_orbit_and_matrix_ekf_controls() {
    use mech_engine::{
        draft16::Optimizations,
        resident::{GraphNumericBackend, ResidentBackend},
    };
    for (opt, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let backend =
            GraphNumericBackend::new(Some(Box::new(ResidentBackend::default())), opt, opt);
        typed_physics::checked_root(&backend, options);
        typed_physics::ekf(&backend, options);
        typed_physics::trace::run(&backend, options, 4);
        typed_physics::n_body(&backend, options);
    }
}

#[test]
fn quantities_use_the_resident_graph_in_both_modes() {
    use mech_engine::{
        draft16::Optimizations,
        resident::{GraphNumericBackend, ResidentBackend},
    };
    for opt in [false, true] {
        let executor =
            GraphNumericBackend::new(Some(Box::new(ResidentBackend::default())), opt, opt);
        parity::quantities(
            &executor,
            if opt {
                Optimizations::ALL
            } else {
                Optimizations::NONE
            },
        );
    }
}

#[test]
fn live_callbacks_use_retained_control_and_keep_prior_state_on_failure() {
    use mech_engine::{
        draft16::Optimizations,
        resident::{GraphNumericBackend, ResidentBackend},
    };
    for opt in [false, true] {
        let executor =
            GraphNumericBackend::new(Some(Box::new(ResidentBackend::default())), opt, opt);
        parity::callbacks(
            &executor,
            if opt {
                Optimizations::ALL
            } else {
                Optimizations::NONE
            },
        );
    }
}

#[path = "support/writer_parity.rs"]
mod writer_parity;

#[test]
fn linked_writers_keep_bounds_grants_and_order_after_decoding() {
    use mech_engine::{draft16::Optimizations, resident::GraphNumericBackend};
    for (opt, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        writer_parity::writers(&GraphNumericBackend::new(None, opt, opt), options);
    }
}

#[test]
fn checked_callback_expressions_preserve_selection_and_write_prefixes() {
    use mech_engine::{draft16::Optimizations, resident::GraphNumericBackend};
    for (opt, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        writer_parity::checked_writer_expressions(
            &GraphNumericBackend::new(None, opt, opt),
            options,
        );
    }
}

#[test]
fn ordinary_callers_inherit_typed_dependencies_through_reexports() {
    use mech_core::ValueData;
    use mech_engine::draft16::Optimizations;
    use mech_runtime::{
        InMemorySourceResolver, ResidentDurabilityPolicy::Retained, RuntimeBuilder,
    };
    let bare = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    let library = "distance(n<f64>) => <m> := 100<ft>.\n<+ distance\n\
        limit<m> := 2\ncap(x<m>) => <m>\n  ├ * if x > limit => limit\n  └ * => x.\n<+ cap";
    let sources = || {
        bare().source_resolver(
            InMemorySourceResolver::new()
                .with_string("./lengths.mec", library)
                .with_string(
                    "./public.mec",
                    "+> lengths/{distance,cap}\n<+ distance\n<+ cap",
                ),
        )
    };
    for options in [Optimizations::NONE, Optimizations::ALL] {
        for name in ["lengths", "public"] {
            let shadows = "limit<m> := 90\nouter(limit<m>) => <m> := cap(limit).";
            for (source, expected) in [
                (
                    format!("+> {name}/distance\nx := distance(1)"),
                    0x403e7ae147ae147b,
                ),
                (
                    format!("+> {name}/cap\n{shadows}\nx := outer(3<m>)"),
                    2f64.to_bits(),
                ),
                (
                    format!("+> {name}/cap\n{shadows}\nx := outer(1<m>)"),
                    1f64.to_bits(),
                ),
            ] {
                let product = sources()
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(options)
                    .compile_source_artifact(&source)
                    .unwrap();
                let artifact = product.artifact();
                let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
                let k = artifact
                    .slot_unit_key(artifact.outputs()[0].source)
                    .unwrap();
                let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
                assert_eq!(decoded.slot_unit_key(decoded.outputs()[0].source), Some(k));
                for route in 0..3 {
                    let mut rt = if route == 0 { sources() } else { bare() }.build().unwrap();
                    rt.set_graph_optimizations(options);
                    match route {
                        0 => rt.load_source_program(&source, Retained),
                        1 => rt.load_compiled_program(artifact.clone(), Retained),
                        _ => rt.load_bytecode_program(&bytes, Retained),
                    }
                    .unwrap();
                    assert!(
                        matches!(rt.program_output_value().unwrap().unwrap().value().data(),ValueData::F64(n) if n.to_f64().to_bits()==expected),
                        "{source}, route {route}"
                    );
                }
            }
        }
    }
}

#[test]
fn journey_publishes_length_per_time_at_scale_one() {
    use mech_engine::{
        decode_program_artifact_bytecode_v1, draft16::Optimizations,
        encode_program_artifact_bytecode_v1,
    };
    use mech_runtime::RuntimeBuilder;
    use sha2::{Digest, Sha256};

    // Independent wire fixture. Two dimensions (length^1, time^-1),
    // followed by a positive signed numerator and denominator, each 1.
    let mut key = Sha256::new();
    key.update(b"mech-state-unit-v1");
    key.update(2u64.to_le_bytes());
    for (name, exponent) in [("length", 1i32), ("time", -1)] {
        key.update((name.len() as u64).to_le_bytes());
        key.update(name.as_bytes());
        key.update(exponent.to_le_bytes());
    }
    for _ in 0..2 {
        key.update(1u64.to_le_bytes());
        key.update([1]);
    }
    let expected: [u8; 32] = key.finalize().into();
    for source in [
        include_str!("../../../examples/draft16/journey.mec"),
        parity::NAMED_JOURNEY,
    ] {
        for options in [Optimizations::NONE, Optimizations::ALL] {
            let mut compiler = RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_catalog())
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let product = compiler.compile_source_artifact(source).unwrap();
            let artifact = product.artifact();
            let bytes = encode_program_artifact_bytecode_v1(artifact).unwrap();
            let decoded = decode_program_artifact_bytecode_v1(&bytes).unwrap();
            for graph in [artifact, &decoded] {
                let speed = graph.outputs()[0].source;
                assert_eq!(graph.slot_unit_key(speed), Some(expected));
            }
        }
    }
}

#[test]
fn named_orbit_gather_publishes_the_index_axes_and_au_scale() {
    use mech_core::{SchemaBody, ValueDataDraft, snapshot::F64Bits};
    use mech_engine::{
        decode_program_artifact_bytecode_v1,
        draft16::Optimizations,
        encode_program_artifact_bytecode_v1,
        resident::{GraphNumericBackend, ResidentBackend},
    };
    use mech_runtime::RuntimeBuilder;
    use sha2::{Digest, Sha256};

    // Independent unit identity for length^1 with scale 149597870700/1.
    let mut hash = Sha256::new();
    hash.update(b"mech-state-unit-v1");
    hash.update(1u64.to_le_bytes());
    hash.update(6u64.to_le_bytes());
    hash.update(b"length");
    hash.update(1i32.to_le_bytes());
    hash.update(5u64.to_le_bytes());
    hash.update(&149_597_870_700u64.to_le_bytes()[..5]);
    hash.update(1u64.to_le_bytes());
    hash.update([1]);
    let expected_key: [u8; 32] = hash.finalize().into();
    // Publish the gathered local in isolation. Consecutive input values
    // distinguish shape preservation from a broadcast or a reordered pair.
    let source = r#"+> combinatorics
<au> ::= 149597870700<m>
x<[au]:1,10> := [1 2 3 4 5 6 7 8 9 10]
ids<[u64]:1,10> := 1..=10
pairs := combinatorics/n-choose-k(ids, 2u64)
left := pairs[1,:]
xl := x[left]"#;
    let expected = ValueDataDraft::Matrix(
        (1..10)
            .flat_map(|i| {
                (i + 1..=10).map(move |_| ValueDataDraft::F64(F64Bits::from_f64(f64::from(i))))
            })
            .collect(),
    );
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let product = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(source)
            .unwrap();
        let graph = product.artifact();
        let bytes = encode_program_artifact_bytecode_v1(graph).unwrap();
        let decoded = decode_program_artifact_bytecode_v1(&bytes).unwrap();
        for artifact in [graph, &decoded] {
            assert_eq!(
                artifact.slot_unit_key(artifact.outputs()[0].source),
                Some(expected_key)
            );
        }
        let executor = GraphNumericBackend::new(
            Some(Box::new(ResidentBackend::default())),
            opt.lanes,
            opt.lanes,
        );
        parity::on_routes(&executor, opt, source, |rt| {
            let output = rt.program_output_value().unwrap().unwrap();
            let v = output.value();
            let schemas = v.schemas().unwrap();
            let SchemaBody::Matrix { dimensions, .. } = schemas.get(v.schema()).unwrap().body()
            else {
                panic!("gather must produce a matrix")
            };
            let axes: Vec<_> = dimensions
                .iter()
                .map(|d| v.shape().resolve_dimension(d).unwrap())
                .collect();
            assert_eq!(axes, [1, 45]);
            assert_eq!(v.canonical_data_draft().unwrap(), expected);
        });
    }
}

/// A combined activation is checked before physical edge selection. Fresh
/// witnesses at two distinct occurrences must stay distinct even when a
/// combined handler repeats the same declarations.
#[test]
fn checked_packet_collections_use_ordinary_graph_operations() {
    use mech_engine::{
        CanonicalSourceFrontend,
        draft16::{Module, Optimizations, Program},
    };
    let source = include_str!("../../../examples/draft16/gps-imu.mec");
    let relay = Module::compile(
        "relay",
        include_str!("../../../examples/draft16/relay.mec"),
        &[],
    )
    .unwrap();
    let mut program = Program::default();
    let main = Module::compile("main", source, &[relay.interface().clone()]).unwrap();
    program.link(relay).unwrap();
    program.link(main).unwrap();
    let doc = mech_syntax::draft16::parse_document(source).unwrap();
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        CanonicalSourceFrontend::default()
            .compile_resolved_sources(
                &[(0, "main", doc.clone())],
                1,
                &program,
                mech_stdlib::source_catalog(),
                opt,
            )
            .unwrap();
    }
}

/// §12.3. A dimension belongs to the interface, not to each numeric lane.
/// Keep a live left operand so constant folding cannot discharge the addition.
#[test]
fn same_scale_columns_erase_units_at_the_arithmetic_boundary() {
    use mech_core::{DimensionExpr::Constant, FloatWidth, ResolvedOperationContract, SchemaBody};
    use mech_engine::{
        decode_program_artifact_bytecode_v1, draft16::Optimizations,
        encode_program_artifact_bytecode_v1,
    };
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let physical = |kind: &str| {
            let mut compiler = mech_runtime::RuntimeBuilder::new()
                .function_catalog(mech_stdlib::source_catalog())
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let source = format!(
                "~a<[{kind}]:3,1> := [1;2;3]\nb<[{kind}]:3,1> := [4;5;6]\nout<[{kind}]:3,1> := a + b\nout"
            );
            let product = compiler.compile_source_artifact(&source).unwrap();
            let bytes = encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
            let decoded = decode_program_artifact_bytecode_v1(&bytes).unwrap();
            assert_eq!(product.artifact().contracts(), decoded.contracts());
            assert_eq!(product.artifact().nodes(), decoded.nodes());
            assert_eq!(product.artifact().bindings(), decoded.bindings());
            let mut result = None;
            for graph in [product.artifact(), &decoded] {
                let output = graph.outputs()[0].source;
                let schema = graph
                    .schemas()
                    .get(graph.slots()[output.get() as usize].schema)
                    .unwrap()
                    .clone();
                let ops = graph
                    .operation_references()
                    .into_iter()
                    .map(|r| r.canonical_name())
                    .collect::<Vec<_>>();
                assert_eq!(ops, ["core/assign", "core/require-finite", "math/add"]);
                let expected = SchemaBody::Matrix {
                    element: Box::new(SchemaBody::FloatingPoint(FloatWidth::W64)),
                    dimensions: Box::new([Constant(3), Constant(1)]),
                };
                assert_eq!(schema.body(), &expected);
                let mut kernel = Vec::new();
                for node in graph.nodes() {
                    let op = node.as_operation().expect("ordinary column operation");
                    let name = op.operation.canonical_name();
                    if name == "core/assign" {
                        continue;
                    }
                    let ResolvedOperationContract::Declared(contract) =
                        graph.contracts().get(op.contract).unwrap()
                    else {
                        panic!("expected declared ports for {name}");
                    };
                    assert_eq!(
                        contract.inputs.len(),
                        if name == "math/add" { 2 } else { 1 }
                    );
                    assert_eq!(contract.outputs.len(), 1);
                    for id in contract
                        .inputs
                        .iter()
                        .map(|p| p.schema)
                        .chain(contract.outputs.iter().map(|p| p.schema))
                    {
                        let port = graph.schemas().get(id).unwrap();
                        assert_eq!(port.body(), &expected, "{name}");
                        assert!(port.dimension_parameters().is_empty());
                    }
                    kernel.push(name);
                }
                assert_eq!(kernel, ["math/add", "core/require-finite"]);
                let shape = (schema, kernel);
                if let Some(ref prior) = result {
                    assert_eq!(prior, &shape);
                }
                result = Some(shape);
            }
            result.unwrap()
        };
        assert_eq!(physical("f64"), physical("m"));
    }
}
