//! §10.4. Count provider calls separately from schema planning.
use mech_core::{MResult, OperationContractDeclaration, Value, ValueCell, ValueData};
use mech_engine::draft16::Optimizations;
use mech_runtime::{
    BasicCapability, CapabilityId, PreparedRuntimeEffect, ResidentDurabilityPolicy::Retained,
    RuntimeAfterCommitEffect, RuntimeBuilder, RuntimeEffectCost, RuntimeEffectMetadata,
    RuntimeEffectSource, RuntimeResourceProvider, RuntimeResourceReadRequest,
    RuntimeResourceWriteIntent, RuntimeResourceWritePreflightRequest, RuntimeResourceWriteRequest,
    compute_effect_contract, resource_observation_contract,
};
use mech_runtime::{
    MechRuntime, RuntimeHostInput, RuntimeHostInputDriver, RuntimeHostInputSource,
    RuntimeHostInputUpdate, RuntimeHostInputValue, RuntimeIngress,
};
use std::sync::{Arc, Mutex};

const PROGRAM: &str = r#"@view := scene://view/frame{:write(replace)}
@clock := time://clock/clock{:read(second), :read(millisecond)}
clock-second := @clock/second + @clock/millisecond / 1000
clock-second-angle := clock-second * 6
clock-scene := {angle: clock-second-angle}
@view/replace <- clock-scene"#;

#[derive(Debug, Default)]
struct Trace {
    reads: Vec<String>,
    prepared: usize,
    frames: Vec<f64>,
}

type Log = Arc<Mutex<Trace>>;

#[derive(Debug, Clone)]
struct Clock {
    trace: Log,
    driven: bool,
}

impl Clock {
    fn sample(&self, path: &str) -> f64 {
        let mut trace = self.trace.lock().unwrap();
        let value = match path {
            "second" => 11.0 + trace.frames.len() as f64,
            "millisecond" => 250.0,
            other => panic!("unexpected read {other}"),
        };
        trace.reads.push(path.to_owned());
        value
    }

    fn advance(&self, rt: &mut MechRuntime) -> MResult<()> {
        let mut updates = vec![];
        for path in ["second", "millisecond"] {
            let source = RuntimeHostInputSource::new("time://clock/clock", path)?;
            rt.authorize_resident_input(&source)?;
            updates.push(RuntimeHostInputUpdate {
                source,
                value: RuntimeHostInputValue::F64(self.sample(path)),
            });
        }
        rt.ingress().submit(RuntimeHostInput::new(updates)?)?;
        let turns = rt.drain_host_inputs(1)?;
        assert_eq!(turns.len(), 1);
        assert!(turns[0].resident_turn.is_some());
        Ok(())
    }
}

impl RuntimeHostInputDriver for Clock {
    fn drives(&self, source: &RuntimeHostInputSource) -> bool {
        self.driven
            && source.base_uri() == "time://clock/clock"
            && matches!(source.path(), "second" | "millisecond")
    }
    fn attach(&mut self, _: RuntimeIngress) -> MResult<()> {
        Ok(())
    }
    fn start(&mut self) -> MResult<()> {
        Ok(())
    }
    fn stop(&mut self) -> MResult<()> {
        Ok(())
    }
    fn is_live(&self) -> bool {
        false
    }
}

impl RuntimeResourceProvider for Clock {
    fn scheme(&self) -> &str {
        "time"
    }
    fn base_uris(&self) -> Vec<String> {
        vec!["time://clock/clock".into()]
    }
    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(resource_observation_contract())
    }
    fn observation_requires_input_driver(&self, _: &RuntimeResourceReadRequest) -> bool {
        self.driven
    }
    fn plan_read(&self, req: RuntimeResourceReadRequest) -> MResult<Value> {
        assert!(matches!(req.path.as_str(), "second" | "millisecond"));
        ValueCell::from_exact(0.0_f64)?.snapshot()
    }
    fn read(&self, req: RuntimeResourceReadRequest) -> MResult<Value> {
        assert!(!self.driven, "packet already supplied both samples");
        ValueCell::from_exact(self.sample(&req.path))?.snapshot()
    }
}

#[derive(Debug)]
struct View(Log);

impl RuntimeResourceProvider for View {
    fn scheme(&self) -> &str {
        "scene"
    }
    fn base_uris(&self) -> Vec<String> {
        vec!["scene://view/frame".into()]
    }
    fn semantic_write_contract(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> Option<&'static OperationContractDeclaration> {
        (intent == RuntimeResourceWriteIntent::Send).then(compute_effect_contract)
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        panic!("write only")
    }
    fn preflight_write(&self, req: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        assert_eq!(req.path, "replace");
        assert_eq!(req.intent, RuntimeResourceWriteIntent::Send);
        Ok(())
    }
    fn prepare_write(&self, req: RuntimeResourceWriteRequest) -> MResult<PreparedRuntimeEffect> {
        assert_eq!(req.path, "replace");
        let ValueData::Record(scene) = req.value.data() else {
            panic!("expected a scene")
        };
        let [angle] = scene.fields() else {
            panic!("expected one hand")
        };
        let ValueData::F64(angle) = angle else {
            panic!("expected a binary64 angle")
        };
        self.0.lock().unwrap().prepared += 1;
        Ok(PreparedRuntimeEffect::AfterCommit(Box::new(Replace(
            self.0.clone(),
            angle.to_f64(),
        ))))
    }
}

#[derive(Debug)]
struct Replace(Log, f64);
impl RuntimeAfterCommitEffect for Replace {
    fn metadata(&self) -> RuntimeEffectMetadata {
        RuntimeEffectMetadata::new(
            RuntimeEffectSource::ResourceProvider {
                scheme: "scene".into(),
            },
            "replace",
        )
        .with_resource("scene://view/frame")
        .with_cost(RuntimeEffectCost { bytes: 8, items: 1 })
    }
    fn deliver(&mut self) -> MResult<()> {
        self.0.lock().unwrap().frames.push(self.1);
        Ok(())
    }
}

#[test]
fn clock_samples_two_paths_and_delivers_one_scene_per_turn() {
    let builder = |clock: &Clock| {
        let builder = RuntimeBuilder::new()
            .function_catalog(mech_stdlib::source_catalog())
            .resource_provider(Box::new(clock.clone()))
            .resource_provider(Box::new(View(clock.trace.clone())));
        if clock.driven {
            builder.input_driver(clock.clone())
        } else {
            builder
        }
    };
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let planning = Log::default();
        let product = builder(&Clock {
            trace: planning.clone(),
            driven: false,
        })
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact(PROGRAM)
        .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        assert!(planning.lock().unwrap().reads.is_empty());
        assert_eq!(planning.lock().unwrap().prepared, 0);
        for route in ["source", "artifact", "decoded"] {
            for (writable, driven) in [(false, false), (true, false), (true, true)] {
                let trace = Log::default();
                let clock = Clock {
                    trace: trace.clone(),
                    driven,
                };
                let mut rt = builder(&clock).build().unwrap();
                rt.set_graph_optimizations(options);
                let subject = rt.runtime_context().unwrap().subject().to_owned();
                for (id, path, mode) in [
                    (11, "time://clock/clock/second", "read"),
                    (12, "time://clock/clock/millisecond", "read"),
                    (13, "scene://view/frame/replace", "write"),
                ] {
                    if mode == "write" && !writable {
                        continue;
                    }
                    rt.grant_capability(Arc::new(BasicCapability::from_keys(
                        CapabilityId(id),
                        subject.clone(),
                        path,
                        [mode],
                    )))
                    .unwrap();
                }
                let result = match route {
                    "source" => rt.load_source_program(PROGRAM, Retained),
                    "artifact" => rt.load_compiled_program(product.artifact().clone(), Retained),
                    _ => rt.load_bytecode_program(&bytes, Retained),
                };
                if !writable {
                    let err = result.err().expect("write must be authorized separately");
                    let msg = format!("{err:?}").to_lowercase();
                    assert!(
                        msg.contains("capability") || msg.contains("authority"),
                        "{msg}"
                    );
                    let trace = trace.lock().unwrap();
                    assert!(trace.reads.is_empty());
                    assert_eq!(trace.prepared, 0);
                    assert!(trace.frames.is_empty());
                    continue;
                }
                result.unwrap();
                // A snapshot supplies the initial turn. A driven clock
                // starts with no samples, then receives complete packets.
                if driven {
                    let state = trace.lock().unwrap();
                    assert!(state.reads.is_empty() && state.frames.is_empty());
                }
                for n in 1..=if driven { 2 } else { 1 } {
                    if driven {
                        clock.advance(&mut rt).unwrap();
                    }
                    let mut trace = trace.lock().unwrap();
                    assert_eq!(trace.prepared, n);
                    assert_eq!(trace.frames, &[67.5, 73.5][..n]);
                    trace.reads.sort();
                    assert_eq!(trace.reads, ["millisecond", "second"]);
                    trace.reads.clear();
                }
            }
        }
    }
}
