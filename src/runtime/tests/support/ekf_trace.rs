//! Reuse the demo equations, with each deterministic fixture frame supplied
//! by one authorized host packet instead of the three-row cycling input.
use super::{EKF, TRACE, read};
use mech_core::{MResult, MechError, OperationContractDeclaration, Value, ValueCell, ValueData};
use mech_engine::{
    __resident_ekf::ResidentEkfBatch, draft16::Optimizations, resident::GraphNumericBackend,
};
use mech_runtime::{
    BasicCapability, CapabilityId, MechRuntime, ResidentDurabilityPolicy::Volatile, RuntimeBuilder,
    RuntimeConfig, RuntimeHostInput, RuntimeHostInputDriver, RuntimeHostInputError,
    RuntimeHostInputSource, RuntimeHostInputUpdate, RuntimeHostInputValue, RuntimeIngress,
    RuntimeResourceProvider, RuntimeResourceReadRequest, resource_observation_contract,
};
use std::{sync::Arc, time::Instant};

const BASE: &str = "sensor://localization/measurements";
const FIELDS: [&str; 6] = ["speed", "yaw", "distance", "bearing", "east", "north"];
const COMPONENTS: [&str; 12] = [
    "x", "y", "heading", "pxx", "pxy", "pxh", "pxy", "pyy", "pyh", "pxh", "pyh", "phh",
];
const LANDMARK: [f64; 2] = [25., -10.];
const BAD: [f64; 2] = [2.0041533385273316, 1.0006276401563892];
const FINAL: [f64; 12] = [
    18.169827258925427,
    4.339708695271022,
    0.2557219366745068,
    0.3270953723043491,
    0.1509754472729972,
    -0.022618166436367253,
    0.1509754472729972,
    0.07105284175378412,
    -0.010486015657880304,
    -0.022618166436367253,
    -0.010486015657880304,
    0.0016395600302299483,
];

// The runnable demo owns the state declarations and the one EKF step. Locate
// just its input adapter by the canonical statement locations. Refuse to drop
// any additional statements if the demo is refactored.
fn source() -> String {
    use mech_syntax::draft16::{Form, parse};
    let program = parse(EKF).unwrap();
    let frames = program
        .iter()
        .position(|s| matches!(&s.form, Form::Define {name, ..} if name == "frames"))
        .unwrap();
    let (tick, body) = program
        .iter()
        .enumerate()
        .find_map(|(i, s)| match &s.form {
            Form::Handler { event, statements } if event == "tick" => Some((i, statements)),
            _ => None,
        })
        .unwrap();
    let advance = body
        .iter()
        .position(
            |s| matches!(&s.form, Form::Update {target, ..} if target.text().unwrap() == "sample"),
        )
        .unwrap();
    let inputs = program[frames..tick]
        .iter()
        .chain(&body[..advance])
        .map(|stmt| {
            let Form::Define { name, .. } = &stmt.form else {
                panic!(
                    "unexpected EKF input adapter statement on line {}",
                    stmt.line
                );
            };
            name.as_str()
        });
    assert!(inputs.eq([
        "frames",
        "landmark-x",
        "landmark-y",
        "speed-now",
        "yaw-now",
        "measured-range",
        "measured-bearing"
    ]));
    let declarations: String = EKF
        .split_inclusive('\n')
        .take(program[frames].line - 1)
        .collect();
    let step: String = EKF
        .split_inclusive('\n')
        .skip(body[advance + 1].line - 1)
        .collect();
    format!("{declarations}@feed := {BASE}{{:read(speed<speed>), :read(yaw<yaw-rate>), :read(distance<m>), :read(bearing<rad>), :read(east<m>), :read(north<m>)}}\n~> tick {{
  speed-now := @feed/speed
  yaw-now := @feed/yaw
  measured-range := @feed/distance
  measured-bearing := @feed/bearing
  landmark-x := @feed/east
  landmark-y := @feed/north
  sample += 1u64
{step}")
}

#[derive(Debug)]
struct Driver;

impl Driver {
    // One frame contains exactly one finite binary64 magnitude per field,
    // in m/s, rad/s, m, rad, m and m respectively. The last two fields
    // locate the landmark. Omission is invalid even after warm-up because
    // held observations in the generic coordinator can belong to an older
    // frame. Validate the packet before queueing any part of it.
    fn submit<'a>(
        &self,
        rt: &MechRuntime,
        fields: impl IntoIterator<Item = (&'a str, f64)>,
    ) -> MResult<()> {
        let mut updates = Vec::with_capacity(FIELDS.len());
        for (path, x) in fields {
            let source = RuntimeHostInputSource::new(BASE, path)?;
            if !self.drives(&source) || !x.is_finite() {
                return Err(MechError::new(
                    RuntimeHostInputError {
                        name: "EkfInvalidField",
                        message: format!("invalid EKF observation at {path}"),
                    },
                    None,
                ));
            }
            updates.push(RuntimeHostInputUpdate {
                source,
                value: RuntimeHostInputValue::F64(x),
            });
        }
        // Generic packet validation also rejects duplicate fields.
        let packet = RuntimeHostInput::new(updates)?;
        for path in FIELDS {
            if !packet.updates.iter().any(|u| u.source.path() == path) {
                return Err(MechError::new(
                    RuntimeHostInputError {
                        name: "EkfMissingField",
                        message: format!("missing EKF observation at {path}"),
                    },
                    None,
                ));
            }
        }
        for update in &packet.updates {
            rt.authorize_resident_input(&update.source)?;
        }
        rt.ingress().submit(packet)
    }
}

impl RuntimeHostInputDriver for Driver {
    fn drives(&self, source: &RuntimeHostInputSource) -> bool {
        source.base_uri() == BASE && FIELDS.contains(&source.path())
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

impl RuntimeResourceProvider for Driver {
    fn scheme(&self) -> &str {
        "sensor"
    }
    fn base_uris(&self) -> Vec<String> {
        vec![BASE.into()]
    }
    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(resource_observation_contract())
    }
    fn observation_requires_input_driver(&self, _: &RuntimeResourceReadRequest) -> bool {
        true
    }
    fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        assert!(FIELDS.contains(&request.path.as_str()));
        Ok(ValueCell::from_exact(0.0f64).unwrap().snapshot().unwrap())
    }
    fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
        panic!("driven input must use its authorized packet")
    }
}

fn builder() -> RuntimeBuilder {
    RuntimeBuilder::new()
        .function_catalog(mech_stdlib::source_catalog())
        .input_driver(Driver)
        .resource_provider(Box::new(Driver))
}

fn step(rt: &mut MechRuntime, row: [f64; 4], landmark: [f64; 2]) -> MResult<()> {
    Driver.submit(rt, FIELDS.into_iter().zip(row.into_iter().chain(landmark)))?;
    let turns = rt.drain_host_inputs(1)?;
    assert_eq!(turns.len(), 1);
    assert!(turns[0].resident_turn.is_some());
    Ok(())
}

pub(super) fn state(rt: &MechRuntime, n: u64) -> [f64; 12] {
    let sample = rt.root_symbol_value("sample").unwrap();
    assert!(
        matches!(sample.value().data(),ValueData::U64(x) if *x == n+1),
        "{sample:?}"
    );
    COMPONENTS.map(|key| read(rt, key))
}

fn rows() -> impl Iterator<Item = [f64; 4]> {
    assert_eq!(TRACE.len(), 4096 * 32);
    TRACE.chunks_exact(32).map(|row| {
        std::array::from_fn(|i| f64::from_le_bytes(row[i * 8..i * 8 + 8].try_into().unwrap()))
    })
}

// A committed first packet leaves a held value for every path. Missing any
// field of a subsequent frame must still fail at the driver's ingress.
fn reject_partial_frames(rt: &mut MechRuntime, executor: &GraphNumericBackend) {
    let before = state(rt, 1).map(f64::to_bits);
    let dispatched = executor.stats();
    let second = rows().nth(1).unwrap();
    for field in FIELDS {
        let partial = FIELDS
            .into_iter()
            .zip(second.into_iter().chain(LANDMARK))
            .filter(|(path, _)| *path != field);
        let err = Driver.submit(rt, partial).expect_err(field);
        assert_eq!(err.kind_name(), "EkfMissingField");
        assert!(err.kind_message().contains(field), "{err:?}");
        assert!(!rt.has_pending_host_inputs().unwrap());
        assert_eq!(executor.stats(), dispatched);
        assert_eq!(state(rt, 1).map(f64::to_bits), before);
        assert_eq!(rt.resident_staged_effect_count(), Some(0));
    }
}

pub(crate) fn run(executor: &GraphNumericBackend, options: Optimizations, count: usize) {
    run_frames(executor, options, count, None);
}

/// A timed sample includes packet validation, ingress and one synchronous
/// resident turn. The control, snapshots and error checks stay outside it.
pub(crate) fn run_frames(
    executor: &GraphNumericBackend,
    options: Optimizations,
    count: usize,
    mut durations: Option<&mut Vec<std::time::Duration>>,
) {
    let source = source();
    let mut config = RuntimeConfig::default();
    if executor.name() == "gpu" {
        config.limits.max_turn_duration_ms = Some(60_000);
    }
    let compiled = builder()
        .config(config.clone())
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(options)
        .compile_source_artifact(&source)
        .unwrap();
    let artifact = compiled.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    for route in ["source", "artifact", "bytecode"] {
        if durations.is_some() && route != "bytecode" {
            continue;
        }
        let mut rt = builder().config(config.clone()).build().unwrap();
        rt.set_graph_optimizations(options);
        let subject = rt.runtime_context().unwrap().subject().to_owned();
        for (i, path) in FIELDS.iter().enumerate() {
            rt.grant_capability(Arc::new(BasicCapability::from_keys(
                CapabilityId(500 + i as u128),
                subject.clone(),
                format!("{BASE}/{path}"),
                ["read"],
            )))
            .unwrap();
        }
        executor.with(|| {
            let result = match route {
                "source" => rt.load_source_program(&source, Volatile),
                "artifact" => rt.load_compiled_program(artifact.clone(), Volatile),
                _ => rt.load_bytecode_program(&bytes, Volatile),
            }
            .unwrap();
            assert_eq!(result.info.program_revision, Some(artifact.revision()));
            let initial = state(&rt, 0);
            assert_eq!(
                initial,
                [2., 1., 0.15, 1., 0., 0., 0., 1., 0., 0., 0., 0.05]
            );
            for _ in 0..2 {
                executor.reset_stats();
                let err = step(&mut rt, rows().next().unwrap(), BAD)
                    .expect_err("geometry must fail before division");
                assert!(format!("{err:?}").contains("LexicalIntegrity"), "{err:?}");
                assert_eq!(state(&rt, 0).map(f64::to_bits), initial.map(f64::to_bits));
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
                // Two trigonometric arguments and two angular derivatives.
                // Even normalization for the root must be after the q guard.
                assert_eq!(
                    executor.stats().calls[3],
                    4,
                    "continued past invalid geometry"
                );
            }
            let mut control = ResidentEkfBatch::new(1);
            let mut max = 0.0f64;
            let start = Instant::now();
            executor.reset_stats();
            for (i, row) in rows().take(count).enumerate() {
                control.turn(row).unwrap();
                let started = durations.as_ref().map(|_| Instant::now());
                step(&mut rt, row, LANDMARK).unwrap_or_else(|e| panic!("frame {i} {e:?}"));
                if let (Some(t), Some(samples)) = (started, durations.as_mut()) {
                    samples.push(t.elapsed());
                }
                let actual = state(&rt, i as u64 + 1);
                let expected = control.state(0);
                for (j, (x, y)) in actual
                    .into_iter()
                    .zip(expected.state.into_iter().chain(expected.covariance))
                    .enumerate()
                {
                    let error = (x - y).abs();
                    assert!(
                        error <= 1e-10 + 1e-10 * y.abs(),
                        "{route} frame {i} component {j}: {x} vs {y}"
                    );
                    max = max.max(error);
                }
                assert!(actual[3] > 0. && actual[7] > 0. && actual[11] > 0.);
                if i == 0 {
                    reject_partial_frames(&mut rt, executor);
                }
                if i == 4095 {
                    for (x, y) in actual.into_iter().zip(FINAL) {
                        assert!((x - y).abs() <= 1e-10 + 1e-10 * y.abs());
                    }
                }
            }
            eprintln!(
                "trace {} {route} optimized={} {count} frames max={max:e} elapsed={:?} {:?}",
                executor.name(),
                options.lanes,
                start.elapsed(),
                executor.stats()
            );
            super::assert_float_dispatch(executor);
        });
    }
}
