use super::*;
use crate::{
    BasicCapability, BasicConstraints, CapabilityId, InMemorySourceResolver,
    ResidentDurabilityPolicy::Volatile, RuntimeBuilder, RuntimeResourceProvider,
    RuntimeResourceReadRequest,
};
use mech_core::{OperationContractDeclaration, ValueCell, ValueData};
use std::sync::{
    Arc,
    atomic::{AtomicU64, AtomicUsize, Ordering::SeqCst},
};

fn value(runtime: &MechRuntime, name: &str) -> f64 {
    let snapshot = runtime.root_symbol_value(name).unwrap();
    let ValueData::F64(x) = snapshot.value().data() else {
        panic!("expected f64")
    };
    x.to_f64()
}

#[test]
fn reference_backends_share_diagnostics_and_rounded_outputs() {
    for choice in [None, Some(true), Some(false)] {
        let mut runtime = RuntimeBuilder::new().build().unwrap();
        runtime.enable_draft16_reference();
        if let Some(opt) = choice {
            runtime.configure_platform(None, opt);
        }
        for source in [
            "ab_cd := 1",
            "x := 1.0 / 0.0",
            "wide<u64> := 5\ny := wide + 1.0<f64>",
            "<bad> := <no-writes(string)>",
        ] {
            assert!(
                runtime.load_source_program(source, Volatile).is_err(),
                "{source}"
            );
            assert!(runtime.platform_stats().is_none());
        }
        let source = "~a<m_f64> := 0.5\nb<ft_f64> := 1\ny<cm_f64> := a + b";
        let outcome = runtime.load_source_program(source, Volatile).unwrap();
        let (backend, stats) = runtime.platform_stats().unwrap();
        assert_eq!(
            backend,
            if choice.is_none() {
                "resident"
            } else {
                "interpreter"
            }
        );
        assert_eq!(stats.folded_initializers > 0, choice != Some(false));
        assert_eq!(stats.dispatched_lanes, usize::from(choice.is_none()));
        assert_eq!(value(&runtime, "y").to_bits(), 0x40541eb851eb851f);
        assert_eq!(
            runtime.program_output_value().unwrap(),
            Some(outcome.initial_value)
        );
        assert!(runtime.load_source_program(source, Volatile).is_err());
        runtime.unload_active_program().unwrap();
        assert!(runtime.platform_state().is_none());
    }
}

#[test]
fn independent_modules_go_through_the_runtime_resolver_and_checked_interface() {
    let relay = include_str!("../../../../../../examples/draft16/relay.mec");
    let mut runtime = RuntimeBuilder::new()
        .source_resolver(InMemorySourceResolver::new().with_string("./relay.mec", relay))
        .build()
        .unwrap();
    runtime.enable_draft16_reference();
    let header = "+> relay/{<writer>, <limited>, <quiet>, log}\n";
    let error = runtime
        .load_source_program(&format!("{header}bad<quiet> := log"), Volatile)
        .unwrap_err();
    assert!(format!("{error:?}").contains("limit"), "{error:?}");
    runtime
        .load_source_program(
            &format!("{header}one<limited> := log\nbroad<writer> := one"),
            Volatile,
        )
        .unwrap();
    assert!(runtime.platform_state().unwrap().get("one").is_some());
}

#[derive(Debug, Clone, Default)]
struct Sensor {
    planned: Arc<AtomicUsize>,
    reads: Arc<AtomicUsize>,
    bits: Arc<AtomicU64>,
}
impl RuntimeResourceProvider for Sensor {
    fn scheme(&self) -> &str {
        "sensor"
    }
    fn base_uris(&self) -> Vec<String> {
        vec!["sensor://a/frame".into()]
    }
    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(crate::resource_observation_contract())
    }
    fn observation_requires_input_driver(&self, _: &RuntimeResourceReadRequest) -> bool {
        false
    }
    fn plan_read(&self, _: RuntimeResourceReadRequest) -> MResult<mech_core::Value> {
        self.planned.fetch_add(1, SeqCst);
        ValueCell::from_exact(1.0f64)?.snapshot()
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<mech_core::Value> {
        self.reads.fetch_add(1, SeqCst);
        ValueCell::from_exact(f64::from_bits(self.bits.load(SeqCst)))?.snapshot()
    }
}

fn sensor_runtime(uses: Option<u64>) -> (MechRuntime, Sensor) {
    let mut runtime = RuntimeBuilder::new().build().unwrap();
    runtime.enable_draft16_reference();
    let sensor = Sensor::default();
    runtime
        .register_resource_provider(Box::new(sensor.clone()))
        .unwrap();
    let subject = runtime.runtime_context().unwrap().subject;
    let capability =
        BasicCapability::from_keys(CapabilityId(410), subject, "sensor://a/frame/n", ["read"])
            .with_constraints(BasicConstraints {
                max_uses: uses,
                ..Default::default()
            });
    runtime.grant_capability(Arc::new(capability)).unwrap();
    (runtime, sensor)
}
const TURN: &str = r#"
@src := sensor://a/frame{:read(n<f64>)}
~total<f64> := 5
~> tick {
  total = total + @src/n
  total = total / @src/n
}
"#;
#[test]
fn lazy_samples_rollback_retry_and_admission() {
    let (mut limited, sensor) = sensor_runtime(Some(5));
    assert!(limited.load_source_program(TURN, Volatile).is_err());
    assert_eq!(sensor.planned.load(SeqCst), 0);
    assert_eq!(sensor.reads.load(SeqCst), 0);

    for opt in [false, true] {
        let (mut runtime, sensor) = sensor_runtime(None);
        runtime.configure_platform(
            Some(Box::new(mech_engine::resident::ResidentBackend::default())),
            opt,
        );
        runtime.load_source_program(TURN, Volatile).unwrap();
        assert_eq!(sensor.planned.load(SeqCst), 1);
        assert_eq!(sensor.reads.load(SeqCst), 0);
        for (i, (sample, expected, success)) in [
            (0.0f64, 5., false),
            (2., 3.5, true),
            (-0.0, 3.5, false),
            (1., 4.5, true),
        ]
        .into_iter()
        .enumerate()
        {
            sensor.bits.store(sample.to_bits(), SeqCst);
            assert_eq!(runtime.step_active_program().is_ok(), success);
            assert_eq!(sensor.reads.load(SeqCst), i + 1);
            assert_eq!(value(&runtime, "total"), expected);
            assert_eq!(
                runtime.program_output_value().unwrap(),
                Some(runtime.root_symbol_value("total").unwrap())
            );
        }
        assert_eq!(runtime.program_execution_info().resident_rejected_turns, 2);
        assert_eq!(runtime.program_execution_info().resident_accepted_turns, 3);
    }
}

fn retained(source: &str) -> crate::SourceDocument {
    crate::SourceDocument::parse_resolved(
        "memory:example.mec",
        mech_syntax::document::Revision(29),
        source,
        Default::default(),
    )
    .unwrap()
}

#[test]
fn one_retained_revision_feeds_compiler_interactive_and_production_loaders() {
    let source = "a<m_f64> := 0.5\nb<ft_f64> := 1\ny<cm_f64> := a + b";
    let doc = retained(source);
    assert!(doc.is_strictly_clean());
    let compiler = RuntimeBuilder::new()
        .build_compiler()
        .unwrap()
        .with_draft16_reference();
    for optimized in [true, false] {
        for route in 0..5 {
            let mut runtime = RuntimeBuilder::new().build().unwrap();
            runtime.enable_draft16_reference();
            runtime.configure_platform(None, optimized);
            match route {
                0 => runtime.load_document_program(&doc, Volatile),
                1 => runtime.load_interactive_document_program(&doc, Volatile),
                2 => runtime.load_source_program(source, Volatile),
                3 => runtime.load_interactive_source_program(source, Volatile),
                _ => runtime
                    .load_executable(compiler.compile_executable(&doc, false).unwrap(), Volatile),
            }
            .unwrap();
            assert_eq!(value(&runtime, "y").to_bits(), 0x40541eb851eb851f);
        }
    }
    for invalid in ["<bad> := <no-writes(string)>", "x<u8> := 1\ny<"] {
        let doc = retained(invalid);
        assert!(
            compiler.compile_executable(&doc, false).is_err(),
            "{invalid}"
        );
        let mut runtime = RuntimeBuilder::new().build().unwrap();
        runtime.enable_draft16_reference();
        assert!(runtime.load_document_program(&doc, Volatile).is_err());
        assert!(runtime.load_source_program(invalid, Volatile).is_err());
        assert!(runtime.platform_state().is_none());
    }
}

#[test]
fn executable_rechecks_its_activating_hosts_grants() {
    let compiler = RuntimeBuilder::new()
        .build_compiler()
        .unwrap()
        .with_draft16_reference();
    let doc = retained(TURN);
    let mut denied = RuntimeBuilder::new().build().unwrap();
    assert!(
        denied
            .load_executable(compiler.compile_executable(&doc, false).unwrap(), Volatile)
            .is_err()
    );
    let (mut allowed, sensor) = sensor_runtime(None);
    allowed
        .load_executable(compiler.compile_executable(&doc, false).unwrap(), Volatile)
        .unwrap();
    sensor.bits.store(2.0f64.to_bits(), SeqCst);
    allowed.trigger_platform("tick").unwrap();
    assert_eq!(value(&allowed, "total"), 3.5);
    assert_eq!(sensor.reads.load(SeqCst), 1);
}

#[test]
fn pipeline_is_checked_against_retained_kind_only_exports_before_activation() {
    use crate::{SourceRequest, SourceResolver};
    use mech_engine::draft16::Bound;
    let resolver = InMemorySourceResolver::new().with_string(
        "./relay.mec",
        include_str!("../../../../../../examples/draft16/relay.mec"),
    );
    let relay = resolver
        .resolve(&SourceRequest::new("./relay.mec"))
        .unwrap()
        .unwrap()
        .admit_canonical_document()
        .unwrap();
    assert!(relay.source_document().unwrap().is_strictly_clean());
    assert!(
        relay
            .exports
            .iter()
            .any(|export| export.name == "<limited>")
    );
    assert!(!relay.exports.iter().any(|export| export.name == "limited"));
    let doc = retained(include_str!(
        "../../../../../../examples/draft16/gps-imu.mec"
    ));
    let compiler = RuntimeBuilder::new()
        .source_resolver(resolver)
        .build_compiler()
        .unwrap()
        .with_draft16_reference();
    let product = compiler.compile_executable(&doc, false).unwrap();
    let super::super::compiler::Plan::Reference { program, entry } = product.0 else {
        panic!("missing typed module")
    };
    let module = program.module(&entry).unwrap();
    assert_eq!(module.handler_writes("imu"), Some(Bound::ZERO));
    for event in ["gps", "both"] {
        assert_eq!(module.handler_writes(event), Some(Bound::Finite(1)));
    }
    let paths = module
        .requirements()
        .iter()
        .map(|r| (r.access.operation.as_str(), r.access.path.as_str()))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        paths,
        [
            (":read", "row"),
            (":read", "accel"),
            (":read", "elapsed"),
            (":write", "line")
        ]
        .into_iter()
        .collect()
    );
}

#[test]
fn typed_literals_and_mixed_statements_cannot_bypass_checking() {
    for optimized in [true, false] {
        for source in ["x := 1u64 + 0.5<f64>", "x := 1.0 / 0.0\ny := [1 2]"] {
            let mut runtime = RuntimeBuilder::new().build().unwrap();
            runtime.enable_draft16_reference();
            runtime.configure_platform(
                Some(Box::new(mech_engine::resident::ResidentBackend::default())),
                optimized,
            );
            assert!(
                runtime.load_source_program(source, Volatile).is_err(),
                "{source}"
            );
        }
        let mut runtime = RuntimeBuilder::new().build().unwrap();
        runtime.enable_draft16_reference();
        runtime.configure_platform(None, optimized);
        runtime.load_source_program("x := 1<m>", Volatile).unwrap();
        assert_eq!(runtime.platform_result_kind().as_deref(), Some("<m_f64>"));
    }
}

#[test]
fn detached_artifact_preserves_interactive_projection_and_rejects_backend_substitution() {
    let doc = retained("x := 2\ny := 3\nx + y");
    let builder = || RuntimeBuilder::new().function_catalog(mech_stdlib::source_catalog());
    let compiler = builder().build_compiler().unwrap();
    let mut runtime = builder().build().unwrap();
    let result = runtime
        .load_executable(compiler.compile_executable(&doc, true).unwrap(), Volatile)
        .unwrap();
    assert_eq!(result.initial_value.to_string(), "5");
    runtime.unload_active_program().unwrap();
    runtime.configure_platform(None, true);
    assert!(
        runtime
            .load_executable(compiler.compile_executable(&doc, true).unwrap(), Volatile)
            .is_err()
    );
}

#[test]
fn v1_artifact_compilation_cannot_erase_an_extended_kind() {
    let mut compiler = RuntimeBuilder::new()
        .build_compiler()
        .unwrap()
        .with_draft16_reference();
    let source = "<logger> := <@{:write(line<string>)}>\n<writer> := <(logger,string) => string>\n<slot> := <writes-at-most(writer,1)>\nx := 1";
    let doc = retained(source);
    compiler.compile_executable(&doc, false).unwrap();
    assert!(compiler.compile_source_artifact(source).is_err());
    assert!(compiler.compile_document(&doc).is_err());
}

#[test]
fn reference_requires_explicit_selection_and_refuses_retention_or_migration() {
    let (mut runtime, sensor) = sensor_runtime(None);
    assert!(
        runtime
            .load_source_program(TURN, crate::ResidentDurabilityPolicy::Retained)
            .is_err()
    );
    assert_eq!(sensor.planned.load(SeqCst), 0);
    assert_eq!(sensor.reads.load(SeqCst), 0);
    let outcome = runtime.load_source_program(TURN, Volatile).unwrap();
    assert_eq!(outcome.route, crate::RuntimeProgramRoute::Draft16Reference);
    let (mut candidate, _) = sensor_runtime(None);
    candidate.load_source_program(TURN, Volatile).unwrap();
    assert!(
        candidate
            .preserve_compatible_resident_state_from(&runtime, &Default::default())
            .is_err()
    );
    sensor.bits.store(2.0f64.to_bits(), SeqCst);
    runtime.step_active_program().unwrap();
    assert_eq!(value(&runtime, "total"), 3.5);
}

#[test]
fn reference_step_requires_a_handler_instead_of_acknowledging_a_dropped_update() {
    let mut runtime = RuntimeBuilder::new().build().unwrap();
    runtime.enable_draft16_reference();
    runtime
        .load_source_program("~state<f64> := 1.0\nstate = state + 1.0\nstate", Volatile)
        .unwrap();
    assert_eq!(value(&runtime, "state"), 2.);
    assert!(
        runtime
            .step_active_program()
            .unwrap_err()
            .display_message()
            .contains("explicit tick")
    );
    assert_eq!(value(&runtime, "state"), 2.);
}

#[test]
fn reference_keeps_opaque_identity_without_publishing_a_synthetic_empty_tuple() {
    let mut runtime = RuntimeBuilder::new().build().unwrap();
    runtime.enable_draft16_reference();
    runtime
        .load_source_program(
            "<month> ::= <u8:1..=12>\nm<month> := 6\nrow := (m, 1u8)",
            Volatile,
        )
        .unwrap();
    assert_eq!(runtime.published_outputs().len(), 2);
    assert!(runtime.root_symbol_values_all().unwrap().is_empty());
    assert!(runtime.program_output_value().unwrap().is_none());
    assert!(
        runtime
            .root_symbol_value("row")
            .unwrap_err()
            .display_message()
            .contains("opaque")
    );
}
