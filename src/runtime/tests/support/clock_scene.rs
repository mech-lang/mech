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
    plans: Vec<String>,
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
        self.trace.lock().unwrap().plans.push(req.path);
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
    check_scene(PROGRAM, false);
}

#[test]
fn alias_views_are_checked_before_sharing_an_observation() {
    let views = "@all := time://clock/clock{:read(*)}\n@seconds := @all{:read(second)}\n";
    for expression in [
        "@all/millisecond + @seconds/millisecond",
        "@seconds/millisecond + @all/millisecond",
        "@all/second + @seconds/millisecond",
    ] {
        for extra in ["", "tag<m_u32> := 1\n"] {
            for options in [Optimizations::NONE, Optimizations::ALL] {
                let trace = Log::default();
                let error = scene_builder(&Clock {
                    trace: trace.clone(),
                    driven: false,
                })
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options)
                .compile_source_artifact(&format!("{views}{extra}x := {expression}\nx"))
                .unwrap_err();
                let msg = error.display_message();
                assert!(
                    msg.contains("@seconds")
                        && msg.contains("millisecond")
                        && msg.contains("permit"),
                    "{msg}"
                );
                let trace = trace.lock().unwrap();
                assert!(trace.plans.is_empty() && trace.reads.is_empty());
            }
        }
    }
    // A legal alias pair must still share the actual observation.
    for extra in ["", "tag<m_u32> := 1\n"] {
        let source = format!("{views}{extra}x := @all/second + @seconds/second\nx");
        for options in [Optimizations::NONE, Optimizations::ALL] {
            let trace = Log::default();
            let mut rt = scene_builder(&Clock {
                trace: trace.clone(),
                driven: false,
            })
            .build()
            .unwrap();
            rt.set_graph_optimizations(options);
            grant_scene(&mut rt, false);
            rt.load_source_program(&source, Retained).unwrap();
            assert_eq!(trace.lock().unwrap().reads, ["second"]);
            assert_eq!(
                rt.program_output_value()
                    .unwrap()
                    .unwrap()
                    .value()
                    .canonical_data_draft()
                    .unwrap(),
                mech_core::ValueDataDraft::F64(mech_core::snapshot::F64Bits::from_f64(22.0))
            );
        }
    }
    // Both views permit second. Only the wider view permits millisecond.
    let program = format!(
        "{views}@view := scene://view/frame{{:write(replace)}}\nsec := (@seconds/second + @all/second) / 2\nangle := (sec + @all/millisecond / 1000) * 6\n@view/replace <- {{angle: angle}}"
    );
    check_scene(&program, false);
}

#[cfg(feature = "compute")]
#[test]
fn mixed_context_arguments_reach_resident_reads_and_writes() {
    let source = r#"@compute := compute://worker/kernel{:write(turn)}
@clock := time://clock/clock{:read(second), :read(millisecond)}
@view := scene://view/frame{:write(replace)}

seconds(@time<@{:read(second<f64>)}>) = n<f64> :=
  n := (@time/second).

sample(@c<@{:read(second<f64>), :read(millisecond)}>) = n<f64> :=
  n := seconds(@c) + @c/millisecond / 1000.

publish(@screen<@{:write(replace)}>, angle<f64>) = n<f64> :=
  @screen/replace <- {angle: angle}
  n := angle.

result := publish(@view, sample(@clock) * 6)
result

calculation @compute
-------------------
~count := 0f32
count += 1f32
count
"#;
    check_scene(source, true);
    let forwarded = source.replace(
        "result := publish(@view, sample(@clock) * 6)",
        "relay(@dest<@{:write(replace)}>, angle<f64>) = n<f64> :=\n  n := publish(@dest, angle).\n\nresult := relay(@view, sample(@clock) * 6)",
    );
    check_scene(&forwarded, true);

    let incompatible = source.replace(
        "@screen/replace <- {angle: angle}",
        "@screen/replace <- {angle: angle}\n  @screen/replace <- true",
    );
    let trace = Log::default();
    let mut compiler = scene_builder(&Clock {
        trace: trace.clone(),
        driven: false,
    })
    .build_compiler()
    .unwrap();
    let failure = compiler
        .compile_mixed_source(&incompatible)
        .err()
        .expect("one write port requires a consistent payload");
    assert!(
        format!("{failure:?}").contains("source-semantics/context-payload"),
        "{failure:?}"
    );
    let log = trace.lock().unwrap();
    assert!(log.reads.is_empty() && log.frames.is_empty());
    assert_eq!(log.prepared, 0);
}

fn scene_builder(clock: &Clock) -> RuntimeBuilder {
    let builder = RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .resource_provider(Box::new(clock.clone()))
        .resource_provider(Box::new(View(clock.trace.clone())));
    if clock.driven {
        builder.input_driver(clock.clone())
    } else {
        builder
    }
}

fn grant_scene(rt: &mut MechRuntime, writable: bool) {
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
}

fn check_scene(program: &str, mixed: bool) {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let planning = Log::default();
        let mut compiler = scene_builder(&Clock {
            trace: planning.clone(),
            driven: false,
        })
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options);
        #[cfg(feature = "compute")]
        let product = if mixed {
            compiler.compile_mixed_source(program).unwrap().coordinator
        } else {
            compiler.compile_source_artifact(program).unwrap()
        };
        #[cfg(not(feature = "compute"))]
        let product = compiler.compile_source_artifact(program).unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        assert!(planning.lock().unwrap().reads.is_empty());
        assert_eq!(planning.lock().unwrap().prepared, 0);
        let routes: &[&str] = if mixed {
            &["artifact", "decoded"]
        } else {
            &["source", "artifact", "decoded"]
        };
        for &route in routes {
            for (writable, driven) in [(false, false), (true, false), (true, true)] {
                let trace = Log::default();
                let clock = Clock {
                    trace: trace.clone(),
                    driven,
                };
                let mut rt = scene_builder(&clock).build().unwrap();
                rt.set_graph_optimizations(options);
                grant_scene(&mut rt, writable);
                let result = match route {
                    "source" => rt.load_source_program(program, Retained),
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

#[cfg(all(feature = "resident-recovery", unix))]
#[test]
fn recovery_restores_the_clock_without_sampling_or_sending_again() {
    use mech_runtime::ResidentDurabilityPolicy::SynchronousDurable;
    let path = std::env::temp_dir().join(format!(
        "mech-clock-recovery-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let trace = Log::default();
    let clock = Clock {
        trace: trace.clone(),
        driven: true,
    };
    let grants = || {
        let mut rt = scene_builder(&clock).build().unwrap();
        grant_scene(&mut rt, true);
        rt
    };
    let mut initial = grants();
    initial
        .create_resident_journal(&path, 4 * 1024 * 1024)
        .unwrap();
    initial
        .load_source_program(PROGRAM, SynchronousDurable)
        .unwrap();
    clock.advance(&mut initial).unwrap();
    drop(initial);
    let mut resumed = grants();
    resumed
        .resume_resident_journal(&path, 4 * 1024 * 1024)
        .unwrap();
    resumed
        .load_source_program(PROGRAM, SynchronousDurable)
        .unwrap();
    {
        let seen = trace.lock().unwrap();
        assert_eq!(seen.frames, [67.5]);
        assert_eq!(seen.reads.len(), 2);
    }
    let mut old = resumed.drain_resident_evidence().unwrap();
    assert_eq!(old.input_batches.len(), 1);
    let (number, first) = old.input_batches.pop().unwrap();
    assert_eq!(first.facts.len(), 2);
    clock.advance(&mut resumed).unwrap();
    let mut after = resumed.drain_resident_evidence().unwrap();
    let (next, last) = after.input_batches.pop().unwrap();
    assert_eq!(next.get(), number.get() + 1);
    assert_eq!(last.range.first().get(), first.range.last().get() + 1);
    let seen = trace.lock().unwrap();
    assert_eq!(seen.frames, [67.5, 73.5]);
    assert_eq!(seen.reads.len(), 4);
    drop(resumed);
    std::fs::remove_dir_all(path).unwrap();
}
