//! Replay examples/draft16/gps-imu.mec through the explicit Draft 16 reference runtime.
//! Run with --backend all --samples 9, or select a single backend. Stdout is
//! CSV. Each sample pairs a separate allocation replay with a timing replay.
#[allow(dead_code)]
#[path = "../../../../src/core/tests/support/allocation_probe.rs"]
mod allocation_probe;
#[path = "draft16_gps_imu/sensor.rs"]
mod sensor;

use mech_core::ValueData;
use mech_engine::{
    draft16::{NumericBackend, Optimizations},
    resident::ResidentBackend,
};
use mech_gpu::{draft16_gpu::GpuBackend, draft16_native::NativeBackend};
use mech_runtime::{
    BasicCapability, CapabilityId, InMemorySourceResolver, MechRuntime,
    ResidentDurabilityPolicy::Volatile, RuntimeBuilder, RuntimeConfig, RuntimeValueSnapshot,
};
use sensor::{BASE, Frame, Sensor};
use std::{
    rc::Rc,
    sync::{Arc, Once},
    time::Instant,
};

#[global_allocator]
static ALLOCATOR: allocation_probe::ProbeAllocator = allocation_probe::ProbeAllocator;

const SOURCE: &str = include_str!("../../../../examples/draft16/gps-imu.mec");
const RELAY: &str = include_str!("../../../../examples/draft16/relay.mec");
const BACKENDS: [&str; 4] = ["interpreter", "resident", "native", "gpu"];
const NONE: Optimizations = Optimizations::NONE;

// Only "off" changes kernel policy. Every single-pass
// measurement compares with "baseline" under the same optimized kernel.
const MODES: [(&str, Optimizations); 9] = [
    ("off", NONE),
    ("baseline", NONE),
    (
        "folding",
        Optimizations {
            folding: true,
            ..NONE
        },
    ),
    (
        "tagging",
        Optimizations {
            tagging: true,
            ..NONE
        },
    ),
    (
        "capacity",
        Optimizations {
            capacity: true,
            ..NONE
        },
    ),
    (
        "history",
        Optimizations {
            history: true,
            ..NONE
        },
    ),
    (
        "staging",
        Optimizations {
            staging: true,
            ..NONE
        },
    ),
    (
        "lanes",
        Optimizations {
            lanes: true,
            ..NONE
        },
    ),
    ("on", Optimizations::ALL),
];

fn backend(name: &str) -> Option<Box<dyn NumericBackend>> {
    match name {
        "interpreter" => None,
        "resident" => Some(Box::new(ResidentBackend::default())),
        "native" => Some(Box::new(NativeBackend::new().expect("native JIT"))),
        "gpu" => {
            let gpu = GpuBackend::new().expect("a compatible GPU is required");
            static REPORT: Once = Once::new();
            REPORT.call_once(|| eprintln!("GPU adapter: {}", gpu.adapter_name()));
            Some(Box::new(gpu))
        }
        _ => unreachable!(),
    }
}

fn runtime(sensor: &Sensor, write: bool, config: RuntimeConfig) -> MechRuntime {
    let mut runtime = RuntimeBuilder::new()
        .config(config)
        .resource_provider(Box::new(sensor.clone()))
        .source_resolver(InMemorySourceResolver::new().with_string("./relay.mec", RELAY))
        .build()
        .unwrap();
    let subject = runtime.runtime_context().unwrap().subject().to_owned();
    for (id, path, op) in [
        (410, "row", "read"),
        (411, "accel", "read"),
        (412, "elapsed", "read"),
        (413, "line", "write"),
    ] {
        if !write && op == "write" {
            continue;
        }
        let grant = BasicCapability::from_keys(
            CapabilityId(id),
            subject.clone(),
            format!("{BASE}/{path}"),
            [op],
        );
        runtime.grant_capability(Arc::new(grant)).unwrap();
    }
    runtime.enable_draft16_reference();
    runtime
}

// Cross-check against ordinary Rust arithmetic outside measured regions.
// Row comparisons include order and every element, not just the widths.
#[derive(Default)]
struct Expected {
    rows: [Vec<u16>; 3],
    velocity: [f64; 3],
    rate: f64,
}

impl Expected {
    fn commit(&mut self, frame: &Frame) {
        if frame.imu() {
            for (i, bias) in [0.125, 0.25, 0.5].into_iter().enumerate() {
                self.velocity[i] += (frame.acceleration[i] - bias) * 0.125;
            }
        }
        if frame.gps() {
            self.rows.rotate_right(1);
            self.rows[0] = frame
                .readings
                .iter()
                .copied()
                .filter(|&v| v <= 30000)
                .collect();
            self.rate = 1.0 / frame.elapsed;
        }
    }

    fn retained_bytes(&self) -> usize {
        self.rows.iter().map(Vec::len).sum::<usize>() * size_of::<u16>()
    }

    fn check_row(row: &RuntimeValueSnapshot, expected: &[u16]) {
        let ValueData::Matrix(matrix) = row.value().data() else {
            panic!("expected GPS row")
        };
        let cells = matrix.elements();
        assert_eq!(cells.len(), expected.len());
        for (i, &value) in expected.iter().enumerate() {
            let Some(ValueData::U16(actual)) = cells.value_at(i) else {
                panic!("expected u16 GPS sample {i}")
            };
            assert_eq!(actual, value, "GPS sample {i}");
        }
    }

    fn verify(&self, runtime: &MechRuntime) {
        let read = |name| runtime.root_symbol_value(name).unwrap();
        for (name, row) in ["current", "lag-one", "lag-two"]
            .into_iter()
            .zip(&self.rows)
        {
            Self::check_row(&read(name), row);
        }
        let points = self.rows.iter().map(Vec::len).sum::<usize>();
        let count = read("points");
        let ValueData::U64(actual) = count.value().data() else {
            panic!("expected u64 point count")
        };
        assert_eq!(*actual, points as u64);
        let velocity = read("velocity");
        let ValueData::Matrix(matrix) = velocity.value().data() else {
            panic!("expected velocity")
        };
        let cells = matrix.elements();
        assert_eq!(cells.len(), self.velocity.len());
        for (i, expected) in self.velocity.iter().enumerate() {
            let Some(ValueData::F64(value)) = cells.value_at(i) else {
                panic!("expected f64")
            };
            assert_eq!(
                value.to_f64().to_bits(),
                expected.to_bits(),
                "velocity[{i}]"
            );
        }
        let rate = read("rate");
        let ValueData::F64(value) = rate.value().data() else {
            panic!("expected rate")
        };
        assert_eq!(value.to_f64().to_bits(), self.rate.to_bits());
        assert!(runtime.pending_platform_action().is_none());
    }
}

fn negative_controls(frames: &[Rc<Frame>]) {
    let feed = Sensor::new();
    let mut denied = runtime(&feed, false, RuntimeConfig::default());
    denied.configure_platform(None, true);
    assert!(denied.load_source_program(SOURCE, Volatile).is_err());
    feed.assert_inactive();

    // Permit the 24-byte IMU vector and status payload but prevent
    // publication of a full GPS row after staging a line.
    let mut config = RuntimeConfig::default();
    config.limits.max_output_bytes = Some(24);
    let mut limited = runtime(&feed, true, config);
    limited.configure_platform(None, true);
    limited.load_source_program(SOURCE, Volatile).unwrap();
    let full = frames.iter().find(|f| f.name == "both-full").unwrap();
    feed.set(full);
    let error = limited.trigger_platform(full.event).unwrap_err();
    assert!(format!("{error:?}").contains("exceeds limit"), "{error:?}");
    assert_eq!(limited.platform_staging_stats().unwrap().staged_actions, 1);
    Expected::default().verify(&limited);
    feed.verify(full, false);

    // The plan declared 1x3. Recheck each live sample before the kernel can run.
    let malformed = sensor::short_imu();
    feed.set(&malformed);
    let error = limited.trigger_platform(malformed.event).unwrap_err();
    assert!(
        format!("{error:?}").contains("invalid provider value"),
        "{error:?}"
    );
    Expected::default().verify(&limited);
    feed.verify(&malformed, false);
}

struct Run {
    runtime: MechRuntime,
    feed: Sensor,
    expected: Expected,
    name: &'static str,
    mode: &'static str,
    passes: Optimizations,
    load_ns: u128,
    folded: usize,
}

impl Run {
    fn load(name: &'static str, (mode, passes): (&'static str, Optimizations)) -> Self {
        let feed = Sensor::new();
        let mut runtime = runtime(&feed, true, RuntimeConfig::default());
        runtime.configure_platform(backend(name), mode != "off");
        runtime.set_platform_optimizations(passes);
        let start = Instant::now();
        runtime
            .load_source_program(SOURCE, Volatile)
            .unwrap_or_else(|error| panic!("{name}/{mode}: {error:?}"));
        let load_ns = start.elapsed().as_nanos();
        let (actual, activation) = runtime.platform_stats().unwrap();
        assert_eq!(actual, name);
        let folded = activation.folded_initializers;
        assert_eq!(folded > 0, passes.folding);
        let info = runtime.program_execution_info();
        assert_eq!((info.observation_count, info.effect_count), (3, 1));
        feed.assert_inactive();
        let expected = Expected::default();
        expected.verify(&runtime);
        Self {
            runtime,
            feed,
            expected,
            name,
            mode,
            passes,
            load_ns,
            folded,
        }
    }

    fn replay(&mut self, frames: &[Rc<Frame>], mut pass: Pass<'_>) {
        for (i, frame) in frames.iter().enumerate() {
            self.feed.set(frame);
            let before = self.runtime.program_execution_info();
            // Keep a detached reader alive while the producer moves to its
            // successor or aborts. Snapshot access stays outside the timer.
            let previous = self.runtime.root_symbol_value("current").unwrap();
            let mut trigger = || self.runtime.trigger_platform(frame.event);
            let (result, ns) = match pass {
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
            let event = frame.name;
            let committed = !frame.abort();
            if let Err(e) = result {
                assert!(
                    !committed && format!("{e:?}").contains("zero"),
                    "{}/{} {event}: {e:?}",
                    self.name,
                    self.mode
                );
            } else {
                assert!(committed, "{event} should abort");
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
            let (_, work) = self.runtime.platform_stats().unwrap();
            let stage = self.runtime.platform_staging_stats().unwrap();
            let (delivered, bytes) = self.feed.verify(frame, committed);
            Expected::check_row(&previous, &self.expected.rows[0]);
            let retained = self.expected.retained_bytes();
            assert_eq!(
                work.history_bytes_copied + work.history_bytes_shared,
                retained + size_of::<[f64; 3]>()
            );
            assert_eq!(
                work.filter_emitted,
                frame.readings.iter().filter(|&&v| v <= 30000).count()
            );
            assert_eq!(
                work.filter_reserved,
                if self.passes.capacity {
                    frame.readings.len()
                } else {
                    0
                }
            );
            assert_eq!(
                work.tagged_products,
                if self.passes.tagging {
                    work.filter_emitted
                } else {
                    0
                }
            );
            assert_eq!(stage.staged_actions, usize::from(frame.gps()));
            assert_eq!(
                stage.reserved_slots,
                usize::from(self.passes.staging && frame.gps())
            );
            if self.name == "interpreter" {
                assert_eq!(work.dispatched_lanes, 0);
            } else if frame.imu() {
                assert!(
                    work.dispatched_lanes >= 9,
                    "IMU vector did not execute on {}",
                    self.name
                );
                assert_eq!(work.hoisted_lanes, if self.passes.lanes { 6 } else { 0 });
            }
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
                    "{},{},{sample},{event},{},{ns},{calls},{requested}",
                    self.name, self.mode, self.load_ns
                );
                for counter in [
                    work.filter_growths,
                    work.filter_emitted,
                    work.filter_reserved,
                    work.history_copies,
                    work.history_shared,
                    work.history_bytes_copied,
                    work.history_bytes_shared,
                    work.binary_plans,
                    work.hoisted_lanes,
                    work.dispatched_lanes,
                    work.host_lanes,
                    stage.staged_actions,
                    stage.reserved_slots,
                    stage.capacity_growths,
                    stage.commit_moves,
                    delivered,
                    bytes,
                    retained,
                    self.folded,
                    work.tagged_products,
                ] {
                    print!(",{counter}");
                }
                println!();
            }
        }
    }
}

enum Pass<'a> {
    Warm,
    Probe(&'a mut [(usize, usize)]),
    Time(usize, &'a [(usize, usize)]),
}

fn measure(name: &'static str, samples: usize, frames: &[Rc<Frame>]) {
    // Prime process-wide caches first. Each sample below gets its own
    // independently timed load, including source checking and activation.
    Run::load(name, ("on", Optimizations::ALL)).replay(frames, Pass::Warm);
    let mut modes = MODES;
    let mut allocations = vec![(0, 0); frames.len()];
    for sample in 1..=samples {
        // Rotate the order so each mode takes a turn going first. Every
        // measurement starts with the same two lags and current GPS row.
        for mode in modes {
            // A fresh warmed instance for each pass keeps velocity,
            // committed lags and provider history identical. Send IDs are fresh.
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

fn main() {
    let mut selected = "all".to_owned();
    let mut samples = 9;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--backend" => selected = args.next().expect("backend name"),
            "--samples" => samples = args.next().expect("sample count").parse().unwrap(),
            "--help" | "-h" => {
                println!(
                    "draft16-gps-imu [--backend all|interpreter|resident|native|gpu] [--samples N]"
                );
                return;
            }
            _ => panic!("unknown argument {arg}"),
        }
    }
    assert!(samples > 0 && (selected == "all" || BACKENDS.contains(&selected.as_str())));
    let frames = sensor::trace();
    negative_controls(&frames);
    println!(concat!(
        "backend,mode,sample,event,load_ns,turn_ns,allocation_requests,requested_bytes,",
        "filter_growths,filter_emitted,filter_reserved,history_copies,history_shared,",
        "history_bytes_copied,history_bytes_shared,binary_plans,hoisted_lanes,dispatched_lanes,host_lanes,",
        "staged_actions,reserved_slots,queue_growths,commit_moves,delivered_actions,payload_bytes,retained_bytes,folded_initializers,tagged_products"
    ));
    for name in BACKENDS {
        if selected == "all" || selected == name {
            measure(name, samples, &frames);
        }
    }
}
