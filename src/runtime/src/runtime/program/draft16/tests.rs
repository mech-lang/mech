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
fn default_and_explicit_executors_share_diagnostics_and_rounded_outputs() {
    for choice in [None, Some(true), Some(false)] {
        let mut runtime = RuntimeBuilder::new().build().unwrap();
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
