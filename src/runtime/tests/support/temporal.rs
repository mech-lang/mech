//! The annotated and inferred controls go through the ordinary compiler,
//! including the public load transaction and its first publication.
use super::*;
use mech_core::ValueDataDraft as Data;

const IMPLICIT: &str = include_str!("../../../engine/tests/fixtures/temporal/01-implicit.mec");
const QUALIFIED: &str = include_str!("../../../engine/tests/fixtures/temporal/02-qualified.mec");
const FIXED: &str = include_str!("../../../engine/tests/fixtures/temporal/03-fixed-call.mec");
const LIVE: &str = include_str!("../../../engine/tests/fixtures/temporal/04-live-call.mec");

#[test]
fn temporal_controls_publish_identical_ticks_on_all_routes() {
    review_composition::cpu(|ex, opt| {
        for (source, seed) in [(IMPLICIT, 0), (QUALIFIED, 0), (FIXED, 1)] {
            on_routes(ex, opt, source, |rt| {
                for tick in 0..=60 {
                    if tick != 0 {
                        rt.step_active_program().unwrap();
                    }
                    assert_eq!(
                        output(rt),
                        Data::U64((seed + tick) / 60),
                        "{source} at tick {tick}"
                    );
                }
            });
        }
        for (source, reason) in [
            (
                LIVE,
                "requires :fixed, inferred :on(tick), tick writer at line 6",
            ),
            (
                include_str!("../../../engine/tests/fixtures/temporal/05-strong-output.mec"),
                "requires :fixed",
            ),
            (
                include_str!("../../../engine/tests/fixtures/temporal/12-constant-call.mec"),
                "requires :constant",
            ),
        ] {
            rejects(opt, source, reason);
        }
    });
}

#[test]
fn temporal_erasure_preserves_numeric_work_and_storage() {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let compile = |source: &str| {
            builder()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options)
                .compile_source_artifact(source)
                .unwrap()
        };
        let ordinary = compile(IMPLICIT);
        let qualified = compile(QUALIFIED);
        let a = ordinary.artifact();
        let b = qualified.artifact();
        for program in [a, b] {
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(program).unwrap();
            let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
            for candidate in [program, &decoded] {
                assert_eq!(a.operation_references(), candidate.operation_references());
                assert_eq!(
                    a.kernel_operation_references(),
                    candidate.kernel_operation_references()
                );
                assert_eq!(a.nodes().len(), candidate.nodes().len());
                assert_eq!(a.slots().len(), candidate.slots().len());
                assert_eq!(a.schemas().len(), candidate.schemas().len());
                for (left, right) in a.schemas().entries().zip(candidate.schemas().entries()) {
                    assert_eq!(left.canonical_bytes(), right.canonical_bytes());
                }
            }
        }
    }
}

use sample_feed::{SampleFeed, one};
const FEED: SampleFeed = SampleFeed {
    base: "sensor://flight/events",
    fields: &["row", "accel"],
};
const GPS: SampleFeed = SampleFeed {
    fields: &["row"],
    ..FEED
};
const IMU: SampleFeed = SampleFeed {
    fields: &["accel"],
    ..FEED
};
const SENSORS: &str = r#"correct(x<m>, bias<m ~ :constant>) => <m> := x + bias.
@feed := sensor://flight/events{:read(row<f64>), :read(accel<f64>)}
~fix<m> := 0
~calls<u64> := 0
~velocity<f64> := 0
~rate<f64> := 0
~> gps {
  raw := @feed/row
  fix = correct(raw * 1<m>, 1<m>)
  calls += 1u64
  rate = 1.0 / raw
}
~> imu { velocity += @feed/accel }
(fix, calls, velocity, rate)
"#;

// Before attaching a freshness requirement, check the underlying delivery
// schedule. A drive-only provider never supplies a fallback snapshot.
#[test]
fn temporal_first_packet_leaves_the_other_driver_dormant() {
    use mech_core::snapshot::F64Bits;
    review_composition::cpu(|ex, opt| {
        for gps_first in [true, false] {
            on_host(
                ex,
                opt,
                SENSORS,
                Default::default(),
                &[],
                Some(FEED),
                |rt| {
                    let f = |x| Data::F64(F64Bits::from_f64(x));
                    let expected = |fix, n, v, rate| {
                        Data::Tuple(vec![f(fix), Data::U64(n), f(v), f(rate)].into())
                    };
                    assert!(rt.program_output_value().unwrap().is_none());
                    if gps_first {
                        one(GPS, rt, 10.0).unwrap();
                        assert_eq!(output(rt), expected(11.0, 1, 0.0, 0.1));
                        one(IMU, rt, 2.0).unwrap();
                    } else {
                        one(IMU, rt, 2.0).unwrap();
                        assert_eq!(output(rt), expected(0.0, 0, 2.0, 0.0));
                        one(GPS, rt, 10.0).unwrap();
                    }
                    assert_eq!(output(rt), expected(11.0, 1, 2.0, 0.1));
                    FEED.submit(rt, [("row", 10.0), ("accel", 3.0)]).unwrap();
                    assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                    assert_eq!(output(rt), expected(11.0, 2, 5.0, 0.1));
                    let previous = output(rt);
                    let failed = one(GPS, rt, 0.0).unwrap_err();
                    assert!(failed.kind_message().contains("Arithmetic"), "{failed:?}");
                    assert_eq!(ex.take_error().as_deref(), Some("division by zero"));
                    assert_eq!(output(rt), previous);
                    one(GPS, rt, 10.0).unwrap();
                    assert_eq!(output(rt), expected(11.0, 3, 5.0, 0.1));
                },
            );
        }
    });
}

#[test]
fn temporal_recorded_turns_keep_observation_slots_when_gps_is_absent() {
    use mech_engine::__resident::{ActivationFacts, ResidentIntegrityMode, activate_external};
    use mech_runtime::{
        CapturedInputBatch, ResidentExternalCoordinator, ResidentExternalLimits,
        ResidentExternalReplayBootstrap,
    };
    let product = FEED
        .install(builder())
        .build_compiler()
        .unwrap()
        .compile_source_artifact(SENSORS)
        .unwrap();
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let mut rt = FEED.install(builder()).build().unwrap();
    FEED.grant(&mut rt);
    rt.load_bytecode_program(&bytes, Retained).unwrap();
    one(IMU, &mut rt, 2.0).unwrap();
    one(IMU, &mut rt, 3.0).unwrap();
    one(GPS, &mut rt, 10.0).unwrap();
    one(IMU, &mut rt, 4.0).unwrap();
    let evidence = rt.drain_resident_evidence().unwrap();
    let batches = &evidence.input_batches;
    assert_eq!(batches.len(), 4);
    assert_eq!(evidence.receipts.len(), 4);
    assert_eq!(
        batches
            .iter()
            .map(|(_, b)| b.facts.len())
            .collect::<Vec<_>>(),
        [1, 1, 2, 2]
    );
    let imu = &batches[0].1.facts[0];
    assert!(imu.trigger);
    let third = &batches[2].1.facts;
    assert_ne!(third[0].slot, imu.slot);
    assert!(third[0].trigger);
    assert_eq!(third[1].slot, imu.slot);
    assert!(!third[1].trigger);
    assert_eq!(third[1].payload_hash, batches[1].1.facts[0].payload_hash);
    let instance = activate_external(
        evidence.receipts[0].1.body.instance,
        artifact,
        &mech_stdlib::source_catalog(),
        &ActivationFacts::default(),
        ResidentIntegrityMode::Checked,
    )
    .unwrap();
    let mut replay = ResidentExternalCoordinator::new_replay(
        instance,
        artifact.clone().into(),
        ResidentExternalReplayBootstrap::default(),
        Retained,
        ResidentExternalLimits::default(),
    )
    .unwrap();
    for ((_, batch), (_, receipt)) in batches.iter().zip(&evidence.receipts) {
        if batch.facts.len() == 2 {
            let incomplete = CapturedInputBatch::new(vec![batch.facts[0].clone()]).unwrap();
            assert!(
                replay
                    .execute_replay_batch(Some(&incomplete), receipt)
                    .is_err()
            );
        }
        replay.execute_replay_batch(Some(batch), receipt).unwrap();
    }
    assert_eq!(
        replay.receipts().last().unwrap().1.body.state_hash,
        evidence.receipts.last().unwrap().1.body.state_hash
    );
}

#[cfg(all(feature = "resident-recovery", unix))]
#[test]
fn temporal_restart_before_first_gps_preserves_absence() {
    use mech_runtime::ResidentDurabilityPolicy::SynchronousDurable;
    let path = std::env::temp_dir().join(format!(
        "mech-temporal-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let limit = 4 * 1024 * 1024;
    let open = || {
        let mut rt = FEED.install(builder()).build().unwrap();
        FEED.grant(&mut rt);
        rt
    };
    let product = FEED
        .install(builder())
        .build_compiler()
        .unwrap()
        .compile_source_artifact(SENSORS)
        .unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    let mut first = open();
    first.create_resident_journal(&path, limit).unwrap();
    first
        .load_source_program(SENSORS, SynchronousDurable)
        .unwrap();
    one(IMU, &mut first, 2.0).unwrap();
    let pinned = output(&first);
    drop(first);

    let mut next = open();
    next.resume_resident_journal(&path, limit).unwrap();
    next.load_bytecode_program(&bytes, SynchronousDurable)
        .unwrap();
    assert_eq!(output(&next), pinned);
    one(IMU, &mut next, 3.0).unwrap();
    one(GPS, &mut next, 10.0).unwrap();
    let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
    assert_eq!(
        output(&next),
        Data::Tuple(vec![f(11.0), Data::U64(1), f(5.0), f(0.1)].into())
    );
    let evidence = next.drain_resident_evidence().unwrap();
    let batches = &evidence.input_batches;
    assert_eq!(batches.len(), 3);
    assert_eq!(batches[0].1.facts.len(), 1);
    assert_eq!(batches[1].1.facts.len(), 1);
    assert_eq!(batches[2].1.facts.len(), 2);
    assert_eq!(batches[0].1.facts[0].slot, batches[2].1.facts[1].slot);
    assert!(!batches[2].1.facts[1].trigger);
    drop(next);
    std::fs::remove_dir_all(path).unwrap();
}

#[test]
fn temporal_missing_active_or_shared_inputs_are_required() {
    use mech_engine::__resident::{
        ActivationFacts, ResidentIntegrityMode, ResidentExecutionError, activate_external,
    };
    let mut compiler = FEED.install(builder()).build_compiler().unwrap();
    let activate = |artifact| {
        activate_external(
            mech_core::ReactiveInstanceId::new(7, 1),
            artifact,
            &mech_stdlib::source_catalog(),
            &ActivationFacts::default(),
            ResidentIntegrityMode::Checked,
        )
        .unwrap()
    };
    let product = compiler.compile_source_artifact(SENSORS).unwrap();
    let mut instance = activate(product.artifact());
    let slots = instance.plan.turn_trigger_inputs.to_vec();
    assert_eq!(slots.len(), 2);
    for slot in slots {
        assert!(instance.plan.is_isolated_trigger_input(slot));
        assert!(matches!(
            instance.prepare_turn_values_with_activation_triggers(&[], &[slot]),
            Err(ResidentExecutionError::InputCount {
                expected: 2,
                actual: 0
            })
        ));
    }

    let shared = compiler
        .compile_source_artifact(
            r#"@feed := sensor://flight/events{:read(row<f64>), :read(accel<f64>)}
~total<f64> := 0
~> both { total += @feed/row + @feed/accel }
total
"#,
        )
        .unwrap();
    let joined = activate(shared.artifact());
    assert_eq!(joined.plan.turn_trigger_inputs.len(), 2);
    for slot in &joined.plan.turn_trigger_inputs {
        assert!(!joined.plan.is_isolated_trigger_input(*slot));
    }
}

#[test]
fn temporal_gps_sample_waits_for_the_tick_writer() {
    const CLOCK: SampleFeed = SampleFeed {
        fields: &["clock"],
        ..FEED
    };
    const SOURCES: SampleFeed = SampleFeed {
        fields: &["row", "clock"],
        ..FEED
    };
    const HELD: &str = r#"@feed := sensor://flight/events{:read(row<f64>), :read(clock<f64>)}
gps := @feed/row
tick := @feed/clock
~held<f64 ~ :on(tick)> := 0
~samples<u64> := 0
~ticks<u64> := 0
~> gps { samples += 1u64 }
~> tick {
  held = gps
  ticks += 1u64
}
(held,samples,ticks)
"#;
    review_composition::cpu(|ex, opt| {
        on_host(
            ex,
            opt,
            HELD,
            Default::default(),
            &[],
            Some(SOURCES),
            |rt| {
                let expected = |x, n, ticks| {
                    Data::Tuple(
                        vec![
                            Data::F64(mech_core::snapshot::F64Bits::from_f64(x)),
                            Data::U64(n),
                            Data::U64(ticks),
                        ]
                        .into(),
                    )
                };
                one(GPS, rt, 10.0).unwrap();
                assert_eq!(output(rt), expected(0.0, 1, 0));
                one(CLOCK, rt, 1.0).unwrap();
                assert_eq!(output(rt), expected(10.0, 1, 1));
                one(GPS, rt, 20.0).unwrap();
                assert_eq!(output(rt), expected(10.0, 2, 1));
                one(CLOCK, rt, 2.0).unwrap();
                assert_eq!(output(rt), expected(20.0, 2, 2));
                one(CLOCK, rt, 3.0).unwrap();
                assert_eq!(output(rt), expected(20.0, 2, 3));
            },
        );
    });
}
