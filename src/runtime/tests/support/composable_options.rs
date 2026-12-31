//! A pre-existing option carries a presence bit and a *typed* value. Keep
//! the same storage boundary even when the document also contains units.
use super::*;
use mech_core::{ValueDataDraft as Data, snapshot::OptionDraft};

fn optional(value: Option<i64>) -> Data {
    Data::Option(OptionDraft {
        present: value.is_some(),
        value: value.map(|n| Box::new(Data::I64(n))),
    })
}

pub(super) fn check(executor: &GraphNumericBackend, options: Optimizations) {
    for (prefix, fractional_error) in [
        ("", "fractional-integer-store"),
        ("d<m> := 1\n", "fractional result"),
    ] {
        for (input, expected) in [("v := 2.0\np<f64?> := v", Some(2)), ("p<f64?> := _", None)] {
            for (store, tick) in [
                ("x<i64?> := p", false),
                ("~x<i64?> := 0\nx = p", false),
                ("~x<i64?> := 0\n~> tick { x = p }", true),
            ] {
                let source = format!("{prefix}{input}\n{store}\nx");
                on_routes(executor, options, &source, |rt| {
                    if tick {
                        assert_eq!(output(rt), optional(Some(0)));
                        rt.step_active_program().unwrap();
                    }
                    assert_eq!(output(rt), optional(expected), "{source}");
                });
            }
        }
        rejects(
            options,
            &format!("{prefix}v := 2.5\np<f64?> := v\nx<i64?> := p"),
            fractional_error,
        );

        // Replace only the producer. The successful retry must start from
        // the last committed 2.0, with neither rejected 0.5 increment applied.
        let source = format!(
            "{prefix}{}",
            r#"advance(n<f64>) => <f64> := n + 1.
fraction(n<f64>) => <f64> := n + 0.5.
<+ advance
<+ fraction
~slot<f64 => f64> := advance
~v<f64> := 1
~p<f64?> := _
~x<i64?> := _
~> tick {
  v = slot(v)
  p = v
  x = p
}
x"#
        );
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), optional(None));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), optional(Some(2)));
            rt.select_callback("slot", "main", "fraction").unwrap();
            for _ in 0..2 {
                let error = rt.step_active_program().err().expect("fractional store");
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                assert_eq!(output(rt), optional(Some(2)));
            }
            rt.select_callback("slot", "main", "advance").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), optional(Some(3)));
        });
    }

    // Moving the store to a return or binding the optional result first
    // keeps the same conversion. A parameter cannot implicitly narrow.
    let calls = r#"d<m> := 1
identity(v<f64?>) => <f64?> := v.
integer(v<f64?>) => <i64?> := v.
take(v<i64?>) => <i64?> := v."#;
    for (token, expected) in [("2.0", Some(2)), ("_", None)] {
        for store in [
            "x<i64?> := identity(p)",
            "q := identity(p)\nx<i64?> := q",
            "x := take(integer(identity(p)))",
        ] {
            let source = format!("{calls}\np<f64?> := {token}\n{store}\nx");
            on_routes(executor, options, &source, |rt| {
                assert_eq!(output(rt), optional(expected), "{source}");
            });
        }
    }
    rejects(
        options,
        &format!("{calls}\np<f64?> := 2\nx := take(p)"),
        "cannot be passed losslessly",
    );
    let scale = "p<ft_f32?> := 100\nx<m_f64?> := p";
    on_routes(executor, options, scale, |rt| {
        assert_eq!(
            output(rt),
            Data::Option(OptionDraft {
                present: true,
                value: Some(Box::new(Data::F64(mech_core::snapshot::F64Bits::from_f64(
                    30.48,
                )))),
            })
        );
    });

    // Both physical payloads are u32. Schema equality alone would turn
    // 100 centimeters into 100 meters. Skip conversion for the first
    // (empty) sample, convert 100, and then reject 101 before publication.
    let scaled = r#"~p<cm_u32?> := _
~x<m_u32?> := 7
~n<cm_u32> := 100
~> tick {
  x = p
  p = n
  n += 1<cm_u32>
}
x"#;
    on_routes(executor, options, scaled, |rt| {
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), optional(None));
        rt.step_active_program().unwrap();
        let meter = Data::Option(OptionDraft {
            present: true,
            value: Some(Box::new(Data::U32(1))),
        });
        assert_eq!(output(rt), meter);
        for _ in 0..2 {
            let error = rt.step_active_program().err().expect("fractional meter");
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(output(rt), meter);
        }
    });
    rejects(
        options,
        "p<s_f64?> := _\nx<m_f64?> := p",
        "incompatible dimensions",
    );
}

#[test]
fn an_optional_result_of_a_counted_call_keeps_its_existing_tag() {
    review_composition::cpu(counted_options);
}

pub(crate) fn counted_options(ex: &GraphNumericBackend, opt: Optimizations) {
    for (seed, expected) in [("2.0", Some(2)), ("_", None)] {
        let source =
            format!("hold(x<f64?>) => <f64?> := x.\np<f64?> := {seed}\nx<i64?> := p |2> hold\nx");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), optional(expected))
        });
    }
}

#[test]
fn optional_inputs_preserve_their_tag_in_tuples_and_callback_parameters() {
    review_composition::cpu(optional_positions);
}

pub(crate) fn optional_positions(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "d<m> := 1\n"] {
        for (seed, expected) in [("_", None), ("9i64", Some(9))] {
            for (inputs, result) in [("(i64?) => i64?", "i64?"), ("(i64?) ⇒ i64?", "i64?")] {
                let source = format!(
                    "{prefix}pass(x<i64?>) => <{result}> := x.\napply(f<{inputs}>, x<i64?>) => <{result}> := f(x).\nitem<i64?> := {seed}\nout := apply(pass, item)\nout"
                );
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), optional(expected), "{source}")
                });
            }
            let source =
                format!("{prefix}item<i64?> := {seed}\nout<(i64?, u64)> := (item, 3u64)\nout");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(
                    output(rt),
                    Data::Tuple(Box::new([optional(expected), Data::U64(3)])),
                    "{source}"
                )
            });
        }
    }
}
