//! Shared benchmark workload, independent oracle and numeric targets.
use super::sensor::Frame;
use mech_core::ValueData;
use mech_engine::{
    draft16::{NumericBackend, Optimizations},
    resident::ResidentBackend,
};
use mech_gpu::{draft16_gpu::GpuBackend, draft16_native::NativeBackend};
use mech_runtime::{MechRuntime, RuntimeValueSnapshot};
use std::sync::Once;

pub(super) const SOURCE: &str = include_str!("../../../../../examples/draft16/gps-imu.mec");
pub(super) const RELAY: &str = include_str!("../../../../../examples/draft16/relay.mec");
pub(super) const BACKENDS: [&str; 4] = ["interpreter", "resident", "native", "gpu"];
const NONE: Optimizations = Optimizations::NONE;

// Only "off" changes kernel policy. Every single-pass
// measurement compares with "baseline" under the same optimized kernel.
pub(super) const MODES: [(&str, Optimizations); 9] = [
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

pub(super) fn backend(name: &str) -> Option<Box<dyn NumericBackend>> {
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

// Cross-check against ordinary Rust arithmetic outside measured regions.
// Row comparisons include order and every element, not just the widths.
#[derive(Default)]
pub(super) struct Expected {
    pub(super) rows: [Vec<u16>; 3],
    velocity: [f64; 3],
    rate: f64,
}

impl Expected {
    pub(super) fn commit(&mut self, frame: &Frame) {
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

    pub(super) fn retained_bytes(&self) -> usize {
        self.rows.iter().map(Vec::len).sum::<usize>() * size_of::<u16>()
    }

    pub(super) fn check_row(row: &RuntimeValueSnapshot, expected: &[u16]) {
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

    pub(super) fn verify(&self, runtime: &MechRuntime) {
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
    }
}

pub(super) enum Pass<'a> {
    Warm,
    Probe(&'a mut [(usize, usize)]),
    Time(usize, &'a [(usize, usize)]),
    #[cfg(feature = "gps-imu-profile")]
    PhaseProbe(&'a mut [mech_engine::resident::turn_profile::Profile]),
    #[cfg(feature = "gps-imu-profile")]
    PhaseTime(usize, &'a [mech_engine::resident::turn_profile::Profile]),
}
