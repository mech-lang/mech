//! The representation is part of the expected answer, even for small exact inputs.
use super::*;
use mech_core::snapshot::{Complex64Bits, F32Bits};

fn double(x: f64) -> Data {
    Data::F64(F64Bits::from_f64(x))
}
fn row(items: impl IntoIterator<Item = Data>) -> Data {
    Data::Matrix(items.into_iter().collect())
}

#[test]
fn lossless_common_domains() {
    cpu(domains)
}

pub fn domains(ex: &GraphNumericBackend, opt: Optimizations) {
    let single = |x| Data::F32(F32Bits::from_f32(x));
    let rational = |numerator| Data::Rational64 {
        numerator,
        denominator: 1,
    };
    let complex = |x| {
        Data::Complex64(Complex64Bits::new(
            F64Bits::from_f64(x),
            F64Bits::from_f64(0.0),
        ))
    };
    for prefix in ["", "tag<m> := 1\n"] {
        for (a, b, first, second) in [
            ("u8", "f64", double(3.), double(5.)),
            ("u16", "f32", single(3.), single(5.)),
            ("u32", "f32", double(3.), double(5.)),
            ("u8", "i8", Data::I16(3), Data::I16(5)),
            ("u64", "i64", Data::I128(3), Data::I128(5)),
            ("u32", "r64", rational(3), rational(5)),
            ("f64", "c32", complex(3.), complex(5.)),
        ] {
            for sum in ["a + b", "b + a"] {
                let source = format!("{prefix}a<{a}> := 1\nb<{b}> := 2\nout := {sum}\nout");
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), first, "{source}")
                });
                let source = format!(
                    "{prefix}a<[{a}]:1,2> := [1 2]\nb<[{b}]:1,2> := [2 3]\nout := {sum}\nout"
                );
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), row([first.clone(), second.clone()]), "{source}")
                });
            }
        }
        let source = format!(
            "{prefix}wide<u64> := 9007199254740993\ny<f64> := 0.5\nrounded<f64> := wide\nout := rounded + y\nout"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), double(9007199254740992.), "{source}")
        });
    }
}

#[test]
fn operand_intervals_and_receiving_intervals_remain_distinct() {
    cpu(|ex, opt| {
        for prefix in ["", "distance<m> := 1\n"] {
            let operands = format!("{prefix}x<u8:1..=10> := 8\ny<u8:1..=10> := 3");
            let inferred = format!("{operands}\na := x + y\na");
            let declared = |bounds: &str| format!("{prefix}a<u8:{bounds}> := 11\na");
            let sum = semantic_key(&inferred, opt);
            assert_eq!(sum, semantic_key(&declared("2..=20"), opt));
            assert_ne!(sum, semantic_key(&declared("11..=11"), opt));
            on_routes(ex, opt, &inferred, |rt| {
                assert_eq!(output(rt), Data::U8(11))
            });
            rejects(
                opt,
                &format!("{operands}\na<u8:1..=10> := x + y\na"),
                "value outside interval 1..=10",
            );
            // A wider destination cannot authorize wraparound of the u8 operation.
            rejects(
                opt,
                &format!("{prefix}a<u16> := 255u8 + 1u8\na"),
                "no valid result in u8",
            );
        }
    });
}

#[test]
fn precision_diagnostic_identifies_the_operand_that_would_round() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "distance<m> := 1\n"] {
            for (name, kind, other) in [("wide", "u64", "f64"), ("offset", "i64", "f32")] {
                for expr in [format!("{name} + y"), format!("y - {name}")] {
                    for bindings in [
                        format!("{name}<{kind}> := 1\ny<{other}> := 2"),
                        format!("{name}<[{kind}]:1,2> := [1 2]\ny<[{other}]:1,2> := [2 3]"),
                    ] {
                        let message = format!(
                            "Some {kind} values lose precision in {other}. Convert {name} explicitly if rounding is intended."
                        );
                        rejects(
                            opt,
                            &format!("{prefix}{bindings}\nout := {expr}\nout"),
                            &message,
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn no_implicit_loss_even_when_the_values_fit() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for (a, b) in [
                ("u64", "f64"),
                ("r64", "f64"),
                ("u64", "r64"),
                ("u128", "i128"),
            ] {
                for sum in ["a + b", "b + a"] {
                    for args in [
                        format!("a<{a}> := 1\nb<{b}> := 2"),
                        format!("a<[{a}]:1,2> := [1 2]\nb<[{b}]:1,2> := [2 3]"),
                    ] {
                        rejects(
                            opt,
                            &format!("{prefix}{args}\nout := {sum}\nout"),
                            "no lossless promotion",
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn compare_represented_lanes_before_rounding() {
    cpu(comparisons)
}

pub fn comparisons(ex: &GraphNumericBackend, opt: Optimizations) {
    let flags = |a, b| row([Data::Bool(a), Data::Bool(b)]);
    for prefix in ["", "tag<m> := 1\n"] {
        let source =
            format!("{prefix}a<[u32]:1,2> := [1 2]\nb<[f32]:1,2> := [2 2]\nout := a < b\nout");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), flags(true, false), "{source}")
        });
    }
    // The two adjacent inch values straddle the represented meter value.
    for (second, expr) in [
        ("b<[m]:1,2> := [0.1778 0.1778]", "a < b"),
        ("b<m> := 0.1778", "b > a"),
        ("b<m> := 0.1778", "a < b"),
    ] {
        let source = format!(
            "~a<[in]:1,2> := [7 7.000000000000001]\n{second}\nout := {expr}\n~> tick {{ a[1] = 8<in> }}\nout"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), flags(true, false), "{source}");
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), flags(false, false), "{source}");
        });
    }
}

#[test]
fn broadcast_axes_belong_to_the_operation() {
    cpu(broadcasts)
}

pub fn broadcasts(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for (op, expected) in [
            ("a + b", row([3., 4., 6., 5., 6., 8.].map(double))),
            ("b + a", row([3., 4., 6., 5., 6., 8.].map(double))),
            (
                "a < b",
                row([true, false, false, true, true, false].map(Data::Bool)),
            ),
            (
                "b > a",
                row([true, false, false, true, true, false].map(Data::Bool)),
            ),
        ] {
            let source =
                format!("{prefix}a<[u32]:1,3> := [1 2 4]\nb<[f32]:2,1> := [2;4]\nout := {op}\nout");
            on_routes(ex, opt, &source, |rt| {
                let snapshot = rt.program_output_value().unwrap().unwrap();
                let value = snapshot.value();
                let schemas = value.schemas().unwrap();
                let mech_core::SchemaBody::Matrix { dimensions, .. } =
                    schemas.get(value.schema()).unwrap().body()
                else {
                    panic!("expected a matrix")
                };
                let shape: Vec<_> = dimensions
                    .iter()
                    .map(|d| value.shape().resolve_dimension(d).unwrap())
                    .collect();
                assert_eq!(shape, [2, 3], "{source}");
                assert_eq!(output(rt), expected, "{source}");
            });
        }
        for op in ["+", "<"] {
            let source = format!(
                "{prefix}a<[u32]:2,3> := [1 2 3; 4 5 6]\nb<[f32]:3,2> := [1 2; 3 4; 5 6]\nout := a {op} b\nout"
            );
            rejects(opt, &source, "different matrix shapes");
        }
        let source = format!(
            "{prefix}~a<[f64]:1,2> := [1 2]\nb<[c32]:1,2> := [2i 3i]\nout := a + b\n~> tick {{ a[2] = 16777217 }}\nout"
        );
        on_routes(ex, opt, &source, |rt| {
            let z = |x, y| {
                Data::Complex64(Complex64Bits::new(
                    F64Bits::from_f64(x),
                    F64Bits::from_f64(y),
                ))
            };
            assert_eq!(output(rt), row([z(1., 2.), z(2., 3.)]), "{source}");
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), row([z(1., 2.), z(16777217., 3.)]), "{source}");
        });
    }
}

#[test]
fn arithmetic_unit_survives_store_and_call_boundaries() {
    cpu(rounding)
}

pub fn rounding(ex: &GraphNumericBackend, opt: Optimizations) {
    const DIRECT: u64 = 0x40541eb851eb851f;
    const METERS: u64 = 0x3fe9c0ebedfa43fe;
    const INDIRECT: u64 = 0x40541eb851eb851e;
    for (body, expected) in [
        ("x<cm_f64> := (a + b)\nx", DIRECT),
        (
            "add(l<m_f64>,r<ft_f64>) => <cm_f64> := l + r.\nx := add(a,b)\nx",
            DIRECT,
        ),
        (
            "r<{distance<cm_f64>}> := {distance: a + b}\nr.distance",
            DIRECT,
        ),
        ("~x<cm_f64> := 50\nx += b\nx", DIRECT),
        ("~x<cm_f64> := 50\nx = x + b\nx", DIRECT),
        ("intermediate := a + b\nintermediate", METERS),
        (
            "cm-id(s<cm_f64>) => <cm_f64> := s.\nx := cm-id(a + b)\nx",
            INDIRECT,
        ),
        ("x<cm_f64> := (a + b) * 1\nx", INDIRECT),
    ] {
        let source = format!("a<m_f64> := 0.5\nb<ft_f64> := 1\n{body}");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(
                output(rt),
                Data::F64(F64Bits::from_bits(expected)),
                "{source}"
            )
        });
    }
}

#[test]
fn known_lane_failure_is_a_compile_error() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for (prefix, invalid, fractional) in [
            ("", "integer-interval-violation", "fractional-integer-store"),
            (
                "tag<m> := 1\n",
                "no valid result in u32",
                "fractional result cannot be stored",
            ),
        ] {
            rejects(
                opt,
                &format!("{prefix}x<[u32]:1,2> := [1 2]\nout := x - 2\nout"),
                invalid,
            );
            rejects(
                opt,
                &format!("{prefix}out<[u32]:1,2> := [5 7] / 2\nout"),
                fractional,
            );
        }
    }
}

#[test]
fn checked_lanes_follow_the_selected_width() {
    cpu(live_widths)
}

pub fn live_widths(ex: &GraphNumericBackend, opt: Optimizations) {
    for (mask, expected) in [
        ("false false false", vec![]),
        ("true false true", vec![true, false]),
        ("true true true", vec![true, false, false]),
    ] {
        for expr in ["xs < 2u8", "2u8 > xs"] {
            let source = format!(
                "{KEEP}\n~q<[bool]:1,3> := [true true true]\n~> tick {{ q = [{mask}] }}\nxs := keep([1 2 3],q)\nout := {expr}\nout"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(
                    output(rt),
                    row([true, false, false].map(Data::Bool)),
                    "{source}"
                );
                rt.step_active_program().unwrap();
                assert_eq!(
                    output(rt),
                    row(expected.iter().copied().map(Data::Bool)),
                    "{source}"
                );
            });
        }
    }
}

#[test]
fn domain_is_not_narrowed_by_small_values_or_a_destination() {
    cpu(precision)
}

pub fn precision(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for op in ["+", "-", "*", "/", "<", "=="] {
            let source = format!("{prefix}x<u64:0..=2> := 1\ny<f64> := 2\nz := x {op} y\nz");
            rejects(opt, &source, "no lossless promotion");
        }
        rejects(
            opt,
            &format!("{prefix}x<u64:0..=2> := 1\ny<f64> := 2\nz<f64> := x + y\nz"),
            "no lossless promotion",
        );
        for sum in ["x + 256", "256 + x"] {
            rejects(
                opt,
                &format!("{prefix}x<u8> := 1\ny<f64> := {sum}\ny"),
                "integer overflow for u8",
            );
        }
        for (expr, expected) in [
            ("x + y", 16777218.0),
            ("x - y", 16777216.0),
            ("x * y", 16777217.0),
            ("x / y", 16777217.0),
        ] {
            let source = format!(
                "{prefix}~x<u32> := 5\ny<f32> := 1\n~> tick {{ x = 16777217 }}\nz := {expr}\nz"
            );
            on_routes(ex, opt, &source, |rt| {
                ex.reset_stats();
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), double(expected), "{source}");
                assert_float_dispatch(ex);
            });
        }
        for (expr, expected) in [("a + b", double(5.)), ("a < b", Data::Bool(true))] {
            // Linear selection is column-major even though the snapshot
            // comparison in broadcasts() expects canonical row-major data.
            let source = format!(
                "{prefix}a<[u32]:1,3> := [1 2 4]\nb<[f32]:2,1> := [2;4]\nout := {expr}\nout[2]"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), expected, "{source}")
            });
        }
        for (source, expected) in [
            (
                "double(x<f64>) => <f64> := x * 2.\ndouble(0.1)",
                Data::F64(F64Bits::from_bits(0x3fc999999999999a)),
            ),
            (
                "offset() => <f64> := 0.1.\noffset()",
                Data::F64(F64Bits::from_bits(0x3fb999999999999a)),
            ),
            (
                "weights<[f64]:1,3> := [0.1 0.2 0.3]\nweights",
                row([0x3fb999999999999a, 0x3fc999999999999a, 0x3fd3333333333333]
                    .map(|bits| Data::F64(F64Bits::from_bits(bits)))),
            ),
            (
                "tenth<r64> := 0.1\ntenth",
                Data::Rational64 {
                    numerator: 1,
                    denominator: 10,
                },
            ),
        ] {
            on_routes(ex, opt, &format!("{prefix}{source}"), |rt| {
                assert_eq!(output(rt), expected, "{source}")
            });
        }
    }
}

#[test]
fn live_centimeter_sum_rounds_after_addition_and_before_a_call() {
    cpu(receiving_unit);
}

pub fn receiving_unit(ex: &GraphNumericBackend, opt: Optimizations) {
    // 80.48 rounds to 0x42a0f5c3, whereas adding single-precision
    // operands gives 0x42a0f5c2. On the next turn, converting the two
    // binary64 values to cm leaves one ulp (2^-45) after cancellation.
    // Computing in meters first, or rounding both to f32, gives zero.
    let declarations = "widen(x<cm_f32>) => <cm_f64> := x.\n\
                        ~a<m_f64> := 0.5\n~b<ft_f64> := 1\n\
                        ~> tick {\n  a = -2.1336<m>\n  b = 7<ft>\n}";
    for sum in ["a + b", "b + a"] {
        for (expression, unit, first, second) in [
            (
                "d",
                "cm_f32",
                Data::F32(F32Bits::from_bits(0x42a0_f5c3)),
                Data::F32(F32Bits::from_bits(0x2900_0000)),
            ),
            (
                "widen(d)",
                "cm_f64",
                Data::F64(F64Bits::from_bits(0x4054_1eb8_6000_0000)),
                Data::F64(F64Bits::from_bits(0x3d20_0000_0000_0000)),
            ),
        ] {
            let source =
                format!("{declarations}\nd<cm_f32> := {sum}\nresult := {expression}\nresult");
            assert_eq!(
                semantic_key(&source, opt),
                semantic_key(&format!("result<{unit}> := 1\nresult"), opt)
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), first, "{source}");
                ex.reset_stats();
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), second, "{source}");
                assert_float_dispatch(ex);
            });
        }
    }
}

#[test]
fn unit_names_and_computed_dimensions_survive_decoding() {
    cpu(unit_expressions);
}

pub fn unit_expressions(ex: &GraphNumericBackend, opt: Optimizations) {
    let velocity = semantic_key("x<(m / s)_f64> := 1\nx", opt);
    for (line, expected) in [
        ("speed<m/s> := 1.0<m/s>", 1.0),
        ("<mps> := <m/s>\nspeed<mps> := 1", 1.0),
        ("speed<(m / s)_f64> := 1.0<m / s>", 1.0),
        ("speed := 10<m> / 2<s>", 5.0),
    ] {
        let source = format!("<m/s> := <m / s>\n{line}\nspeed");
        assert_eq!(semantic_key(&source, opt), velocity, "{line}");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), double(expected), "{line}")
        });
    }

    // m/s is in the default prelude. Exercise a pair with no compact
    // prelude entry to test the same scope change on the public loader.
    let defs = "<stride> := <m>\n<period> := <s>";
    for line in [
        "speed<stride/period> := 1.0<stride/period>",
        "<mps> := <stride/period>\nspeed<mps> := 1",
    ] {
        rejects(
            opt,
            &format!("{defs}\n{line}"),
            "unknown kind 'stride/period'",
        );
        let source = format!("{defs}\n<stride/period> := <stride / period>\n{line}\nspeed");
        assert_eq!(semantic_key(&source, opt), velocity);
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), double(1.0)));
    }
    for (line, expected) in [
        ("speed<(stride / period)_f64> := 1.0<stride / period>", 1.0),
        ("speed := 10<stride> / 2<period>", 5.0),
    ] {
        let source = format!("{defs}\n{line}\nspeed");
        assert_eq!(semantic_key(&source, opt), velocity);
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), double(expected))
        });
    }

    for (unit, expected) in [("m/s", 0.3048), ("m / s", 1.0)] {
        let source = format!("<m/s> := <ft / s>\nx<(m / s)_f64> := 1<{unit}>\nx");
        assert_eq!(semantic_key(&source, opt), velocity);
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), double(expected))
        });
    }
    let square = "x<(m/s ^ 2)_f64> := 1\nx";
    let acceleration = "x<(m / s ^ 2)_f64> := 1\nx";
    assert_ne!(semantic_key(square, opt), semantic_key(acceleration, opt));
    for (source, other) in [
        (square, "x<(m ^ 2 / s ^ 2)_f64> := 1\nx"),
        (acceleration, "x<m/s^2_f64> := 1\nx"),
    ] {
        assert_eq!(semantic_key(source, opt), semantic_key(other, opt));
        on_routes(ex, opt, source, |rt| assert_eq!(output(rt), double(1.0)));
    }
    for invalid in ["m /s", "m/ s"] {
        rejects(
            opt,
            &format!("x<{invalid}> := 1"),
            "requires whitespace on both sides",
        );
    }
}

#[test]
fn quantity_roles_and_cancellation() {
    cpu(quantities)
}

pub fn quantities(ex: &GraphNumericBackend, opt: Optimizations) {
    let ratio = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    for (source, expected) in [
        ("5<(m / m)_u32> / 2<(m / m)_u32>", Data::U32(2)),
        ("5<m_u32> / 2<m_u32>", ratio(5, 2)),
        ("1<m_u32> / 1<ft_u32>", ratio(1250, 381)),
        ("x<(m / s)_f64> := 1\ny<m/s_f64> := x\ny", double(1.0)),
        (
            "x<quantity(m, f32)> := 2\ny<m_f32> := x\ny",
            Data::F32(F32Bits::from_f32(2.)),
        ),
        (
            "<span> := <mm>\nx<span_u16:0..=30000> := 30000\nx",
            Data::U16(30000),
        ),
        ("x<mm_u16:0..=30000> := 0\nx", Data::U16(0)),
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
    for (source, why) in [
        (
            "bad<(m / ft)_u32> := 3",
            "dimensionless scale requires a magnitude",
        ),
        (
            "3<(m / ft)_u32>",
            "dimensionless scale requires a magnitude",
        ),
        ("x<m_f32_f64> := 3", "expected one '_'"),
        ("x<m / s_f64> := 1", "parenthesize a compound unit"),
        ("x<mm_u16:0..=30000> := 30001", "outside interval"),
    ] {
        rejects(opt, source, why);
    }
    // Round 5*1250/(2*381), 7*1250/(2*381) and 1250/381 once.
    let word = |bits| Data::F64(F64Bits::from_bits(bits));
    let source = "~x<[m_f64]:1,2> := [5 7]\n~> tick { x[1] = 2<m> }\nout := x / 2<ft_f64>\nout";
    on_routes(ex, opt, source, |rt| {
        assert_eq!(
            output(rt),
            row([word(0x402067799de6779a), word(0x4026f743dd0f743e)])
        );
        rt.step_active_program().unwrap();
        assert_eq!(
            output(rt),
            row([word(0x400a3f28fca3f290), word(0x4026f743dd0f743e)])
        );
    });
}

#[test]
fn only_the_immediate_receiver_chooses_a_mixed_arithmetic_unit() {
    cpu(receiver_units)
}

pub fn receiver_units(ex: &GraphNumericBackend, opt: Optimizations) {
    // In centimeters: round(50 + round(30.48 * b)). Via meters:
    // round(100 * round(0.5 + round(0.3048 * b))). The answers differ
    // by one binary64 step on both turns.
    const DIRECT: [u64; 2] = [0x4054_1eb8_51eb_851f, 0x405b_bd70_a3d7_0a3e];
    const VIA_M: [u64; 2] = [0x4054_1eb8_51eb_851e, 0x405b_bd70_a3d7_0a3d];
    let floats = |words: [u64; 2]| words.map(|word| Data::F64(F64Bits::from_bits(word)));
    let present = |value| {
        Data::Option(mech_core::snapshot::OptionDraft {
            present: true,
            value: Some(Box::new(value)),
        })
    };
    for (body, expected) in [
        ("v<cm> := (a + b)\nv", floats(DIRECT)),
        ("v := | d<cm> t<s> | (a + b) 1 |\nv[1].d", floats(DIRECT)),
        ("v<[cm]:1,2> := [(a + b) 0]\nv[1]", floats(DIRECT)),
        ("v<(cm, s)> := ((a + b), 1)\nv.1", floats(DIRECT)),
        ("v<{d<cm>}> := {d: a + b}\nv.d", floats(DIRECT)),
        ("v<cm?> := a + b\nv", floats(DIRECT).map(present)),
        (
            "sum(l<m>, r<ft>) => <cm>\n  ├ (*, *) if r > 0 => (l + r)\n  └ (*, *) => 0.\nsum(a, b)",
            floats(DIRECT),
        ),
        ("take(x<cm>) => <cm> := x.\ntake(a + b)", floats(VIA_M)),
        ("v<cm> := (a + b) * 1\nv", floats(VIA_M)),
        ("v<cm> := (a + b) + 0<m>\nv", floats(VIA_M)),
        (
            "intermediate := a + b\nv<cm> := intermediate\nv",
            floats(VIA_M),
        ),
    ] {
        let src = format!("a<m> := 0.5\n~b<ft> := 1\n~> tick {{ b = 2<ft> }}\n{body}");
        on_routes(ex, opt, &src, |rt| {
            for (turn, want) in expected.iter().enumerate() {
                if turn != 0 {
                    rt.step_active_program().unwrap();
                }
                assert_eq!(&output(rt), want, "{src}, turn {turn}");
            }
        });
    }
    for (update, expected) in [
        ("v = (a + b)", DIRECT[0]),
        ("v += (a + b)", VIA_M[0]),
        ("v -= (a + b)", VIA_M[0] | 1 << 63),
        ("v += a\nv += b", DIRECT[0]),
    ] {
        let src = format!("a<m> := 0.5\nb<ft> := 1\n~v<cm> := 0\n~> tick {{ {update} }}\nv");
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), double(0.0));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_bits(expected)), "{src}");
        });
    }
}

#[test]
fn declared_stores_round_once_at_each_live_update() {
    cpu(check_live_receivers)
}

pub fn check_live_receivers(ex: &GraphNumericBackend, opt: Optimizations) {
    // Round binary64(previous binary32 + binary64(0.1)) to binary32 on
    // every write. Keeping a hidden f64 accumulator would end at 0x3f800000.
    const WORDS: [u32; 10] = [
        0x3dcc_cccd,
        0x3e4c_cccd,
        0x3e99_999a,
        0x3ecc_cccd,
        0x3f00_0000,
        0x3f19_999a,
        0x3f33_3334,
        0x3f4c_ccce,
        0x3f66_6668,
        0x3f80_0001,
    ];
    for prefix in ["", "tag<m> := 1\n"] {
        for update in ["t = t + dt", "t += dt"] {
            let src = format!("{prefix}~t<f32> := 0.0\ndt<f64> := 0.1\n~> tick {{ {update} }}\nt");
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), Data::F32(F32Bits::from_bits(0)), "{src}");
                for word in WORDS {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::F32(F32Bits::from_bits(word)), "{src}");
                }
            });
        }
    }
}

#[test]
fn normalized_aliases_select_the_operator_before_scaling_rows() {
    cpu(normalized_rows)
}

pub fn normalized_rows(ex: &GraphNumericBackend, opt: Optimizations) {
    let ratio = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    for (lhs, rhs, expected) in [
        ("(m / m)_u32", "u32", row([Data::U32(2), Data::U32(1)])),
        ("m_u32", "m_u32", row([ratio(5, 2), ratio(1, 1)])),
        ("m_u32", "ft_u32", row([ratio(3125, 381), ratio(1250, 381)])),
    ] {
        for aliases in [false, true] {
            let (prefix, a, b) = if aliases {
                (
                    format!("<first> := <{lhs}>\n<second> := <{rhs}>\n"),
                    "first",
                    "second",
                )
            } else {
                (String::new(), lhs, rhs)
            };
            let src =
                format!("{prefix}a<[{a}]:1,2> := [5 1]\nb<[{b}]:1,2> := [2 1]\nout := a / b\nout");
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), expected, "{src}")
            });
        }
    }
    rejects(
        opt,
        "<bad> := <(m / ft)_u32>\na<[bad]:1,2> := [1 2]",
        "dimensionless scale requires a magnitude",
    );
}

#[test]
fn signed_zero_and_gradual_underflow_in_aliased_rows() {
    cpu(zero_rows)
}

pub fn zero_rows(ex: &GraphNumericBackend, opt: Optimizations) {
    for (repr, normal, tiny, triple, sign, half_normal) in [
        (
            "f32",
            "1.1754943508222875e-38",
            "1.401298464324817e-45",
            "4.203895392974451e-45",
            1u64 << 31,
            1u64 << 22,
        ),
        (
            "f64",
            "2.2250738585072014e-308",
            "4.9406564584124654e-324",
            "1.4821969375237396e-323",
            1u64 << 63,
            1u64 << 51,
        ),
    ] {
        let words = |v: [u64; 4]| {
            row(v.map(|bits| {
                if repr == "f32" {
                    Data::F32(F32Bits::from_bits(bits as u32))
                } else {
                    Data::F64(F64Bits::from_bits(bits))
                }
            }))
        };
        for use_alias in [true, false] {
            let full = format!("m_{repr}");
            let (alias, unit) = if use_alias {
                (format!("<sample> := <{full}>\n"), "sample")
            } else {
                (String::new(), full.as_str())
            };
            let src = format!(
                "{alias}a<[{unit}]:1,4> := [{normal} {tiny} -{tiny} {triple}]\n~divisor<{unit}> := 2\n~> tick {{ divisor = -2<{full}> }}\nout := a / divisor\nout"
            );
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), words([half_normal, 0, sign, 2]), "{src}");
                rt.step_active_program().unwrap();
                assert_eq!(
                    output(rt),
                    words([sign | half_normal, sign, 0, sign | 2]),
                    "{src}"
                );
            });
        }
        let src = format!(
            "<reading> := <ft_{repr}>\na<[reading]:1,4> := [-0.0 0.0 -0.0 0.0]\nb<[m_{repr}]:1,4> := a\nb"
        );
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), words([sign, 0, sign, 0]), "{src}")
        });
    }
}

#[test]
fn quantity_lane_operations_preserve_zero_signs_and_abort_before_overflow() {
    cpu(zero_operations)
}

pub fn zero_operations(ex: &GraphNumericBackend, opt: Optimizations) {
    for (repr, max) in [
        ("f32", "3.4028234663852886e38"),
        ("f64", "1.7976931348623157e308"),
    ] {
        let alias = format!("<reading> := <m_{repr}>\n");
        let words = |v: [bool; 4]| {
            row(v.map(|negative| {
                let value = if negative { -0.0 } else { 0.0 };
                if repr == "f32" {
                    Data::F32(F32Bits::from_f32(value as f32))
                } else {
                    double(value)
                }
            }))
        };
        let neg = true;
        let pos = false;
        // The inputs cover (-,-), (+,-), (-,+), (+,+). A live tick
        // flips just the left signs. Compare both versions bit-for-bit.
        let prelude = format!(
            "{alias}~a<[reading]:1,4> := [-0.0 0.0 -0.0 0.0]\nb<[reading]:1,4> := [-0.0 -0.0 0.0 0.0]\np<[{repr}]:1,4> := [2 2 -2 -2]\n~> tick {{ a = -a }}\n"
        );
        let equal = row([
            Data::Bool(true),
            Data::Bool(true),
            Data::Bool(true),
            Data::Bool(true),
        ]);
        for (expr, initial, after) in [
            (
                "-a",
                words([pos, neg, pos, neg]),
                words([neg, pos, neg, pos]),
            ),
            (
                "a + b",
                words([neg, pos, pos, pos]),
                words([pos, neg, pos, pos]),
            ),
            (
                "a - b",
                words([pos, pos, neg, pos]),
                words([pos, pos, pos, neg]),
            ),
            (
                "a * p",
                words([neg, pos, pos, neg]),
                words([pos, neg, neg, pos]),
            ),
            (
                "a / p",
                words([neg, pos, pos, neg]),
                words([pos, neg, neg, pos]),
            ),
            ("a == b", equal.clone(), equal),
        ] {
            let src = format!("{prelude}out := {expr}\nout");
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), initial, "{src}");
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), after, "{src}");
            });
        }
        let other = if repr == "f32" { "f64" } else { "f32" };
        let src = format!(
            "{alias}a<[ft_{other}]:1,4> := [-0.0 0.0 -0.0 0.0]
b<[reading]:1,4> := a
b"
        );
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), words([neg, pos, neg, pos]), "{src}")
        });
        for (initial, expr, expected, failure) in [
            (max, "a * 2", 2.0, "floating overflow"),
            ("0.0", "1 / a", 1.0, "division by zero"),
            ("-0.0", "1 / a", 1.0, "division by zero"),
        ] {
            let known = format!(
                "{alias}a<[reading]:1,2> := [1 {initial}]
out := {expr}"
            );
            rejects(opt, &known, failure);
            let src = format!(
                "{alias}~a<[reading]:1,2> := [1 1]\n~> tick {{ a[2] = {initial}<m_{repr}> }}\nout := {expr}\nout"
            );
            let lane = if repr == "f32" {
                Data::F32(F32Bits::from_f32(expected as f32))
            } else {
                double(expected)
            };
            let expected = row([lane.clone(), lane]);
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), expected, "{src}");
                for _ in 0..2 {
                    let err = rt.step_active_program().err().expect("invalid second lane");
                    assert!(format!("{err:?}").contains("Arithmetic"), "{src}: {err:?}");
                    assert_eq!(output(rt), expected, "{src}");
                }
            });
        }
    }
}

#[test]
fn negation_tracks_each_specialization_before_the_receiving_conversion() {
    cpu(|ex, opt| {
        let generic = r#"
invert(a<[*T]:1,*n>) => <[T]:1,n> := -a.
distance<[cm_f64]:1,2> := [125 -0.0]
times<[s_f32]:1,3> := [-3 0.0 4]
"#;
        let length = "x<[m_f32]:1,2> := invert(distance)";
        let time = "y<[s_f32]:1,3> := invert(times)";
        for (first, second, expected) in [
            (length, time, &[3.0f32, -0.0, -4.0][..]),
            (time, length, &[-1.25, 0.0][..]),
        ] {
            let source = format!("{generic}{first}\n{second}");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(
                    output(rt),
                    row(expected.iter().map(|x| Data::F32(F32Bits::from_f32(*x)))),
                    "{source}"
                );
            });
        }
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!("{prefix}~a<f64> := 0.0\n~> tick {{ a = -a }}\nout := -a\nout");
            on_routes(ex, opt, &source, |rt| {
                for expected in [-0.0, 0.0, -0.0] {
                    assert_eq!(output(rt), double(expected), "{source}");
                    rt.step_active_program().unwrap();
                }
            });
        }
        rejects(
            opt,
            "a<[m_u32]:1,2> := [0 1]\nout := -a",
            "cannot negate an unsigned integer",
        );
        rejects(
            opt,
            "<tag> ::= <i32>\na := [tag(1) tag(2)]\nout := -a",
            "nominal arithmetic requires explicit unwrapping",
        );
    });
}

#[test]
fn checked_bounds_survive_intersection_and_decoding() {
    cpu(bounds)
}

pub fn bounds(ex: &GraphNumericBackend, opt: Optimizations) {
    // Compare both the result and its entire successful domain. The constants
    // alone cannot distinguish an inferred interval from a singleton.
    for prefix in ["", "tag<m> := 1\n"] {
        for (inputs, expr, expected, value) in [
            (
                "x<u8:1..5> := 4\ny<u8:1..5> := 4",
                "x + y",
                "<u8:2..=8> := 8",
                Data::U8(8),
            ),
            (
                "x<u8:200..=255> := 200\ny<u8:1..=10> := 1",
                "x + y",
                "<u8:201..=255> := 201",
                Data::U8(201),
            ),
            (
                "x<u8:2..=5> := 5\ny<u8:4..=7> := 4",
                "x - y",
                "<u8:0..=1> := 1",
                Data::U8(1),
            ),
            (
                "x<i8:-3..=2> := -3\ny<i8:-4..=5> := 5",
                "x * y",
                "<i8:-15..=12> := -15",
                Data::I8(-15),
            ),
            ("x<i8:-3..=2> := 2", "-x", "<i8:-2..=3> := -2", Data::I8(-2)),
            (
                "x<i8:-9..=4> := -9\ny<i8:-3..=2> := 2",
                "x / y",
                "<i8:-9..=9> := -4",
                Data::I8(-4),
            ),
            (
                "x<i8:-9..=4> := -8\ny<i8:-3..=2> := -3",
                "x % y",
                "<i8:-2..=2> := -2",
                Data::I8(-2),
            ),
        ] {
            let source = format!("{prefix}{inputs}\nout := {expr}\nout");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), value, "{source}")
            });
            let declared = format!("{prefix}out{expected}\nout");
            assert_eq!(
                semantic_key(&source, opt),
                semantic_key(&declared, opt),
                "{source} expected {expected}"
            );
        }
    }
}

#[test]
fn checked_bounds_never_authorize_live_wraparound() {
    cpu(live_bounds)
}

pub fn live_bounds(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for (kind, step, inputs, expr, first, last, committed) in [
            (
                "u8",
                "+",
                "~x<u8:200..=255> := 244\ny<u8:1..=10> := 10",
                "x + y",
                Data::U8(254),
                Data::U8(255),
                Data::U8(245),
            ),
            (
                "u8",
                "-",
                "~x<u8:2..=5> := 5\ny<u8:4..=7> := 4",
                "x - y",
                Data::U8(1),
                Data::U8(0),
                Data::U8(4),
            ),
            (
                "i8",
                "-",
                "~x<i8:-128..=-126> := -126",
                "-x",
                Data::I8(126),
                Data::I8(127),
                Data::I8(-127),
            ),
            (
                "i8",
                "-",
                "~x<i8:-128..=-126> := -126\ny<i8> := -1",
                "x / y",
                Data::I8(126),
                Data::I8(127),
                Data::I8(-127),
            ),
            (
                "i8",
                "-",
                "~x<i8:-128..=-126> := -126\ny<i8> := -1",
                "x % y",
                Data::I8(0),
                Data::I8(0),
                Data::I8(-127),
            ),
        ] {
            let source = format!(
                r#"{prefix}advance(v<{kind}>) => <{kind}> := v {step} 1{kind}.
hold(v<{kind}>) => <{kind}> := v.
<+ advance
<+ hold
~step<{kind} => {kind}> := advance
{inputs}
~> tick {{ x = step(x) }}
out := {expr}
out"#
            );
            on_routes(ex, opt, &source, |rt| {
                let check = |rt: &mech_runtime::MechRuntime| {
                    assert_eq!(output(rt), last, "{source}");
                    assert_eq!(
                        rt.root_symbol_value("x")
                            .unwrap()
                            .value()
                            .canonical_data_draft()
                            .unwrap(),
                        committed,
                        "{source}"
                    );
                };
                assert_eq!(output(rt), first);
                rt.step_active_program().unwrap();
                check(rt);
                for _ in 0..2 {
                    let error = rt.step_active_program().expect_err(&source);
                    assert!(
                        format!("{error:?}").contains("Arithmetic"),
                        "{source} {error:?}"
                    );
                    check(rt);
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                }
                rt.select_callback("step", "main", "hold").unwrap();
                rt.step_active_program().unwrap();
                check(rt);
            });
        }
    }
}

#[test]
fn checked_bounds_reject_divisor_domains_with_no_valid_pair() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for op in ["/", "%"] {
                for (divisor, reason) in [
                    ("<i8:0..=0> := 0", "division by zero"),
                    ("<i8:-1..=0> := -1", "division overflow"),
                ] {
                    let source = format!(
                        "{prefix}~x<i8:-128..=-128> := -128\n~y{divisor}\nout := x {op} y\nout"
                    );
                    rejects(opt, &source, reason);
                }
            }
        }
    }
}

// The scalar bits cannot distinguish these reference quantities. Both
// their decoded identity and the conversion into each reference matter.
#[test]
fn reference_dimensions_keep_their_identity_after_erasure() {
    cpu(reference_dimensions);
}

pub fn reference_dimensions(ex: &GraphNumericBackend, opt: Optimizations) {
    let mut identities = std::collections::BTreeSet::new();
    for name in ["m", "s", "kg", "K", "A", "mol", "cd"] {
        let direct = format!("distance<{name}_f64> := 10\ndistance");
        let reference = semantic_key(&direct, opt);
        assert!(identities.insert(reference), "duplicate dimension {name}");
        for src in [direct, format!("alias<quantity({name}, f64)> := 10\nalias")] {
            assert_eq!(semantic_key(&src, opt), reference, "{src}");
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), double(10.0), "{src}");
            });
        }
        let changing = format!(
            "<portion> ::= 1/10<{name}>\n~x<portion> := 100\ny<{name}> := x\n~> tick {{ x += 5<portion> }}\ny"
        );
        assert_eq!(semantic_key(&changing, opt), reference);
        on_routes(ex, opt, &changing, |rt| {
            assert_eq!(output(rt), double(10.0));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), double(10.5), "{changing}");
        });
    }
    rejects(
        opt,
        "mass<kg> := 10\ndistance<m> := mass",
        "incompatible dimensions",
    );
}

#[test]
fn equal_dimensions_do_not_erase_a_nominal_measurement() {
    cpu(measurement_roles)
}

pub fn measurement_roles(ex: &GraphNumericBackend, opt: Optimizations) {
    // N m and J have the same dimension. Only a declared operation on
    // the selected quantity can supply its application-specific role.
    let defs = "<torque> ::= <(N * m)_r64>\n<energy> ::= <J_r64>\nwork(x<energy>) => (out<J_r64>) :=\n  raw<J_r64> := x\n  out := raw.";
    for (input, n, d) in [("1<J>", 1, 1), ("1<N * m>", 1, 1), ("1<N * ft>", 381, 1250)] {
        let src = format!("{defs}\nresult := work(energy({input}))\nresult");
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(
                output(rt),
                Data::Rational64 {
                    numerator: n,
                    denominator: d
                },
                "{src}"
            );
        });
    }
    rejects(
        opt,
        &format!("{defs}\nwork(torque(1<N * m>))"),
        "expected main/energy, found main/torque",
    );
}

#[test]
fn interval_endpoints_check_the_receiver_at_each_boundary() {
    cpu(interval_endpoints)
}

pub fn interval_endpoints(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "distance<m> := 1\n"] {
        for (range, low, high) in [("-3..2", -3i8, 1i8), ("-3..=2", -3, 2)] {
            let make =
                |n| format!("{prefix}a<i8:{range}> := {n}\nb<i8:-4..=4> := a\nc<i8> := b\nc");
            for n in [low, high] {
                let source = make(n);
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), Data::I8(n), "{source}");
                });
            }
            for n in [low - 1, high + 1] {
                rejects(
                    opt,
                    &make(n),
                    if prefix.is_empty() {
                        "integer-interval-violation"
                    } else {
                        "outside interval"
                    },
                );
            }
        }
    }
    rejects(
        opt,
        "distance<m> := 1\nx<u8:1..1> := 1\nx",
        "empty destination interval",
    );
    rejects(
        opt,
        "distance<m> := 1\nx := [2 3]\nx[4294967296u64]",
        "selector outside 1..=u32::MAX",
    );
}

#[test]
fn comparison_proofs_guard_only_the_selected_call() {
    cpu(checked_index_guards)
}

pub fn checked_index_guards(ex: &GraphNumericBackend, opt: Optimizations) {
    let get = "get(xs<[f64]:1,*n>, i<u64:1..=n>) => <f64> := xs[i].";
    for guard in ["i <= 3", "3 >= i", "i < 4", "4 > i"] {
        let func = format!(
            "{get}\nprobe(i<u64:1..=10>) => <f64>\n  ├ * if {guard} => get([10 20 30], i)\n  └ * => 0."
        );
        let source =
            format!("{func}\n~i<u64:1..=10> := 2\n~> tick {{ i += 1u64 }}\nout := probe(i)\nout");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), double(20.), "{source}");
            for expected in [30., 0., 0.] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), double(expected), "{source}");
            }
        });
    }
    for (guard, taken, fallback) in [
        ("i <= 4", "get([10 20 30], i)", "0"),
        ("i <= 3", "0", "get([10 20 30], i)"),
        ("i <= 3", "get([10 20], i)", "0"),
    ] {
        let func = format!(
            "{get}\nprobe(i<u64:1..=10>) => <f64>\n  ├ * if {guard} => {taken}\n  └ * => {fallback}.\nprobe(2u64)"
        );
        rejects(opt, &func, "unproved scaling or refinement");
    }
}

#[test]
fn interval_receivers_follow_their_declared_size_witness() {
    cpu(receiver_intervals)
}

pub fn receiver_intervals(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        let static_width = format!("{prefix}w<u64> := 3\nx<u64:1..=w> := 2\nx");
        assert_eq!(
            semantic_key(&static_width, opt),
            semantic_key("x<u64:1..=3> := 2\nx", opt)
        );
        on_routes(ex, opt, &static_width, |rt| {
            assert_eq!(output(rt), Data::U64(2))
        });
        rejects(
            opt,
            &static_width.replace(" := 2", " := 4"),
            "outside interval 1..=3",
        );
        rejects(
            opt,
            &static_width.replace("w<u64> := 3\n", ""),
            "missing size witness",
        );
        let src = format!(
            r#"{prefix}get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].
w<u64> := 3
~i<u64> := 1
~> tick {{ i += 1u64 }}
j<u64:1..=w> := i
out := get([10 20 30], j)
out"#
        );
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), double(10.));
            for value in [20., 30.] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), double(value));
            }
            for _ in 0..2 {
                let why = rt.step_active_program().unwrap_err();
                assert!(format!("{why:?}").contains("Arithmetic"), "{why:?}");
                assert_eq!(output(rt), double(30.));
            }
        });
    }
}

#[test]
fn a_changed_interval_endpoint_rechecks_an_unchanged_value() {
    cpu(live_interval)
}

pub fn live_interval(ex: &GraphNumericBackend, opt: Optimizations) {
    for (range, kind, number, value) in [
        ("1..=w", "u64", "3", Data::U64(3)),
        ("1..w + 1", "u64", "3", Data::U64(3)),
        ("-1..=w", "i8", "3", Data::I8(3)),
        ("w..=9", "u64", "3", Data::U64(3)),
    ] {
        let lower = range.starts_with("w");
        let initial = if lower { 2 } else { 4 };
        let op = if lower { "+" } else { "-" };
        let src = format!(
            r#"advance(n<u64>) => <u64> := n {op} 1u64.
hold(n<u64>) => <u64> := n.
<+ advance
<+ hold
~step<u64 => u64> := advance
~w<u64> := {initial}
~> tick {{ w = step(w) }}
j<{kind}:{range}> := {number}
j"#
        );
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), value, "{src}");
            rt.step_active_program().unwrap();
            for _ in 0..2 {
                let why = rt.step_active_program().unwrap_err();
                assert!(format!("{why:?}").contains("LexicalIntegrity"), "{why:?}");
                assert_eq!(output(rt), value);
                assert_eq!(
                    rt.root_symbol_value("w")
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap(),
                    Data::U64(3)
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("step", "main", "hold").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), value);
        });
    }
}
