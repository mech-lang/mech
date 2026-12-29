//! Compile the typed GPS/IMU program, then replay the ordinary bytecode graph.
//! Timed turns include acquisition, packet admission, commit and delivery.
//! A separate replay measures allocation traffic with the same pinned reader.
#[allow(dead_code)]
#[path = "../../../../src/core/tests/support/allocation_probe.rs"]
mod allocation_probe;
#[path = "draft16_gps_imu/boundaries.rs"]
mod boundaries;
#[path = "draft16_gps_imu/common.rs"]
mod common;
#[path = "draft16_gps_imu/graph_sensor.rs"]
mod graph_sensor;
#[path = "draft16_gps_imu/sensor.rs"]
mod sensor;

use common::*;
use graph_sensor::Sensor;
#[cfg(feature = "gps-imu-profile")]
use mech_engine::resident::turn_profile::{PHASES, Profile, measure as profile_turn};
use mech_engine::{
    draft16::Optimizations,
    encode_program_artifact_bytecode_v1,
    resident::{GraphNumericBackend, with_filter_options},
};
use mech_runtime::{
    MechRuntime, ResidentDurabilityPolicy::Volatile, RuntimeConfig, RuntimeProgramRoute,
};
use sensor::Frame;
use std::{rc::Rc, time::Instant};

#[global_allocator]
static ALLOCATOR: allocation_probe::ProbeAllocator = allocation_probe::ProbeAllocator;

struct Run {
    runtime: MechRuntime,
    feed: Sensor,
    expected: Expected,
    numeric: GraphNumericBackend,
    mode: &'static str,
    passes: Optimizations,
    compile_ns: u128,
    encode_ns: u128,
    load_ns: u128,
    bytecode_bytes: usize,
    nodes: usize,
    constants: usize,
}

impl Run {
    fn load(name: &'static str, mode: (&'static str, Optimizations)) -> Self {
        Self::install(name, mode, true)
    }

    fn install(
        name: &'static str,
        (mode, passes): (&'static str, Optimizations),
        decoded: bool,
    ) -> Self {
        let feed = Sensor::new();
        let numeric = GraphNumericBackend::new(backend(name), mode != "off", passes.lanes);
        assert_eq!(numeric.name(), name);
        let mut compiler = graph_sensor::builder(&feed)
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(passes);
        let start = Instant::now();
        let product = compiler
            .compile_source_artifact(SOURCE)
            .unwrap_or_else(|e| panic!("{name}/{mode} compilation: {e:?}"));
        let compile_ns = start.elapsed().as_nanos();
        let artifact = product.artifact();
        let nodes = artifact.nodes().len();
        let constants = artifact.constants().len();
        let start = Instant::now();
        let bytes = encode_program_artifact_bytecode_v1(artifact).unwrap();
        let encode_ns = start.elapsed().as_nanos();
        let mut runtime = graph_sensor::runtime(&feed, true, RuntimeConfig::default());
        runtime.set_graph_optimizations(passes);
        let start = Instant::now();
        let info = numeric
            .with(|| {
                if decoded {
                    runtime.load_bytecode_program(&bytes, Volatile)
                } else {
                    runtime.load_source_program(SOURCE, Volatile)
                }
            })
            .unwrap_or_else(|e| panic!("{name}/{mode} activation (decoded={decoded}): {e:?}"))
            .info;
        runtime.set_resident_effect_reservation(passes.staging);
        let load_ns = start.elapsed().as_nanos();
        assert_eq!(info.route, RuntimeProgramRoute::ResidentExternal);
        assert_eq!(info.program_revision, Some(artifact.revision()));
        assert_eq!((info.observation_count, info.effect_count), (3, 1));
        feed.assert_inactive();
        let expected = Expected::default();
        expected.verify(&runtime);
        Self {
            runtime,
            feed,
            expected,
            numeric,
            mode,
            passes,
            compile_ns,
            encode_ns,
            load_ns,
            bytecode_bytes: bytes.len(),
            nodes,
            constants,
        }
    }

    fn replay(&mut self, frames: &[Rc<Frame>], mut pass: Pass<'_>) {
        for (i, frame) in frames.iter().enumerate() {
            let name = self.numeric.name();
            let mode = self.mode;
            let event = frame.name;
            let before = self.runtime.program_execution_info();
            let previous = self.runtime.root_symbol_value("current").unwrap();
            self.numeric.reset_stats();
            let mut trigger = || {
                self.numeric.with(|| {
                    with_filter_options(
                        self.passes.capacity,
                        matches!(mode, "packed" | "on"),
                        || graph_sensor::turn(&mut self.runtime, &self.feed, frame),
                    )
                })
            };
            let ((result, filter), ns) = match pass {
                #[cfg(feature = "gps-imu-profile")]
                Pass::PhaseProbe(ref mut profiles) => {
                    let ((result, profile), calls, bytes) =
                        allocation_probe::measured_with_bytes(|| {
                            profile_turn(allocation_probe::current_counts, trigger)
                        });
                    assert_eq!(
                        calls,
                        profile.iter().map(|cost| cost.requests).sum::<usize>()
                    );
                    assert_eq!(bytes, profile.iter().map(|cost| cost.bytes).sum::<usize>());
                    profiles[i] = profile;
                    (result, 0)
                }
                #[cfg(feature = "gps-imu-profile")]
                Pass::PhaseTime(sample, profiles) => {
                    let (result, timing) = profile_turn(|| (0, 0), trigger);
                    let total = timing.iter().map(|cost| cost.ns).sum::<u128>();
                    print!(
                        "{name},{mode},{sample},{event},{},{total}",
                        u8::from(!frame.abort())
                    );
                    for (time, alloc) in timing.iter().zip(&profiles[i]) {
                        print!(",{},{},{}", time.ns, alloc.requests, alloc.bytes);
                    }
                    println!();
                    (result, total)
                }
                Pass::Probe(ref mut alloc) => {
                    let (result, calls, bytes) = allocation_probe::measured_with_bytes(trigger);
                    alloc[i] = (calls, bytes);
                    (result, 0)
                }
                _ => {
                    let start = Instant::now();
                    let result = trigger();
                    (result, start.elapsed().as_nanos())
                }
            };
            let committed = !frame.abort();
            let error = self.numeric.take_error();
            if let Err(e) = result {
                assert!(
                    !committed && error.as_deref().is_some_and(|e| e.contains("zero")),
                    "{name}/{mode} {event}: {e:?}, numeric {error:?}"
                );
            } else {
                assert!(committed && error.is_none(), "{event} should abort");
            }
            let after = self.runtime.program_execution_info();
            assert_eq!(
                after.resident_accepted_turns,
                before.resident_accepted_turns + u64::from(committed)
            );
            assert_eq!(
                after.resident_rejected_turns,
                before.resident_rejected_turns + u64::from(!committed)
            );
            let (delivered, bytes) = self.feed.verify(frame, committed);
            Expected::check_row(&previous, &self.expected.rows[0]);
            let work = self.numeric.stats();
            let imu = usize::from(frame.imu());
            let gps = usize::from(frame.gps());
            let staged = self.runtime.resident_staged_effect_count().unwrap();
            assert_eq!(staged, gps, "{name}/{mode} {event} staged effects");
            assert_eq!(
                work.calls,
                [imu, imu, imu, gps],
                "{name}/{mode} {event}: {work:?}"
            );
            let success_lanes = 9 * imu + gps * usize::from(committed);
            if name == "interpreter" {
                assert_eq!(work.host_lanes, success_lanes);
                assert_eq!(work.dispatched_kernels, 0);
            } else {
                assert_eq!(work.dispatched_lanes, success_lanes, "{event}");
                assert_eq!(work.host_lanes, 0);
            }
            assert_eq!(
                work.hoisted_lanes,
                if self.passes.lanes { 6 * imu } else { 0 }
            );
            assert_eq!(
                filter.packed_filters,
                if matches!(mode, "packed" | "on") {
                    gps as u64
                } else {
                    0
                },
                "{mode}/{event}: {filter:?}"
            );
            assert_eq!(filter.visited, frame.readings.len() as u64, "{event}");
            assert_eq!(
                filter.emitted,
                frame.readings.iter().filter(|&&v| v <= 30000).count() as u64,
                "{event}"
            );
            assert_eq!(
                filter.reserved_elements,
                if self.passes.capacity {
                    filter.visited
                } else {
                    0
                }
            );
            if committed {
                self.expected.commit(frame);
            }
            self.expected.verify(&self.runtime);
            let retained = self.expected.retained_bytes();
            if matches!(event, "gps-peak" | "both-abort") {
                assert_eq!(retained, 6480);
            }
            if let Pass::Time(sample, alloc) = pass {
                let (calls, requested) = alloc[i];
                print!(
                    "{name},{mode},{sample},{event},{},{},{},{ns},{calls},{requested}",
                    self.compile_ns, self.encode_ns, self.load_ns
                );
                for count in [
                    self.bytecode_bytes,
                    self.nodes,
                    self.constants,
                    work.binary_plans,
                    work.hoisted_lanes,
                    work.dispatched_kernels,
                    work.dispatched_lanes,
                    work.host_lanes,
                ] {
                    print!(",{count}");
                }
                for count in work.calls {
                    print!(",{count}");
                }
                for count in [
                    filter.packed_filters,
                    filter.visited,
                    filter.emitted,
                    filter.reservations,
                    filter.reserved_elements,
                    filter.growths,
                    filter.growth_slots,
                ] {
                    print!(",{count}");
                }
                println!(
                    ",{staged},{delivered},{bytes},{retained},{}",
                    usize::from(committed)
                );
            }
        }
    }
}

/// Check direct source loading and the default resident scheduler, without
/// any of the scoped numeric executors or instrumentation under test.
fn source_control(frames: &[Rc<Frame>]) {
    let feed = Sensor::new();
    let mut runtime = graph_sensor::runtime(&feed, true, RuntimeConfig::default());
    let info = runtime.load_source_program(SOURCE, Volatile).unwrap().info;
    assert_eq!(info.route, RuntimeProgramRoute::ResidentExternal);
    feed.assert_inactive();
    let mut expected = Expected::default();
    expected.verify(&runtime);
    for frame in frames {
        let result = graph_sensor::turn(&mut runtime, &feed, frame);
        assert_eq!(result.is_err(), frame.abort(), "{}: {result:?}", frame.name);
        feed.verify(frame, !frame.abort());
        if !frame.abort() {
            expected.commit(frame);
        }
        expected.verify(&runtime);
    }
}

fn negative_controls() {
    let feed = Sensor::new();
    let mut denied = graph_sensor::runtime(&feed, false, RuntimeConfig::default());
    assert!(denied.load_source_program(SOURCE, Volatile).is_err());
    feed.assert_inactive();

    // An invalid acceleration shape must fail before an arithmetic kernel.
    let mut runtime = graph_sensor::runtime(&feed, true, RuntimeConfig::default());
    runtime.load_source_program(SOURCE, Volatile).unwrap();
    let malformed = sensor::short_imu();
    let numeric = GraphNumericBackend::new(None, false, false);
    let error = numeric
        .with(|| graph_sensor::turn(&mut runtime, &feed, &malformed))
        .unwrap_err();
    assert!(format!("{error:?}").contains("schema"), "{error:?}");
    assert_eq!(numeric.stats().calls, [0; 4]);
    Expected::default().verify(&runtime);
    feed.verify(&malformed, false);
}

// Compare the packed loop both alone and against every prior pass together.
fn graph_modes() -> impl Iterator<Item = (&'static str, Optimizations)> {
    MODES.into_iter().chain([
        ("packed", Optimizations::NONE),
        ("prior", Optimizations::ALL),
    ])
}

fn measure(name: &'static str, selected_mode: &str, samples: usize, frames: &[Rc<Frame>]) {
    let mut modes: Vec<_> = graph_modes()
        .filter(|(mode, _)| selected_mode == "all" || *mode == selected_mode)
        .collect();
    assert!(!modes.is_empty(), "unknown mode {selected_mode}");
    Run::load(name, *modes.last().unwrap()).replay(frames, Pass::Warm);
    let mut allocations = vec![(0, 0); frames.len()];
    for sample in 1..=samples {
        // Rotate order while keeping the same starting history, even for
        // the allocation replay. Each new instance receives one warm trace.
        for &mode in &modes {
            let mut probe = Run::load(name, mode);
            probe.replay(frames, Pass::Warm);
            probe.replay(frames, Pass::Probe(&mut allocations));
            drop(probe);
            let mut timed = Run::load(name, mode);
            timed.replay(frames, Pass::Warm);
            timed.replay(frames, Pass::Time(sample, &allocations));
        }
        modes.rotate_left(1);
        eprintln!("{name} {sample}/{samples} verified");
    }
}

#[cfg(feature = "gps-imu-profile")]
fn profile_resident(samples: usize, frames: &[Rc<Frame>]) {
    print!("backend,mode,sample,event,committed,turn_ns");
    for phase in PHASES {
        let label = format!("{phase:?}").to_lowercase();
        print!(",{label}_ns,{label}_requests,{label}_bytes");
    }
    println!();
    let mut alloc = vec![Profile::default(); frames.len()];
    let warmed = || {
        let mut run = Run::load("resident", ("on", Optimizations::ALL));
        run.replay(frames, Pass::Warm);
        run
    };
    for sample in 1..=samples {
        warmed().replay(frames, Pass::PhaseProbe(&mut alloc));
        warmed().replay(frames, Pass::PhaseTime(sample, &alloc));
    }
}

fn main() {
    let mut selected = "all".to_owned();
    let mut mode = "all".to_owned();
    let mut samples = 11;
    let mut check = false;
    #[cfg(feature = "gps-imu-profile")]
    let mut profile = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--backend" => selected = args.next().expect("backend name"),
            "--mode" => mode = args.next().expect("mode name"),
            "--samples" => samples = args.next().expect("sample count").parse().unwrap(),
            "--check" => check = true,
            #[cfg(feature = "gps-imu-profile")]
            "--profile" => profile = true,
            "--help" | "-h" => {
                println!(
                    "draft16-gps-imu [--backend all|interpreter|resident|native|gpu] [--mode all|off|baseline|folding|tagging|capacity|history|staging|lanes|packed|prior|on] [--samples N] [--check]"
                );
                #[cfg(feature = "gps-imu-profile")]
                println!("--profile measures exclusive phases on the optimized resident CPU");
                return;
            }
            _ => panic!("unknown argument {arg}"),
        }
    }
    assert!(samples > 0 && (selected == "all" || BACKENDS.contains(&selected.as_str())));
    let frames = sensor::trace();
    #[cfg(feature = "gps-imu-profile")]
    if profile {
        assert!(
            matches!(selected.as_str(), "resident" | "all")
                && matches!(mode.as_str(), "on" | "all")
        );
        if check {
            negative_controls();
            boundaries::check();
            source_control(&frames);
            boundaries::check_numeric("resident");
        }
        return profile_resident(samples, &frames);
    }
    if check || selected == "all" {
        negative_controls();
        boundaries::check();
        source_control(&frames);
    }
    println!(concat!(
        "backend,mode,sample,event,compile_ns,encode_ns,load_ns,turn_ns,allocation_requests,requested_bytes,",
        "bytecode_bytes,graph_nodes,constants,binary_plans,hoisted_lanes,dispatched_kernels,dispatched_lanes,host_lanes,",
        "add_calls,sub_calls,mul_calls,div_calls,packed_filters,filter_visited,filter_emitted,filter_reservations,filter_reserved,",
        "filter_growths,filter_growth_slots,staged_actions,delivered_actions,payload_bytes,retained_bytes,committed"
    ));
    for name in BACKENDS {
        if selected == "all" || selected == name {
            if check || selected == "all" {
                boundaries::check_numeric(name);
            }
            measure(name, &mode, samples, &frames);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_and_decoded_packets_match_with_and_without_passes() {
        let trace = sensor::trace();
        negative_controls();
        source_control(&trace);
        boundaries::check_numeric("resident");
        for mode in graph_modes() {
            Run::load("resident", mode).replay(&trace, Pass::Warm);
        }
    }

    #[test]
    fn distinct_combined_handler_cannot_be_silently_decomposed() {
        let feed = Sensor::new();
        let mut compiler = graph_sensor::builder(&feed).build_compiler().unwrap();
        let changed = SOURCE.replacen("1.0 / @feed/elapsed", "2.0 / @feed/elapsed", 1);
        assert_ne!(changed, SOURCE);
        for opts in [Optimizations::NONE, Optimizations::ALL] {
            compiler = compiler.with_graph_optimizations(opts);
            let error = compiler
                .compile_source_artifact(&changed)
                .err()
                .expect("non-compositional events");
            assert!(
                format!("{error:?}").contains("multiple-activation-state-owners"),
                "{error:?}"
            );
        }
        feed.assert_inactive();
    }
}

#[cfg(test)]
#[path = "../../../../src/runtime/tests/support/draft16_parity.rs"]
mod graph_parity;

#[cfg(test)]
fn replace_sensor_writer(executor: &GraphNumericBackend, options: Optimizations, decoded: bool) {
    let feed = Sensor::new();
    let mut rt = graph_sensor::runtime(&feed, true, RuntimeConfig::default());
    rt.set_graph_optimizations(options);
    executor.with(|| {
        if decoded {
            let mut compiler = graph_sensor::builder(&feed)
                .build_compiler()
                .unwrap()
                .with_graph_optimizations(options);
            let product = compiler.compile_source_artifact(SOURCE).unwrap();
            let bytes = encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
            rt.load_bytecode_program(&bytes, Volatile).unwrap();
        } else {
            rt.load_source_program(SOURCE, Volatile).unwrap();
        }
        feed.assert_inactive();
        let sample = sensor::Frame::new("status", "gps", vec![42, 30001], [0.; 3], 0.5);
        rt.select_callback("status", "main", "echo").unwrap();
        graph_sensor::turn(&mut rt, &feed, &sample).unwrap();
        feed.verify(&sample, false);
        rt.select_callback("status", "relay", "log").unwrap();
        assert!(rt.select_callback("status", "main", "twice").is_err());
        feed.verify(&sample, false);
        graph_sensor::turn(&mut rt, &feed, &sample).unwrap();
        feed.verify(&sample, true);
    });
}

#[test]
fn source_and_bytecode_agree_across_graph_executors() {
    for name in BACKENDS {
        for optimized in [false, true] {
            let executor = GraphNumericBackend::new(backend(name), optimized, optimized);
            assert_eq!(executor.name(), name);
            let options = if optimized {
                Optimizations::ALL
            } else {
                Optimizations::NONE
            };
            graph_parity::quantities(&executor, options);
            graph_parity::callbacks(&executor, options);
            graph_parity::review_composition::checked_activations::independent_clocks(
                &executor, options,
            );
            graph_parity::review_composition::checked_activations::many_clocks(&executor, options);
            graph_parity::review_composition::checked_activations::history(&executor, options);
            graph_parity::review_composition::checked_activations::document_guards(
                &executor, options,
            );
            graph_parity::review_composition::checked_activations::forwarded_observation(
                &executor, options,
            );
            graph_parity::review_composition::checked_activations::document_observation(
                &executor, options,
            );
            let mode = if optimized { "on" } else { "off" };
            let trace = sensor::trace();
            for decoded in [false, true] {
                replace_sensor_writer(&executor, options, decoded);
                Run::install(name, (mode, options), decoded).replay(&trace, Pass::Warm);
            }
            eprintln!("{name} optimized={optimized} source and decoded graph checks passed");
        }
    }
}
