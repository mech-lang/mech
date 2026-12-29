//! §11.4. Probe the stored step on the real model and the bits obtained
//! when a later operation consumes it. The decimal tokens are the inputs.
//! The expected encodings do not use the compiler's conversion planner.
use super::*;

const HUNDREDTH: u64 = 0x3f84_7ae1_47ae_147b;
const TENTH: u64 = 0x3fb9_9999_9999_999a;
const SHORT: [u64; 2] = [0x3fd6_6666_6666_6667, 0x3f9e_b851_eb85_1eb8];
const LONG: [u64; 2] = [0x400c_0000_0000_0000, 0x3fd3_3333_3333_3334];

fn expect(rt: &MechRuntime, step: u64, products: [u64; 2]) {
    use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};
    let result = rt.program_output_value().unwrap().unwrap();
    let actual = result.value().canonical_data_draft().unwrap();
    let expected = [step, products[0], products[1]].map(|word| Data::F64(F64Bits::from_bits(word)));
    assert_eq!(actual, Data::Matrix(Box::new(expected)));
}

#[test]
fn decimal_steps_keep_their_bits_through_orbits_and_filter_updates() {
    super::super::parity::review_composition::cpu(models);
}

pub(crate) fn models(executor: &GraphNumericBackend, options: Optimizations) {
    // Vary only the timestep and expose its two products alongside the
    // real state updates. Rounding 35/100 or 3/10 after multiplication
    // instead of rounding the operand first would lose a bit.
    for (model, template, name, unit, default) in [
        (
            "orbits",
            include_str!("../../../../examples/draft16/n-body-arrays.mec"),
            "step",
            "yr",
            "0.01",
        ),
        ("filter", EKF, "dt", "s", "0.05"),
    ] {
        let original = format!("{name}<{unit}> := {default}");
        let times = format!(
            "receive(v<{unit}>) => <{unit}> := v.\n\
             duration() => <{unit}> := 0.1.\n\
             ~{name}<{unit}> := 0.01"
        );
        assert_eq!(template.matches(&original).count(), 1);
        assert_eq!(template.matches("~> tick {").count(), 1);
        let model_source = template.replace(&original, &times).replace(
            "~> tick {",
            &format!("~> tick {{\n  {name} = receive(duration())"),
        );
        let source = format!(
            "{model_source}\ntrial-a := {name} * 35.0\ntrial-b := {name} * 3.0\n[{name} trial-a trial-b]"
        );
        run(executor, options, model, &source, |rt| {
            expect(rt, HUNDREDTH, SHORT);
            rt.step_active_program().unwrap();
            expect(rt, TENTH, LONG);
        });
    }
}

#[test]
fn particles_consume_the_rounded_step_on_every_drift() {
    super::super::parity::review_composition::cpu(particles);
}

pub(crate) fn particles(executor: &GraphNumericBackend, options: Optimizations) {
    let kernel = include_str!("../../../../hosts/gpu/fixtures/particle-kernel.mec");
    // No acceleration and unit drag isolate dt in the existing drift.
    // The second displacement doubles both binary64 values exactly.
    for (token, step, products) in [("0.01", HUNDREDTH, SHORT), ("0.1", TENTH, LONG)] {
        let source = format!(
            r#"receive(v<f64>) => <f64> := v.
host-positions := [0.0 0.0]
host-velocities := [35.0 3.0]
host-origin := [0.0 0.0]
host-attraction := 0.0
host-drag := 1.0
host-dt := receive({token})
{kernel}
[dt positions[1] positions[2]]"#
        );
        on_routes(executor, options, &source, |rt| {
            expect(rt, step, products);
            executor.reset_stats();
            rt.step_active_program().unwrap();
            expect(rt, step, products.map(|word| word + (1u64 << 52)));
            assert_float_dispatch(executor);
            eprintln!(
                "particle drift {} optimized={} {:?}",
                executor.name(),
                options.lanes,
                executor.stats()
            );
        });
    }
}
