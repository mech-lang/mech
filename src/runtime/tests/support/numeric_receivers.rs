//! Distinguish one conversion at a record field from two conversions
//! separated by a declared binary64 store in the returning function.
use super::super::sample_feed::{SampleFeed, one};
use super::*;
use mech_core::snapshot::{Complex32Bits, F32Bits};

const FEED: SampleFeed = SampleFeed {
    base: "sensor://receiver/input",
    fields: &["value"],
};
const INPUT: &str = "@feed := sensor://receiver/input{:read(value<m_f64>)}\nx := @feed/value";

fn replay(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    source: &str,
    first: (f64, Data),
    invalid: &[f64],
    next: (f64, Data),
) {
    on_host(ex, opt, source, Default::default(), &[], Some(FEED), |rt| {
        one(FEED, rt, first.0).unwrap();
        assert_eq!(output(rt), first.1, "{source}");
        let pinned = rt.program_output_value().unwrap().unwrap();
        let accepted = rt.program_execution_info().resident_accepted_turns;
        for &bad in invalid {
            for _ in 0..2 {
                let err = one(FEED, rt, bad).expect_err("unrepresentable return component");
                assert!(err.kind_message().contains("Arithmetic"), "{bad}: {err:?}");
                assert_eq!(
                    rt.program_execution_info().resident_accepted_turns,
                    accepted
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
                assert_eq!(output(rt), first.1);
            }
        }
        one(FEED, rt, next.0).unwrap();
        assert_eq!(output(rt), next.1, "{source}");
        assert_eq!(pinned.value().canonical_data_draft().unwrap(), first.1);
    });
}

const COMPLEX: &str = r#"pair(v<m_c64>) => <{rounded<[cm_c32]:1,2>}> :=
  staged<cm_c64> := v
  {rounded: [v staged]}.
read-row(v<[cm_c32]:1,2>) => <[cm_c32]:1,2> := v."#;
const COMPONENT: &str = "z<m_c64> := 0.010000000596046449<m> + x * 1i";

// In centimeters this exact binary64 input is 1 + 2^-24 + 11*2^-57.
// Its immediate binary32 receiver rounds up. The intervening cm_c64
// rounds to 1 + 2^-24, a tie which rounds down to 1 in binary32.
const METERS: f64 = f64::from_bits(0x3f84_7ae1_5c28_f5c3);

#[test]
fn record_returns_scale_each_complex_component_at_its_receiver() {
    cpu(complex);
}

pub fn complex(ex: &GraphNumericBackend, opt: Optimizations) {
    let words = |re, im| {
        Data::Complex32(Complex32Bits::new(
            F32Bits::from_bits(re),
            F32Bits::from_bits(im),
        ))
    };
    let q = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    let pair = |a, b| Data::Tuple(Box::new([a, b]));
    let row = |a, b| Data::Matrix(Box::new([a, b]));
    let (up, tie) = (0x3f80_0001, 0x3f80_0000);
    let (n, d) = (144_115_196_665_790_475, 144_115_188_075_855_872);
    let (m, k) = (16_777_217, 16_777_216);
    for (target, arg, first, next, invalid) in [
        // A real input gets a positive zero imaginary component.
        (
            "c32",
            "x",
            row(words(up, 0), words(tie, 0)),
            row(words(0xbf80_0001, 0), words(0xbf80_0000, 0)),
            &[1e37][..],
        ),
        (
            "c32",
            "z",
            row(words(up, up), words(tie, tie)),
            row(words(up, 0xbf80_0001), words(tie, 0xbf80_0000)),
            &[1e37][..],
        ),
        // The two bad samples exceed the reduced numerator and denominator
        // bounds respectively. The other component remains representable.
        (
            "cr64",
            "z",
            row(pair(q(n, d), q(n, d)), pair(q(m, k), q(m, k))),
            row(pair(q(n, d), q(-n, d)), pair(q(m, k), q(-m, k))),
            &[1e17, 1e-100][..],
        ),
    ] {
        let fns = COMPLEX.replace("cm_c32", &format!("cm_{target}"));
        let prepare = if arg == "z" { COMPONENT } else { "" };
        let source = format!("{fns}\n{INPUT}\n{prepare}\np := pair({arg})\nread-row(p.rounded)");
        replay(ex, opt, &source, (METERS, first), invalid, (-METERS, next));
        if arg == "z" {
            // A call cannot introduce either narrowing implicitly.
            let direct = format!(
                "{fns}\n~x<m_f64> := 0.25\n{COMPONENT}\nstaged<cm_c64> := z\nread-row([z staged])"
            );
            rejects(
                opt,
                &direct,
                &format!("c64 cannot be passed losslessly to {target}"),
            );
        }
    }
}

const INTEGER: &str = r#"pair(v<m_f64>) => <{counts<[cm_u8]:1,2>}> :=
  staged<cm_f64> := v
  {counts: [staged v]}.
read-row(v<[cm_u8]:1,2>) => <[cm_u8]:1,2> := v."#;

#[test]
fn second_lane_rejects_fraction_hidden_by_an_intermediate_float_store() {
    cpu(integral);
}

pub fn integral(ex: &GraphNumericBackend, opt: Optimizations) {
    // Binary64(0.01) * 100 is exactly 1 + 3*2^-57. The first lane
    // stores 1 after cm_f64 rounding. The direct second lane must fail.
    let row = |v| Data::Matrix(Box::new([Data::U8(v), Data::U8(v)]));
    let read = "p := pair(x)\nread-row(p.counts)";
    let source = format!("{INTEGER}\n{INPUT}\n{read}");
    replay(ex, opt, &source, (0.25, row(25)), &[0.01], (0.5, row(50)));
    let known = format!("{INTEGER}\nx<m_f64> := 0.01\n{read}");
    rejects(opt, &known, "fractional result cannot be stored as u8");
    let staged = known.replace("[staged v]", "[staged staged]");
    on_routes(ex, opt, &staged, |rt| assert_eq!(output(rt), row(1)));
}

#[test]
fn floating_return_cannot_recover_an_unrepresentable_exact_product() {
    cpu(exact_product);
}

pub fn exact_product(ex: &GraphNumericBackend, opt: Optimizations) {
    // 2^-62 m fits r64. Halving in meters gives the illegal denominator
    // 2^63 before the result can reach the floating centimeter receiver.
    let half = "half(v<m_r64>) => <cm_f64> := v * 1/2.";
    let body = "a<m_r64> := x\nb<m_r64> := a\nhalf(b)";
    let source = format!("{half}\n{INPUT}\n{body}");
    let tiny = f64::from_bits(0x3c10_0000_0000_0000);
    let f = |x| Data::F64(F64Bits::from_f64(x));
    replay(ex, opt, &source, (0.25, f(12.5)), &[tiny], (0.5, f(25.0)));
    rejects(
        opt,
        &format!("{half}\nx<m_r64> := 1/4611686018427387904\n{body}"),
        "reduced rational exceeds r64",
    );

    // A separate centimeter store *before* the operation reduces the
    // operand to 25/2^60. The exact product 25/2^61 now fits.
    let scaled = source
        .replace("v<m_r64>", "v<cm_r64>")
        .replace("b<m_r64>", "b<cm_r64>");
    replay(
        ex,
        opt,
        &scaled,
        (tiny, f(25.0 / (1u64 << 61) as f64)),
        &[],
        (0.5, f(25.0)),
    );
}

#[test]
fn rational_scaling_cancels_before_the_operand_return_and_call_limits() {
    cpu(reduced_scale);
}

pub fn reduced_scale(ex: &GraphNumericBackend, opt: Optimizations) {
    // The numerator times 100 exceeds i64 in both cases. Cancellation
    // leaves MAX when the denominator is 100, twice MAX when it is 50.
    let seed = "x<m_r64> := 9223372036854775807/100";
    let live = format!("~{seed}\n~> tick {{ x = 9223372036854775807/50<m> }}");
    let expected = Data::Rational64 {
        numerator: i64::MAX,
        denominator: 1,
    };
    let take = "whole(v<cm_r64>) => <cm_r64> := v.";
    let direct = format!("{take}\nwhole(x)");
    on_routes(ex, opt, &format!("{seed}\n{direct}"), |rt| {
        assert_eq!(output(rt), expected)
    });
    rejects(
        opt,
        &format!("{}\n{direct}", seed.replace("/100", "/50")),
        "reduced rational exceeds r64",
    );
    rejects(
        opt,
        &format!("{live}\n{direct}"),
        "unproved scaling or refinement",
    );

    for use_site in [
        "y<cm_r64> := x + 0<cm_r64>\ny".to_owned(),
        "change(v<m_r64>) => <cm_r64> := v.\nchange(x)".to_owned(),
        format!("{take}\ny<cm_r64> := x\nwhole(y)"),
    ] {
        let source = format!("{live}\n{use_site}");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected, "{source}");
            for _ in 0..2 {
                let err = rt.step_active_program().expect_err("twice i64::MAX");
                assert!(
                    format!("{err:?}").contains("Arithmetic"),
                    "{source}: {err:?}"
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
                assert_eq!(output(rt), expected);
            }
        });
    }
}
