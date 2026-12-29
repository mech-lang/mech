//! Knowing a call argument does not select a replaceable target.
use super::*;

#[test]
fn a_literal_argument_must_not_evaluate_unselected_targets() {
    cpu(selected)
}

pub fn selected(ex: &GraphNumericBackend, opt: Optimizations) {
    for (ty, fail, pass, operand, expected) in [
        ("u64", "x - 1u64", "x + 1u64", "0u64", Data::U64(1)),
        ("u64", "1u64 / x", "x + 1u64", "0u64", Data::U64(1)),
        (
            "f64",
            "x * 2.0",
            "x / 2.0",
            "1e308",
            Data::F64(F64Bits::from_f64(5e307)),
        ),
    ] {
        let source = format!(
            r#"bad(x<{ty}>) => <{ty}> := {fail}.
ok(x<{ty}>) => <{ty}> := {pass}.
<+ ok
<+ bad
~slot<{ty} => {ty}> := ok
~v<{ty}> := 0
~> tick {{ v = slot({operand}) }}
v"#
        );
        on_routes(ex, opt, &source, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected);
            rt.select_callback("slot", "main", "bad").unwrap();
            for _ in 0..2 {
                let why = rt.step_active_program().unwrap_err();
                assert!(
                    format!("{why:?}").contains("Arithmetic"),
                    "{source} {why:?}"
                );
                assert_eq!(output(rt), expected);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("slot", "main", "ok").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected);
        });
    }
}

#[test]
fn a_conversion_belongs_to_the_selected_body() {
    cpu(conditional_store)
}

pub fn conditional_store(ex: &GraphNumericBackend, opt: Optimizations) {
    for (ty, argument, output_ty, expected) in [
        ("f64", "2.5", "u64", Data::U64(1)),
        ("u64", "256u64", "u8", Data::U8(1)),
    ] {
        let source = format!(
            r#"checked(x<{ty}>) => <{output_ty}> := x.
ok(x<{ty}>) => <{output_ty}> := 1.
<+ ok
<+ checked
~slot<{ty} => {output_ty}> := ok
~v<{output_ty}> := 0
~> tick {{ v = slot({argument}) }}
v"#
        );
        on_routes(ex, opt, &source, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected);
            rt.select_callback("slot", "main", "checked").unwrap();
            for _ in 0..2 {
                let why = rt.step_active_program().unwrap_err();
                assert!(
                    format!("{why:?}").contains("Arithmetic"),
                    "{source} {why:?}"
                );
                assert_eq!(output(rt), expected);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("slot", "main", "ok").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected);
        });
    }
}
