//! Production receiver boundaries from §11.3.2.
use super::*;
use mech_core::snapshot::F32Bits;

#[test]
fn quantities_inherit_units_only_at_literal_receivers() {
    cpu(receivers)
}

pub fn receivers(ex: &GraphNumericBackend, opt: Optimizations) {
    for (source, value) in [
        ("x := 1<m>\nx", 1.0),
        ("x<m> := 1\nx", 1.0),
        ("id(x<m>) => <m> := x.\nid(1<m>)", 1.0),
        ("x<m> := 6<ft>\nx", 1.8288),
        ("p<[m]:3,1> := [1; 2; 3]\np[3]", 3.0),
        ("p<{d<m>, t<s>}> := {d: 3, t: 1}\np.d", 3.0),
        ("height() => <m> := 100.\nheight()", 100.0),
        ("height() => (h<m>) :=\n  h := 100.\nheight()", 100.0),
        ("t := | d<m> t<s> | 100<ft> 10 |\nt[1].d", 30.48),
        ("t := | d<m> t<s> | 100 10 |\nt[1].t", 10.0),
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), bits(value), "{source}")
        });
    }
    for (level, expected) in [(0, 100.0), (1, 200.0)] {
        let source =
            format!("depth(level<u8>) => <m>\n  ├ 0u8 => 100\n  └ * => 200.\ndepth({level}u8)");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(expected))
        });
    }
    for source in [
        "n := 6\nx<m> := n",
        "x<m> := 6<s>",
        "p<[m]:3,1> := [1; 2; 1 + 2]",
        "p<{d<m>, t<s>}> := {d: 1 + 2, t: 1}",
        "height() => <m> := 50 + 50.\nheight()",
        "depth(level<u8>) => <m>\n  ├ 0u8 => 100\n  └ * => (50 + 50).\ndepth(0u8)",
        "t := | d<m> t<s> | 100<s> 10 |",
        "t := | d<m> t<s> | 50 + 50 10 |",
    ] {
        rejects(opt, source, "incompatible dimensions");
    }
    for (statement, expected) in [
        ("d = 5<m>", 5.0),
        ("d = 5<ft>", 1.524),
        ("d = 0", 0.0),
        ("d += 2<m>", 7.0),
        ("d *= 2", 10.0),
    ] {
        let source = format!("~d<m> := 5\n{statement}\nd");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(expected), "{source}")
        });
    }
    rejects(
        opt,
        "~d<m> := 5\nd = 5",
        "nonzero literal requires a unit suffix",
    );
    rejects(
        opt,
        "~d<m> := 5\nd += 2",
        "arithmetic requires matching dimensions",
    );
    let table = "~measurements := | d<m> t<s> | 100 10 |\nmeasurements[1].d";
    for (input, expected) in [("5<m>", 5.0), ("0", 0.0)] {
        let source = format!("{table} = {input}\nmeasurements[1].d");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(expected))
        });
    }
    rejects(
        opt,
        &format!("{table} = 5"),
        "nonzero literal requires a unit suffix",
    );
    for unit in ["m", "ft"] {
        let source = format!(
            "travel(d<{unit}>, t<s>) => <m/s> := d / t.\nv<m/s> := travel(100<m>, 10<s>)\nv"
        );
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), bits(10.0)));
    }
    for (expr, expected) in [
        ("+ 2<m>", bits(12.)),
        ("> 10<m>", Data::Bool(false)),
        ("* 2", bits(20.)),
        ("/ 2", bits(5.)),
        ("> 0", Data::Bool(true)),
        ("+ 0.0", bits(10.)),
    ] {
        let source = format!("distance<m> := 10\nout := distance {expr}\nout");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
    for (expr, why) in [
        (
            "out<m> := distance + 2",
            "arithmetic requires matching dimensions",
        ),
        (
            "out<bool> := distance > 10",
            "cannot compare different dimensions",
        ),
        (
            "out<(m ^ 2)_f64> := distance * 2",
            "incompatible dimensions",
        ),
        (
            "out<(m ^ 2)_f64> := distance / 2",
            "incompatible dimensions",
        ),
    ] {
        rejects(opt, &format!("distance<m> := 10\n{expr}"), why);
    }
    for offset in ["0<s>", "0<f64>", "z", "(1 - 1)"] {
        rejects(
            opt,
            &format!("distance<m> := 10\nz := 0\nout := distance + {offset}"),
            "arithmetic requires matching dimensions",
        );
    }
    on_routes(ex, opt, "zero() => <m_f32> := 0.\nzero()", |rt| {
        assert_eq!(output(rt), Data::F32(F32Bits::from_bits(0)))
    });
}

#[test]
fn independent_argument_diagnostics_before_entry() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let source = "travel(d<m>, t<s>) => <m/s> := d / t.\nv<m/s> := travel(100, 10)";
        for index in [1, 2] {
            rejects(
                opt,
                source,
                &format!("argument {index} of travel: nonzero literal requires a unit suffix"),
            );
        }
        let source = "use-three(a<m>, b<m>, c<s>) => <m> := a.\nuse-three(0, 1, 2)";
        for index in [2, 3] {
            rejects(
                opt,
                source,
                &format!("argument {index} of use-three: nonzero literal requires a unit suffix"),
            );
        }
    }
}

#[test]
fn named_returns_keep_header_order_and_each_declared_receiver() {
    cpu(|ex, opt| {
        let pair = "pair(x<f32>) = (left<f32>, right<f32>) :=\n  right := x + 2f32; left := x.";
        let one = "twice(x<f32>) = value<f32> :=\n  value := x + x.";
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!("{prefix}{pair}\n\n(a, b) := pair(20f32)\na - b");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::F32(F32Bits::from_f32(-2.)));
            });
            let source = format!("{prefix}{one}\n\ntwice(21f32)");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::F32(F32Bits::from_f32(42.)));
            });
            let source = format!(
                "{prefix}split(x<[f64]:1,2>) = (row<[f64]:1,2>, first<f64>, flag<bool>) :=\n  flag := true; first := x[1]; row := x.\n\n(a, b, ok) := split([3 5])\n(a[2] + b, ok)"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(
                    output(rt),
                    Data::Tuple(vec![bits(8.), Data::Bool(true)].into())
                );
            });
            let source =
                format!("{prefix}identity(x<f32>) = x<f32> :=\n  y := 0f32.\n\nidentity(21f32)");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::F32(F32Bits::from_f32(21.)));
            });
            for (body, reason) in [
                (
                    "(a<f32>, a<f32>) :=\n  a := x.",
                    "duplicate-function-output",
                ),
                (
                    "(a<f32>, b<f32>) :=\n  a := x.",
                    "undefined-function-output",
                ),
            ] {
                rejects(
                    opt,
                    &format!("{prefix}bad(x<f32>) = {body}\n\nbad(1f32)"),
                    reason,
                );
            }
        }
        for body in ["far := x; near := 200", "(far, near) := (x, 2<m>)"] {
            let source =
                format!("lengths(x<m>) = (near<cm>, far<m>) :=\n  {body}.\n\nlengths(3<m>)");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::Tuple(vec![bits(200.), bits(3.)].into()));
            });
        }
    });
}

#[test]
fn tuple_destructure_preserves_positions_captures_and_result() {
    cpu(|ex, opt| {
        let mixed = "mix(d<m>, t<s>) => <(m, s)> := (d, t).\n(distance, time) := mix(3<m>, 4<s>)";
        on_routes(ex, opt, mixed, |rt| {
            assert_eq!(output(rt), Data::Tuple(vec![bits(3.), bits(4.)].into()));
        });
        let converted = format!("{mixed}\nresult<cm> := distance\nresult");
        on_routes(ex, opt, &converted, |rt| assert_eq!(output(rt), bits(300.)));
        rejects(
            opt,
            &format!("{mixed}\nresult<m> := time"),
            "incompatible dimensions",
        );
        let local = r#"(offset, step) := (1<m>, 2<m>)
shift(p<(m, s)>) => <m> :=
  (distance, time) := p
  distance + offset + step.
shift((4<m>, 5<s>))"#;
        on_routes(ex, opt, local, |rt| assert_eq!(output(rt), bits(7.)));
        let partial = "(a, b) := (2<m>, 5<m>, true)\na + b";
        on_routes(ex, opt, partial, |rt| assert_eq!(output(rt), bits(7.)));
        rejects(opt, "(a, b) := 1<m>", "requires a tuple value");
        rejects(
            opt,
            "(a, b, c) := (2<m>, 5<m>)",
            "more names than tuple elements",
        );
        let hidden = "<box> ::= <(m,s)>\nwrap() => <box> := box((1<m>, 2<s>)).\n<+ wrap";
        reject_module(
            opt,
            "+> hidden/wrap\n(x, y) := wrap()",
            &[("hidden", hidden)],
            "cannot inspect opaque",
        );
    });
}

#[test]
fn tuple_quantities_use_canonical_positions() {
    cpu(tuple_positions)
}

pub fn tuple_positions(ex: &GraphNumericBackend, opt: Optimizations) {
    for expr in ["p.1", "p[1]"] {
        let source = format!("p<(m, s)> := (3, 1)\nx<m> := {expr}\nx");
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), bits(3.0)));
    }
    rejects(opt, "p<(m, s)> := (1 + 2, 1)", "incompatible dimensions");
    for (source, expected) in [
        (
            "p<(m, s)> := (3, 1)\np",
            Data::Tuple(vec![bits(3.), bits(1.)].into_boxed_slice()),
        ),
        ("p<(m, s)> := (3, 1)\nk := 2u64\np[k]", bits(1.0)),
        ("p<(m, s)> := (3, 1)\np.2", bits(1.0)),
        ("p<(m, bool)> := (3, true)\np.2", Data::Bool(true)),
        ("p<((m, s), m)> := ((3, 1), 2)\np[1].2", bits(1.0)),
        ("p<(ft, s)> := (100, 1)\nq<(m, s)> := p\nq.1", bits(30.48)),
        (
            "p<(m_f32, s)> := (16777217, 1)\nq<(m_f64, s)> := p\nq.1",
            bits(16777216.0),
        ),
        (
            "first(p<(m, s)>) => <m> := p.1.\np<(m, s)> := (3, 1)\nfirst(p)",
            bits(3.0),
        ),
        (
            "mix(d<m>, t<s>) => <(m, s)> := (d, t).\np := mix(3<m>, 1<s>)\np[1]",
            bits(3.0),
        ),
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
    let local = "p<(m, s)> := (3, 1)";
    assert_ne!(
        semantic_key(local, opt),
        semantic_key("p<(s, m)> := (3, 1)", opt)
    );
    assert_eq!(
        semantic_key(local, opt),
        semantic_key("p<(m_f64, s_f64)> := (3, 1)", opt)
    );
    rejects(opt, &format!("{local}\np[3]"), "index 3 is out of bounds");
    rejects(
        opt,
        &format!("{local}\nx<m> := p.2"),
        "incompatible dimensions",
    );
    rejects(
        opt,
        &format!("{local}\n~i<u64> := 1\nx := p[i]"),
        "heterogeneous tuple requires a constant ordinal",
    );
    let source = "p<(m,m)> := (3,5)\n~i<u64> := 1\n~> tick { i += 1u64 }\ny := p[i]\ny";
    on_routes(ex, opt, source, |rt| {
        assert_eq!(output(rt), bits(3.0));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), bits(5.0));
        for _ in 0..2 {
            let error = rt
                .step_active_program()
                .err()
                .expect("invalid tuple ordinal");
            assert!(
                format!("{error:?}").contains("IndexOutOfRange { index: 3, upper_bound: 2 }"),
                "{error:?}"
            );
            assert_eq!(output(rt), bits(5.0));
        }
    });
    let live =
        "~p<(cm_f64, s_f64)> := (100, 10)\n~> tick { p[1] += 50<cm> }\nq<(m_f64, s_f64)> := p\nq.1";
    on_routes(ex, opt, live, |rt| {
        for expected in [1., 1.5, 2.] {
            if expected != 1. {
                rt.step_active_program().unwrap();
            }
            assert_eq!(output(rt), bits(expected));
        }
    });
    let live = "~d<m> := 1.25\n~> tick { d = 0.1<m> }\np<(m,s)> := (d, 5)\nq<(cm_u32,s)> := p\nq.1";
    on_routes(ex, opt, live, |rt| {
        assert_eq!(output(rt), Data::U32(125));
        for _ in 0..2 {
            let error = rt
                .step_active_program()
                .err()
                .expect("fractional centimeter");
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(output(rt), Data::U32(125));
        }
    });
    rejects(
        opt,
        "p<(m, s)> := (3, 1)\nx<(s, s)> := p",
        "incompatible dimensions",
    );
}
