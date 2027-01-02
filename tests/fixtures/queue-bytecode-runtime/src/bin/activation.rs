//! One durable transition per invocation. Only the saved bytes and journal
//! cross process boundaries.
use mech_core::ValueDataDraft as Data;
use mech_runtime::{
    MechRuntime, ResidentDurabilityPolicy::SynchronousDurable, RuntimeBuilder, RuntimeHostInput,
    RuntimeHostInputSource, RuntimeHostInputValue,
};
use sha2::{Digest, Sha256};
use std::path::Path;
#[allow(
    dead_code,
    reason = "Only the versioned reader is needed in this consumer"
)]
#[path = "../../../../../src/runtime/tests/support/sample_feed.rs"]
mod sample_feed;
use sample_feed::SampleFeed;

fn output(rt: &MechRuntime) -> Option<Data> {
    rt.program_output_value()
        .unwrap()
        .map(|v| v.value().canonical_data_draft().unwrap())
}

fn main() {
    let mut args = std::env::args().skip(1);
    let kind = args.next().unwrap();
    let turn: usize = args.next().unwrap().parse().unwrap();
    let bytes = std::fs::read(args.next().unwrap()).unwrap();
    let path = args.next().unwrap();
    assert!(args.next().is_none());
    let path = Path::new(&path);
    let suspended = kind == "yield";
    let temporal = kind == "current" || suspended;
    let mut config = mech_runtime::RuntimeConfig::default();
    if suspended && turn == 0 {
        config.limits.max_steps_per_turn = Some(1);
    }
    let feed = if temporal {
        SampleFeed {
            base: "sensor://flight/events",
            fields: &["row", "accel"],
        }
    } else {
        SampleFeed {
            base: "sensor://activation/integers",
            fields: &["a", "b", "c"],
        }
    };
    let mut rt = feed
        .install(RuntimeBuilder::new().function_catalog(mech_stdlib::runtime_catalog()))
        .config(config)
        .build()
        .unwrap();
    feed.grant(&mut rt);
    if turn == 0 {
        rt.create_resident_journal(path, 4 * 1024 * 1024).unwrap();
    } else {
        rt.resume_resident_journal(path, 4 * 1024 * 1024).unwrap();
    }
    let loaded = rt
        .load_bytecode_program(&bytes, SynchronousDurable)
        .unwrap();
    let before = rt.resident_production_probe();
    let prior = output(&rt);
    if turn != 0 {
        assert_eq!(
            (
                before.resident_turns,
                before.activation_firings,
                before.live_sample_checks
            ),
            (u64::from(suspended && turn == 1), 0, 0)
        );
    }
    let mut rejected = false;
    if suspended {
        if turn != 0 {
            assert_eq!(
                prior,
                Some(Data::F64(mech_core::snapshot::F64Bits::from_f64(12.)))
            );
        }
        if turn == 0 {
            assert!(prior.is_none());
        }
        if turn < 2 {
            feed.submit_versions(
                &rt,
                [("row", 10.), ("accel", 2.)],
                [("row", 1), ("accel", 1)],
            )
            .unwrap();
            let err = rt.drain_host_inputs(1).unwrap_err();
            eprintln!("continuation {turn} {err:?}");
            if turn == 0 {
                assert!(format!("{err:?}").contains("continuation wakeup limit exhausted"));
                assert!(output(&rt).is_none());
                let probe = rt.resident_production_probe();
                assert_eq!((probe.activation_firings, probe.live_sample_checks), (1, 2));
            } else {
                assert!(err.kind_message().contains("version"), "{err:?}");
                rejected = true;
            }
        }
    } else if temporal {
        let result = |n| Data::F64(mech_core::snapshot::F64Bits::from_f64(n));
        let expected = [0., 12., 12., 13., 13., 13.];
        assert_eq!(prior, Some(result(expected[turn])));
        if let Some(&(gps, imu)) = [(1, 9), (2, 9), (2, 10), (1, 11)].get(turn) {
            feed.submit_versions(
                &rt,
                [("row", if gps == 1 { 10. } else { 11. }), ("accel", 2.)],
                [("row", gps), ("accel", imu)],
            )
            .unwrap();
            let attempted = rt.drain_host_inputs(1);
            if turn == 1 || turn == 3 {
                let err = attempted.unwrap_err();
                eprintln!("refused ({gps},{imu}) {err:?}");
                assert!(err.kind_message().contains(if turn == 1 {
                    ":fresh(imu)"
                } else {
                    ":fresh(gps)"
                }));
                rejected = true;
            } else {
                assert_eq!(attempted.unwrap().len(), 1);
            }
        }
        assert_eq!(output(&rt), Some(result(expected[turn + 1])));
    } else {
        let expected = |n| match kind.as_str() {
            "value" => Data::U64(n),
            "tag" => Data::Tuple(Box::new(
                match n {
                    0 => [0, 0, 0, 0],
                    30 => [2, 10, 3, 0],
                    13 => [1, 11, 2, 0],
                    _ => panic!(),
                }
                .map(Data::U64),
            )),
            _ => panic!(),
        };
        let sequence = [0, 0, 0, 0, 30, 30, 30, 13, 13];
        assert_eq!(prior, Some(expected(sequence[turn])));
        if let Some(&(key, x, v)) = [
            ("a", 2, 1),
            ("b", 3, 1),
            ("a", 8, 1),
            ("c", 10, 1),
            ("b", 3, 1),
            ("c", 11, 2),
            ("a", 2, 2),
        ]
        .get(turn)
        {
            let src = RuntimeHostInputSource::new(feed.base, key).unwrap();
            rt.authorize_resident_input(&src).unwrap();
            let packet = RuntimeHostInput::single(src.clone(), RuntimeHostInputValue::U64(x))
                .with_sample_version(src, v)
                .unwrap();
            rt.ingress().submit(packet).unwrap();
            let result = rt.drain_host_inputs(1);
            if turn == 2 || turn == 4 {
                let err = result.unwrap_err();
                assert!(err.kind_message().contains("version"), "{err:?}");
                eprintln!("duplicate {key} {v} refused {err:?}");
                rejected = true;
            } else {
                assert_eq!(result.unwrap().len(), 1);
            }
        }
        assert_eq!(output(&rt), Some(expected(sequence[turn + 1])));
        assert_eq!(
            rt.resident_production_probe().activation_firings,
            u64::from(matches!(turn, 3 | 6))
        );
    }
    let after = rt.resident_production_probe();
    if rejected {
        assert_eq!(output(&rt), prior);
    }
    if turn
        == if suspended {
            2
        } else if temporal {
            4
        } else {
            7
        }
    {
        assert_eq!(before, after);
    }
    assert!(rt.pending_resident_delivery().is_none());
    println!(
        "product={kind} turn={turn} sha={} revision={:?} before={prior:?} after={:?} rejected={rejected} counters={after:?}",
        Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        loaded.info.program_revision.unwrap(),
        output(&rt)
    );
}
