//! Scale checks belong to the selected call or receiving binding.
use super::*;

#[test]
fn a_live_argument_needs_the_declared_evidence_even_without_a_handler() {
    cpu(evidence)
}

pub fn evidence(ex: &GraphNumericBackend, opt: Optimizations) {
    const WHOLE: &str = "whole(x<m_u32>) => <m_u32> := x.";
    const CM: &str = "centimeters(x<cm_u32>) => <cm_u32> := x.";
    for suffix in ["", "\n~> tick { x = x }"] {
        for (function, arg, name) in [
            (WHOLE, "x<cm_u32> := 100", "whole"),
            (CM, "x<m_u32:0..=42949673> := 1", "centimeters"),
        ] {
            rejects(
                opt,
                &format!("{function}\n~{arg}{suffix}\nout := {name}(x)\nout"),
                "unproved scaling or refinement",
            );
        }
    }
    let maximum = format!("{CM}\n~x<m_u32:0..=42949672> := 42949672\nout := centimeters(x)\nout");
    on_routes(ex, opt, &maximum, |rt| {
        assert_eq!(output(rt), Data::U32(4_294_967_200))
    });
    rejects(
        opt,
        &format!("{CM}\nout := centimeters(42949673<m_u32>)"),
        "integer overflow for u32",
    );
    let limited = "limited(x<m_u32:0..=3>) => <m_u32> := x.";
    let call = |x| format!("{limited}\nout := limited({x}<cm_u32>)\nout");
    on_routes(ex, opt, &call(300), |rt| {
        assert_eq!(output(rt), Data::U32(3))
    });
    rejects(opt, &call(301), "fractional result cannot be stored as u32");
    rejects(opt, &call(400), "value outside interval 0..=3");
}

#[test]
fn a_failed_conversion_prevents_entry_and_a_wide_receiver_does_not_widen_the_sum() {
    cpu(scaled_stores)
}
pub fn scaled_stores(ex: &GraphNumericBackend, opt: Optimizations) {
    for (program, expected) in [
        (
            r#"whole(x<m_u32>) => <m_u32> := x.
checked(c<cm_u32>) => <m_u32> :=
  meters<m_u32> := c
  whole(meters).
~c<cm_u32> := 100
~> tick { c += 1<cm_u32> }
out := checked(c)
out"#,
            Data::U32(1),
        ),
        (
            r#"~x<m_u32> := 42949672
~> tick { x += 1<m_u32> }
out<cm_u32> := x
out"#,
            Data::U32(4_294_967_200),
        ),
        (
            r#"~x<m_u32> := 1
y<m_u32> := 2
~> tick { x = 4294967295<m_u32> }
out<cm_u64> := x + y
out"#,
            Data::U64(300),
        ),
        (
            r#"~x<[m_u32]:1,2> := [1 2]
y<[m_u32]:1,2> := [2 3]
~> tick { x[2] = 4294967295<m_u32> }
out<[cm_u64]:1,2> := x + y
out"#,
            Data::Matrix(Box::new([Data::U64(300), Data::U64(500)])),
        ),
    ] {
        on_routes(ex, opt, program, |rt| {
            assert_eq!(output(rt), expected);
            for _ in 0..2 {
                let failure = rt
                    .step_active_program()
                    .expect_err("invalid conversion or sum");
                assert!(format!("{failure:?}").contains("Arithmetic"), "{failure:?}");
                assert_eq!(output(rt), expected);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
    // Keep the exact integer example above and instrument a second body.
    // Only the selected body can issue this floating-point addition.
    let checked = r#"whole(x<m_u32>) => <m_u32> := x + 0<m_f64>.
checked(c<cm_u32>) => <m_u32> :=
  meters<m_u32> := c
  whole(meters).
~c<cm_u32> := 100
~> tick { c += 1<cm_u32> }
out := checked(c)
out"#;
    // The addition is an observable body-entry marker, independent of
    // the host scale operation. A failed conversion must not reach it.
    let feet = r#"feet(x<ft_f64>) => <ft_f64> := x + 1<ft>.
meters(x<m_f64>) => <m_f64> := x.
~x<m_f64> := 0
~> tick { x = 1.7976931348623157e308<m_f64> }
out := meters(feet(x))
out"#;
    for (program, expected) in [
        (checked, Data::U32(1)),
        (feet, Data::F64(F64Bits::from_f64(0.3048))),
    ] {
        on_routes(ex, opt, program, |rt| {
            assert_eq!(output(rt), expected);
            assert_eq!(ex.stats().calls[0], 1);
            for _ in 0..2 {
                ex.reset_stats();
                let failure = rt
                    .step_active_program()
                    .expect_err("invalid call conversion");
                assert!(format!("{failure:?}").contains("Arithmetic"), "{failure:?}");
                assert_eq!(ex.stats().calls[0], 0);
                assert_eq!(output(rt), expected);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
}
