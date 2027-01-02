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
    crate::each_recovery_executor(|ex, opt| {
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
fn temporal_inferred_minutes_cross_the_hour_divisor_without_changing_kind() {
    let source = include_str!("../../../engine/tests/fixtures/temporal/14-inferred-minutes.mec");
    crate::each_recovery_executor(|ex, opt| {
        on_routes(ex, opt, source, |rt| {
            for tick in 0..=3600 {
                if tick != 0 {
                    rt.step_active_program().unwrap();
                }
                if matches!(tick, 0 | 59 | 60 | 3599 | 3600) {
                    let minutes = output(rt);
                    assert_eq!(minutes, Data::U64(tick / 3600));
                    eprintln!("{} {opt:?} ticks={tick} minutes={minutes:?}", ex.name());
                }
            }
        });
    });
}

#[test]
fn temporal_reexported_named_results_keep_their_own_clock_on_every_route() {
    // T03, T10–T13 and T18. A named call and a pipe must bind the
    // fixed argument separately from the live array projection.
    let rates = r#"rate<u64> := 60
identity(x<u64>) => <u64> := x.
split(x<u64>, scale<u64 ~ :fixed>) => (base<u64 ~ :fixed>, elapsed<u64>) :=
  base := scale
  elapsed := x / scale.
<+ rate
<+ identity
<+ split"#;
    let relay = r#"+> hz := rates/rate
+> id := rates/identity
+> read := rates/split
<+ hz
<+ id
<+ read"#;
    let modules = [("rates", rates), ("relay", relay)];
    crate::each_recovery_executor(|ex, opt| {
        for call in [
            "relay/read(scale: relay/hz, x: relay/id(keep(row[1])))",
            "relay/id(keep(row[1])) |> relay/read(scale: relay/hz, x: _)",
        ] {
            let source = format!(
                r#"+> relay
keep(x<*T>) => <T> := x.
~counter<u64> := 0
~> tick {{ counter += 1u64 }}
row := [counter 0u64]
(divisor, seconds) := {call}
fixed<u64 ~ :fixed> := divisor
minutes<u64 ~ :on(tick)> := seconds / fixed
(fixed, seconds, minutes)"#
            );
            on_modules(ex, opt, &source, Default::default(), &modules, |rt| {
                for count in 0..=60 {
                    if count != 0 {
                        rt.step_active_program().unwrap();
                    }
                    assert_eq!(
                        output(rt),
                        Data::Tuple(
                            vec![
                                Data::U64(60),
                                Data::U64(count / 60),
                                Data::U64(count / 3600)
                            ]
                            .into()
                        ),
                        "{call} at {count}"
                    );
                }
            });
            for invalid in [
                source.replace(":= divisor", ":= seconds"),
                source.replace("scale: relay/hz", "scale: counter"),
            ] {
                reject_module(opt, &invalid, &modules, "requires :fixed");
            }
        }
    });
}

#[test]
fn temporal_counted_calls_check_the_seed_and_every_subsequent_input() {
    let source = r#"next(x<u64>) => <u64> := x + 1u64.
constant-step(x<u64 ~ :fixed>) => <u64 ~ :fixed> := x + 1u64.
replace(x<u64 ~ :fixed>, y<u64>) => <u64> := y.
~v := 0u64
~> tick { v += 1u64 }
seed<u64 ~ :on(tick)> := v |0> next
live<u64 ~ :on(tick)> := v |2> next
held<u64 ~ :fixed> := 5u64 |3> constant-step
observed := v
once<u64 ~ :on(tick)> := 1u64 |1> replace(_, observed)
variable<u64 ~ :on(tick)> := 1u64 |[observed]> next
(seed, live, held, once, variable)"#;
    crate::each_recovery_executor(|ex, opt| {
        on_routes(ex, opt, source, |rt| {
            for tick in 0..=2 {
                if tick != 0 {
                    rt.step_active_program().unwrap();
                }
                assert_eq!(
                    output(rt),
                    Data::Tuple(
                        vec![
                            Data::U64(tick),
                            Data::U64(tick + 2),
                            Data::U64(8),
                            Data::U64(tick),
                            Data::U64(tick + 1),
                        ]
                        .into()
                    )
                );
            }
        });
        // The first call is valid. A second one would feed live data
        // into the same fixed-only position.
        rejects(
            opt,
            &source.replace("|1> replace", "|2> replace"),
            "requires :fixed",
        );
        rejects(
            opt,
            &source.replace("variable<u64 ~ :on(tick)>", "variable<u64 ~ :fixed>"),
            "requires :fixed",
        );
        // A fixed actual at a call site cannot strengthen a plain formal
        // forwarded from the enclosing declaration.
        rejects(
            opt,
            r#"add(x<u64>, delta<u64 ~ :fixed>) => <u64> := x + delta.
shift(input<u64>) => <u64> := 1u64 |2> add(_, input).
out := shift(3u64)
out"#,
            "requires :fixed",
        );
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
    crate::each_recovery_executor(|ex, opt| {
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
                    assert!(ex.take_error().unwrap().contains("division by zero"));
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
    check_recorded_observations(FRESH);
    check_recorded_observations(&guarded_fix());
}

fn check_recorded_observations(source: &str) {
    use mech_engine::__resident::{ActivationFacts, ResidentIntegrityMode, activate_external};
    use mech_runtime::{
        CapturedInputBatch, ResidentExternalCoordinator, ResidentExternalLimits,
        ResidentExternalReplayBootstrap,
    };
    let product = FEED
        .install(builder())
        .build_compiler()
        .unwrap()
        .compile_source_artifact(source)
        .unwrap();
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let mut rt = FEED.install(builder()).build().unwrap();
    FEED.grant(&mut rt);
    rt.load_bytecode_program(&bytes, Retained).unwrap();
    one(IMU, &mut rt, 2.0).unwrap();
    one(IMU, &mut rt, 3.0).unwrap();
    GPS.submit_versioned(&rt, [("row", 10.)], Some(("row", 1)))
        .unwrap();
    rt.drain_host_inputs(1).unwrap();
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
    assert_eq!(third[0].sample_version.unwrap().get(), 1);
    assert!(batches[3].1.facts[0].sample_version.is_none());
    let mut instance = activate_external(
        evidence.receipts[0].1.body.instance,
        artifact,
        &mech_stdlib::source_catalog(),
        &ActivationFacts::default(),
        ResidentIntegrityMode::Checked,
    )
    .unwrap();
    let raw: Vec<_> = instance
        .plan
        .inputs
        .iter()
        .map(|input| {
            let fact = third
                .iter()
                .find(|f| f.slot == input.artifact_slot)
                .unwrap();
            mech_engine::__resident::CapturedValueInput {
                slot: input.slot,
                value: &fact.value,
            }
        })
        .collect();
    assert!(matches!(
        instance.prepare_turn_values_with_activation_triggers(&raw, &[third[0].slot]),
        Err(mech_engine::__resident::ResidentExecutionError::ExternalPublicationUnauthorized)
    ));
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
        if batch.facts[0].sample_version.is_some() {
            let mut facts = batch.facts.to_vec();
            facts[0].sample_version = None;
            let missing = CapturedInputBatch::new(facts).unwrap();
            assert_ne!(missing.batch_hash, batch.batch_hash);
            let mut changed = receipt.clone();
            changed.body.input_batch_hash = missing.batch_hash;
            let why = replay
                .execute_replay_batch(Some(&missing), &changed)
                .unwrap_err();
            assert!(why.kind_message().contains(":fresh(gps)"), "{why:?}");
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
        .compile_source_artifact(FRESH)
        .unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
    let mut first = open();
    first.create_resident_journal(&path, limit).unwrap();
    first
        .load_source_program(FRESH, SynchronousDurable)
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
    GPS.submit_versioned(&next, [("row", 10.)], Some(("row", 1)))
        .unwrap();
    next.drain_host_inputs(1).unwrap();
    let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
    assert_eq!(
        output(&next),
        Data::Tuple(vec![f(11.0), Data::U64(1), f(5.0)].into())
    );
    let after = output(&next);
    drop(next);
    let mut next = open();
    next.resume_resident_journal(&path, limit).unwrap();
    next.load_bytecode_program(&bytes, SynchronousDurable)
        .unwrap();
    assert_eq!(output(&next), after);
    let evidence = next.drain_resident_evidence().unwrap();
    let batches = &evidence.input_batches;
    assert_eq!(batches.len(), 3);
    assert_eq!(batches[0].1.facts.len(), 1);
    assert_eq!(batches[1].1.facts.len(), 1);
    assert_eq!(batches[2].1.facts.len(), 2);
    assert_eq!(batches[0].1.facts[0].slot, batches[2].1.facts[1].slot);
    assert!(!batches[2].1.facts[1].trigger);
    assert_eq!(batches[2].1.facts[0].sample_version.unwrap().get(), 1);
    GPS.submit_versioned(&next, [("row", 10.)], Some(("row", 1)))
        .unwrap();
    assert!(
        next.drain_host_inputs(1)
            .unwrap_err()
            .kind_message()
            .contains(":fresh(gps)")
    );
    assert_eq!(output(&next), after);
    GPS.submit_versioned(&next, [("row", 10.)], Some(("row", 2)))
        .unwrap();
    next.drain_host_inputs(1).unwrap();
    assert_eq!(
        output(&next),
        Data::Tuple(vec![f(11.), Data::U64(2), f(5.)].into())
    );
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
        assert!(joined.plan.can_omit_trigger_input(*slot, |_| false));
        assert!(!joined.plan.can_omit_trigger_input(*slot, |other| other != *slot));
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
    crate::each_recovery_executor(|ex, opt| {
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

const FRESH: &str = concat!(
    include_str!("../../../engine/tests/fixtures/temporal/10-fresh-consumer.mec"),
    r#"
@feed := sensor://flight/events{:read(row<f64>), :read(accel<f64>)}
gps := @feed/row
imu := @feed/accel
~fix<m> := 0
~calls<u64> := 0
~velocity<f64> := 0
~> gps {
  fix = correct(gps * 1<m>, 1<m>)
  calls += 1u64
}
~> imu { velocity += imu }
(fix, calls, velocity)
"#
);

#[test]
fn temporal_fresh_requires_an_attested_version_on_the_right_event() {
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, FRESH, Default::default(), &[], Some(FEED), |rt| {
            let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
            let expected = |n, v| Data::Tuple(vec![f(11.0), Data::U64(n), f(v)].into());
            assert!(rt.drain_host_inputs(1).unwrap().is_empty());
            assert!(rt.program_output_value().unwrap().is_none());
            GPS.submit_versioned(rt, [("row", 10.)], Some(("row", 1)))
                .unwrap();
            assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
            assert_eq!(output(rt), expected(1, 0.));
            one(IMU, rt, 2.).unwrap();
            assert_eq!(output(rt), expected(1, 2.));
            for witness in [None, Some(("row", 1)), Some(("accel", 2))] {
                FEED.submit_versioned(rt, [("row", 99.), ("accel", 7.)], witness)
                    .unwrap();
                let error = rt.drain_host_inputs(1).unwrap_err();
                assert!(error.kind_message().contains(":fresh(gps)"), "{error:?}");
                assert_eq!(output(rt), expected(1, 2.));
            }
            FEED.submit_versioned(rt, [("row", 10.), ("accel", 3.)], Some(("row", 2)))
                .unwrap();
            assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
            assert_eq!(output(rt), expected(2, 5.));
            for version in [3, 4] {
                GPS.submit_versioned(rt, [("row", 10.)], Some(("row", version)))
                    .unwrap();
            }
            assert_eq!(rt.drain_host_inputs(2).unwrap().len(), 1);
            assert_eq!(rt.drain_host_inputs(2).unwrap().len(), 1);
            assert_eq!(output(rt), expected(4, 5.));
        });
    });
}

#[test]
fn temporal_fresh_projection_survives_conversion_but_a_held_field_does_not() {
    let source = FRESH.replace(
        "fix = correct(gps * 1<m>, 1<m>)",
        "pair := (gps * 1<cm>, fix)\n  fix = correct(pair.1, 1<m>)",
    );
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                let f = |n| Data::F64(mech_core::snapshot::F64Bits::from_f64(n));
                for (version, reading, expected) in
                    [(1, 125., 2.25), (2, 125., 2.25), (3, 250., 3.5)]
                {
                    GPS.submit_versioned(rt, [("row", reading)], Some(("row", version)))
                        .unwrap();
                    assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                    assert_eq!(
                        output(rt),
                        Data::Tuple(vec![f(expected), Data::U64(version), f(0.)].into())
                    );
                    assert_eq!(rt.resident_production_probe().live_sample_checks, version);
                }
            },
        );
        for replacement in ["pair.2", "(gps > 0.0? | true => pair.1 | false => pair.2)"] {
            let invalid = source.replace("pair.1", replacement);
            let error = FEED
                .install(builder())
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .compile_source_artifact(&invalid)
                .err()
                .unwrap_or_else(|| panic!("accepted {invalid}"));
            assert!(
                error.kind_message().contains("requires :fresh(gps)"),
                "{invalid}: {error:?}"
            );
        }
    });
}

#[test]
fn temporal_filter_width_depends_on_the_mask_even_when_row_width_is_fixed() {
    let source = r#"+> sequence
~threshold := 0u64
~row<[u64]:1,3> := [1 2 3]
~> tick {
  threshold += 1u64
  row[1] = threshold
}
selected := [x | x <- row, x > threshold]
width<u64 ~ :constant> := row_length
count<u64 ~ :on(tick)> := selected_length
(width, count)"#;
    crate::each_recovery_executor(|ex, opt| {
        on_routes(ex, opt, source, |rt| {
            for (tick, count) in [3, 2, 1, 0, 0].into_iter().enumerate() {
                if tick != 0 {
                    rt.step_active_program().unwrap();
                }
                assert_eq!(
                    output(rt),
                    Data::Tuple(vec![Data::U64(3), Data::U64(count)].into())
                );
            }
        });
        rejects(
            opt,
            &source.replace(":on(tick)", ":fixed"),
            "requires :fixed",
        );
    });
}

#[test]
fn temporal_fresh_rejects_held_wrong_and_unguarded_paths() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let wrong = FRESH
            .replace("fix = correct(gps * 1<m>, 1<m>)", "fix = 0<m>")
            .replace("velocity += imu", "bad := correct(imu * 1<m>, 1<m>)");
        let error = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&wrong)
            .err()
            .expect("IMU does not establish GPS");
        assert!(
            error
                .kind_message()
                .contains("requires :fresh(gps), inferred :fresh(imu)"),
            "{error:?}"
        );
        for invalid in [
            FRESH.replace("gps * 1<m>", "fix"),
            FRESH.replace("gps * 1<m>", "imu * 1<m>"),
            FRESH.replace("gps * 1<m>", "1<m>"),
            FRESH.replace(
                "~> gps {",
                "both := (gps, imu)\n~> gps { seen := gps }\n~> both {",
            ),
        ] {
            let error = FEED
                .install(builder())
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .compile_source_artifact(&invalid)
                .err()
                .unwrap_or_else(|| panic!("accepted {invalid}"));
            let message = format!("{error:?}");
            assert!(
                message.contains("requires :fresh(gps)") && message.contains("temporal-contract"),
                "{invalid} {message}"
            );
        }
    }
}

#[test]
fn temporal_rejection_cannot_change_the_next_held_sample() {
    let source = FRESH.replace("velocity += imu", "velocity += gps");
    let mut rt = FEED.install(builder()).build().unwrap();
    FEED.grant(&mut rt);
    rt.load_source_program(&source, Retained).unwrap();
    GPS.submit_versioned(&rt, [("row", 10.)], Some(("row", 1)))
        .unwrap();
    rt.drain_host_inputs(1).unwrap();
    GPS.submit_versioned(&rt, [("row", 99.)], Some(("row", 1)))
        .unwrap();
    assert!(
        rt.drain_host_inputs(1)
            .unwrap_err()
            .kind_message()
            .contains(":fresh(gps)")
    );
    one(IMU, &mut rt, 1.).unwrap();
    let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
    assert_eq!(
        output(&rt),
        Data::Tuple(vec![f(11.), Data::U64(1), f(10.)].into())
    );
}

#[test]
fn temporal_obligation_survives_decoding_and_cannot_move_to_imu() {
    use mech_engine::{encode_program_artifact_sections, decode_program_artifact_sections};
    use serde_json::{Value, from_slice, to_vec};
    let mut compiler = FEED.install(builder()).build_compiler().unwrap();
    for options in [Optimizations::NONE, Optimizations::ALL] {
        compiler = compiler.with_graph_optimizations(options);
        let product = compiler.compile_source_artifact(FRESH).unwrap();
        let graph = product.artifact();
        let ordinary = compiler
            .compile_source_artifact(&FRESH.replace(" ~ :fresh(gps)", ""))
            .unwrap();
        assert_ne!(graph.revision(), ordinary.artifact().revision());
        assert_eq!(graph.nodes(), ordinary.artifact().nodes());
        assert_eq!(graph.slots(), ordinary.artifact().slots());
        let mut sections = encode_program_artifact_sections(graph).unwrap();
        let nodes: Value = from_slice(&sections.nodes).unwrap();
        assert_eq!(nodes["revision"], 20);
        let decoded = decode_program_artifact_sections(&sections).unwrap();
        assert_eq!(decoded.revision(), graph.revision());
        let names: Vec<_> = decoded
            .slots()
            .iter()
            .filter_map(|s| decoded.sample_producer(s.slot))
            .collect();
        assert_eq!(names.len(), 1);
        assert_eq!(names[0].1, "gps");
        let mut slots: Value = from_slice(&sections.slots).unwrap();
        let site = slots
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|s| !s["sample_producer"].is_null())
            .unwrap();
        site["sample_producer"][1] = Value::String("imu".into());
        sections.slots = to_vec(&slots).unwrap();
        assert!(decode_program_artifact_sections(&sections).is_err());
        for slot in slots.as_array_mut().unwrap() {
            slot.as_object_mut().unwrap().remove("sample_producer");
        }
        sections.slots = to_vec(&slots).unwrap();
        assert!(decode_program_artifact_sections(&sections).is_err());
    }
}

#[test]
fn temporal_restricted_view_accepts_one_sample_without_widening_the_grant() {
    let source = FRESH
        .replace(
            "gps := @feed/row",
            "@row := @feed{:read(row)}\ngps := @row/row",
        )
        .replace(
            "correct(gps * 1<m>, 1<m>)",
            "correct(correct(gps * 1<m>, 1<m>), 2<m>)",
        );
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                GPS.submit_versioned(rt, [("row", 10.)], Some(("row", 1)))
                    .unwrap();
                assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                assert_eq!(rt.resident_production_probe().live_sample_checks, 1);
                let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
                assert_eq!(
                    output(rt),
                    Data::Tuple(vec![f(13.), Data::U64(1), f(0.)].into())
                );
            },
        );
        let denied = source.replace("imu := @feed/accel", "imu := @row/accel");
        let mut rt = FEED.install(builder()).build().unwrap();
        rt.set_graph_optimizations(opt);
        // Both fields have a host grant. The row-only view is narrower.
        FEED.grant(&mut rt);
        let error = rt.load_source_program(&denied, Retained).unwrap_err();
        assert!(
            error
                .display_message()
                .contains("@row does not permit :read at accel"),
            "{error:?}"
        );
        assert_eq!(rt.resident_production_probe().live_sample_checks, 0);
    });
}

#[test]
fn temporal_fixed_owner_still_requires_an_explicit_argument() {
    let declared = r#"<ticket!> ::= <{serial<u64>}>
item<ticket ~ :fixed> := ticket({serial: 7u64})
read(t<ticket>) => <u64> := t.serial.
"#;
    crate::each_recovery_executor(|ex, opt| {
        let valid = format!("{declared}read(item)");
        on_declared(ex, opt, &valid, |rt| assert_eq!(output(rt), Data::U64(7)));
        let captured = format!("{declared}use(x<u64>) => <u64> := x + read(item).\nuse(1u64)");
        rejects(opt, &captured, "Pass live values and contexts explicitly");
    });
}

#[test]
fn temporal_link_needs_read_authority_and_the_promised_producer() {
    let swapped = FRESH.replace(
        "gps := @feed/row\nimu := @feed/accel",
        "gps := @feed/accel\nimu := @feed/row",
    );
    for opts in [Optimizations::NONE, Optimizations::ALL] {
        for (source, grant) in [(FRESH, false), (swapped.as_str(), true)] {
            let product = FEED
                .install(builder())
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opts)
                .compile_source_artifact(source)
                .unwrap();
            let bytes =
                mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
            for route in [Route::Source, Route::Artifact, Route::Bytecode] {
                let mut rt = FEED.install(builder()).build().unwrap();
                rt.set_graph_optimizations(opts);
                if grant {
                    FEED.grant(&mut rt);
                }
                let error = match route {
                    Route::Source => rt.load_source_program(source, Retained),
                    Route::Artifact => {
                        rt.load_compiled_program(product.artifact().clone(), Retained)
                    }
                    Route::Bytecode => rt.load_bytecode_program(&bytes, Retained),
                }
                .err()
                .expect("untrusted sample link");
                let reason = format!("{error:?}").to_lowercase();
                if grant {
                    assert!(reason.contains("provider does not attest"), "{reason}");
                } else {
                    assert!(
                        reason.contains("capability") || reason.contains("authority"),
                        "{reason}"
                    );
                }
                assert!(!reason.contains("panicked"));
            }
        }
    }
}

#[test]
fn temporal_capture_only_gps_needs_no_fallback_before_the_first_tick() {
    const HELD: &str = r#"@feed := sensor://flight/events{:read(row<f64>)}
sample := @feed/row
~held<f64 ~ :on(tick)> := 0
~ticks<u64> := 0
~> tick {
  held = sample
  ticks += 1u64
}
(held,ticks)
"#;
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, HELD, Default::default(), &[], Some(GPS), |rt| {
            let expected = |x, ticks| {
                Data::Tuple(
                    vec![
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(x)),
                        Data::U64(ticks),
                    ]
                    .into(),
                )
            };
            for (i, value) in [10.0, 20.0].into_iter().enumerate() {
                let before = rt.program_output_value().unwrap();
                GPS.submit(rt, [("row", value)]).unwrap();
                let outcomes = rt.drain_host_inputs(1).unwrap();
                assert_eq!(outcomes.len(), 1);
                assert!(outcomes[0].resident_turn.is_none());
                assert_eq!(rt.program_output_value().unwrap(), before);
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), expected(value, i as u64 + 1));
            }
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected(20.0, 3));
        });
    });
}

#[test]
fn temporal_live_guard_is_separate_from_numeric_work() {
    check_sample_work(FRESH, &FRESH.replace(" ~ :fresh(gps)", ""), false);
}

#[test]
fn temporal_joint_versions_guard_the_same_numeric_work() {
    let ordinary = JOINT
        .replace(" ~ {:fresh(gps), :fresh(imu)}", "")
        .replace(" ~ {:fresh(imu), :fresh(gps)}", "")
        .replace(" ~ :on(both)", "");
    check_sample_work(JOINT, &ordinary, true);
}

fn check_sample_work(qualified: &str, ordinary: &str, joint: bool) {
    crate::each_recovery_executor(|ex, opt| {
        let run = |source: &str, guarded: bool| {
            let traces = std::cell::RefCell::new(Vec::new());
            on_host(ex, opt, source, Default::default(), &[], Some(FEED), |rt| {
                ex.reset_stats();
                if joint {
                    FEED.submit_versions(
                        rt,
                        [("row", 10.), ("accel", 2.)],
                        [("row", 1), ("accel", 9)],
                    )
                    .unwrap();
                } else {
                    GPS.submit_versioned(rt, [("row", 10.)], Some(("row", 1)))
                        .unwrap();
                }
                rt.drain_host_inputs(1).unwrap();
                let s = ex.stats();
                let work = (
                    s.host_lanes,
                    s.dispatched_lanes,
                    s.dispatched_kernels,
                    s.device_readbacks,
                );
                let checks = rt.resident_production_probe().live_sample_checks;
                assert_eq!(checks, u64::from(guarded) * if joint { 2 } else { 1 });
                assert!(s.host_lanes + s.dispatched_lanes > 0);
                eprintln!(
                    "{} {} optimized={} route={} guard={} work={work:?}",
                    if joint { "both" } else { "gps" },
                    ex.name(),
                    opt.lanes,
                    ["source", "artifact", "bytecode"][traces.borrow().len()],
                    checks
                );
                traces.borrow_mut().push((work, output(rt)));
                if joint {
                    return;
                }
                one(IMU, rt, 1.).unwrap();
                assert_eq!(rt.resident_production_probe().live_sample_checks, checks);
                if guarded {
                    ex.reset_stats();
                    GPS.submit_versioned(rt, [("row", 10.)], Some(("row", 1)))
                        .unwrap();
                    assert!(
                        rt.drain_host_inputs(1)
                            .unwrap_err()
                            .kind_message()
                            .contains(":fresh(gps)")
                    );
                    let s = ex.stats();
                    assert_eq!(
                        (
                            s.host_lanes,
                            s.dispatched_lanes,
                            s.dispatched_kernels,
                            s.device_readbacks
                        ),
                        (0, 0, 0, 0)
                    );
                    assert_eq!(rt.resident_production_probe().live_sample_checks, 2);
                }
            });
            traces.into_inner()
        };
        assert_eq!(run(ordinary, false), run(qualified, true));
    });
}

#[test]
fn temporal_new_empty_row_is_a_sample_and_absence_is_not() {
    use mech_runtime::{RuntimeHostInput, RuntimeHostInputSource, RuntimeHostInputValue};
    const ROWS: SampleFeed = SampleFeed {
        base: "sensor://flight/events",
        fields: &["values"],
    };
    let source = r#"accept(x<[f64]:1,*n ~ :fresh(gps)>) => <[f64]:1,n ~ :fresh(gps)> := x.
@feed := sensor://flight/events{:read(values<[f64]:1,*>)}
gps := @feed/values
~row<[f64]:1,*> := [1 2]
~count<u64> := 0
~> gps {
  row = accept(gps)
  count += 1u64
}
(row,count)"#;
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, source, Default::default(), &[], Some(ROWS), |rt| {
            let key = RuntimeHostInputSource::new(ROWS.base, "values").unwrap();
            for (i, values) in [vec![1., 2.], vec![3., 4.], vec![], vec![], vec![5., 6., 7.]]
                .into_iter()
                .enumerate()
            {
                let version = i as u64 + 1;
                let payload = RuntimeHostInputValue::F64Matrix {
                    rows: 1,
                    columns: values.len(),
                    values: values.clone(),
                };
                let packet = RuntimeHostInput::single(key.clone(), payload)
                    .with_sample_version(key.clone(), version)
                    .unwrap();
                rt.authorize_resident_input(&key).unwrap();
                rt.ingress().submit(packet).unwrap();
                rt.drain_host_inputs(1).unwrap();
                let row = Data::Matrix(
                    values
                        .into_iter()
                        .map(|v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v)))
                        .collect(),
                );
                assert_eq!(
                    output(rt),
                    Data::Tuple(vec![row, Data::U64(version)].into())
                );
                assert!(rt.drain_host_inputs(1).unwrap().is_empty());
                assert_eq!(rt.resident_production_probe().live_sample_checks, version);
            }
        });
    });
}

#[test]
fn temporal_widening_a_fresh_result_slot_cannot_restore_its_promise() {
    let declarations = r#"<reader> := <(x<m ~ :fresh(gps)>) => m>
forward(x<m ~ :fresh(gps)>) => <m ~ :fresh(gps)> := x.
<+ forward
~read<reader> := forward
"#;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let mixed = format!(
            "{declarations}{}",
            FRESH.replace("correct(gps * 1<m>", "correct(read(gps * 1<m>)")
        );
        let err = compiler
            .compile_source_artifact(&mixed)
            .err()
            .expect("slot only promises the payload");
        assert!(
            err.kind_message().contains("requires :fresh(gps)"),
            "{err:?}"
        );
        let accepted = mixed.replace("correct(read(gps * 1<m>), 1<m>)", "read(gps * 1<m>)");
        compiler.compile_source_artifact(&accepted).unwrap();
    }
}

#[test]
fn temporal_fresh_allows_a_contribution_from_an_earlier_turn() {
    let displacement = FRESH
        .replace("~fix<m>", "~previous-position<m> := 0\n~fix<m>")
        .replace(
            "fix = correct(gps * 1<m>, 1<m>)",
            "current-position := gps * 1<m>\n  displacement := current-position - previous-position\n  fix = correct(displacement, 1<m>)\n  previous-position = current-position",
        );
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &displacement,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                // The bias is one metre. An equal, newly versioned reading
                // contributes a zero displacement and still enters the consumer.
                for (version, position, corrected) in [(1, 10., 11.), (2, 14., 5.), (3, 14., 1.)] {
                    GPS.submit_versioned(rt, [("row", position)], Some(("row", version)))
                        .unwrap();
                    assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                    assert_eq!(
                        output(rt),
                        Data::Tuple(
                            vec![
                                Data::F64(mech_core::snapshot::F64Bits::from_f64(corrected)),
                                Data::U64(version),
                                Data::F64(mech_core::snapshot::F64Bits::from_f64(0.)),
                            ]
                            .into()
                        )
                    );
                }
            },
        );
    });
}

#[test]
fn temporal_compound_contract_needs_both_the_change_bound_and_the_reading() {
    let qualified = FRESH.replace(":fresh(gps)", "{:on(gps), :fresh(gps)}");
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &qualified,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                GPS.submit_versioned(rt, [("row", 3.)], Some(("row", 1)))
                    .unwrap();
                rt.drain_host_inputs(1).unwrap();
                let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
                assert_eq!(
                    output(rt),
                    Data::Tuple(vec![f(4.), Data::U64(1), f(0.)].into())
                );
                GPS.submit(rt, [("row", 3.)]).unwrap();
                assert!(
                    rt.drain_host_inputs(1)
                        .unwrap_err()
                        .kind_message()
                        .contains(":fresh(gps)")
                );
            },
        );
    });
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for bad in [
            qualified.replace("gps * 1<m>", "1<m>"),
            qualified.replace(":on(gps)", ":on(imu)"),
            qualified.replace(":on(gps)", ":fresh(imu)"),
        ] {
            let error = FEED
                .install(builder())
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt)
                .compile_source_artifact(&bad)
                .err()
                .expect("one unsatisfied conjunct");
            assert!(
                error.kind_message().contains("temporal-contract"),
                "{bad}: {error:?}"
            );
        }
    }
}

const JOINT: &str =
    include_str!("../../../engine/tests/fixtures/temporal/15-joint-observations.mec");

#[test]
fn temporal_joint_event_requires_both_observations_on_the_same_attempt() {
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, JOINT, Default::default(), &[], Some(FEED), |rt| {
            let f = |x| Data::F64(mech_core::snapshot::F64Bits::from_f64(x));
            let send = |rt: &mut mech_runtime::MechRuntime, x, a, b| {
                FEED.submit_versions(rt, [("row", x), ("accel", 2.)], [("row", a), ("accel", b)])
                    .unwrap();
                rt.drain_host_inputs(1)
            };
            send(rt, 10., 1, 9).unwrap();
            assert_eq!(output(rt), f(12.));
            for (a, b, origin) in [(2, 9, "imu"), (1, 10, "gps")] {
                let err = send(rt, 11., a, b).unwrap_err();
                assert!(
                    err.kind_message().contains(&format!(":fresh({origin})")),
                    "{err:?}"
                );
                assert_eq!(output(rt), f(12.));
            }
            GPS.submit_versioned(rt, [("row", 11.)], Some(("row", 2)))
                .unwrap();
            let error = rt.drain_host_inputs(1).unwrap_err();
            assert!(error.kind_message().contains(":fresh(imu)"), "{error:?}");
            assert_eq!(output(rt), f(12.));
            send(rt, 11., 2, 10).unwrap();
            assert_eq!(output(rt), f(13.));
            // Equal counters on different clocks do not attest each other.
            // GPS 10 is new. IMU 10 was already committed above.
            let repeated = send(rt, 12., 10, 10).unwrap_err();
            assert!(
                repeated.kind_message().contains(":fresh(imu)"),
                "{repeated:?}"
            );
            assert_eq!(output(rt), f(13.));
            send(rt, 12., 10, 11).unwrap();
            assert_eq!(output(rt), f(14.));
            // Keep payloads and the numeric timestamp fixed. Only the clock
            // attesting that timestamp changes. Both payloads are present.
            for (clock, missing) in [("row", "imu"), ("accel", "gps")] {
                FEED.submit_versions(rt, [("row", 12.), ("accel", 2.)], [(clock, 12)]).unwrap();
                let err = rt.drain_host_inputs(1).unwrap_err();
                eprintln!("clock={clock} timestamp=12 {err:?}");
                assert!(err.kind_message().contains(&format!(":fresh({missing})")), "{err:?}");
                assert_eq!(output(rt), f(14.));
            }
            send(rt, 12., 12, 12).unwrap();
            assert_eq!(output(rt), f(14.));
            eprintln!(
                "joint {} optimized={} committed=(1,9)/12 refused=(2,9),(1,10),(2,absent) retained=12 retried=(2,10)/13 refused=(10,10) retried=(10,11)/14",
                ex.name(),
                opt.lanes
            );
        });
    });
}

#[test]
fn temporal_joint_other_trigger_cannot_bypass_a_single_protected_read() {
    let source = JOINT
        .replace("{:fresh(gps), :fresh(imu)}", ":fresh(gps)")
        .replace("{:fresh(imu), :fresh(gps)}", ":fresh(gps)");
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                FEED.submit_versions(rt, [("row", 1.), ("accel", 2.)], [("row", 1)])
                    .unwrap();
                rt.drain_host_inputs(1).unwrap();
                let prior = output(rt);
                IMU.submit(rt, [("accel", 3.)]).unwrap();
                let error = rt.drain_host_inputs(1).unwrap_err();
                assert!(error.kind_message().contains(":fresh(gps)"), "{error:?}");
                assert_eq!(output(rt), prior);
            },
        );
    });
}

#[test]
fn temporal_joint_event_does_not_supply_an_ignored_origin() {
    for source in [
        JOINT.replace("fix + delta", "fix"),
        JOINT.replace("fix + delta", "delta"),
        JOINT.replace("fix + delta", "0.0"),
        JOINT.replace(":on(both)", ":on(gps)"),
    ] {
        let error = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .compile_source_artifact(&source)
            .err()
            .expect("both contributions required");
        assert!(
            error.kind_message().contains("temporal-contract"),
            "{error:?}"
        );
    }
}

#[test]
fn temporal_joint_graph_preserves_each_origin_and_requires_the_linked_activation() {
    use mech_engine::{decode_program_artifact_sections, encode_program_artifact_sections};
    use serde_json::{Value, from_slice, to_vec};
    for opts in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opts);
        // Supplying both parameters directly admits entry checks (v21).
        // Summing before the consumer can fail and needs ordered checks.
        let direct = JOINT
            .replace(
                "fuse(x<f64 ~ {:fresh(gps), :fresh(imu)}>)",
                "fuse(x<f64 ~ :fresh(gps)>, y<f64 ~ :fresh(imu)>)",
            )
            .replace(":= x.", ":= x + y.")
            .replace("fuse(fix + delta)", "fuse(fix, delta)");
        for (source, revision) in [(&*direct, 21), (JOINT, 22)] {
            let product = compiler.compile_source_artifact(source).unwrap();
            let artifact = product.artifact();
            let mut sections = encode_program_artifact_sections(artifact).unwrap();
            let nodes: Value = from_slice(&sections.nodes).unwrap();
            assert_eq!(nodes["revision"], revision);

        let decoded = decode_program_artifact_sections(&sections).unwrap();
        let mut pairs = decoded
            .slots()
            .iter()
            .filter_map(|slot| {
                Some((
                    decoded.sample_producer(slot.slot)?,
                    decoded.sample_activation(slot.slot)?,
                ))
            })
            .collect::<Vec<_>>();
        pairs.sort();
        assert_eq!(
            pairs,
            [
                (("main", "gps"), ("main", "both")),
                (("main", "imu"), ("main", "both"))
            ]
        );
        let mut slots: Value = from_slice(&sections.slots).unwrap();
        let entry = slots
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|s| !s["sample_activation"].is_null())
            .unwrap();
        entry.as_object_mut().unwrap().remove("sample_activation");
        sections.slots = to_vec(&slots).unwrap();
        assert!(decode_program_artifact_sections(&sections).is_err());

        // Keep the individual event identities and the host driver. Remove
        // just the declaration that the joint activation supplies both.
        let mut rt = builder()
            .input_driver(FEED)
            .resource_provider(Box::new(GPS))
            .build()
            .unwrap();
        FEED.grant(&mut rt);
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&decoded).unwrap();
        let error = rt
            .load_bytecode_program(&bytes, Retained)
            .err()
            .expect("unattested joint activation");
        assert!(
            error.kind_message().contains("provider does not attest"),
            "{error:?}"
        );
        }
    }
}

fn guarded_fix() -> String {
    FRESH.replace(
        "fix = correct(gps * 1<m>, 1<m>)",
        "fix = (gps > 0.0)? | true => correct(gps * 1<m>, 1<m>) | false => 0<m>.",
    )
}

#[test]
fn temporal_public_finalization_requires_the_protected_observation() {
    use mech_engine::{
        ArtifactBuildError, ProgramArtifact, ProgramArtifactDraft,
        decode_program_artifact_sections, encode_program_artifact_sections,
    };

    let structural = |a: &ProgramArtifact| ProgramArtifactDraft {
        schemas: a.schemas().clone(),
        constants: a.constants().clone(),
        contracts: a.contracts().clone(),
        requirements: a.requirements().clone(),
        inputs: a.inputs().into(),
        slots: a.slots().into(),
        nodes: a.nodes().into(),
        bindings: a.bindings().into(),
        outputs: a.outputs().into(),
        constraints: a.constraints().into(),
        compute_regions: a.compute_regions().into(),
    };
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let source = compiler.compile_source_artifact(&guarded_fix()).unwrap();
        let sections = encode_program_artifact_sections(source.artifact()).unwrap();
        let decoded = decode_program_artifact_sections(&sections).unwrap();
        assert_eq!(decoded.revision(), source.artifact().revision());
        assert_eq!(
            decoded
                .slots()
                .iter()
                .filter(|s| decoded.sample_at_use(s.slot))
                .count(),
            1
        );
        assert!(matches!(
            structural(&decoded).finalize(),
            Err(ArtifactBuildError::InvalidControl {
                reason: "protected sample use without a linked observation",
                ..
            })
        ));

        // Without a protected consumer the same resource reads are valid.
        let plain = guarded_fix().replace(" ~ :fresh(gps)", "");
        let unprotected = compiler.compile_source_artifact(&plain).unwrap();
        let result = structural(unprotected.artifact()).finalize().unwrap();
        let sections = encode_program_artifact_sections(&result).unwrap();
        let decoded = decode_program_artifact_sections(&sections).unwrap();
        assert_eq!(decoded.revision(), result.revision());
    }
}

#[test]
fn temporal_corrupt_sample_or_selector_is_refused_before_use() {
    use mech_engine::{
        ArtifactBuildError, ArtifactBytecodeError as Error, decode_program_artifact_sections,
        encode_program_artifact_sections,
    };
    use serde_json::{Value, from_slice, to_vec};
    let source = format!(
        r#"up(x<f64>) => <f64> := x + 11.0.
down(x<f64>) => <f64> := 22.0 / x.
<+ up
<+ down
~left<f64 => f64> := up
~right<f64 => f64> := down
{}"#,
        guarded_fix().replace(
            "(fix, calls, velocity)",
            "(fix, calls, velocity, left(2.0), right(4.0))"
        )
    );
    for options in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(options);
        let product = compiler.compile_source_artifact(&source).unwrap();
        let mut wire = encode_program_artifact_sections(product.artifact()).unwrap();
        let original = decode_program_artifact_sections(&wire).unwrap();
        assert_eq!(original.revision(), product.artifact().revision());
        let mut nodes: Value = from_slice(&wire.nodes).unwrap();
        assert_eq!(nodes["revision"], 22);
        nodes["revision"] = Value::from(20);
        let intact = std::mem::replace(&mut wire.nodes, to_vec(&nodes).unwrap());
        assert!(matches!(
            decode_program_artifact_sections(&wire),
            Err(Error::InvalidWireTag {
                section: "graph revision",
                tag: 20
            })
        ));
        wire.nodes = intact;
        let slots: Vec<Value> = from_slice(&wire.slots).unwrap();
        let gps = slots
            .iter()
            .position(|s| s["sample_at_use"] == true)
            .unwrap();
        assert_eq!(slots[gps]["sample_producer"][1], "gps");
        let mut missing = slots.clone();
        missing[gps]
            .as_object_mut()
            .unwrap()
            .remove("sample_producer");
        wire.slots = to_vec(&missing).unwrap();
        assert!(matches!(
            decode_program_artifact_sections(&wire),
            Err(Error::InvalidWireTag {
                section: "observation activation without producer",
                ..
            })
        ));
        let mut redirected = slots.clone();
        redirected[gps]["sample_producer"][1] = Value::from("imu");
        wire.slots = to_vec(&redirected).unwrap();
        let error = decode_program_artifact_sections(&wire).unwrap_err();
        assert!(
            matches!(error, Error::Artifact(ArtifactBuildError::InvalidSlotRole{slot}) if slot == original.slots()[gps].slot),
            "{error:?}"
        );
        let mut exchanged = slots;
        let mut selectors = exchanged.iter_mut().filter(|s| s["callback"].is_object());
        let a = selectors.next().unwrap();
        let b = selectors.next().unwrap();
        assert_eq!(a["schema"], b["schema"]);
        assert_ne!(a["callback"], b["callback"]);
        std::mem::swap(&mut a["callback"], &mut b["callback"]);
        wire.slots = to_vec(&exchanged).unwrap();
        // The existing graph revision commits the exact callback table.
        assert!(matches!(
            decode_program_artifact_sections(&wire),
            Err(Error::InvalidWireTag {
                section: "opaque revision",
                ..
            })
        ));
    }
}

#[test]
fn temporal_guarded_obligation_requires_its_linked_slot_and_wire_revision() {
    use mech_engine::{decode_program_artifact_sections, encode_program_artifact_sections};
    use serde_json::{Value, from_slice, to_vec};
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let compiled = compiler.compile_source_artifact(&guarded_fix()).unwrap();
        let mut sections = encode_program_artifact_sections(compiled.artifact()).unwrap();
        let decoded = decode_program_artifact_sections(&sections).unwrap();
        assert_eq!(
            decoded
                .slots()
                .iter()
                .filter(|s| decoded.sample_at_use(s.slot))
                .count(),
            1
        );
        let mut nodes: Value = from_slice(&sections.nodes).unwrap();
        assert_eq!(nodes["revision"], 22);
        // Retaining the slot is insufficient if the protected consumer
        // lost its check or its identity was changed.
        fn replace_site(value: &mut Value, replacement: &Value) -> usize {
            match value {
                Value::Object(entries) if entries.contains_key("RequireCurrent") => {
                    *value = replacement.clone();
                    1
                }
                Value::Object(entries) => entries
                    .values_mut()
                    .map(|v| replace_site(v, replacement))
                    .sum(),
                Value::Array(values) => values
                    .iter_mut()
                    .map(|v| replace_site(v, replacement))
                    .sum(),
                _ => 0,
            }
        }
        let original = sections.nodes.clone();
        for replacement in [
            Value::from("Assert"),
            serde_json::json!({"RequireCurrent":["sensor://flight/events","imu"]}),
        ] {
            let mut malformed = nodes.clone();
            assert_eq!(replace_site(&mut malformed, &replacement), 1);
            sections.nodes = to_vec(&malformed).unwrap();
            assert!(decode_program_artifact_sections(&sections).is_err());
        }
        nodes["revision"] = Value::from(20);
        sections.nodes = to_vec(&nodes).unwrap();
        assert!(decode_program_artifact_sections(&sections).is_err());
        sections.nodes = original;
        let mut slots: Value = from_slice(&sections.slots).unwrap();
        for slot in slots.as_array_mut().unwrap() {
            slot.as_object_mut().unwrap().remove("sample_at_use");
        }
        sections.slots = to_vec(&slots).unwrap();
        assert!(decode_program_artifact_sections(&sections).is_err());
    }
}

#[test]
fn temporal_only_dominating_checks_reuse_a_live_observation() {
    let call = "correct(gps * 1<m>, 1<m>)";
    let repeated = guarded_fix().replace(call, &format!("correct({call}, 1<m>)"));
    let siblings = guarded_fix().replace("false => 0<m>", &format!("false => {call}"));
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        for (source, count) in [(&repeated, 1), (&siblings, 2)] {
            let product = compiler.compile_source_artifact(source).unwrap();
            let sections =
                mech_engine::encode_program_artifact_sections(product.artifact()).unwrap();
            let nodes = std::str::from_utf8(&sections.nodes).unwrap();
            assert_eq!(nodes.matches("\"RequireCurrent\"").count(), count);
        }
    }
}

#[test]
fn temporal_dormant_branch_does_not_require_a_current_version() {
    let source = guarded_fix();
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
                let expected = |x, n| Data::Tuple(vec![f(x), Data::U64(n), f(0.)].into());
                one(GPS, rt, -1.).expect("the guarded call is dormant");
                assert_eq!(rt.resident_production_probe().live_sample_checks, 0);
                assert_eq!(output(rt), expected(0., 1));
                let error = one(GPS, rt, 10.).expect_err("the selected call needs a version");
                assert!(error.kind_message().contains(":fresh(gps)"), "{error:?}");
                assert_eq!(output(rt), expected(0., 1));
                GPS.submit_versioned(rt, [("row", 10.)], Some(("row", 1)))
                    .unwrap();
                rt.drain_host_inputs(1).unwrap();
                assert_eq!(output(rt), expected(11., 2));
                GPS.submit_versioned(rt, [("row", -1.)], Some(("row", 1)))
                    .unwrap();
                let replay = rt.drain_host_inputs(1).unwrap_err();
                assert!(replay.kind_message().contains("committed version"),"{replay:?}");
                assert_eq!(output(rt), expected(11., 2));
                one(GPS,rt,-1.).expect("an unversioned packet may take the dormant branch");
                assert_eq!(output(rt), expected(0., 3));
                assert_eq!(rt.resident_production_probe().live_sample_checks, 2);
                GPS.submit_versioned(rt, [("row", 10.)], Some(("row", 1)))
                    .unwrap();
                assert!(
                    rt.drain_host_inputs(1)
                        .unwrap_err()
                        .kind_message()
                        .contains(":fresh(gps)")
                );
                assert_eq!(output(rt), expected(0., 3));
            },
        );
    });
}

#[test]
fn temporal_earlier_failure_precedes_a_protected_call() {
    for source in [
        FRESH.replace("fix = correct", "checked := 1.0 / gps\n  fix = correct"),
        FRESH.replace("gps * 1<m>", "(1.0 / gps) * 1<m>"),
        FRESH
            .replace("bias<m ~ :constant>", "bias<m>")
            .replace("1<m>, 1<m>)", "1<m>, (1.0 / gps) * 1<m>)"),
    ] {
        crate::each_recovery_executor(|ex, opt| {
            on_host(
                ex,
                opt,
                &source,
                Default::default(),
                &[],
                Some(FEED),
                |rt| {
                    let error = one(GPS, rt, 0.).expect_err("division must fail first");
                    assert!(error.kind_message().contains("Arithmetic"), "{error:?}");
                    assert!(ex.take_error().unwrap().contains("division by zero"));
                    assert_eq!(rt.resident_production_probe().live_sample_checks, 0);
                    assert!(rt.program_output_value().unwrap().is_none());
                    let error = one(GPS, rt, 2.).expect_err("the selected call needs a version");
                    assert!(error.kind_message().contains(":fresh(gps)"), "{error:?}");
                    GPS.submit_versioned(rt, [("row", 10.)], Some(("row", 1)))
                        .unwrap();
                    rt.drain_host_inputs(1).unwrap();
                },
            );
        });
    }
}

#[test]
fn temporal_direct_and_joint_activations_can_share_one_sample() {
    let source = JOINT
        .replace(
            "@feed :=",
            "read(x<f64 ~ :fresh(gps)>) => <f64> := x.\n@feed :=",
        )
        .replace(
            "~total",
            "gps := @feed/row\n~single<f64> := 0\n~> gps { single = read(gps) }\n~total",
        )
        .replace("\nanswer\n", "\n(single, answer)\n");
    crate::each_recovery_executor(|ex, opt| {
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                FEED.submit_versions(rt, [("row", 3.), ("accel", 4.)], [("row", 1), ("accel", 2)])
                    .unwrap();
                rt.drain_host_inputs(1).unwrap();
                let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
                let prior = Data::Tuple(vec![f(3.), f(7.)].into());
                assert_eq!(output(rt), prior);
                assert_eq!(rt.resident_production_probe().live_sample_checks, 2);
                FEED.submit_versions(rt, [("row", 3.), ("accel", 5.)], [("row", 1), ("accel", 3)])
                    .unwrap();
                assert!(
                    rt.drain_host_inputs(1)
                        .unwrap_err()
                        .kind_message()
                        .contains(":fresh(gps)")
                );
                assert_eq!(output(rt), prior);
                FEED.submit_versions(rt, [("row", 3.), ("accel", 5.)], [("row", 2), ("accel", 3)])
                    .unwrap();
                rt.drain_host_inputs(1).unwrap();
                assert_eq!(output(rt), Data::Tuple(vec![f(3.), f(8.)].into()));
            },
        );
    });
}

#[test]
fn temporal_suspended_payload_keeps_its_value_and_loses_its_proof() {
    let carry = r#"#Carry(x<m>) => <m>
  | :Start(x<m>)
  | :Saved(x<m>).
#Carry(x) -> :Start(x)
  :Start(x) ~> :Saved(x)
  :Saved(x) => x.
"#;
    let source = format!(
        "{carry}{}",
        guarded_fix().replace("(fix, calls, velocity)", "#Carry(fix)")
    );
    let stale = source.replace(":Saved(x) => x.", ":Saved(x) => correct(x, 1<m>).");
    crate::each_recovery_executor(|ex, opt| {
        let error = FEED
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&stale)
            .err()
            .expect("a saved value is not a current observation");
        assert!(
            error.kind_message().contains("requires :fresh(gps)"),
            "{error:?}"
        );
        let document = declared_document(&source);
        on_resolved_input(
            ex,
            opt,
            &source,
            Default::default(),
            builder,
            Some(FEED),
            Some(&document),
            |rt| {
                let f = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
                GPS.submit_versioned(rt, [("row", 6.)], Some(("row", 1)))
                    .unwrap();
                rt.drain_host_inputs(1).unwrap();
                assert_eq!(output(rt), f(7.));
                assert_eq!(rt.resident_production_probe().live_sample_checks, 1);
                GPS.submit_versioned(rt, [("row", 6.)], Some(("row", 1)))
                    .unwrap();
                let error = rt.drain_host_inputs(1).unwrap_err();
                assert!(error.kind_message().contains(":fresh(gps)"), "{error:?}");
                assert_eq!(output(rt), f(7.));
                GPS.submit_versioned(rt, [("row", 7.)], Some(("row", 2)))
                    .unwrap();
                rt.drain_host_inputs(1).unwrap();
                assert_eq!(output(rt), f(8.));
                // The duplicate failed admission before it could reach a use.
                assert_eq!(rt.resident_production_probe().live_sample_checks, 2);
            },
        );
    });
}

#[test]
fn temporal_ekf_and_array_orbits_keep_their_payloads_and_work() {
    const EKF: &str = include_str!("../../../../examples/draft16/ekf.mec");
    const ARRAYS: &str = include_str!("../../../../examples/draft16/n-body-arrays.mec");
    let ekf = qualify(
        EKF,
        &[
            ("dt<s>", "dt<s ~ :constant>"),
            ("~x<m>", "~x<m ~ :on(tick)>"),
            ("~y<m>", "~y<m ~ :on(tick)>"),
        ],
    );
    let arrays = qualify(
        ARRAYS,
        &[
            ("step<yr>", "step<yr ~ :constant>"),
            ("mu<parameters>", "mu<parameters ~ :fixed>"),
            ("~x<positions>", "~x<positions ~ :on(tick)>"),
        ],
    );
    for (name, ordinary, qualified) in [("ekf", EKF, ekf), ("orbits", ARRAYS, arrays)] {
        let reference = std::cell::RefCell::new(None);
        crate::each_recovery_executor(|ex, opt| {
            let mut compiler = builder()
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt);
            let plain = compiler.compile_source_artifact(ordinary).unwrap();
            let checked = compiler.compile_source_artifact(&qualified).unwrap();
            let (a, b) = (plain.artifact(), checked.artifact());
            assert_eq!(
                a.kernel_operation_references(),
                b.kernel_operation_references()
            );
            assert_eq!(a.operation_references(), b.operation_references());
            assert_eq!(a.nodes().len(), b.nodes().len());
            assert_eq!(a.slots().len(), b.slots().len());
            assert_eq!(a.constants().len(), b.constants().len());
            assert_eq!(a.schemas().len(), b.schemas().len());
            for (left, right) in a.schemas().entries().zip(b.schemas().entries()) {
                assert_eq!(left.canonical_bytes(), right.canonical_bytes());
            }
            let run = |source: &str, annotated| {
                let traces = std::cell::RefCell::new(Vec::new());
                let mut config = mech_runtime::RuntimeConfig::default();
                if ex.name() == "gpu" {
                    config.limits.max_turn_duration_ms = Some(60_000);
                }
                let selected = if annotated { b } else { a };
                on_products(ex, opt, source, config, builder, None, None, |rt, load| {
                    assert_eq!(load.graph.revision(), selected.revision());
                    let mut trajectory = vec![output(rt)];
                    ex.reset_stats();
                    let snapshot = |rt: &mech_runtime::MechRuntime| trajectory.push(output(rt));
                    if name == "orbits" {
                        crate::typed_physics::orbits::check_arrays(rt, snapshot);
                    } else {
                        crate::typed_physics::check_ekf(rt, 3, snapshot);
                    }
                    let stats = ex.stats();
                    assert_float_dispatch(ex);
                    assert_eq!(rt.resident_production_probe().live_sample_checks, 0);
                    assert_ne!(trajectory.first(), trajectory.last());
                    if name == "orbits" {
                        assert_eq!(stats.host_lanes + stats.dispatched_lanes, 3420);
                        assert_eq!(stats.calls.iter().sum::<usize>(), 90);
                    }
                    let mut expected = reference.borrow_mut();
                    assert_eq!(
                        expected.get_or_insert_with(|| trajectory.clone()),
                        &trajectory,
                        "{name} {} {opt:?}",
                        ex.name()
                    );
                    let mut rows = traces.borrow_mut();
                    load.record(ex,opt,name,if annotated{"qualified"}else{"plain"},serde_json::json!({
                        "ticks":trajectory.len()-1,"checks":rt.resident_production_probe().live_sample_checks,
                        "total_lanes":stats.host_lanes+stats.dispatched_lanes,"host":stats.host_lanes,
                        "dispatched":stats.dispatched_lanes,"dispatches":stats.dispatched_kernels,
                        "readbacks":stats.device_readbacks,"calls":stats.calls.iter().sum::<usize>(),
                        "by_op":stats.calls,"plans":stats.binary_plans,"hoisted":stats.hoisted_lanes
                    }));
                    rows.push((
                        stats.calls,
                        stats.host_lanes,
                        stats.dispatched_lanes,
                        stats.dispatched_kernels,
                        stats.device_readbacks,
                        stats.binary_plans,
                        stats.hoisted_lanes,
                    ));
                });
                let rows = traces.into_inner();
                assert_eq!(rows.len(), 3);
                assert!(rows.iter().all(|r| r == &rows[0]));
                rows
            };
            assert_eq!(run(ordinary, false), run(&qualified, true));
        });
    }
}

#[test]
fn temporal_callback_replacement_preserves_the_last_compatible_target() {
    const PROGRAM: &str = r#"<reader> := <(x<u64 ~ :on(tick)>) => u64>
any-time(x<u64>) => <u64> := x + 1u64.
each-tick(x<u64 ~ :on(tick)>) => <u64> := x + 2u64.
only-fixed(x<u64 ~ :fixed>) => <u64> := x + 3u64.
<+ any-time
<+ each-tick
<+ only-fixed
~read<reader> := any-time
~n<u64> := 0
~> tick { n = read(n) }
n
"#;
    crate::each_recovery_executor(|ex, opt| {
        for open in [false, true] {
            let source = if open {
                PROGRAM.replace("<reader> := <(x<u64 ~ :on(tick)>)", "<reader> := <(x<u64>)")
            } else {
                PROGRAM.to_owned()
            };
            on_routes(ex, opt, &source, |rt| {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U64(1));
                assert_eq!(
                    rt.select_callback("read", "main", "each-tick").is_ok(),
                    !open
                );
                assert!(rt.select_callback("read", "main", "only-fixed").is_err());
                rt.step_active_program().unwrap();
                let n = if open { 2 } else { 3 };
                assert_eq!(output(rt), Data::U64(n));
                rt.select_callback("read", "main", "any-time").unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U64(n + 1));
            });
        }
    });
}

const RETURNS: &str = r#"<reader> := <(x<u64>) => u64 ~ :constant>
first(x<u64>) => <u64 ~ :constant> := 11u64.
second(x<u64>) => <u64 ~ :constant> := 22u64.
weaker(x<u64>) => <u64 ~ :fixed> := 33u64.
<+ first
<+ second
<+ weaker
"#;

#[test]
fn temporal_callback_selection_is_a_dependency_even_for_constant_returns() {
    let dynamic =
        format!("{RETURNS}~read<reader> := first\n~n<u64> := 0\n~> tick {{ n = read(n) }}\nn");
    let static_call =
        format!("{RETURNS}read<reader> := first\nn<u64 ~ :constant> := read(0u64)\nn");
    let changing = format!("{RETURNS}~read<reader> := first\nn<u64 ~ :fixed> := read(0u64)\nn");
    crate::each_recovery_executor(|ex, opt| {
        on_routes(ex, opt, &static_call, |rt| {
            assert_eq!(output(rt), Data::U64(11))
        });
        on_routes(ex, opt, &dynamic, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(11));
            rt.select_callback("read", "main", "second").unwrap();
            assert!(rt.select_callback("read", "main", "weaker").is_err());
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(22));
        });
        rejects(opt, &changing, "requires :fixed");
        rejects(
            opt,
            &changing.replace(":fixed> := read", ":constant> := read"),
            "requires :constant",
        );
    });
}

#[test]
fn temporal_selected_callback_inherits_the_selector_clock() {
    let prefix = format!(
        r#"{RETURNS}run(f<reader>) => <u64> := f(0u64).
@feed := sensor://flight/events{{:read(row<f64>)}}
gps := @feed/row
~flag<bool> := false
~> gps {{ flag = gps > 0.0 }}
"#
    );
    crate::each_recovery_executor(|ex, opt| {
        for choice in [
            "read<reader> := (flag? | true => first | false => second)\nn<u64 ~ :on(gps)> := read(0u64)",
            "read<reader> := flag? | true => first | false => second.\nn<u64 ~ :on(gps)> := read(0u64)",
            "left<reader> := first\nread<reader> := flag? | true => left | * => second.\nn<u64 ~ :on(gps)> := run(read)",
            "n<u64 ~ :on(gps)> := run((flag? | true => first | false => second))",
        ] {
            let source = format!("{prefix}{choice}\nn");
            on_host(ex, opt, &source, Default::default(), &[], Some(GPS), |rt| {
                // The match owns the selection. A host cannot overwrite it.
                assert!(rt.select_callback("read", "main", "second").is_err());
                for (x, n) in [(1., 11), (-1., 22), (2., 11)] {
                    one(GPS, rt, x).unwrap();
                    assert_eq!(output(rt), Data::U64(n));
                }
            });
            for (bad, diagnostic) in [
                (
                    choice.replace(":on(gps)", ":fixed"),
                    "requires :fixed, inferred :on(gps)",
                ),
                (
                    choice.replace("=> second", "=> weaker"),
                    "incompatible callback parameters",
                ),
            ] {
                let invalid = format!("{prefix}{bad}\nn");
                let error = GPS
                    .install(builder())
                    .build_compiler()
                    .unwrap()
                    .with_graph_optimizations(opt)
                    .compile_source_artifact(&invalid)
                    .err()
                    .expect("selection must preserve the slot contract and the GPS dependency");
                assert!(error.kind_message().contains(diagnostic), "{error:?}");
            }
        }
    });
}

#[test]
fn temporal_explicit_callback_widening_forgets_the_body_clock() {
    let prefix = r#"increment(x<f64>) => <f64> := x + 11.0.
divide(x<f64>) => <f64> := 22.0 / x.
@feed := sensor://flight/events{:read(row<f64>)}
gps := @feed/row
~flag<bool> := false
~> gps { flag = gps >= 0.0 }
"#;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = GPS
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let direct = format!(
            "{prefix}n<f64 ~ :on(gps)> := (flag? | true => increment(2.0) | false => divide(2.0))\nn"
        );
        compiler.compile_source_artifact(&direct).unwrap();
        // The literal isolates widening from the timing of a raw provider read.
        for argument in ["2.0", "gps"] {
            let invalid = format!(
                "{prefix}chosen<f64 => f64> := (flag? | true => increment | false => divide)\nn<f64 ~ :on(gps)> := chosen({argument})\nn"
            );
            let error = compiler
                .compile_source_artifact(&invalid)
                .err()
                .expect("an explicit slot must forget undeclared result guarantees");
            assert!(
                error
                    .kind_message()
                    .contains("n requires :on(gps), inferred unrestricted"),
                "{error:?}"
            );
        }
    }
}

#[test]
fn temporal_callback_uses_the_concrete_specialization_of_a_generic_arm() {
    let source = r#"identity(x<*T>) => <T> := x.
other(x<f64>) => <f64> := 99.0.
~flag<bool> := true
~> tick { flag = false }
chosen<f64 => f64> := (flag? | true => identity | false => other)
result := chosen(2.0)
result"#;
    crate::each_recovery_executor(|ex, opt| {
        on_routes(ex, opt, source, |rt| {
            let expected = |value| Data::F64(mech_core::snapshot::F64Bits::from_f64(value));
            assert_eq!(output(rt), expected(2.));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected(99.));
        });
    });
}

#[test]
fn temporal_inferred_callback_uses_the_exported_target_origin() {
    let east = "apply(x<f64>) => <f64> := x + 11.0.\n<+ apply";
    let west = "apply(x<f64>) => <f64> := 22.0 / x.\n<+ apply";
    let relay = r#"+> left := east/apply
+> right := west/apply
<+ left
<+ right"#;
    let source = r#"+> relay
~flag<bool> := true
~> tick { flag = false }
chosen := (flag? | true => relay/left | false => relay/right)
n<f64 ~ :on(tick)> := chosen(2.0)
n"#;
    let modules = [("east", east), ("west", west), ("relay", relay)];
    crate::each_recovery_executor(|ex, opt| {
        on_modules(ex, opt, source, Default::default(), &modules, |rt| {
            let expected = |value| Data::F64(mech_core::snapshot::F64Bits::from_f64(value));
            assert_eq!(output(rt), expected(13.));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected(11.));
        });
    });
}

#[test]
fn temporal_inferred_callback_joins_the_targets_and_preserves_the_selector() {
    let source = r#"increment(x<f64>) => <f64> := x + 11.0.
divide(x<f64>) => <f64> := 22.0 / x.
@feed := sensor://flight/events{:read(row<f64>)}
gps := @feed/row
~flag<bool> := false
~current<f64> := -1
~> gps {
  flag = gps >= 0.0
  current = gps
}
left := increment
chosen := (flag? | true => left | false => divide)
saved := chosen
n<f64 ~ :on(gps)> := saved(current)
n"#;
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, source, Default::default(), &[], Some(GPS), |rt| {
            assert!(rt.select_callback("chosen", "main", "divide").is_err());
            for (input, expected) in [(0., 11.), (-1., -22.), (2., 13.)] {
                one(GPS, rt, input).unwrap();
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(expected))
                );
            }
        });
    });
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = GPS
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let constant_input = source.replace("saved(current)", "saved(2.0)");
        compiler.compile_source_artifact(&constant_input).unwrap();
        let activated = constant_input
            .replace("  flag = gps >= 0.0", "")
            .replace(":on(gps)", ":fixed");
        compiler.compile_source_artifact(&activated).unwrap();
        let fixed = constant_input
            .replace("flag?", "true?")
            .replace(":on(gps)", ":constant");
        compiler.compile_source_artifact(&fixed).unwrap();
        for (invalid, diagnostic) in [
            (
                activated.replace(":fixed", ":constant"),
                "requires :constant, inferred :fixed",
            ),
            (
                constant_input.replace(":on(gps)", ":fixed"),
                "requires :fixed, inferred :on(gps)",
            ),
            (
                source.replace("saved(current)", "saved(gps)"),
                "requires :on(gps), inferred unrestricted",
            ),
            (
                source
                    .replace(
                        "left := increment",
                        "left<f64 => f64> := increment\nright<f64 => f64> := divide",
                    )
                    .replace("=> divide)", "=> right)"),
                "requires :on(gps), inferred unrestricted",
            ),
            (
                source.replace("saved :=", "saved<f64 => f64> :="),
                "requires :on(gps), inferred unrestricted",
            ),
            (
                source.replace(
                    "saved := chosen",
                    "~slot<f64 => f64> := increment\nsaved := slot",
                ),
                "requires :on(gps), inferred unrestricted",
            ),
        ] {
            let error = compiler
                .compile_source_artifact(&invalid)
                .err()
                .expect("selector, argument and slot clocks must all hold");
            assert!(
                error.kind_message().contains(diagnostic),
                "{invalid}: {error:?}"
            );
        }
    }
}

#[test]
fn temporal_stored_callback_dispatches_only_the_selected_arm() {
    let source = r#"increment(x<f64>) => <f64> := x + 11.0.
divide(x<f64>) => <f64> := 22.0 / x.
@feed := sensor://flight/events{:read(row<f64>)}
gps := @feed/row
~flag<bool> := false
~> gps { flag = gps >= 0.0 }
chosen<f64 => f64> := (flag? | true => increment | false => divide)
n := chosen(gps)
n"#;
    crate::each_recovery_executor(|ex, opt| {
        on_host(ex, opt, source, Default::default(), &[], Some(GPS), |rt| {
            for (input, expected) in [(0., 11.), (-1., -22.), (2., 13.)] {
                ex.reset_stats();
                one(GPS, rt, input).unwrap();
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(expected))
                );
                let stats = ex.stats();
                assert_eq!(stats.dispatched_lanes + stats.host_lanes, 1, "{stats:?}");
            }
        });
    });
}

#[test]
fn temporal_callback_branches_keep_activation_and_gps_selection_distinct() {
    let choose = format!(
        "{RETURNS}pick(flag<bool>) => <u64> := flag? | true => first(0u64) | false => second(0u64).\n"
    );
    let activated = format!("{choose}~flag<bool> := true\nn<u64 ~ :fixed> := pick(flag)\nn");
    let gps = format!(
        r#"{choose}@feed := sensor://flight/events{{:read(row<f64>)}}
gps := @feed/row
~flag<bool> := false
~> gps {{ flag = gps > 0.0 }}
n<u64 ~ :on(gps)> := pick(flag)
n"#
    );
    crate::each_recovery_executor(|ex, opt| {
        on_routes(ex, opt, &activated, |rt| {
            assert_eq!(output(rt), Data::U64(11))
        });
        rejects(
            opt,
            &activated.replace(":fixed> := pick", ":constant> := pick"),
            "requires :constant",
        );
        on_host(ex, opt, &gps, Default::default(), &[], Some(GPS), |rt| {
            for (x, y) in [(1., 11), (-1., 22), (2., 11)] {
                one(GPS, rt, x).unwrap();
                assert_eq!(output(rt), Data::U64(y));
            }
        });
        let bad = gps.replace(":on(gps)", ":fixed");
        let error = GPS
            .install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&bad)
            .err()
            .expect("the selector can change on gps");
        assert!(
            error
                .kind_message()
                .contains("requires :fixed, inferred :on(gps)"),
            "{error:?}"
        );
    });
}

#[test]
fn temporal_rejected_clauses_never_reach_the_provider() {
    use mech_core::{MResult, OperationContractDeclaration, Value};
    use mech_runtime::{RuntimeResourceProvider, RuntimeResourceReadRequest};
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    #[derive(Debug)]
    struct CountingFeed(Arc<AtomicUsize>);
    impl RuntimeResourceProvider for CountingFeed {
        fn scheme(&self) -> &str {
            GPS.scheme()
        }
        fn base_uris(&self) -> Vec<String> {
            GPS.base_uris()
        }
        fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
            GPS.semantic_read_contract()
        }
        fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
            self.0.fetch_add(1, Ordering::Relaxed);
            GPS.plan_read(request)
        }
        fn read(&self, _: RuntimeResourceReadRequest) -> MResult<Value> {
            panic!("a rejected clause must not observe GPS")
        }
    }
    let source = |clause| {
        format!(
            r#"accept(x<f64{clause}>) => <f64> := x.
@feed := sensor://flight/events{{:read(row)}}
gps := @feed/row
~held<f64> := 0
~> gps {{ held = accept(gps) }}
held"#
        )
    };
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let plans = Arc::new(AtomicUsize::new(0));
        let mut compiler = builder()
            .input_driver(GPS)
            .resource_provider(Box::new(CountingFeed(plans.clone())))
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let syntax_error = "syntax/invalid-temporal-clause";
        for (clause, reason) in [
            (" ~ :on()", syntax_error),
            (" ~ :fresh(gps, imu)", syntax_error),
            (" ~ :fixed ~ :constant", syntax_error),
            ("!once", syntax_error),
            (" ~ :occasionally", syntax_error),
            (" ~ {}", syntax_error),
            (" ~ :fresh(other)", "unknown temporal producer other"),
            (" ~ :on(gps, gps)", "duplicate temporal producer"),
            (
                " ~ {:fixed, :fresh(gps)}",
                "contradictory temporal requirement",
            ),
            (" ~ {:on(gps), :on(gps)}", "specify one :on bound"),
        ] {
            let error = compiler
                .compile_source_artifact(&source(clause))
                .err()
                .unwrap_or_else(|| panic!("accepted {clause}"));
            assert!(format!("{error:?}").contains(reason), "{clause} {error:?}");
            assert_eq!(plans.load(Ordering::Relaxed), 0, "{clause}");
        }
        compiler
            .compile_source_artifact(&source(" ~ :on(gps)"))
            .unwrap();
        assert_eq!(plans.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn temporal_inferred_transitive_identity_keeps_constants_and_ticks_distinct() {
    let modules = [
        (
            "rates",
            "rate<u64> := 60\nkeep(x<*T>) => <T> := x.\n<+ rate\n<+ keep",
        ),
        (
            "relay",
            "+> hz := rates/rate\n+> id := rates/keep\n<+ hz\n<+ id",
        ),
    ];
    let source = r#"+> relay
pass(x<u64>) => <u64> := x.
local(x<*T>) => <T> := x.
unrelated<m> := 1
~count<u64> := 0
~> tick { count += 1u64 }
rate := local(relay/hz) |> pass(_)
seconds := relay/id(pass(local(count))) / rate
minutes := seconds / relay/id(rate)
(rate, seconds, minutes)"#;
    crate::each_recovery_executor(|ex, opt| {
        on_modules(ex, opt, source, Default::default(), &modules, |rt| {
            for n in 0..=60 {
                if n != 0 {
                    rt.step_active_program().unwrap();
                }
                assert_eq!(
                    output(rt),
                    Data::Tuple(vec![Data::U64(60), Data::U64(n / 60), Data::U64(0)].into()),
                    "tick {n}"
                );
            }
        });
        for name in ["seconds", "minutes"] {
            let invalid =
                source.replace(&format!("{name} :="), &format!("{name}<u64 ~ :fixed> :="));
            reject_module(
                opt,
                &invalid,
                &modules,
                "requires :fixed, inferred :on(tick)",
            );
        }
        let prove = source
            .replace("rate :=", "rate<u64 ~ :constant> :=")
            .replace("minutes :=", "minutes<u64 ~ :on(tick)> :=");
        module_builder(&modules)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&prove)
            .unwrap();
    });
}

#[test]
fn temporal_configuration_is_fixed_until_reactivation() {
    let source = r#"literal(x<u64 ~ :constant>) => <u64> := x.
stable(x<u64 ~ :fixed>) => <u64> := x.
~configuration<u64> := 60
~count<u64> := 0
~> tick { count += 1u64 }
(literal(60u64), stable(60u64), stable(configuration), count)"#;
    crate::each_recovery_executor(|ex, opt| {
        for (call, reason) in [
            (
                "literal(configuration)",
                "requires :constant, inferred :fixed",
            ),
            ("literal(count)", "requires :constant, inferred :on(tick)"),
            ("stable(count)", "requires :fixed, inferred :on(tick)"),
        ] {
            rejects(opt, &source.replace("stable(configuration)", call), reason);
        }
        // One graph. A compatible state transfer supplies the next activation's
        // configuration. Neither state is a host-writable signal input.
        let configured = source
            .replace("~configuration", "~next-config<u64> := 90\n~configuration")
            .replace(
                "stable(configuration), count)",
                "stable(configuration), count, next-config)",
            );
        let product = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&configured)
            .unwrap();
        let graph = product.artifact();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(graph).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        ex.with(|| {
            use mech_engine::__resident::{
                ActivationFacts, CapturedValueInput, StateMigrationMapping, StateMigrationPolicy,
                activate,
            };
            let catalog = mech_stdlib::runtime_catalog();
            for program in [graph, &decoded] {
                let mut instance = activate(
                    mech_core::ReactiveInstanceId::new(404, 0),
                    program,
                    &catalog,
                    &ActivationFacts::default(),
                )
                .unwrap();
                assert!(instance.plan.inputs.is_empty());
                let state = |name: &str| {
                    program
                        .interactive_symbol_bindings()
                        .find(|s| s.lexical_name == name)
                        .unwrap()
                        .storage
                };
                let mapping = StateMigrationMapping {
                    source: state("next-config"),
                    target: state("configuration"),
                };
                let config_slot = instance
                    .plan
                    .slots
                    .iter()
                    .find(|s| s.artifact_id == mapping.target)
                    .unwrap()
                    .physical_index;
                let result = program
                    .outputs()
                    .iter()
                    .position(|o| o.name == "result")
                    .unwrap();
                let host = mech_runtime::RuntimeHostInputValue::U64(90)
                    .into_value()
                    .unwrap();
                for rate in [60, 90] {
                    if rate == 90 {
                        instance
                            .reactivate_with_state_map(
                                program,
                                &catalog,
                                &ActivationFacts::default(),
                                StateMigrationPolicy::PreserveCompatibleResetIncompatible,
                                &[mapping],
                            )
                            .unwrap();
                    }
                    instance
                        .prepare_initial_turn_values(&[])
                        .unwrap()
                        .publish()
                        .unwrap();
                    for count in 0..=1 {
                        if count == 1 {
                            instance.turn(&[]).unwrap();
                        }
                        let actual = instance
                            .copied_output(result)
                            .unwrap()
                            .canonical_data_draft()
                            .unwrap();
                        assert_eq!(
                            actual,
                            Data::Tuple(Box::new([60, 60, rate, count, 90].map(Data::U64)))
                        );
                    }
                    let old = instance.published_state_hash();
                    let err = instance
                        .prepare_turn_values(&[CapturedValueInput {
                            slot: config_slot,
                            value: &host,
                        }])
                        .err()
                        .expect("fixed slot cannot accept an input");
                    assert!(matches!(
                        err,
                        mech_engine::__resident::ResidentExecutionError::InputCount {
                            expected: 0,
                            actual: 1
                        }
                    ));
                    assert_eq!(instance.published_state_hash(), old);
                    eprintln!(
                        "configuration {:?} rate={rate} refused={err:?}",
                        program.revision()
                    );
                }
            }
        });
    });
}

#[test]
fn temporal_explicit_host_replacements_prevent_a_tick_bound() {
    use mech_core::{ReactiveInstanceId, ResidentValueRef};
    use mech_engine::resident::{ActivationFacts, CapturedSignalInput, activate};
    use mech_runtime::RuntimeHostInputValue;
    let source = "live := input\nresult := live\nresult";
    let defaults = [("input".to_owned(), RuntimeHostInputValue::F64(0.))].into();
    let external = ["live".to_owned()].into();
    crate::each_recovery_executor(|ex, opt| {
        let mut compiler = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt);
        let mut compile = |text: &str| {
            compiler.compile_document_artifact_with_inputs(
                &declared_document(text),
                &defaults,
                &external,
            )
        };
        let error = compile(&source.replace("result :=", "result<f64 ~ :on(tick)> :="))
            .err()
            .expect("zero is only the planning value");
        assert!(
            error
                .kind_message()
                .contains("requires :on(tick), inferred unrestricted"),
            "{error:?}"
        );
        let artifact = compile(source).unwrap().into_artifact();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        ex.with(|| {
            for program in [&artifact, &decoded] {
                let mut instance = activate(
                    ReactiveInstanceId::new(0x106, 0),
                    program,
                    &mech_stdlib::runtime_catalog(),
                    &ActivationFacts::default(),
                )
                .unwrap();
                assert_eq!(instance.plan.inputs.len(), 1);
                let slot = instance.plan.inputs[0].slot;
                for x in [0., 1., 7., 0.] {
                    instance
                        .turn(&[CapturedSignalInput {
                            slot,
                            value: ResidentValueRef::F64(&[x]),
                        }])
                        .unwrap();
                    let observed = instance.copied_output(program.outputs().len() - 1).unwrap();
                    assert_eq!(
                        observed.canonical_data_draft().unwrap(),
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(x))
                    );
                }
            }
        });
    });
}

fn reject_gps_contract(opt: Optimizations, feed: SampleFeed, source: &str) {
    let error = feed
        .install(builder())
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(source)
        .err()
        .unwrap_or_else(|| panic!("unexpected freshness on {source}"));
    let message = format!("{error:?}");
    assert!(
        message.contains("temporal-contract") && message.contains("requires :fresh(gps)"),
        "{source} {message}"
    );
}

#[test]
fn temporal_tick_and_held_state_cannot_supply_current_gps_data() {
    let feed = SampleFeed {
        fields: &["row", "clock"],
        ..FEED
    };
    let source = r#"accept(x<f64 ~ :fresh(gps)>) => <f64> := x.
@feed := sensor://flight/events{:read(row<f64>), :read(clock<f64>)}
gps := @feed/row
tick := @feed/clock
~held<f64> := 0
~result<f64> := 0
~> gps { result = accept(gps) }
~> tick { held = gps }
(held,result)"#;
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        feed.install(builder())
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(source)
            .unwrap();
        for bad in [
            source.replace("accept(gps)", "accept(held)"),
            source.replace("held = gps", "held = accept(gps)"),
            source.replace("held = gps", "held = accept(held)"),
        ] {
            reject_gps_contract(opt, feed, &bad);
        }
    }
}

#[test]
fn temporal_current_plus_history_requires_current_data_on_every_arm() {
    let mix = |expression| {
        FRESH
        .replace("~fix<m>", "~previous-position<m> := 0\n~fix<m>")
        .replace(
            "fix = correct(gps * 1<m>, 1<m>)",
            &format!("measurement := {expression}\n  fix = correct(measurement, 1<m>)\n  previous-position = gps * 1<m>"),
        )
    };
    crate::each_recovery_executor(|ex, opt| {
        for bad in [
            "previous-position",
            "previous-position + 1<m>",
            "(gps > 0.0)? | true => gps * 1<m> | false => previous-position.",
            "(gps > 0.0)? | true => 1<m> | false => 2<m>.",
        ] {
            reject_gps_contract(opt, FEED, &mix(bad));
        }
        for expression in [
            "gps * 1<m> + previous-position",
            "previous-position + gps * 1<m>",
        ] {
            on_host(
                ex,
                opt,
                &mix(expression),
                Default::default(),
                &[],
                Some(FEED),
                |rt| {
                    let f = |x| Data::F64(mech_core::snapshot::F64Bits::from_f64(x));
                    let expected = |value, version| {
                        Data::Tuple(vec![f(value), Data::U64(version), f(0.)].into())
                    };
                    // The consumer adds one metre after combining both positions.
                    for (version, position, corrected) in
                        [(1, 10., 11.), (2, 14., 25.), (3, 14., 29.)]
                    {
                        GPS.submit_versioned(rt, [("row", position)], Some(("row", version)))
                            .unwrap();
                        assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                        assert_eq!(output(rt), expected(corrected, version));
                        assert_eq!(rt.resident_production_probe().live_sample_checks, version);
                    }
                    GPS.submit_versioned(rt, [("row", 99.)], Some(("row", 3)))
                        .unwrap();
                    let error = rt.drain_host_inputs(1).unwrap_err();
                    assert!(error.kind_message().contains(":fresh(gps)"), "{error:?}");
                    assert_eq!(output(rt), expected(29., 3));
                },
            );
        }
    });
}

#[test]
fn temporal_optional_absence_is_not_a_sample() {
    let source = r#"accept(x<f64? ~ :fresh(gps)>) => <f64?> := x.
@feed := sensor://flight/events{:read(row<f64>)}
gps := @feed/row
~held<f64?> := _
~> gps {
  sample<f64?> := gps
  held = accept(sample)
}
held"#;
    crate::each_recovery_executor(|ex, opt| {
        for absent in ["_", "(gps > 0.0)? | true => gps | false => _."] {
            let bad = source.replace("sample<f64?> := gps", &format!("sample<f64?> := {absent}"));
            reject_gps_contract(opt, GPS, &bad);
        }
        on_host(ex, opt, source, Default::default(), &[], Some(GPS), |rt| {
            for (version, x) in [(1, 0.), (2, -1.)] {
                GPS.submit_versioned(rt, [("row", x)], Some(("row", version)))
                    .unwrap();
                assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                assert_eq!(
                    output(rt),
                    Data::Option(mech_core::snapshot::OptionDraft {
                        present: true,
                        value: Some(Box::new(Data::F64(mech_core::snapshot::F64Bits::from_f64(
                            x
                        )))),
                    })
                );
                assert_eq!(rt.resident_production_probe().live_sample_checks, version);
            }
        });
    });
}

#[test]
fn temporal_recursive_result_cannot_supply_its_own_proof() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for clause in [":fixed", ":constant", ":fresh(gps)"] {
            let source =
                format!("cycle(x<u64>) => <u64 ~ {clause}> := cycle(x).\n~> gps {{}}\ncycle(1u64)");
            rejects(
                opt,
                &source,
                &format!("result requires {clause}, inferred unrestricted"),
            );
        }
    }
}

#[test]
fn temporal_imported_generic_preserves_only_the_forwarded_sample() {
    // The unused export uses the opposite argument of the same signature.
    // A name alias and argument order must leave the checked formal intact.
    let modules = [
        (
            "sensors",
            "choose(a<*T>, b<T>) => <T> := b.\nneighbor(a<*T>, b<T>) => <T> := a.\n<+ choose\n<+ neighbor",
        ),
        ("relay", "+> sample := sensors/choose\n<+ sample"),
    ];
    let source = r#"+> relay
accept(x<f64 ~ :fresh(gps)>) => <f64> := x.
@feed := sensor://flight/events{:read(row<f64>)}
gps := @feed/row
~prior<f64> := 0
~> gps { prior = accept(relay/sample(b: gps, a: prior)) }
prior"#;
    crate::each_recovery_executor(|ex, opt| {
        let wrong = source.replace("b: gps, a: prior", "b: prior, a: gps");
        let error = GPS
            .install(module_builder(&modules))
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(&wrong)
            .err()
            .expect("an ignored sample cannot supply freshness");
        assert!(
            error.kind_message().contains("requires :fresh(gps)"),
            "{error:?}"
        );
        on_host(
            ex,
            opt,
            source,
            Default::default(),
            &modules,
            Some(GPS),
            |rt| {
                for (version, reading) in [(1, 8.), (2, 11.), (3, 11.)] {
                    GPS.submit_versioned(rt, [("row", reading)], Some(("row", version)))
                        .unwrap();
                    assert_eq!(rt.drain_host_inputs(1).unwrap().len(), 1);
                    assert_eq!(
                        output(rt),
                        Data::F64(mech_core::snapshot::F64Bits::from_f64(reading))
                    );
                    assert_eq!(rt.resident_production_probe().live_sample_checks, version);
                }
            },
        );
    });
}
