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

use crate::parity::{
    Route,
    observations::{Loaded, qualify},
};

fn qualified_source() -> String {
    let source = qualify(
        SOURCE,
        &[
            ("bias<[f64]:1,3>", "bias<[f64]:1,3 ~ :fixed>"),
            (
                "~velocity<[f64]:1,3>",
                "~velocity<[f64]:1,3 ~ :on(imu, both)>",
            ),
            ("~points<u64>", "~points<u64 ~ :on(gps, both)>"),
        ],
    );
    // Each handler has its own read. Check the positions separately.
    let mut out = String::new();
    for (n, block) in source.split("~> ").enumerate() {
        if n == 0 {
            out.push_str(block);
            continue;
        }
        out.push_str("~> ");
        let mut edits = vec![];
        let event = block.split_whitespace().next().unwrap();
        if matches!(event, "gps" | "both") {
            edits.push((
                "raw := @feed/row",
                "raw<[u16]:1,* ~ :fresh(gps)> := @feed/row",
            ));
        }
        if matches!(event, "imu" | "both") {
            edits.push((
                "velocity = velocity + (@feed/accel - bias)",
                "acc<[f64]:1,3 ~ :fresh(imu)> := @feed/accel\n  velocity = velocity + (acc - bias)",
            ));
        }
        out.push_str(&qualify(block, &edits));
    }
    for event in ["imu", "gps", "both"] {
        assert_eq!(out.matches(&format!("~> {event} {{")).count(), 1);
    }
    out
}

fn flight_routes(
    ex: &GraphNumericBackend,
    opt: mech_engine::draft16::Optimizations,
    source: &str,
    mut run: impl FnMut(&mut MechRuntime, &Sensor, Loaded<'_>),
) {
    let host = Sensor::new();
    let mut compiler = graph_sensor::builder(&host)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt);
    let product = compiler.compile_source_artifact(source).unwrap();
    let graph = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(graph).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    assert_eq!(decoded.revision(), graph.revision());
    host.assert_inactive();
    for route in [Route::Artifact, Route::Bytecode, Route::Source] {
        let feed = Sensor::new();
        let mut config = RuntimeConfig::default();
        if ex.name() == "gpu" {
            config.limits.max_turn_duration_ms = Some(60_000);
        }
        let mut rt = graph_sensor::runtime(&feed, true, config);
        rt.set_graph_optimizations(opt);
        ex.reset_stats();
        ex.with(|| {
            let loaded = match route {
                Route::Source => rt.load_source_program(source, Volatile),
                Route::Artifact => rt.load_compiled_program(graph.clone(), Volatile),
                Route::Bytecode => rt.load_bytecode_program(&bytes, Volatile),
            }
            .unwrap();
            let graph = if route == Route::Bytecode {
                &decoded
            } else {
                graph
            };
            let product = Loaded::new(route, graph, loaded.info.program_revision, &rt);
            feed.assert_inactive();
            ex.reset_stats();
            run(&mut rt, &feed, product);
        });
    }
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
        let plain = compiler.compile_source_artifact(SOURCE).unwrap();
        let plain = plain.artifact();
        assert_eq!(plain.operation_references(), graph.operation_references());
        assert_eq!(plain.kernel_operation_references(), graph.kernel_operation_references());
        assert_eq!(plain.schemas().len(), graph.schemas().len());
        for (a,b) in plain.schemas().entries().zip(graph.schemas().entries()) {
            assert_eq!(a.canonical_bytes(), b.canonical_bytes());
        }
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
        // Omit each independent witness, keeping all other paths available.
        for omit in 0..full.activations.len() {
            let mut partial = Sensor::new();
            partial.activations = match omit {
                0 => &[
                    ("imu", "accel", "imu"),
                    ("both", "row", "gps"),
                    ("both", "accel", "imu"),
                ],
                1 => &[
                    ("gps", "row", "gps"),
                    ("both", "row", "gps"),
                    ("both", "accel", "imu"),
                ],
                2 => &[
                    ("gps", "row", "gps"),
                    ("imu", "accel", "imu"),
                    ("both", "accel", "imu"),
                ],
                3 => &[
                    ("gps", "row", "gps"),
                    ("imu", "accel", "imu"),
                    ("both", "row", "gps"),
                ],
                _ => unreachable!(),
            };
            let mut compiler = graph_sensor::builder(&partial)
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(opts);
            let err = compiler
                .compile_source_artifact(&qualified)
                .err()
                .expect("incomplete activation contract");
            eprintln!("missing {:?} at compile {err:?}", full.activations[omit]);
            assert!(
                err.kind_message()
                    .contains(&format!("requires :fresh({})", full.activations[omit].2)),
                "{err:?}"
            );
            let mut rt = graph_sensor::runtime(&partial, true, RuntimeConfig::default());
            let err = rt
                .load_bytecode_program(&bytes, Volatile)
                .err()
                .expect("incomplete link contract");
            eprintln!("missing {:?} at link {err:?}", full.activations[omit]);
            assert!(
                err.kind_message()
                    .contains("provider does not attest the required sample activation"),
                "{err:?}"
            );
            partial.assert_inactive();
        }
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
            let mut trials = Vec::new();
            flight_routes(ex, opt, source, |rt, feed, product| {
                let before = rt.program_execution_info();
                let trace = replay(ex, rt, feed, &frames, annotated, product.route);
                let after = rt.program_execution_info();
                let mut totals = [0usize; 5];
                for step in &trace {
                    for (sum, n) in totals.iter_mut().zip(step) {
                        *sum += n;
                    }
                }
                let checks = rt.resident_production_probe().live_sample_checks;
                let commits = after.resident_accepted_turns - before.resident_accepted_turns;
                let aborts = after.resident_rejected_turns - before.resident_rejected_turns;
                assert_eq!((trace.len(), commits, aborts, totals[0]), (12, 11, 1, 9));
                assert_eq!(checks, if annotated { 16 } else { 0 });
                product.record(ex,opt,"flight",if annotated{"qualified"}else{"plain"},serde_json::json!({
                    "attempts":trace.len(),"commits":commits,"aborts":aborts,"deliveries":totals[0],
                    "checks":checks,"host":totals[1],"dispatched":totals[2],"dispatches":totals[3],"readbacks":totals[4],
                    "trace":trace
                }));
                trials.push(trace);
            });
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
    route: Route,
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
        let result = crate::allocation_probe::window("flight", || {
            graph_sensor::turn_with_versions(rt, feed, frame, &claims)
        });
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
        eprintln!(
            "flight attempt {} {route:?} {} versions=({gps},{imu}) committed={committed} delivered={delivery:?} stats={stats:?} checks={}",
            ex.name(),
            frame.name,
            rt.resident_production_probe().live_sample_checks
        );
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
        flight_routes(ex, opt, &qualified, |rt, host, product| {
            let mut outcomes = Vec::new();
            let mut expected = Expected::default();
            for (row, accel, error) in [
                (1, 1, None),
                (1, 2, Some("gps")),
                (2, 1, Some("imu")),
                (2, 2, None),
            ] {
                let before = rt.program_execution_info();
                let result = graph_sensor::turn_with_versions(
                    rt,
                    host,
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
                let delivery = host.verify(both, error.is_none());
                assert_eq!(delivery.0, usize::from(error.is_none()));
                let after = rt.program_execution_info();
                assert_eq!(
                    after.resident_accepted_turns - before.resident_accepted_turns,
                    u64::from(error.is_none())
                );
                assert_eq!(
                    after.resident_rejected_turns - before.resident_rejected_turns,
                    u64::from(error.is_some())
                );
                expected.verify(rt);
                eprintln!(
                    "stale pair {:?} versions=({row},{accel}) refusal={error:?} delivered={delivery:?} probe={:?}",
                    product.route,
                    rt.resident_production_probe()
                );
                outcomes.push(
                    error.map_or_else(|| "commit".to_string(), |event| format!("stale-{event}")),
                );
            }
            let stats = ex.stats();
            product.record(
                ex,
                opt,
                "stale-flight",
                "qualified",
                serde_json::json!({
                    "outcomes":outcomes,"host":stats.host_lanes,"dispatched":stats.dispatched_lanes,
                    "dispatches":stats.dispatched_kernels,"readbacks":stats.device_readbacks
                }),
            );
        });
    });
}
