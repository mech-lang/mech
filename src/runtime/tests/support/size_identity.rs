//! A fresh result is evidence for this invocation alone. Keep the payload
//! private across imports, and test the physical result before use.
use super::*;

const STRIPS: &str = r#"<strip(*T, n<u64>)> ::= <[T]:1,n>
pack(x<[f64]:1,*n>) => <strip(f64,n)> := strip(x).
equal(a<strip(f64,*n)>, b<strip(f64,n)>) => <f64> := 5.
<+ <strip>
<+ pack
<+ equal"#;

const CLIENT: &str = r#"+> ribbons/{<strip>, pack, equal}
a := pack([1 2 3 4 5])"#;

#[test]
fn opaque_fixed_inputs() {
    cpu(|ex, opt| {
        let source = format!("{CLIENT}\nb := pack([6 7 8 9 10])\nequal(a, b)");
        on_modules(
            ex,
            opt,
            &source,
            Default::default(),
            &[("ribbons", STRIPS)],
            |rt| {
                assert_eq!(output(rt), bits(5.));
            },
        );
        reject_module(
            opt,
            &source.replace("9 10]", "9 10 11]"),
            &[("ribbons", STRIPS)],
            "shape mismatch",
        );
    })
}

#[test]
fn opaque_live_widths() {
    cpu(|ex, opt| {
        // If the callee ran before the equality check, the new first
        // member would cause division by zero, a different failure.
        let producer = STRIPS.replace(":= 5.", ":= 5 / (b[1] - 5).");
        let source = format!(
            "{CLIENT}\n~x<[f64]:1,*> := [6 7 8 9 10]\n~> tick {{ x = [5 7 8 9 10 11] }}\nb := pack(x)\nequal(a,b)"
        );
        on_modules(
            ex,
            opt,
            &source,
            Default::default(),
            &[("ribbons", &producer)],
            |rt| {
                assert_eq!(output(rt), bits(5.));
                for _ in 0..2 {
                    let e = rt
                        .step_active_program()
                        .expect_err("six must fail before entry");
                    assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                    assert_eq!(output(rt), bits(5.));
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                }
            },
        );
    })
}

#[test]
fn opaque_widths_are_remeasured_on_the_next_invocation() {
    cpu(check_live_strips)
}

pub fn check_live_strips(ex: &GraphNumericBackend, opt: Optimizations) {
    // Even with the same binder name from the same constructor, two
    // different filtered results do not have the same size witness.
    let program = format!(
        r#"+> ribbons/{{<strip>, pack, equal}}
{KEEP}
same(n<u64>) => <u64> := 1u64.
shorter(n<u64>) => <u64> := 0u64.
<+ same
<+ shorter
~choose<u64 => u64> := same
~p<[bool]:1,3> := [true true true]
~q<[bool]:1,3> := [true true true]
~commits<u64> := 0
~> tick {{
  commits += 1u64
  q[2] = choose(0u64) == 1u64
}}
a := pack(keep([1 2 3],p))
b := pack(keep([4 5 6],q))
out := (equal(a,b), commits)
out"#
    );
    on_modules(
        ex,
        opt,
        &program,
        Default::default(),
        &[("ribbons", STRIPS)],
        |rt| {
            let value = |n| Data::Tuple(Box::new([bits(5.), Data::U64(n)]));
            assert_eq!(output(rt), value(0));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), value(1));
            rt.select_callback("choose", "main", "shorter").unwrap();
            for _ in 0..2 {
                let e = rt.step_active_program().expect_err("unequal live widths");
                assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                assert_eq!(output(rt), value(1));
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("choose", "main", "same").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), value(2));
        },
    );
}

#[test]
fn nominal_identity_precedes_size_inference() {
    cpu(|_, opt| {
        let other = STRIPS.replace("pack", "wrap");
        for values in ["1 2 3 4 5", "1 2 3 4 5 6"] {
            let source =
                format!("+> foreign/{{wrap}}\n{CLIENT}\nb := wrap([{values}])\nequal(a,b)");
            reject_module(
                opt,
                &source,
                &[("ribbons", STRIPS), ("foreign", &other)],
                "expected ribbons/strip, found foreign/strip",
            );
        }
        reject_module(
            opt,
            &format!("{CLIENT}\na[1]"),
            &[("ribbons", STRIPS)],
            "cannot inspect opaque",
        );
    });
}

#[test]
fn explicit_receiver_tracks_the_scalar_witness() {
    cpu(|ex, opt| {
        let invalid = format!("{CLIENT}\nn<u64> := 6\nb<strip(f64,n)> := a\nequal(a,b)");
        reject_module(opt, &invalid, &[("ribbons", STRIPS)], "shape mismatch");
        let source = format!(
            "{CLIENT}\n~n<u64> := 5u64\n~> tick {{ n = 6u64 }}\nb<strip(f64,n)> := a\nequal(a,b)"
        );
        on_modules(
            ex,
            opt,
            &source,
            Default::default(),
            &[("ribbons", STRIPS)],
            |rt| {
                assert_eq!(output(rt), bits(5.));
                for _ in 0..2 {
                    let error = rt
                        .step_active_program()
                        .expect_err("the explicit receiving size changed");
                    assert!(
                        format!("{error:?}").contains("LexicalIntegrity"),
                        "{error:?}"
                    );
                    assert_eq!(output(rt), bits(5.));
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                }
            },
        );
    });
}
