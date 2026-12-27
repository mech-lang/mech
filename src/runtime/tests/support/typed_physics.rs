//! Physical examples are ordinary retained programs. Only the independent
//! numerical controls below know that one is an EKF and one simulates orbits.
use super::parity::{assert_float_dispatch, on_routes, on_routes_configured, rejects};
use mech_core::{ValueData, snapshot::SequenceView};
use mech_engine::{
    __resident_ekf::ResidentEkfBatch, draft16::Optimizations, resident::GraphNumericBackend,
};
use mech_runtime::MechRuntime;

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
        check(rt);
        let stats = executor.stats();
        eprintln!("{label} {} {options:?} {stats:?}", executor.name());
        if executor.name() == "gpu" {
            assert_eq!(stats.device_readbacks, stats.dispatched_kernels);
        }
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
        let mut control = ResidentEkfBatch::new(1);
        close(rt, "heading", 0.15);
        for row in TRACE.chunks_exact(32).take(3).cycle().take(6) {
            let input = std::array::from_fn(|i| {
                f64::from_le_bytes(row[i * 8..(i + 1) * 8].try_into().unwrap())
            });
            control.turn(input).unwrap();
            rt.step_active_program().unwrap();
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
    });
}

// Orthogonal probes ensure each invariant runs at its own program point.
// Zero covariance and process noise isolate the singular innovation. A
// small negative prior variance leaves a finite but invalid candidate.
#[test]
fn invalid_covariance_and_singular_solve_cannot_publish() {
    use mech_engine::resident::ResidentBackend;
    let singular = EKF
        .replace(":= 0.04", " := 0")
        .replace(":= 0.0025", ":= 0")
        .replace(":= 0.25", ":= 0")
        .replace(":= 0.05\n\n~> tick", ":= 0\n\n~> tick")
        .replace("pxx<area> := 1", "pxx<area> := 0")
        .replace("pyy<area> := 1", "pyy<area> := 0");
    let negative = EKF.replace("pxx<area> := 1", "pxx<area> := -0.01");
    for (optimized, options) in [(false, Optimizations::NONE), (true, Optimizations::ALL)] {
        let executor = GraphNumericBackend::new(
            Some(Box::new(ResidentBackend::default())),
            optimized,
            optimized,
        );
        for source in [&singular, &negative] {
            on_routes(&executor, options, source, |rt| {
                let before = trace::state(rt, 0);
                for _ in 0..2 {
                    let err = rt
                        .step_active_program()
                        .expect_err("invalid covariance candidate");
                    assert!(format!("{err:?}").contains("LexicalIntegrity"), "{err:?}");
                    assert_eq!(before, trace::state(rt, 0));
                }
            });
        }
    }
}

pub(super) fn n_body(executor: &GraphNumericBackend, options: Optimizations) {
    // The original resident example uses these mass ratios and its own
    // value for pi. Keep those inputs fixed when comparing integrations.
    let ratios = [
        1.0,
        1.660120e-7,
        2.447838e-6,
        3.003489e-6,
        3.227151e-7,
        0.0009547919384243266,
        0.0002858859806661308,
        0.00004366244043351563,
        0.000051513890204661145,
        6.547e-9,
    ];
    let pi = 3_141_592_654_f64 / 1_000_000_000.0;
    let mu = ratios.map(|m| m * 4.0 * pi * pi);
    run(executor, options, "N-body", ORBITS, |rt| {
        let vector = |prefix: &str| -> [[f64; 3]; 10] {
            std::array::from_fn(|i| {
                ["x", "y", "z"].map(|axis| read(rt, &format!("{prefix}{axis}{i}")))
            })
        };
        let mut positions = vector("");
        let mut velocities = vector("v");
        close(rt, "x3", -0.17713546150023925);
        close(rt, "vy3", -0.0031864352617521142 * 365.24);
        for _ in 0..3 {
            rt.step_active_program().unwrap();
            for i in 0..10 {
                for j in i + 1..10 {
                    let delta: [f64; 3] =
                        std::array::from_fn(|k| positions[i][k] - positions[j][k]);
                    let r2 = delta.iter().map(|v| v * v).sum::<f64>();
                    let factor = 0.01 * r2.powf(-1.5);
                    for (k, d) in delta.into_iter().enumerate() {
                        velocities[i][k] -= d * mu[j] * factor;
                        velocities[j][k] += d * mu[i] * factor;
                    }
                }
            }
            for i in 0..10 {
                for (k, axis) in ["x", "y", "z"].iter().enumerate() {
                    positions[i][k] += velocities[i][k] * 0.01;
                    close(rt, &format!("v{axis}{i}"), velocities[i][k]);
                    close(rt, &format!("{axis}{i}"), positions[i][k]);
                }
            }
            check_positions(rt, &positions);
        }
    });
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
