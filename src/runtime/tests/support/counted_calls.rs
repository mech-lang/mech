//! Counted applications share the ordinary iteration block, even when
//! a typed operand, a helper, or an unrelated declaration is present.
use super::*;
use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};

#[test]
fn counted_calls_preserve_whole_value_and_elementwise_semantics() {
    review_composition::cpu(counted);
}

pub(crate) fn counted(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "d<m> := 1\n"] {
        for (op, expected) in [("|0>", 10.), ("|3>", 13.), ("|[2]>", 12.)] {
            let source = format!(
                "{prefix}next(x<f64>) => <f64> := x + 1.0.\nresult := 10.0 {op} next\nresult"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(expected)));
            });
        }
    }
    let step = "next(x<m>) => <m> := x + 1<m>.";
    for operation in ["|3>", "|[3]>"] {
        let source = format!("{step}\nresult<cm> := 10<m> {operation} next\nresult");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1300.)));
        });
    }
    for (op, expected) in [("|[1 3 2]>", [11., 23., 32.]), ("|[2]>", [12., 22., 32.])] {
        let source = format!(
            "{step}\nseed<[m]:1,3> := [10 20 30]\nresult<[cm]:1,3> := seed {op} next\nresult"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_row(rt, &expected.map(|v| v * 100.))
        });
    }
    let whole = "shift(x<[m]:1,2>) => <[m]:1,2> := x + [1<m> 2<m>].\nseed<[m]:1,2> := [10 20]\nresult := seed |3> shift\nresult";
    on_routes(ex, opt, whole, |rt| assert_row(rt, &[13., 26.]));
}

#[test]
fn counted_calls_recheck_the_live_count_and_do_not_publish_failed_lanes() {
    review_composition::cpu(live);
}

pub(crate) fn live(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = "next(x<m_u32>) => <m_u32> := x + 1<m_u32>.\napply(n<u64>, seed<m_u32>) => <m_u32> := seed |[n * 2u64]> next.\n~n<u64> := 0\n~> tick { n += 1u64 }\nout := apply(n, 10<m_u32>)\nout";
    on_routes(ex, opt, source, |rt| {
        for expected in [10, 12, 14] {
            assert_eq!(output(rt), Data::U32(expected));
            rt.step_active_program().unwrap();
        }
    });
    let invalid = "next(x<m>) => <m> := x + 1<m>.\n~n<f64> := 2\n~> tick { n /= 2.0 }\nseed<[m]:1,2> := [10 20]\nout := seed |[1 n]> next\nout";
    on_routes(ex, opt, invalid, |rt| {
        assert_row(rt, &[11., 22.]);
        rt.step_active_program().unwrap();
        for _ in 0..2 {
            assert_row(rt, &[11., 21.]);
            let error = rt.step_active_program().unwrap_err();
            let diagnostic = format!("{error:?}");
            assert!(
                diagnostic.contains("resident pure step failed")
                    && diagnostic.contains("InvalidInput"),
                "{diagnostic}"
            );
            assert_row(rt, &[11., 21.]);
        }
    });
}

#[test]
fn counted_calls_rollback_the_entire_result_on_a_failing_iteration() {
    review_composition::cpu(recover);
}

pub(crate) fn recover(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = r#"stable(x<m>) => <m> := x.
grow(x<m>) => <m> := x * 1e100.
double(x<m>) => <m> := x * 2.
<+ stable
<+ grow
<+ double
~step<m => m> := stable
~out<[m]:1,2> := [1 2]
~> tick {
  out = out |[1 4]> step
}
out"#;
    on_routes(ex, opt, source, |rt| {
        rt.step_active_program().unwrap();
        assert_row(rt, &[1., 2.]);
        rt.select_callback("step", "main", "grow").unwrap();
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_row(rt, &[1., 2.]);
        }
        rt.select_callback("step", "main", "double").unwrap();
        rt.step_active_program().unwrap();
        assert_row(rt, &[2., 32.]);
    });
}

#[test]
fn counted_calls_check_even_a_zero_trip_contract() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        rejects(
            opt,
            "wrong(x<m>) => <s> := 1.\ny := 4<m> |0> wrong",
            "iteration must preserve",
        );
        rejects(
            opt,
            "next(x<m>) => <m> := x + 1<m>.\ny := 4<m> |[3<s>]> next",
            "dimensionless numeric",
        );
    }
}

#[test]
fn counted_calls_preserve_a_zero_bound_through_a_live_count() {
    use mech_engine::draft16::{Bound, Interface, Module};
    let code = "next(x<m_u32>) => <m_u32> := x + 1<m_u32>.\napply(n<u64>, seed<m_u32>) => <m_u32> := seed |[n * 2u64]> next.\n<+ apply";
    let provider = Module::compile("steps", code, &[]).unwrap();
    let iface = Interface::decode(&provider.interface().encode().unwrap()).unwrap();
    let apply = iface.function("apply").unwrap();
    assert_eq!(apply.summary.writes, Bound::ZERO);
    assert!(apply.summary.requires.is_empty());
    let client =
        "+> steps/{apply}\n<step> := <(u64, m_u32) => m_u32>\ncallback<no-writes(step)> := apply";
    Module::compile("client", client, &[iface]).unwrap();
}

#[test]
fn document_and_checked_stages_bind_callbacks_like_direct_calls() {
    review_composition::cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            for signature in ["(f64) => f64", "f64 => f64"] {
                let prelude = format!(
                    "{prefix}next(x<f64>) => <f64> := x + 1.0.\napply(f<{signature}>, x<f64>) => <f64> := f(x)."
                );
                for (stage, expected) in [
                    ("apply(next, 3.0)", 4.0),
                    ("3.0 |> apply(next, _)", 4.0),
                    ("3.0 |> apply(x: _, f: next)", 4.0),
                    ("3.0 |0> apply(next, _)", 3.0),
                    ("3.0 |2> apply(f: next, x: _)", 5.0),
                    ("3.0 |[2]> apply(next, _)", 5.0),
                ] {
                    let source = format!("{prelude}\nout := {stage}\nout");
                    on_routes(ex, opt, &source, |rt| {
                        assert_eq!(
                            output(rt),
                            Data::F64(F64Bits::from_f64(expected)),
                            "{source}"
                        );
                    });
                }
            }
        }
    });
}

#[test]
fn document_stage_checks_the_callback_and_carried_parameter_even_at_zero_trips() {
    let prefix = "bad(x<bool>) => <bool> := x.\napply(f<(f64) => f64>, x<f64>) => <f64> := f(x).";
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for stage in [
            "apply(bad, 3.0)",
            "3.0 |> apply(bad, _)",
            "3.0 |0> apply(x: _, f: bad)",
        ] {
            rejects(
                opt,
                &format!("{prefix}\nout := {stage}\nout"),
                "incompatible-function-kind",
            );
        }
        rejects(
            opt,
            &format!("{prefix}\nout := 3.0 |0> apply(_, 3.0)\nout"),
            "invalid-application-carrier",
        );
    }
}

#[test]
fn counted_stages_keep_explicit_parameters_in_source_order() {
    review_composition::cpu(arguments);
}

pub(crate) fn arguments(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        let prelude = format!("{prefix}delta(a<f64>, b<f64>) => <f64> := a - b.\n");
        for (stage, expected) in [
            ("|3> delta(_, 2.0)", -5.),
            ("|3> delta(2.0, _)", 1.),
            ("|3> delta(b: 2.0, a: _)", -5.),
            ("|[3]> delta(_, 2.0)", -5.),
            ("|> delta(_, 2.0)", -1.),
            ("|> delta(b: 2.0, a: _)", -1.),
            ("|> delta(8.0, _)", 7.),
        ] {
            let source = format!("{prelude}out := 1.0 {stage}\nout");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(
                    output(rt),
                    Data::F64(F64Bits::from_f64(expected)),
                    "{source}"
                );
            });
        }
        for args in ["_, _", "1.0, 2.0"] {
            let source = format!("{prelude}out := 1.0 |3> delta({args})");
            rejects(opt, &source, "exactly one _");
        }
    }
}

#[test]
fn counted_stages_do_not_reuse_an_outer_owner() {
    let prelude = "<ticket!> ::= <u64>\ntake(t<ticket!>, x<u64>) => <u64> := x.\na := ticket(1u64)";
    review_composition::cpu(|ex, opt| {
        let code = format!("{prelude}\nb := 2u64 |1> take(a, _)\nb");
        on_routes(ex, opt, &code, |rt| assert_eq!(output(rt), Data::U64(2)));
        rejects(opt, &code.replace("|1>", "|2>"), "repeated transfer of a");
        rejects(opt, &format!("{code}\nc := take(a, b)"), "stale owner a");
    });
}
