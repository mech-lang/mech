//! Replay the flight example using the benchmark's reader, delivery
//! assertions and independent row and velocity oracle.
#[allow(
    dead_code,
    reason = "conformance reuses the flight reader and oracle without timing the benchmark"
)]
#[path = "../../src/bin/draft16_gps_imu/common.rs"]
mod common;
#[allow(
    dead_code,
    reason = "conformance reuses the flight reader and oracle without timing the benchmark"
)]
#[path = "../../src/bin/draft16_gps_imu/graph_sensor.rs"]
mod graph_sensor;
#[allow(
    dead_code,
    reason = "conformance reuses the flight reader and oracle without timing the benchmark"
)]
#[path = "../../src/bin/draft16_gps_imu/sensor.rs"]
mod sensor;

use common::{Expected, RELAY, SOURCE};
use mech_engine::resident::GraphNumericBackend;
use mech_runtime::{MechRuntime, ResidentDurabilityPolicy::Volatile, RuntimeConfig};
use sensor::Sensor;

#[derive(Clone, Copy, Debug)]
enum Load {
    Source,
    Artifact,
    Bytecode,
}

fn qualified_source() -> String {
    SOURCE
        .replace("bias<[f64]:1,3>", "bias<[f64]:1,3 ~ :fixed>")
        .replace(
            "~velocity<[f64]:1,3>",
            "~velocity<[f64]:1,3 ~ :on(imu, both)>",
        )
        .replace("~points<u64>", "~points<u64 ~ :on(gps, both)>")
        .replace(
            "raw := @feed/row",
            "raw<[u16]:1,* ~ :fresh(gps)> := @feed/row",
        )
        .replace(
            "velocity = velocity + (@feed/accel - bias)",
            "acc<[f64]:1,3 ~ :fresh(imu)> := @feed/accel\n  velocity = velocity + (acc - bias)",
        )
}

#[test]
fn temporal_flight_program_requires_composed_activation_bindings() {
    use mech_engine::draft16::Optimizations;
    use mech_engine::{decode_program_artifact_sections, encode_program_artifact_sections};
    use serde_json::{Value, from_slice, to_vec};
    let qualified = qualified_source();
    let full = Sensor::new();
    let mut single = Sensor::new();
    single.activations = &full.activations[..2];
    for opts in [Optimizations::NONE, Optimizations::ALL] {
        let mut compiler = graph_sensor::builder(&full)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opts);
        let product = compiler.compile_source_artifact(&qualified).unwrap();
        let graph = product.artifact();
        let sections = encode_program_artifact_sections(graph).unwrap();
        let nodes: Value = from_slice(&sections.nodes).unwrap();
        assert_eq!(nodes["revision"], 23);
        let decoded = decode_program_artifact_sections(&sections).unwrap();
        let mut names = Vec::new();
        for slot in decoded.slots() {
            let Some((module, producer)) = decoded.sample_producer(slot.slot) else {
                continue;
            };
            names.push(producer);
            assert_eq!(module, "main");
            assert_eq!(
                decoded.sample_activation(slot.slot),
                Some(("main", producer))
            );
            assert_eq!(
                decoded.sample_compositions(slot.slot).collect::<Vec<_>>(),
                [("main", "both")]
            );
        }
        names.sort_unstable();
        assert_eq!(names, ["gps", "imu"]);

        for replacement in [
            serde_json::json!([]),
            serde_json::json!([["main", "other"]]),
            serde_json::json!([["main", "both"], ["main", "both"]]),
        ] {
            let mut damaged = encode_program_artifact_sections(graph).unwrap();
            let mut slots: Value = from_slice(&damaged.slots).unwrap();
            let entry = slots
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|s| !s["sample_compositions"].is_null())
                .unwrap();
            entry["sample_compositions"] = replacement;
            damaged.slots = to_vec(&slots).unwrap();
            assert!(decode_program_artifact_sections(&damaged).is_err());
        }
        let mut unlinked = graph_sensor::builder(&single)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opts);
        // The same handler bodies and the same producer names do not
        // provide a contract for the simultaneous packet.
        unlinked.compile_source_artifact(SOURCE).unwrap();
        let missing = unlinked
            .compile_source_artifact(&qualified)
            .err()
            .expect("missing joint contract");
        assert!(
            missing.kind_message().contains("requires :fresh"),
            "{missing:?}"
        );
        let conflicting = qualified.replacen("1.0 / @feed/elapsed", "2.0 / @feed/elapsed", 1);
        let conflict = compiler
            .compile_source_artifact(&conflicting)
            .err()
            .expect("distinct writes");
        assert!(
            conflict
                .kind_message()
                .contains("multiple-activation-state-owners"),
            "{conflict:?}"
        );
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(&decoded).unwrap();
        let mut runtime = graph_sensor::runtime(&single, true, RuntimeConfig::default());
        let error = runtime
            .load_bytecode_program(&bytes, Volatile)
            .err()
            .expect("joint activation missing at link");
        assert!(
            error
                .kind_message()
                .contains("provider does not attest the required sample activation"),
            "{error:?}"
        );
        full.assert_inactive();
        single.assert_inactive();
    }
}

#[test]
fn temporal_flight_program_preserves_reads_writes_and_retry() {
    let qualified = qualified_source();
    let frames = sensor::trace();
    crate::each_recovery_executor(|ex, opt| {
        let run = |source: &str, annotated: bool| {
            let host = Sensor::new();
            let mut compiler = graph_sensor::builder(&host)
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opt);
            let product = compiler.compile_source_artifact(source).unwrap();
            let graph = product.artifact();
            let bytes = mech_engine::encode_program_artifact_bytecode_v1(graph).unwrap();
            host.assert_inactive();
            let mut trials = Vec::new();
            for route in [Load::Source, Load::Artifact, Load::Bytecode] {
                let feed = Sensor::new();
                let mut config = RuntimeConfig::default();
                if ex.name() == "gpu" {
                    config.limits.max_turn_duration_ms = Some(60_000);
                }
                let mut rt = graph_sensor::runtime(&feed, true, config);
                rt.set_graph_optimizations(opt);
                ex.with(|| {
                    let loaded = match route {
                        Load::Source => rt.load_source_program(source,Volatile),
                        Load::Artifact => rt.load_compiled_program(graph.clone(),Volatile),
                        Load::Bytecode => rt.load_bytecode_program(&bytes,Volatile),
                    }
                    .unwrap();
                    assert_eq!(loaded.info.program_revision, Some(graph.revision()));
                    feed.assert_inactive();
                    let trace = replay(ex, &mut rt, &feed, &frames, annotated, route);
                    let totals = trace.iter().fold([0usize; 5], |mut work, step| {
                        for (total, count) in work.iter_mut().zip(step) {
                            *total += *count;
                        }
                        work
                    });
                    assert_eq!(totals[0], 9);
                    let checks = rt.resident_production_probe().live_sample_checks;
                    eprintln!(
                        "temporal-flight {} optimized={} annotated={annotated} route={route:?} frames={} nodes={} slots={} checks={checks} deliveries={} host={} device={} kernels={} readbacks={}",
                        ex.name(), opt.lanes, trace.len(), graph.nodes().len(), graph.slots().len(),
                        totals[0], totals[1], totals[2], totals[3], totals[4],
                    );
                    trials.push(trace);
                });
            }
            assert!(trials.iter().all(|t| t == &trials[0]));
            trials
        };
        assert_eq!(run(&qualified, true), run(SOURCE, false));
    });
}

fn replay(
    ex: &GraphNumericBackend,
    rt: &mut MechRuntime,
    feed: &Sensor,
    frames: &[std::rc::Rc<sensor::Frame>],
    annotated: bool,
    route: Load,
) -> Vec<[usize; 5]> {
    let mut expected = Expected::default();
    expected.verify(rt);
    let mut trace = Vec::new();
    let (mut gps, mut imu) = (1u64, 1u64);
    let mut checks = 0;
    let mut aborted = None;
    for frame in frames {
        let mut claims = Vec::new();
        if annotated && frame.gps() {
            claims.push(("row", gps));
        }
        if annotated && frame.imu() {
            claims.push(("accel", imu));
        }
        let before = rt.program_execution_info();
        ex.reset_stats();
        let result = graph_sensor::turn_with_versions(rt, feed, frame, &claims);
        let numeric = ex.take_error();
        let committed = !frame.abort();
        if committed {
            result.unwrap();
            assert!(numeric.is_none());
            expected.commit(frame);
        } else {
            assert!(
                result.is_err() && numeric.as_deref().is_some_and(|s| s.contains("zero")),
                "{result:?} {numeric:?}"
            );
            aborted = Some((gps, imu));
        }
        let after = rt.program_execution_info();
        assert_eq!(
            after.resident_accepted_turns,
            before.resident_accepted_turns + u64::from(committed)
        );
        assert_eq!(
            after.resident_rejected_turns,
            before.resident_rejected_turns + u64::from(!committed)
        );
        expected.verify(rt);
        let delivery = feed.verify(frame, committed);
        let stats = ex.stats();
        let axes = usize::from(frame.imu());
        assert_eq!(stats.calls, [axes, axes, axes, usize::from(frame.gps())]);
        checks += claims.len() as u64;
        assert_eq!(
            rt.resident_production_probe().live_sample_checks,
            checks,
            "{}",
            frame.name
        );
        if annotated && aborted.is_some() {
            assert_eq!(aborted, Some((gps, imu)));
            assert!(frame.gps() && frame.imu());
            eprintln!(
                "flight-turn {} route={route:?} frame={} gps={gps} imu={imu} committed={committed} rows={:?} sent={}",
                ex.name(),
                frame.name,
                expected.rows.each_ref().map(Vec::len),
                delivery.0,
            );
        }
        if committed {
            gps += u64::from(frame.gps());
            imu += u64::from(frame.imu());
            aborted = None;
        }
        trace.push([
            delivery.0,
            stats.host_lanes,
            stats.dispatched_lanes,
            stats.dispatched_kernels,
            stats.device_readbacks,
        ]);
    }
    assert!(aborted.is_none());
    trace
}

#[test]
fn temporal_flight_program_refuses_reused_sample_before_retry() {
    let frames = sensor::trace();
    let both = frames
        .iter()
        .find(|f| f.gps() && f.imu() && !f.abort())
        .unwrap();
    let qualified = qualified_source();
    crate::each_recovery_executor(|ex, opt| {
        let host = Sensor::new();
        let mut config = RuntimeConfig::default();
        if ex.name() == "gpu" {
            config.limits.max_turn_duration_ms = Some(60_000);
        }
        let mut rt = graph_sensor::runtime(&host, true, config);
        rt.set_graph_optimizations(opt);
        ex.with(|| {
            rt.load_source_program(&qualified, Volatile).unwrap();
            let mut expected = Expected::default();
            for (row, accel, error) in [
                (1, 1, None),
                (1, 2, Some("gps")),
                (2, 1, Some("imu")),
                (2, 2, None),
            ] {
                let result = graph_sensor::turn_with_versions(
                    &mut rt,
                    &host,
                    both,
                    &[("row", row), ("accel", accel)],
                );
                if let Some(event) = error {
                    let why = result.unwrap_err();
                    assert!(
                        why.kind_message().contains(&format!(":fresh({event})")),
                        "{why:?}"
                    );
                } else {
                    result.unwrap();
                    expected.commit(both);
                }
                host.verify(both, error.is_none());
                expected.verify(&rt);
            }
        });
    });
}
