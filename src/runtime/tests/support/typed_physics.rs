//! Physical examples are ordinary retained programs. Only the independent
//! numerical controls below know that one is an EKF and one simulates orbits.
use super::parity::{assert_float_dispatch, on_routes, on_routes_configured, rejects};
use mech_core::{ValueData, snapshot::SequenceView};
use mech_engine::{
    __resident_ekf::ResidentEkfBatch, draft16::Optimizations, resident::GraphNumericBackend,
};
use mech_runtime::MechRuntime;

#[path = "decimal_steps.rs"]
pub(super) mod decimals;

#[path = "ekf_trace.rs"]
pub(super) mod trace;

const EKF: &str = include_str!("../../../../examples/draft16/ekf.mec");
const ORBITS: &str = include_str!("../../../../examples/draft16/n-body.mec");
const TRACE: &[u8] = include_bytes!("../../../../tests/fixtures/resident-ekf/ekf-input-v1.bin");

fn run(
    executor: &GraphNumericBackend,
    options: Optimizations,
    label: &str,
    source: &str,
    check: impl Fn(&mut MechRuntime),
) {
    let mut config = mech_runtime::RuntimeConfig::default();
    if executor.name() == "gpu" {
        // The hardware conformance executor synchronizes each scalar.
        // Allow a bounded, slower turn here without changing host defaults.
        config.limits.max_turn_duration_ms = Some(60_000);
    }
    on_routes_configured(executor, options, source, config, |rt| {
        // Activation can do arithmetic too. Count only the live steps.
        executor.reset_stats();
        let start = std::time::Instant::now();
        check(rt);
        let elapsed = start.elapsed();
        let stats = executor.stats();
        eprintln!(
            "{label} {} optimized={} elapsed={elapsed:?} {stats:?}",
            executor.name(),
            options.lanes
        );
        assert!(stats.calls[2] > 0 && stats.calls[3] > 0);
        assert_float_dispatch(executor);
    });
}

fn check_positions<const N: usize>(rt: &MechRuntime, expected: &[[f64; N]]) {
    let result = rt.program_output_value().unwrap().unwrap();
    let ValueData::Matrix(matrix) = result.value().data() else {
        panic!("expected the position matrix");
    };
    let actual: Vec<f64> = match matrix.elements() {
        SequenceView::F64(xs) => xs.iter().map(|x| x.to_f64()).collect(),
        SequenceView::Values(xs) => xs
            .iter()
            .map(|x| match x {
                ValueData::F64(n) => n.to_f64(),
                other => panic!("unexpected position {other:?}"),
            })
            .collect(),
        other => panic!("unexpected position matrix {other:?}"),
    };
    assert_eq!(actual.len(), N * expected.len());
    // Detached snapshots are row-major even though Mech linear
    // indexing uses column-major offsets.
    for (i, row) in expected.iter().enumerate() {
        for (j, &value) in row.iter().enumerate() {
            close_value("position", actual[i * N + j], value);
        }
    }
}

fn read(rt: &MechRuntime, name: &str) -> f64 {
    let snapshot = rt
        .root_symbol_value(name)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    match snapshot.value().data() {
        ValueData::F64(x) => x.to_f64(),
        other => panic!("{name}: expected f64 storage, found {other:?}"),
    }
}

fn close(rt: &MechRuntime, name: &str, expected: f64) {
    close_value(name, read(rt, name), expected);
}

fn close_value(name: &str, actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 2e-12 * expected.abs().max(1.0),
        "{name}: expected {expected}, got {actual}"
    );
}

pub(super) fn ekf(executor: &GraphNumericBackend, options: Optimizations) {
    run(executor, options, "EKF", EKF, |rt| {
        check_ekf(rt, 6, |_| {});
    });
    ekf_invalid_inputs(executor, options);
}

// Run on the actual executor selected by the parity harness, including GPU.
// Division counts distinguish a failure at the guard from a later abort.
pub(crate) fn check_ekf(
    rt: &mut MechRuntime,
    ticks: usize,
    mut snapshot: impl FnMut(&MechRuntime),
) {
    let mut control = ResidentEkfBatch::new(1);
    close(rt, "heading", 0.15);
    for row in TRACE.chunks_exact(32).take(3).cycle().take(ticks) {
        let input = std::array::from_fn(|i| {
            f64::from_le_bytes(row[i * 8..(i + 1) * 8].try_into().unwrap())
        });
        control.turn(input).unwrap();
        crate::allocation_probe::window("ekf", || rt.step_active_program().unwrap());
        snapshot(rt);
        let expected = control.state(0);
        check_positions(rt, &[[expected.state[0], expected.state[1]]]);
        for (name, value) in ["x", "y", "heading"].iter().zip(expected.state) {
            close(rt, name, value);
        }
        for (name, value) in [
            "pxx", "pxy", "pxh", "pxy", "pyy", "pyh", "pxh", "pyh", "phh",
        ]
        .iter()
        .zip(expected.covariance)
        {
            close(rt, name, value);
        }
    }
}
fn ekf_invalid_inputs(executor: &GraphNumericBackend, options: Optimizations) {
    let coincident = EKF
        .replace("landmark-x<m> := 25", "landmark-x<m> := 2.0041533385273316")
        .replace(
            "landmark-y<m> := -10",
            "landmark-y<m> := 1.0006276401563892",
        );
    let named = coincident.replace(
        "separated! := q > 1e-12<area>",
        "safe := q > 1e-12<area>\n  separated! := safe",
    );
    assert_ne!(named, coincident);
    // Zero covariance, process noise and range noise isolate the singular
    // solve. The separate negative prior produces a finite negative variance.
    let singular = EKF
        .replace(
            "speed-noise<speed * speed> := 0.04",
            "speed-noise<speed * speed> := 0",
        )
        .replace(
            "yaw-noise<yaw-rate * yaw-rate> := 0.0025",
            "yaw-noise<yaw-rate * yaw-rate> := 0",
        )
        .replace("range-noise<area> := 0.25", "range-noise<area> := 0")
        .replace(
            "phh<angular-variance> := 0.05",
            "phh<angular-variance> := 0",
        )
        .replace("pxx<area> := 1", "pxx<area> := 0")
        .replace("pyy<area> := 1", "pyy<area> := 0");
    let negative = EKF.replace("pxx<area> := 1", "pxx<area> := -0.01");
    for (guard, source, divisions) in [
        ("separated", &coincident, 4),
        ("named separated", &named, 4),
        ("invertible", &singular, 12),
        ("positive-x", &negative, 18),
    ] {
        run(executor, options, guard, source, |rt| {
            let before = trace::state(rt, 0).map(f64::to_bits);
            for _ in 0..2 {
                executor.reset_stats();
                let err = rt.step_active_program().expect_err(guard);
                assert!(
                    format!("{err:?}").contains("LexicalIntegrity"),
                    "{guard} {err:?}"
                );
                assert_eq!(before, trace::state(rt, 0).map(f64::to_bits));
                check_positions(rt, &[[2., 1.]]);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
                assert_eq!(executor.stats().calls[3], divisions, "{guard}");
                assert_float_dispatch(executor);
            }
        });
    }
}

#[path = "orbit_comparison.rs"]
pub(crate) mod orbits;
pub(super) fn n_body(executor: &GraphNumericBackend, options: Optimizations) {
    orbits::compare(executor, options);
}

pub(super) fn checked_root(executor: &GraphNumericBackend, options: Optimizations) {
    for neighbor in ["", "distance<m> := 1\n"] {
        let program = |expression: &str| format!("+> math\n{neighbor}y := {expression}");
        on_routes(executor, options, &program("math/tan(0f64)"), |rt| {
            assert!(
                matches!(rt.program_output_value().unwrap().unwrap().value().data(),ValueData::F64(n) if n.to_f64().to_bits()==0)
            );
        });
        rejects(
            options,
            &program("math/sqrt(2u32)"),
            "incompatible-call-kind",
        );
        on_routes(executor, options, &program("math/sqrt(2f32)"), |rt| {
            let value = rt.program_output_value().unwrap().unwrap();
            assert!(
                matches!(value.value().data(), ValueData::F32(n) if n.to_f32().to_bits() == 0x3fb504f3)
            );
        });
        on_routes(
            executor,
            options,
            &program("math/atan2(0f32, 1f64)"),
            |rt| {
                let value = rt.program_output_value().unwrap().unwrap();
                assert!(
                    matches!(value.value().data(), ValueData::F64(n) if n.to_f64().to_bits() == 0)
                );
            },
        );
    }
    let source = r#"
+> root := math/sqrt
<area> := <m * m>
~squared<area> := 3
~distance<m> := 0
~> tick {
  squared -= 2<area>
  distance = root(squared / 1<area>) * 1<m>
}
distance
"#;
    on_routes(executor, options, source, |rt| {
        rt.step_active_program().unwrap();
        for _ in 0..2 {
            let error = rt.step_active_program().expect_err("negative square root");
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            close(rt, "squared", 1.0);
            close(rt, "distance", 1.0);
        }
    });
}

#[test]
fn physical_calls_check_units_at_the_argument_and_store() {
    for options in [Optimizations::NONE, Optimizations::ALL] {
        rejects(
            options,
            "+> math\nx<m> := math/sqrt(-1.0) * 1<m>",
            "non-finite-result",
        );
        for source in [
            "+> math\nx := math/cos(3<m>)",
            "+> root := math/sqrt\nx := root(2<s>)",
            "<angle> ::= <dimension>\n<rad> ::= <unit(angle)>\nx<m> := 1<rad>",
            "p<m * m> := 2<m> * 1<s>",
        ] {
            rejects(options, source, "incompatible dimensions");
        }
    }
}
