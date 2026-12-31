use super::*;
use Destination::*;
use Repr::*;

fn unit(name: &str) -> Unit {
    Unit::builtin(name).unwrap()
}
fn kind(repr: Repr, u: &str) -> NumericKind {
    NumericKind::new(repr, unit(u)).unwrap()
}
fn lit(value: &str) -> Number {
    Number::literal(value, None).unwrap()
}
fn typed(value: &str, repr: Repr, u: &str) -> Number {
    lit(value).convert(&kind(repr, u), Initializer).unwrap()
}

#[test]
fn exact_scale_algebra_and_dimensionless_cancellation() {
    let m = unit("m");
    let ft = m.scaled("0.0254").unwrap().scaled("12").unwrap();
    assert_eq!(ft, unit("ft"));
    assert_eq!(*ft.scale(), BigRational::new(381.into(), 1250.into()));
    assert!(m.scaled("-1").is_err());
    assert!(m.scaled("0").is_err());
    assert_eq!(m.quotient(&m).unwrap(), Unit::one());
    assert!(NumericKind::new(U32, m.quotient(&ft).unwrap()).is_err());
    assert_eq!(unit("km/h").scale(), &BigRational::new(5.into(), 18.into()));
    assert_eq!(
        Unit::base("*L")
            .quotient(&unit("s"))
            .unwrap()
            .substitute("*L", &m)
            .unwrap(),
        unit("m/s")
    );
    assert_eq!(unit("A").product(&unit("Ohm")).unwrap(), unit("V"));
    assert_ne!(unit("m/s").power(2).unwrap(), unit("m/s^2"));
    assert!(unit("m").power(i32::MAX).unwrap().product(&m).is_err());
}

#[test]
fn integer_unit_products_preserve_magnitudes_units_and_inferred_intervals() {
    for repr in [U8, U16, U32, U64, U128, I8, I16, I32, I64, I128] {
        let domain = repr.domain().unwrap();
        let factor = typed("1", repr, "mm");
        let mut refined = kind(repr, "1");
        refined.interval = Some(Bounds::new(1, 4));
        for x in [
            typed(&domain.lo.to_string(), repr, "1"),
            typed(&domain.hi.to_string(), repr, "1"),
            lit("2").convert(&refined, Initializer).unwrap(),
        ] {
            let product = x.binary("*", &factor, None).unwrap();
            assert_eq!(x.unit_product(&factor).unwrap(), product);
            assert_eq!(factor.unit_product(&x).unwrap(), product);
        }
    }
    let x = Number::from_u16(7);
    let mut refined = kind(U16, "ft");
    refined.interval = Some(Bounds::new(1, 4));
    for other in [
        Number::unknown(kind(U16, "ft")),
        lit("1"),
        lit("1").convert(&refined, Initializer).unwrap(),
        typed("2", U16, "ft"),
        typed("1", U16, "1"),
        typed("1", U8, "ft"),
        typed("1", F64, "ft"),
    ] {
        assert!(x.unit_product(&other).is_none());
        assert!(other.unit_product(&x).is_none());
    }
    for repr in [F32, F64, R64, C32, C64, Cr64] {
        let one = typed("1", repr, "m");
        assert!(typed("2", repr, "1").unit_product(&one).is_none());
    }
    let denominator = typed("1", U16, "ft");
    assert!(typed("1", U16, "m").unit_product(&denominator).is_none());
}

#[test]
fn promotion_is_independent_of_values_and_destinations() {
    assert_eq!(I8.promote(U8).unwrap(), I16);
    assert_eq!(U32.promote(F32).unwrap(), F64);
    assert_eq!(I64.promote(R64).unwrap(), R64);
    assert_eq!(Cr64.promote(U16).unwrap(), Cr64);
    for (left, right) in [
        (U128, I128),
        (U64, R64),
        (I64, F64),
        (U64, C32),
        (R64, F64),
        (Cr64, C32),
    ] {
        assert!(left.promote(right).is_err());
    }
    let wide = typed("9007199254740993", U64, "1");
    let dest = kind(F64, "1");
    assert_eq!(
        wide.convert(&dest, Return).unwrap().as_f64(),
        Some(9007199254740992.0)
    );
    assert!(wide.convert(&dest, Argument).is_err());
    assert!(
        wide.binary("+", &typed("0.5", F64, "1"), Some(&dest))
            .is_err()
    );
    assert!(
        typed("5", U64, "ft")
            .convert(&kind(F64, "m"), Argument)
            .is_err()
    );
    assert!(
        typed("5", U32, "ft")
            .convert(&kind(F64, "m"), Argument)
            .is_ok()
    );
    assert!(
        typed("1", U8, "1")
            .binary("+", &lit("256"), Some(&dest))
            .is_err()
    );
}

#[test]
fn unit_inheritance_stops_at_operands_and_updates() {
    let meters = kind(F64, "m");
    for dest in [Initializer, Column, Return] {
        assert!(lit("5").convert(&meters, dest).is_ok());
    }
    for dest in [Argument, Operand, Assignment, Compound] {
        assert!(lit("5").convert(&meters, dest).is_err());
        assert!(lit("0").convert(&meters, dest).is_ok());
    }
    assert!(typed("6", F64, "1").convert(&meters, Initializer).is_err());
    let d = typed("5", F64, "m");
    assert_eq!(d.compare(">", &lit("0")).unwrap(), Some(true));
    assert!(d.binary("+", &lit("2"), Some(&meters)).is_err());
    assert!(d.binary("+", &typed("0", F64, "s"), Some(&meters)).is_err());
    assert_eq!(
        d.binary("*", &lit("2"), None).unwrap(),
        typed("10", F64, "m")
    );
    assert!(
        lit("50")
            .binary("+", &lit("50"), Some(&meters))
            .unwrap()
            .convert(&meters, Return)
            .is_err()
    );
}

#[test]
fn represented_quotients_and_remainders_check_the_signed_division_domain() {
    for repr in [I8, I16, I32, I64, I128] {
        let min = repr.domain().unwrap().lo;
        let x = Number::from_integer(min.clone(), repr).unwrap();
        let neg = Number::from_integer(-1, repr).unwrap();
        let one = Number::from_integer(1, repr).unwrap();
        let next = Number::from_integer(&min + 1, repr).unwrap();
        for op in ["%", "/"] {
            let why = x
                .represented_binary(op, &neg, repr, (1, 1))
                .err()
                .expect("MIN and -1");
            assert!(why.contains("division overflow"), "{why}");
            assert!(x.represented_binary(op, &one, repr, (1, 1)).is_ok());
            assert!(next.represented_binary(op, &neg, repr, (1, 1)).is_ok());
            // Promotion changes the operation domain, even for identical inputs.
            if repr != I128 {
                assert!(x.represented_binary(op, &neg, I128, (1, 1)).is_ok());
            }
        }
    }
}

#[test]
fn remainder_keeps_the_operand_family_and_dividend_sign() {
    let scalar = |text, repr| lit(text).resolve(Some(&NumericKind::scalar(repr))).unwrap();
    for repr in [F32, F64] {
        let modulus = scalar("-2", repr);
        for (input, expected) in [
            ("5.5", 1.5f64),
            ("-5.5", -1.5),
            ("-4", -0.0),
            ("-0.0", -0.0),
        ] {
            let n = scalar(input, repr).binary("%", &modulus, None).unwrap();
            assert_eq!(n.kind().unwrap().repr, repr);
            assert_eq!(n.as_f64().unwrap().to_bits(), expected.to_bits());
        }
        let zero = scalar("-0.0", repr);
        assert!(modulus.binary("%", &zero, None).is_err());
        for other in [U8, I32, R64, C32, C64] {
            let peer = scalar("2", other);
            assert!(modulus.binary("%", &peer, None).is_err());
            assert!(peer.binary("%", &modulus, None).is_err());
        }
    }
    let promoted = scalar("5.25", F32)
        .resolve_binary("%", &scalar("2", F64), None)
        .unwrap();
    assert_eq!(promoted.result.as_f64(), Some(1.25));
    assert_eq!(
        promoted.steps,
        [OperandStep::Promote(F64), OperandStep::Keep]
    );
    assert!(
        typed("5", F64, "m")
            .binary("%", &typed("2", F64, "cm"), None)
            .is_err()
    );
}

#[test]
fn integer_bounds_contain_all_small_checked_results() {
    // Treat the fixed-width language operations as an independent oracle.
    // Remainder may overapproximate. Every successful result must fit.
    let intervals = [(-128i8, -124i8), (-4, 4), (123, 127)]
        .into_iter()
        .flat_map(|(lo, hi)| (lo..=hi).flat_map(move |a| (a..=hi).map(move |b| (a, b))))
        .collect::<Vec<_>>();
    for &(a, b) in &intervals {
        let left = Bounds::new(a, b);
        for x in a..=b {
            if let Some(n) = x.checked_neg() {
                assert!(left.negate().contains(&n.into()));
            }
        }
        for &(c, d) in &intervals {
            let right = Bounds::new(c, d);
            for op in ["+", "-", "*", "/", "%"] {
                let result = left.binary(op, &right, I8);
                let mut possible = false;
                for x in a..=b {
                    for y in c..=d {
                        let n = match op {
                            "+" => x.checked_add(y),
                            "-" => x.checked_sub(y),
                            "*" => x.checked_mul(y),
                            "/" => x.checked_div(y),
                            "%" => x.checked_rem(y),
                            _ => unreachable!(),
                        };
                        if let Some(n) = n {
                            possible = true;
                            assert!(
                                result.as_ref().is_ok_and(|range| range.contains(&n.into())),
                                "{left:?} {op} {right:?} misses {x} {op} {y} = {n} in {result:?}"
                            );
                        }
                    }
                }
                assert_eq!(
                    possible,
                    result.is_ok(),
                    "{left:?} {op} {right:?}: {result:?}"
                );
            }
        }
    }
    for (op, repr, left, right, expected) in [
        ("+", U8, (1, 4), (1, 4), (2, 8)),
        ("+", U8, (200, 255), (1, 10), (201, 255)),
        ("-", U8, (2, 5), (4, 7), (0, 1)),
        ("*", I8, (-3, 2), (-4, 5), (-15, 12)),
    ] {
        let range = Bounds::new(left.0, left.1).binary(op, &Bounds::new(right.0, right.1), repr);
        assert_eq!(range.unwrap(), Bounds::new(expected.0, expected.1));
    }
}

#[test]
fn known_and_live_integer_checks_are_distinct() {
    let range = NumericKind {
        interval: Some(Bounds::new(1, 10)),
        ..kind(U8, "1")
    };
    let x = lit("8").convert(&range, Initializer).unwrap();
    let y = lit("3").convert(&range, Initializer).unwrap();
    let sum = x.binary("+", &y, None).unwrap();
    assert_eq!(sum.as_u64(), Some(11));
    assert_eq!(sum.kind().unwrap().interval, Some(Bounds::new(2, 20)));
    assert!(sum.convert(&range, Assignment).is_err());
    let live = Number::unknown(range.clone());
    let possible = live.binary("+", &live, None).unwrap();
    assert!(possible.convert(&range, Initializer).is_ok());
    assert!(possible.convert(&range, Argument).is_err());
    let heading = NumericKind {
        interval: Some(Bounds::new(0, 359)),
        ..kind(U64, "1")
    };
    let angle = Number::unknown(kind(U64, "1"))
        .binary("%", &lit("360"), None)
        .unwrap();
    assert_eq!(angle.kind().unwrap(), &heading);
    assert!(angle.convert(&heading, Argument).is_ok());
    assert_eq!(
        typed("-450", I64, "1")
            .binary("%", &lit("360"), None)
            .unwrap()
            .as_i64(),
        Some(-90)
    );
    for op in ["/", "%"] {
        assert!(typed("-128", I8, "1").binary(op, &lit("-1"), None).is_err());
        assert!(live.binary(op, &lit("0"), None).is_err());
    }
    assert!(
        Bounds::new(250, 255)
            .binary("+", &Bounds::new(10, 20), U8)
            .is_err()
    );
    assert_eq!(
        Bounds::new(-20, 15)
            .binary("/", &Bounds::new(-3, 2), I8)
            .unwrap(),
        Bounds::new(-20, 20)
    );
    assert!(
        Bounds::new(0, 0)
            .binary("-", &Bounds::new(1, 1), U8)
            .is_err()
    );
}

#[test]
fn integer_scaling_needs_evidence_only_for_implicit_calls() {
    let cm = kind(U32, "cm");
    let meters = kind(U32, "m");
    let live = Number::unknown(cm.clone());
    assert!(live.convert(&meters, Argument).is_err());
    assert!(
        live.convert(&meters, Initializer)
            .unwrap()
            .convert(&meters, Argument)
            .is_ok()
    );
    assert!(
        typed("150", U32, "cm")
            .convert(&meters, Initializer)
            .is_err()
    );
    assert_eq!(
        typed("200", U32, "cm")
            .convert(&meters, Argument)
            .unwrap()
            .as_u64(),
        Some(2)
    );
    for (max, admitted) in [(42_949_672, true), (42_949_673, false)] {
        let range = NumericKind {
            interval: Some(Bounds::new(0, max)),
            ..meters.clone()
        };
        assert_eq!(
            Number::unknown(range).convert(&cm, Argument).is_ok(),
            admitted
        );
    }
    assert!(
        Number::unknown(kind(R64, "cm"))
            .convert(&kind(R64, "m"), Argument)
            .is_err()
    );
    assert!(
        Number::unknown(kind(F64, "m"))
            .convert(&kind(F64, "cm"), Argument)
            .is_ok()
    );
    assert!(
        typed("1e308", F64, "m")
            .convert(&kind(F64, "cm"), Argument)
            .is_err()
    );
}

#[test]
fn integer_quantities_choose_operator_before_unit_cancellation() {
    let plain = typed("5", U32, "1").binary("/", &lit("2"), None).unwrap();
    assert_eq!(plain.as_u64(), Some(2));
    let d = typed("5", U32, "m");
    let half = d.binary("/", &lit("2"), None).unwrap();
    assert_eq!(half, typed("5/2", R64, "m"));
    assert!(half.convert(&kind(U32, "m"), Compound).is_err());
    assert_eq!(
        d.binary("/", &typed("2", U32, "m"), None).unwrap(),
        typed("5/2", R64, "1")
    );
    assert_eq!(
        d.binary("/", &typed("5", U32, "ft"), None).unwrap(),
        typed("1250/381", R64, "1")
    );
    let max = typed(&u128::MAX.to_string(), U128, "ft");
    assert_eq!(max.binary("/", &max, None).unwrap(), typed("1", R64, "1"));
    let mixed = typed("1", U32, "m")
        .binary("+", &typed("1", U32, "cm"), None)
        .unwrap();
    assert_eq!(mixed, typed("101/100", R64, "m"));
    assert!(d.binary("%", &typed("1", U32, "ft"), None).is_err());
    assert_eq!(lit("1/2").resolve(None).unwrap().to_string(), "1/2");
    assert_eq!(
        lit("1").binary("/", &lit("2"), None).unwrap().as_f64(),
        Some(0.5)
    );
}

#[test]
fn ieee_quantity_arithmetic_defers_only_the_exceptional_magnitude() {
    for u in ["m", "cm"] {
        let large = typed("1e308", F64, u);
        for (op, rhs, result) in [
            ("/", lit("0.0"), u),
            ("/", lit("-0.0"), u),
            ("/", typed("0", F64, u), "1"),
            ("*", lit("2.0"), u),
            ("+", large.clone(), u),
            ("-", large.negate().unwrap(), u),
        ] {
            assert!(large.resolve_binary(op, &rhs, None).is_err());
            let plan = large
                .resolve_binary_with_intermediates(op, &rhs, None, true)
                .unwrap();
            plan.validate_ports(op).unwrap();
            assert_eq!(plan.steps, [OperandStep::Keep; 2]);
            assert!(plan.residual.is_scalar());
            assert_eq!(plan.result, Number::unknown(kind(F64, result)));
        }
    }
}

#[test]
fn ieee_quantity_conversions_and_scaled_ratios_stay_checked() {
    let m = typed("1", F64, "m");
    let ratio = |n| m.resolve_binary_with_intermediates("/", &typed(n, F64, "cm"), None, true);
    assert!(ratio("0").is_err());
    let plan = ratio("1").unwrap();
    plan.validate_ports("/").unwrap();
    assert_eq!(plan.residual, unit("m").quotient(&unit("cm")).unwrap());
    assert_eq!(plan.result.as_f64(), Some(100.0));

    // The conversion to meters overflows before the addition.
    let km = typed("1e308", F64, "km");
    assert!(
        km.resolve_binary_with_intermediates("+", &m, m.kind(), true)
            .is_err()
    );
    for (op, repr) in [("%", F64), ("/", F32), ("/", R64), ("/", U32)] {
        assert!(
            typed("1", repr, "m")
                .resolve_binary_with_intermediates(op, &typed("0", repr, "m"), None, true)
                .is_err()
        );
    }
}

#[test]
fn floating_scale_rounding_boundaries_are_observable() {
    let m = kind(F64, "m");
    let ft = Number::literal("1.3", Some(unit("ft"))).unwrap();
    assert_eq!(ft.convert(&m, Argument).unwrap().as_f64(), Some(0.39624));
    assert_eq!(
        ft.resolve(None)
            .unwrap()
            .convert(&m, Argument)
            .unwrap()
            .as_f64(),
        Some(0.39624000000000004)
    );
    let a = typed("0.5", F64, "m");
    let b = typed("1", F64, "ft");
    let cm = kind(F64, "cm");
    assert_eq!(a.binary("+", &b, Some(&cm)).unwrap().as_f64(), Some(80.48));
    assert_eq!(
        a.binary("+", &b, None)
            .unwrap()
            .convert(&cm, Initializer)
            .unwrap()
            .as_f64(),
        Some(80.47999999999999)
    );
}

#[test]
fn mixed_scale_operands_round_once_in_the_arithmetic_unit() {
    for (repr, text, direct, stored) in [
        (
            F64,
            "1.3",
            f64::from_bits(0x3fd95bff04577d95),
            f64::from_bits(0x3fd95bff04577d96),
        ),
        (
            F32,
            "0.1",
            f64::from(f32::from_bits(0x3cf9b131)),
            f64::from(f32::from_bits(0x3cf9b132)),
        ),
    ] {
        let zero = typed("0", repr, "m");
        let open = Number::literal(text, Some(unit("ft"))).unwrap();
        let fixed = typed(text, repr, "ft");
        for (feet, expected) in [(&open, direct), (&fixed, stored)] {
            for (a, b, left, right) in [(&zero, feet, 0.0, expected), (feet, &zero, expected, 0.0)]
            {
                for op in ["+", "-"] {
                    let value = a.binary(op, b, None).unwrap();
                    let result = if op == "+" {
                        left + right
                    } else {
                        left - right
                    };
                    assert_eq!(value.as_f64(), Some(result));
                    let BinaryPlan::Float {
                        kind,
                        left: x,
                        right: y,
                    } = a.prepare_binary(op, b, None).unwrap()
                    else {
                        panic!("expected two prepared operands");
                    };
                    assert_eq!(Some(&kind), value.kind());
                    assert_eq!((x, y), (left, right));
                }
            }
        }
    }
}

#[test]
fn exact_comparisons_do_not_convert_to_a_shared_float() {
    let low = typed("7", F64, "in");
    let mid = typed("0.1778", F64, "m");
    let high = typed("7.000000000000001", F64, "in");
    assert_eq!(low.compare("<", &mid).unwrap(), Some(true));
    assert_eq!(mid.compare("<", &high).unwrap(), Some(true));
    for value in [low, high] {
        assert_eq!(value.convert(&kind(F64, "m"), Initializer).unwrap(), mid);
    }
    let inches = typed("12", F64, "in");
    let foot = typed("1", F64, "ft");
    assert_eq!(inches.comparison_key(), foot.comparison_key());
    let (_, re, im) = inches.comparison_key().unwrap();
    assert_eq!(inches.represented_key((127, 5000)), Some([re, im]));
    assert_eq!(
        inches.represented_key((127, 5000)),
        foot.represented_key((381, 1250))
    );
    assert_eq!(inches.represented_key((0, 1)), None);
    assert_eq!(inches.represented_key((1, 0)), None);
    assert_eq!(
        foot.compare("<", &typed("0.3048", F64, "m")).unwrap(),
        Some(true)
    );
}

#[test]
fn binary_rounding_is_direct_finite_and_preserves_signed_zero() {
    let f = kind(F32, "1");
    let midpoint = "1.000000059604644775390625";
    assert_eq!(
        lit(midpoint).convert(&f, Initializer).unwrap().as_f64(),
        Some(1.0)
    );
    let above = lit(&format!("{midpoint}00000000001"));
    assert_eq!(
        above.convert(&f, Initializer).unwrap().as_f64(),
        Some(f64::from(f32::from_bits(1f32.to_bits() + 1)))
    );
    let nz = Number::from_f64(-0.0).unwrap();
    let pz = Number::from_f64(0.0).unwrap();
    assert_eq!(nz.compare("==", &pz).unwrap(), Some(true));
    assert_eq!(nz.negate().unwrap(), pz);
    assert_eq!(nz.binary("+", &nz, None).unwrap(), nz);
    assert_eq!(nz.binary("+", &pz, None).unwrap(), pz);
    assert_eq!(nz.binary("*", &lit("-2"), None).unwrap(), pz);
    assert_eq!(nz.binary("/", &lit("2"), None).unwrap(), nz);
    assert!(pz.binary("/", &nz, None).is_err());
    assert_eq!(typed("-1e-400", F64, "1"), nz);
    assert_eq!(typed("5e-324", F64, "1").as_f64().unwrap().to_bits(), 1);
    assert_eq!(
        typed("-1e-45", F32, "1").as_f64(),
        Some(-f64::from(f32::from_bits(1)))
    );
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(Number::from_f64(n).is_err());
    }
    assert!(
        Number::from_f64(f64::MAX)
            .unwrap()
            .binary("*", &lit("2"), None)
            .is_err()
    );
    assert!(lit("1e39").convert(&f, Initializer).is_err());
}

#[test]
fn exact_complex_division_and_projection() {
    let dest = kind(Cr64, "1");
    let z = Number::complex(&lit("3"), &lit("4"), &dest).unwrap();
    assert_eq!(z.abs2().unwrap(), typed("25", R64, "1"));
    assert_eq!(z.real().unwrap(), typed("3", R64, "1"));
    assert_eq!(z.conj().unwrap().imag().unwrap(), typed("-4", R64, "1"));
    assert!(z.convert(&kind(F64, "1"), Return).is_err());
    assert!(z.binary("/", &lit("0"), None).is_err());
    assert!(z.compare("<", &z).is_err());
    assert_eq!(
        z.binary("/", &z, None).unwrap().real().unwrap(),
        typed("1", R64, "1")
    );
    let exactly = typed("0.1", R64, "1");
    assert_eq!(exactly.to_string(), "1/10");
    assert_ne!(
        typed("0.1", F64, "1")
            .convert(&kind(R64, "1"), Initializer)
            .unwrap(),
        exactly
    );
    assert!(
        lit("9223372036854775808")
            .convert(&kind(R64, "1"), Initializer)
            .is_err()
    );
    assert_eq!(
        typed("18446744073709551614/2", R64, "1").as_i64(),
        Some(i64::MAX)
    );
}

#[cfg(feature = "serde")]
#[test]
fn decoded_magnitudes_and_units_are_revalidated() {
    let n = typed("1.3", F64, "ft");
    let text = serde_json::to_string(&n).unwrap();
    assert_eq!(serde_json::from_str::<Number>(&text).unwrap(), n);
    let mut bad = n.clone();
    bad.value.as_mut().unwrap().re = Real::parse("1.3").unwrap();
    assert!(serde_json::from_str::<Number>(&serde_json::to_string(&bad).unwrap()).is_err());
    let mut invalid = kind(F32, "1");
    invalid.interval = Some(Bounds::new(1, 2));
    assert!(
        serde_json::from_str::<NumericKind>(&serde_json::to_string(&invalid).unwrap()).is_err()
    );
}

#[test]
fn open_complex_literals_resolve_in_the_destination() {
    let q = kind(Cr64, "1");
    for (text, real, imag) in [
        ("1+2i", "1", "2"),
        ("0xFE-0xEj", "254", "-14"),
        ("1e-2+3e-4i", "1/100", "3/10000"),
        ("1/2-3/4i", "1/2", "-3/4"),
    ] {
        let n = lit(text);
        assert!(n.is_open());
        let z = n.resolve(Some(&q)).unwrap();
        assert_eq!(z.real().unwrap(), typed(real, R64, "1"));
        assert_eq!(z.imag().unwrap(), typed(imag, R64, "1"));
        assert_eq!(
            n.negate().unwrap().resolve(Some(&q)).unwrap(),
            z.negate().unwrap()
        );
    }
    // No intermediate binary64 rounding of either component.
    let edge = "1.000000059604644775390626";
    let z = typed(&format!("{edge}+{edge}i"), C32, "1");
    assert_eq!(
        z.real().unwrap().as_f64(),
        Some(f32::from_bits(0x3f800001) as f64)
    );
    assert_eq!(z.real().unwrap(), z.imag().unwrap());
    let z = lit("3").binary("+", &lit("4i"), Some(&q)).unwrap();
    assert_eq!(z.abs2().unwrap(), typed("25", R64, "1"));
    assert_eq!(
        lit("1").binary("+", &lit("2i"), None).unwrap().kind(),
        Some(&kind(C64, "1"))
    );
    assert_eq!(
        lit("0.1i")
            .negate()
            .unwrap()
            .resolve(Some(&q))
            .unwrap()
            .imag()
            .unwrap(),
        typed("-1/10", R64, "1")
    );
    let m = Number::literal("5", Some(unit("m"))).unwrap();
    assert_eq!(
        m.binary("+", &lit("0"), None).unwrap(),
        typed("5", F64, "m")
    );
}

#[test]
fn a_checked_integer_store_still_needs_one_possible_exact_result() {
    // 2/3 and 4/3 bracket 1, but neither can be stored as a whole meter.
    let source = NumericKind {
        repr: I64,
        unit: unit("m").scaled("2/3").unwrap(),
        interval: Some(Bounds::new(1, 2)),
    };
    assert!(
        Number::unknown(source.clone())
            .convert(&kind(I64, "m"), Initializer)
            .is_err()
    );
    let singleton = NumericKind {
        interval: Some(Bounds::new(-3, -3)),
        ..source
    };
    assert!(
        Number::unknown(singleton)
            .convert(&kind(I64, "m"), Argument)
            .is_ok()
    );
}

#[test]
fn fixed_power_plans_keep_the_exponent_and_validate_the_result() {
    for (base, exp, target) in [
        (kind(F32, "cm"), 2, F32),
        (kind(U32, "m"), -1, R64),
        (kind(Cr64, "ft"), 0, Cr64),
        (kind(U8, "m"), 2, U8),
    ] {
        let plan = Number::unknown(base.clone())
            .resolve_binary("^", &lit(&exp.to_string()), None)
            .unwrap();
        assert_eq!(
            plan.steps,
            [OperandStep::Keep, OperandStep::FixedExponent(exp)]
        );
        assert_eq!(plan.left.kind(), Some(&base));
        assert_eq!(
            plan.result.kind(),
            Some(&NumericKind::new(target, base.unit.power(exp).unwrap()).unwrap())
        );
        assert!(plan.residual.is_scalar());
        plan.validate_ports("^").unwrap();
        let mut bad = plan.clone();
        bad.steps[1] = OperandStep::Keep;
        assert!(bad.validate_ports("^").is_err());
        bad = plan.clone();
        bad.right = Number::from_integer(exp + 1, I64).unwrap();
        assert!(bad.validate_ports("^").is_err());
        bad = plan;
        bad.result = Number::unknown(kind(target, "s"));
        assert!(bad.validate_ports("^").is_err());
    }
    let live = Number::unknown(NumericKind::scalar(I32));
    let d = Number::unknown(kind(F64, "m"));
    assert!(d.resolve_binary("^", &live, None).is_err());
    assert!(d.resolve_binary("^", &typed("2", F64, "1"), None).is_err());
    assert!(d.resolve_binary("^", &typed("2", I32, "s"), None).is_err());
    let n = Number::unknown(NumericKind::scalar(F64));
    n.resolve_binary("^", &live, None)
        .unwrap()
        .validate_ports("^")
        .unwrap();
}

#[test]
fn powers_raise_complex_components_and_the_unit_together() {
    let z = Number::complex(&lit("3"), &lit("4"), &kind(Cr64, "ft")).unwrap();
    let square = z.binary("^", &lit("2"), None).unwrap();
    assert_eq!(square.unit(), Some(&unit("ft").power(2).unwrap()));
    assert_eq!(square.real().unwrap().as_i64(), Some(-7));
    assert_eq!(square.imag().unwrap().as_i64(), Some(24));
    let inverse = z.binary("^", &lit("-1"), None).unwrap();
    assert_eq!(inverse.real().unwrap().to_string(), "3/25");
    assert_eq!(inverse.imag().unwrap().to_string(), "-4/25");
    assert!(typed("0", Cr64, "1").binary("^", &lit("-1"), None).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn malformed_scale_sign_and_interval_evidence_cannot_cross_the_wire() {
    fn corrupt(n: &Number) -> bool {
        serde_json::from_slice::<Number>(&serde_json::to_vec(n).unwrap()).is_err()
    }
    let mut bad = typed("2", I8, "1");
    bad.value.as_mut().unwrap().re.negative_zero = true;
    assert!(corrupt(&bad));
    let mut out_of_range = typed("10", U8, "1");
    if let Form::Typed(k) = &mut out_of_range.form {
        k.interval = Some(Bounds::new(0, 9));
    }
    assert!(corrupt(&out_of_range));
    let mut invalid_literal = lit("1");
    invalid_literal.value.as_mut().unwrap().re = Real::parse("1/2").unwrap();
    assert!(corrupt(&invalid_literal));
    let mut invalid_unit = serde_json::to_value(unit("ft")).unwrap();
    invalid_unit["dimensions"]["length"] = 0.into();
    assert!(serde_json::from_value::<Unit>(invalid_unit).is_err());
    let mut invalid_scale = serde_json::to_value(unit("ft")).unwrap();
    invalid_scale["scale"] = serde_json::to_value(BigRational::zero()).unwrap();
    assert!(serde_json::from_value::<Unit>(invalid_scale).is_err());
}

#[test]
fn unit_clones_share_dimensions_and_algebra_preserves_the_sources() {
    let scalar = Unit::one();
    let m = unit("m");
    let copy = m.clone();
    let cm = m.scaled("0.01").unwrap();
    let speed = copy.quotient(&unit("s")).unwrap();
    assert!(core::ptr::eq(m.dimensions(), copy.dimensions()));
    assert!(core::ptr::eq(cm.dimensions(), copy.dimensions()));
    assert!(core::ptr::eq(scalar.dimensions(), Unit::one().dimensions()));
    assert_eq!(copy, unit("m"));
    assert_eq!(cm, unit("cm"));
    assert_eq!(speed, unit("m/s"));
    assert_eq!(m.quotient(&copy).unwrap(), scalar);
    let residual = m.quotient(&cm).unwrap();
    assert!(residual.is_dimensionless());
    assert!(!residual.is_scalar());
    let generic = Unit::base("*L").quotient(&unit("s")).unwrap();
    assert_eq!(generic.substitute("*L", &m).unwrap(), speed);
    assert_eq!(generic.dimensions().get("*L"), Some(&1));
}

#[cfg(feature = "serde")]
#[test]
fn shared_units_keep_the_original_map_and_scale_wire_layout() {
    for u in [
        Unit::one(),
        unit("ft"),
        unit("m/s"),
        unit("m").quotient(&unit("ft")).unwrap(),
    ] {
        let wire = serde_json::json!({"dimensions":u.dimensions(),"scale":u.scale()});
        assert_eq!(serde_json::to_value(&u).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Unit>(wire).unwrap(), u);
    }
}

#[test]
fn operand_steps_preserve_arithmetic_and_comparison_boundaries() {
    use OperandStep::*;
    let left = Number::unknown(kind(F32, "m"));
    let right = Number::unknown(kind(F64, "cm"));
    let sum = left.resolve_binary("+", &right, None).unwrap();
    assert_eq!(sum.steps, [Promote(F64), Scale]);
    let in_cm = left
        .resolve_binary("+", &right, Some(&kind(F64, "cm")))
        .unwrap();
    assert_eq!(in_cm.steps, [Scale, Keep]);
    let ratio = left.resolve_binary("/", &right, None).unwrap();
    assert_eq!(ratio.steps, [Keep, Keep]);
    assert!(!ratio.residual.is_scalar());
    assert_eq!(
        left.resolve_comparison("<", &right).unwrap().steps,
        [Keep, Keep]
    );
    let concrete = typed("1", F32, "m")
        .resolve_binary("+", &typed("25", F64, "cm"), None)
        .unwrap();
    assert_eq!(concrete.steps, sum.steps);
    assert_eq!(concrete.result.as_f64(), Some(1.25));
}

#[test]
fn matching_steps_cannot_authorize_narrower_arithmetic_ports() {
    use OperandStep::*;
    for (op, unit, result, steps) in [
        ("+", "m", "m", [Keep, Promote(F32)]),
        ("+", "cm", "m", [Keep, Scale]),
        ("/", "cm", "1", [Keep, Keep]),
    ] {
        let mut plan = Number::unknown(kind(F32, "m"))
            .resolve_binary(op, &Number::unknown(kind(F64, unit)), None)
            .unwrap();
        plan.validate_ports(op).unwrap();
        // A receiving f32 store may round the f64 result. Changing the
        // operation itself to f32 would move that rounding before the store.
        plan.result = Number::unknown(kind(F32, result));
        plan.steps = steps;
        assert_eq!(
            plan.validate_ports(op).unwrap_err(),
            "incompatible arithmetic representations"
        );
    }
}

#[test]
fn exact_integer_ratios_check_the_reduced_result_instead_of_narrowing_operands() {
    let wide = typed("18446744073709551615", U64, "m");
    let mut ratio = wide.resolve_binary("/", &wide, None).unwrap();
    assert_eq!(ratio.result.as_u64(), Some(1));
    assert_eq!(ratio.result.kind().unwrap().repr, R64);
    ratio.validate_ports("/").unwrap();
    ratio.result = Number::unknown(kind(U64, "1"));
    assert!(ratio.validate_ports("/").is_err());
}

#[test]
fn selected_integer_guards_use_exact_represented_thresholds() {
    let mut cm = kind(I32, "cm");
    cm.interval = Some(Bounds::new(-10, 10));
    let live = Number::unknown(cm.clone());
    for (millimeters, op, reversed, lo, hi) in [
        ("30", "<", ">", -10, 2),
        ("31", "<", ">", -10, 3),
        ("30", "<=", ">=", -10, 3),
        ("-30", ">", "<", -2, 10),
        ("-31", ">", "<", -3, 10),
        ("-30", ">=", "<=", -3, 10),
        ("-30", "==", "==", -3, -3),
        ("100", "!=", "!=", -10, 9),
    ] {
        let boundary = typed(millimeters, I32, "mm");
        for (left, right, operator, side) in [
            (&live, &boundary, op, true),
            (&boundary, &live, reversed, false),
        ] {
            let comparison = left.resolve_comparison(operator, right).unwrap();
            let guard = comparison.integer_guard(operator, side).unwrap();
            let mut destination = cm.clone();
            destination.interval = Some(Bounds::new(lo, hi));
            assert!(guard.proves_argument(&cm, &destination));
            destination.interval = Some(Bounds::new(lo + 1, hi));
            assert!(!guard.proves_argument(&cm, &destination));
            destination.interval = Some(Bounds::new(lo, hi - 1));
            assert!(!guard.proves_argument(&cm, &destination));
            // A runtime bound cannot change the representation rule.
            assert!(!guard.proves_argument(&cm, &kind(I8, "cm")));
            assert!(!guard.proves_argument(&cm, &kind(I32, "s")));
        }
    }

    let mut positive = kind(U32, "cm");
    positive.interval = Some(Bounds::new(0, 1000));
    let mut meters = kind(U32, "m");
    let guard = IntegerGuard::MultipleOf(100);
    assert!(guard.proves_argument(&positive, &meters));
    assert!(!IntegerGuard::MultipleOf(10).proves_argument(&positive, &meters));
    assert!(!IntegerGuard::MultipleOf(0).proves_argument(&positive, &meters));
    meters.interval = Some(Bounds::new(0, 9));
    assert!(!guard.proves_argument(&positive, &meters));
}
