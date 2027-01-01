//! Refactorings and live evidence at the checked call boundary.
use super::*;
use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};
use mech_engine::resident::ResidentBackend;

#[path = "catalog_parity.rs"]
pub mod catalog_parity;
#[path = "declaration_identity.rs"]
pub mod declaration_identity;
#[path = "ieee_intermediates.rs"]
pub mod ieee_intermediates;
#[path = "interval_arguments.rs"]
pub mod interval_arguments;
#[path = "lexical_constants.rs"]
pub mod lexical_constants;
#[path = "matrix_lanes.rs"]
pub mod matrix_lanes;
#[path = "measurements.rs"]
pub mod measurements;
#[path = "namespace_parity.rs"]
pub mod namespace_parity;
#[path = "numeric_receivers.rs"]
pub mod numeric_receivers;
#[path = "optional_scheduling.rs"]
pub mod optional_scheduling;
#[path = "promotion_parity.rs"]
pub mod promotion_parity;
#[path = "quantity_keys.rs"]
pub mod quantity_keys;
#[path = "quantity_powers.rs"]
pub mod quantity_powers;
#[path = "retained_intervals.rs"]
pub mod retained_intervals;
#[path = "scaled_arguments.rs"]
pub mod scaled_arguments;
#[path = "selected_arguments.rs"]
pub mod selected_arguments;
#[path = "size_identity.rs"]
pub mod size_identity;
#[path = "specialization_parity.rs"]
pub mod specialization_parity;

#[path = "literal_units.rs"]
pub mod literal_units;

pub(crate) fn cpu(probe: impl Fn(&GraphNumericBackend, Optimizations)) {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let executor = GraphNumericBackend::new(
            Some(Box::new(ResidentBackend::default())),
            opt.lanes,
            opt.lanes,
        );
        probe(&executor, opt);
    }
}

fn rejects_activation(
    ex: &GraphNumericBackend,
    opt: Optimizations,
    client: &str,
    modules: &[(&str, &str)],
    category: &str,
) {
    let artifact = module_builder(modules)
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(client)
        .unwrap();
    let wire = mech_engine::encode_program_artifact_bytecode_v1(artifact.artifact()).unwrap();
    for route in [Route::Source, Route::Artifact, Route::Bytecode] {
        let mut rt = if matches!(route, Route::Source) {
            module_builder(modules)
        } else {
            builder()
        }
        .build()
        .unwrap();
        rt.set_graph_optimizations(opt);
        ex.with(|| {
            let err = match route {
                Route::Source => rt.load_source_program(client, Retained),
                Route::Artifact => rt.load_compiled_program(artifact.artifact().clone(), Retained),
                Route::Bytecode => rt.load_bytecode_program(&wire, Retained),
            }
            .err()
            .unwrap_or_else(|| panic!("{route:?}: published {client}"));
            let why = format!("{err:?}");
            assert!(why.contains(category), "{route:?} {client} {why}");
            assert!(rt.program_output_value().unwrap().is_none());
        });
    }
}

#[test]
fn implicit_tick_retains_inputs_and_publishes_candidate_outputs() {
    cpu(tick_publication)
}

pub fn tick_publication(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for (equations, first, second) in [
            ("~> tick { x += 1u32 }\nproduct := x * 2u32", 4, 6),
            ("product := x * 2u32\n~> tick { x += 1u32 }", 4, 6),
            // The handler needs product before it can write x.
            ("product := x * 2u32\n~> tick { x = product }", 2, 4),
            (
                "product := x * 2u32\ncopy := product\n~> tick { x = copy }",
                2,
                4,
            ),
        ] {
            let source = format!("{prefix}~x<u32> := 1\n{equations}\nproduct");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U32(2), "{source}");
                for expected in [first, second] {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::U32(expected), "{source}");
                }
            });
        }
    }
}

#[test]
fn refined_state_uses_the_current_version_across_stores() {
    cpu(|ex, opt| {
        for (seed, update, second) in [("first", "x += 1u8", 3), ("1", "x = replacement", 2)] {
            let source = format!(
                "first<u8:1..=3> := 1\nreplacement<u8:1..=3> := 2\n~x<u8:1..=3> := {seed}\n~> tick {{ {update} }}\nx"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U8(1), "{source}");
                for expected in [2, second] {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::U8(expected), "{source}");
                }
                if second == 3 {
                    for _ in 0..2 {
                        rt.step_active_program()
                            .expect_err("the next value exceeds 3");
                        assert_eq!(output(rt), Data::U8(3));
                        assert_eq!(rt.resident_staged_effect_count(), Some(0));
                    }
                }
            });
        }
    });
}

#[test]
fn refined_operands_use_the_checked_comparison() {
    cpu(check_refined_comparisons);
}

pub fn check_refined_comparisons(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "d<m> := 1\n"] {
        for peer in ["1", "1u8", "1u16"] {
            for (a, op, b, expected) in [
                ("x", "==", peer, false),
                ("x", "<", peer, false),
                (peer, "<", "x", true),
            ] {
                let source = format!("{prefix}x<u8:1..=9> := 6\nout := {a} {op} {b}\nout");
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), Data::Bool(expected), "{source}");
                });
            }
        }
        rejects(
            opt,
            &format!("{prefix}x := 255u8 + 1u8"),
            "no valid result in u8",
        );
        let source = format!("{prefix}~x<u8:1..=10> := 4\n~> tick {{ x += 3 }}\nx");
        on_routes(ex, opt, &source, |rt| {
            for value in [7, 10] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U8(value));
            }
            for _ in 0..2 {
                rt.step_active_program()
                    .expect_err("interval overflow must abort");
                assert_eq!(output(rt), Data::U8(10));
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
        let source =
            format!("{prefix}~x<u8:1..=9> := 6\n~> tick {{ x = 2 }}\nout := 3u16 < x\nout");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::Bool(true));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::Bool(false));
        });
    }
}

#[test]
fn imaginary_literals_preserve_the_real_peers_precision() {
    cpu(check_imaginary_peers);
}

pub fn check_imaginary_peers(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::{Complex32Bits, Complex64Bits, F32Bits};
    let ratio = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    let exact = |a, b| Data::Tuple(Box::new([a, b]));
    let single = |x, y| {
        Data::Complex32(Complex32Bits::new(
            F32Bits::from_f32(x),
            F32Bits::from_f32(y),
        ))
    };
    let double = |x, y| {
        Data::Complex64(Complex64Bits::new(
            F64Bits::from_f64(x),
            F64Bits::from_f64(y),
        ))
    };
    for prefix in ["", "d<m> := 1\n"] {
        for (declaration, sum, quotient) in [
            (
                "x<r64> := 1/3",
                exact(ratio(1, 3), ratio(1, 1)),
                exact(ratio(0, 1), ratio(-1, 3)),
            ),
            ("x<f32> := 0", single(0., 1.), single(0., 0.)),
            ("x<u8> := 6", double(6., 1.), double(0., -6.)),
        ] {
            for (expr, expected) in [
                ("x + 1i", &sum),
                ("1i + x", &sum),
                ("x / 1i", &quotient),
                ("x == 1i", &Data::Bool(false)),
            ] {
                let source = format!("{prefix}{declaration}\nout := {expr}\nout");
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(&output(rt), expected, "{source}")
                });
            }
        }
        let result = format!("{prefix}x<r64> := 1/3\nz := x + 1i\nz");
        let key = semantic_key("x<cr64> := 0\nx", opt);
        assert_eq!(optional_semantic_key(&result, opt), Some(key), "{result}");
        let live = format!(
            "{prefix}~x<r64> := 1/3\n~> tick {{ x = 2/3 }}\nz := x + 1i\nout := z + x\nout"
        );
        on_routes(ex, opt, &live, |rt| {
            assert_eq!(output(rt), exact(ratio(2, 3), ratio(1, 1)));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), exact(ratio(4, 3), ratio(1, 1)));
        });
        on_routes(ex, opt, &format!("{prefix}x := 1u32 + 1i\nx"), |rt| {
            assert_eq!(output(rt), double(1., 1.));
        });
    }
}

#[test]
fn remainder_obeys_the_same_operand_contract_in_both_environments() {
    cpu(check_remainder);
}

pub fn check_remainder(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::F32Bits;
    for (prefix, invalid) in [
        ("", "invalid-modulus-kind"),
        (
            "d<m> := 1\n",
            "remainder requires two integers or two floating operands",
        ),
    ] {
        for (expression, expected) in [
            ("5.0 % 2.0", 1.0),
            ("5 % 2", 1.0),
            ("-4.0 % 2.0", -0.0),
            ("-5.5 % -2.0", -1.5),
        ] {
            let source = format!("{prefix}x := {expression}\nx");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(expected)));
            });
        }
        let source = format!("{prefix}~v<f32> := 5\n~> tick {{ v = -4.0 }}\nx := v % 2\nx");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::F32(F32Bits::from_f32(1.0)));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F32(F32Bits::from_f32(-0.0)));
        });
        let source =
            format!("{prefix}~v<f32> := 5.5\n~w<f64> := 2\n~> tick {{ w = 0.0 }}\nx := v % w\nx");
        on_routes(ex, opt, &source, |rt| {
            for _ in 0..2 {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1.5)));
                let error = rt.step_active_program().err().expect("live zero divisor");
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1.5)));
        });
        rejects(
            opt,
            &format!("{prefix}v<u8> := 5\nw<f32> := 2\nx := v % w"),
            invalid,
        );
    }
}

const KEEP: &str = r#"+> sequence
keep(x<[f64]:1,3>, mask<[bool]:1,3>) => <[f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]]."#;
const MASK: &str = "~q<[bool]:1,3> := [true true true]\n~> tick { q[2] = false }";

fn row(ex: &GraphNumericBackend, opt: Optimizations, source: &str, shrink: bool) {
    on_routes(ex, opt, source, |rt| {
        assert_row(rt, &[1., 2., 3.]);
        if shrink {
            rt.step_active_program().unwrap();
            assert_row(rt, &[1., 3.]);
        } else {
            for _ in 0..2 {
                let error = rt
                    .step_active_program()
                    .err()
                    .unwrap_or_else(|| panic!("invalid publication {:?}", output(rt)));
                assert!(
                    format!("{error:?}").contains("LexicalIntegrity"),
                    "{error:?}"
                );
                assert_row(rt, &[1., 2., 3.]);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        }
    });
}
fn receiver(ex: &GraphNumericBackend, opt: Optimizations, ty: &str, shrink: bool) {
    row(
        ex,
        opt,
        &format!("{KEEP}\n{MASK}\nout{ty} := keep([1 2 3], q)\nout"),
        shrink,
    );
}
#[test]
fn fixed_receiver() {
    cpu(check_fixed_receiver)
}
pub fn check_fixed_receiver(ex: &GraphNumericBackend, opt: Optimizations) {
    receiver(ex, opt, "", true);
    let above = format!(
        "{KEEP}\n~q<[bool]:1,3> := [true true true]\nout := keep([1 2 3], q)\n~> tick {{ q[2] = false }}\nout"
    );
    on_routes(ex, opt, &above, |rt| {
        assert_row(rt, &[1., 2., 3.]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[1., 3.]);
    });
    // An actual handler input still reads the previous version.
    let input = above.replace("q[2] = false", "before := out\n q[2] = false");
    on_routes(ex, opt, &input, |rt| {
        rt.step_active_program().unwrap();
        assert_row(rt, &[1., 2., 3.]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[1., 3.]);
    });
    receiver(ex, opt, "<[f64]:1,3>", false);
    for (n, size) in [("~n<u64> := 3", "n"), ("~n<u64> := 2", "n + 1")] {
        row(
            ex,
            opt,
            &format!("{KEEP}\n{n}\n{MASK}\nout<[f64]:1,{size}> := keep([1 2 3],q)\nout"),
            false,
        );
    }
    row(
        ex,
        opt,
        &format!("{KEEP}\nn<u64> := 3\n{MASK}\nout<[f64]:1,n> := keep([1 2 3],q)\nout"),
        false,
    );
}
#[test]
fn wildcard_axis() {
    cpu(check_wildcard_axis)
}
pub fn check_wildcard_axis(ex: &GraphNumericBackend, opt: Optimizations) {
    receiver(ex, opt, "<[f64]:1,*>", true);
    receiver(ex, opt, "<[f64]:*,3>", false);
}
#[test]
fn dependent_result() {
    cpu(check_dependent_result)
}
pub fn check_dependent_result(ex: &GraphNumericBackend, opt: Optimizations) {
    for (axis, shrink) in [("other", true), ("n", false)] {
        let src = format!(
            "{KEEP}\nsecond(a<[*T]:1,*n>, b<[T]:1,*other>) => <[T]:1,{axis}> := b.\n~p<[bool]:1,3> := [true true true]\n{MASK}\na := keep([1 2 3], p)\nb := keep([1 2 3], q)\nout := second(a,b)\nout"
        );
        row(ex, opt, &src, shrink);
        if !shrink {
            // A short result is the first fault, before a caller indexes lane 3.
            let named = src.replace(
                "=> <[T]:1,n> := b.",
                "=> (result<[T]:1,n>) :=\n  result := b\n  read := result[3u64].",
            );
            row(ex, opt, &named, false);
            let local = src.replace(
                "=> <[T]:1,n> := b.",
                "=> <[T]:1,other> :=\n  mid<[f64]:1,n> := b\n  mid.",
            );
            row(ex, opt, &local, false);
            let read = format!("{src}[3u64]");
            on_routes(ex, opt, &read, |rt| {
                assert_eq!(output(rt), bits(3.));
                for _ in 0..2 {
                    let e = rt.step_active_program().expect_err("mismatched return");
                    assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                    assert_eq!(output(rt), bits(3.));
                }
            });
        }
    }
}
#[test]
fn rectangular_witnesses_follow_the_selected_version() {
    cpu(check_rectangular_witnesses);
}

pub fn check_rectangular_witnesses(ex: &GraphNumericBackend, opt: Optimizations) {
    let gather = r#"indexed(x<[m]:1,6>, picks<[u64]:*h,*w>) => <[m]:h,w> := x[picks].
xs<[m]:1,6> := [10 20 30 40 50 60]
~sel<[u64]:*,*> := [6 2 4; 1 5 3]
~> tick { sel = [2 4; 5 1; 2 6] }
out := indexed(xs,sel)
out"#;
    for expression in ["xs[sel]", "indexed(xs,sel)"] {
        let source = gather.replace("indexed(xs,sel)", expression);
        let original = [60., 20., 40., 10., 50., 30.];
        for (next, axes, expected) in [
            (
                "[2 4; 5 1; 2 6]",
                [3, 2],
                &[20., 40., 50., 10., 20., 60.][..],
            ),
            ("[]", [1, 0], &[][..]),
        ] {
            let src = source.replace("[2 4; 5 1; 2 6]", next);
            on_routes(ex, opt, &src, |rt| {
                assert_rectangle(rt, [2, 3], &original);
                let pinned = rt.program_output_value().unwrap().unwrap();
                let before = output(rt);
                rt.step_active_program().unwrap();
                assert_rectangle(rt, axes, expected);
                assert_eq!(pinned.value().canonical_data_draft().unwrap(), before);
            });
        }
        let late = source.replace("2 6]", "2 7]");
        on_routes(ex, opt, &late, |rt| {
            assert_rectangle(rt, [2, 3], &original);
            for _ in 0..2 {
                let err = rt.step_active_program().expect_err("invalid last ordinal");
                assert!(format!("{err:?}").contains("IndexOutOfRange"), "{err:?}");
                assert_rectangle(rt, [2, 3], &original);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
    let body = "~b<[f64]:*,*> := [1 2 3;4 5 6]\n~> tick { b = [7 8;9 10;11 12] }";
    let check = |source: &str, changes: bool| {
        on_routes(ex, opt, source, |rt| {
            let original = [1., 2., 3., 4., 5., 6.];
            assert_rectangle(rt, [2, 3], &original);
            for _ in 0..2 {
                let step = rt.step_active_program();
                if changes {
                    step.unwrap();
                    assert_rectangle(rt, [3, 2], &[7., 8., 9., 10., 11., 12.]);
                } else {
                    let e = step.expect_err("equal length cannot prove equal axes");
                    assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                    assert_rectangle(rt, [2, 3], &original);
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                }
            }
        });
    };
    check(&format!("{body}\nb"), true);
    check(&format!("d<m> := 1\n{body}\nb"), true);
    for axes in ["2,*", "*,3", "2,3"] {
        check(&format!("{body}\nout<[f64]:{axes}> := b\nout"), false);
    }
    let pair = format!("~a<[f64]:*,*> := [1 2 3;4 5 6]\n{body}");
    // Compare input axes before entering a helper and joined outputs
    // before projection of just one member. The cell counts still agree.
    for (function, result) in [
        ("f(a<[*T]:*h,*w>, b<[T]:h,w>) => <[T]:h,w> := a.", "f(a,b)"),
        (
            "f(a<[f64]:*,*>, b<[f64]:*,*>) => <tuple(matrix(f64,*h,*w),matrix(f64,h,w))> := (a,b).",
            "f(a,b).1",
        ),
    ] {
        check(&format!("{function}\n{pair}\nout := {result}\nout"), false);
    }
    for (axes, changes) in [
        ("r,s", true),
        ("h,w", false),
        ("h,s", false),
        ("r,w", false),
    ] {
        check(
            &format!(
                "second(a<[*T]:*h,*w>, b<[T]:*r,*s>) => <[T]:{axes}> := b.\n{pair}\nout := second(a,b)\nout"
            ),
            changes,
        );
    }
}

#[test]
fn optional_rectangular_witnesses_come_from_present_payloads() {
    cpu(check_optional_rectangle);
}

pub fn check_optional_rectangle(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::OptionDraft;
    let some = |rt: &mech_runtime::MechRuntime, expected: &[f64]| {
        use mech_core::{FloatWidth, SchemaBody};
        let snapshot = rt.program_output_value().unwrap().unwrap();
        let value = snapshot.value();
        let schemas = value.schemas().unwrap();
        let SchemaBody::Option(payload) = schemas.get(value.schema()).unwrap().body() else {
            panic!("expected optional row");
        };
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = payload.as_ref()
        else {
            panic!("expected row payload");
        };
        assert_eq!(
            element.as_ref(),
            &SchemaBody::FloatingPoint(FloatWidth::W64)
        );
        let shape: Vec<_> = dimensions
            .iter()
            .map(|d| value.shape().resolve_dimension(d).unwrap())
            .collect();
        assert_eq!(shape, [1, expected.len() as u64]);
        assert_eq!(
            output(rt),
            Data::Option(OptionDraft {
                present: true,
                value: Some(Box::new(Data::Matrix(
                    expected.iter().copied().map(bits).collect()
                ))),
            })
        );
    };
    for payload in ["(x, true)", "_"] {
        let source = format!(
            r#"~x<[m]:1,*> := [1 2]
~> tick {{ x = [3<m> 4<m> 5<m>] }}
p<tuple(matrix(m,1,*),bool)?> := {payload}
z<tuple(matrix(cm,1,*),bool)?> := p
z"#
        );
        on_routes(ex, opt, &source, |rt| {
            let expected = |cells: &[f64]| {
                Data::Option(OptionDraft {
                    present: payload != "_",
                    value: (payload != "_").then(|| {
                        Box::new(Data::Tuple(Box::new([
                            Data::Matrix(cells.iter().copied().map(bits).collect()),
                            Data::Bool(true),
                        ])))
                    }),
                })
            };
            assert_eq!(output(rt), expected(&[100., 200.]));
            let pinned = rt.program_output_value().unwrap().unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected(&[300., 400., 500.]));
            assert_eq!(
                pinned.value().canonical_data_draft().unwrap(),
                expected(&[100., 200.])
            );
        });
    }
    // No size assertion or payload conversion runs on the absent arm.
    on_routes(
        ex,
        opt,
        "d<m> := 1\nr<[f64]:1,*?> := _\nfixed<[f64]:1,3?> := r\nfixed",
        |rt| {
            assert_eq!(
                output(rt),
                Data::Option(OptionDraft {
                    present: false,
                    value: None
                })
            );
        },
    );
    for (mask, expected) in [
        ("false false false", &[][..]),
        ("true false true", &[1., 3.][..]),
        ("true true true", &[1., 2., 3.][..]),
    ] {
        let source = format!(
            "{KEEP}\n~q<[bool]:1,3> := [true true true]\n~> tick {{ q = [{mask}] }}\nrow := keep([1 2 3], q)\nr<[f64]:1,*?> := row"
        );
        on_routes(ex, opt, &format!("{source}\nr"), |rt| {
            some(rt, &[1., 2., 3.]);
            rt.step_active_program().unwrap();
            some(rt, expected);
        });
        let fixed = format!("{source}\nfixed<[f64]:1,3?> := r\nfixed");
        on_routes(ex, opt, &fixed, |rt| {
            some(rt, &[1., 2., 3.]);
            for _ in 0..2 {
                let step = rt.step_active_program();
                if expected.len() == 3 {
                    step.unwrap();
                } else {
                    let e = step.expect_err("optional width mismatch");
                    assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                }
                some(rt, &[1., 2., 3.]);
            }
        });
    }
}

#[test]
fn scalar_witness() {
    cpu(check_scalar_witness)
}
pub fn check_scalar_witness(ex: &GraphNumericBackend, opt: Optimizations) {
    let pass = "pass(n<u64>, x<[f64]:1,n>) => <[f64]:1,n> := x.";
    on_routes(
        ex,
        opt,
        &format!("{pass}\nout := pass(3u64,[1 2 3])"),
        |rt| assert_row(rt, &[1., 2., 3.]),
    );
    rejects(
        opt,
        &format!("{pass}\nout := pass(2u64,[1 2 3])"),
        "shape mismatch",
    );
    let src = format!("{pass}\n~n<u64> := 3\n~> tick {{ n = 2u64 }}\nout := pass(n, [1 2 3])\nout");
    row(ex, opt, &src, false);
    // A live scalar can constrain an independently live row, in either
    // parameter order. A size check cannot be deferred past the first use.
    for (params, args) in [
        ("n<u64>, x<[f64]:1,n>", "n, xs"),
        ("x<[f64]:1,n>, n<u64>", "xs, n"),
    ] {
        let src = format!(
            "{KEEP}\npass({params}) => <[f64]:1,n> := x.\n~n<u64> := 3\n{MASK}\nxs := keep([1 2 3], q)\nout := pass({args})\nout"
        );
        row(ex, opt, &src, false);
    }
    // A declaration above the handler may also observe later versions.
    let above =
        format!("{pass}\n~n<u64> := 3\nout := pass(n, [1 2 3])\n~> tick {{ n = 2u64 }}\nout");
    on_routes(ex, opt, &above, |rt| {
        for _ in 0..2 {
            let e = rt
                .step_active_program()
                .expect_err("candidate n now differs");
            assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
            assert_row(rt, &[1., 2., 3.]);
        }
    });
    // Composite axes still depend on their named scalar inputs after
    // specialization. A known physical row cannot fix a changing scalar.
    for (expression, initial) in [("n + 1", 2), ("3 * n", 1)] {
        let src = format!(
            "sized(n<u64>, x<[f64]:1,{expression}>) => <[f64]:1,3> := x.\n~n<u64> := {initial}\n~> tick {{ n = 0u64 }}\nout := sized(n, [1 2 3])\nout"
        );
        row(ex, opt, &src, false);
    }
    let wildcard = KEEP.replace("1,*k", "1,*");
    row(
        ex,
        opt,
        &format!(
            "{wildcard}\npass(x<[f64]:1,*n>) => <[f64]:1,n> := x.\n{MASK}\nout := pass(keep([1 2 3], q))\nout"
        ),
        true,
    );
    let fails_before_division = r#"first(n<u64>, x<[f64]:1,n>, d<m>, divisor<f64>) => <m> := d / divisor.
~n<u64> := 3
~z<f64> := 1
~> tick {
  n = 2u64
  z = 0
}
out := first(n, [1 2 3], 1<m>, z)
out"#;
    on_routes(ex, opt, fails_before_division, |rt| {
        assert_eq!(output(rt), bits(1.));
        ex.reset_stats();
        for _ in 0..2 {
            let error = rt.step_active_program().expect_err("bad input width");
            assert!(
                format!("{error:?}").contains("LexicalIntegrity"),
                "{error:?}"
            );
            assert_eq!(ex.stats().calls[3], 0);
            assert_eq!(output(rt), bits(1.));
        }
    });
}
#[test]
fn parameterized_scale_keeps_the_selected_width() {
    cpu(scale_width)
}

pub fn scale_width(ex: &GraphNumericBackend, opt: Optimizations) {
    let function = "scale(x<[f64]:1,*n>) => <[f64]:1,n> := x * 2.";
    let module = format!("{function}\n<+ scale");
    for (header, deps) in [
        (function, vec![]),
        ("+> rows/{scale}", vec![("rows", module.as_str())]),
    ] {
        let source = format!("{header}\n{KEEP}\n{MASK}\nout := scale(keep([1 2 3], q))\nout");
        on_modules(ex, opt, &source, Default::default(), &deps, |rt| {
            assert_row(rt, &[2., 4., 6.]);
            rt.step_active_program().unwrap();
            assert_row(rt, &[2., 6.]);
        });
    }
}

#[test]
fn computed_witnesses_recheck_the_entire_expression() {
    cpu(check_computed_witnesses);
}

pub fn check_computed_witnesses(ex: &GraphNumericBackend, opt: Optimizations) {
    // Inverting a filtered axis would make the type depend on the first mask.
    for term in ["2 * *k", "2 * *k + 1", "min(*k, 3)", "max(*k, 3)"] {
        let src = format!(
            "{KEEP}\nconsume(x<[f64]:1,{term}>) => <f64> := x[1].\n{MASK}\nout := consume(keep([1 2 3], q))"
        );
        rejects(opt, &src, "missing a direct size witness");
    }
    for (term, next) in [("min(n, 3)", 2), ("max(n, 3)", 4)] {
        let src = format!(
            "sized(n<u64>, x<[f64]:1,{term}>) => <[f64]:1,3> := x.\n~n<u64> := 3\n~> tick {{ n = {next}u64 }}\nout := sized(n, [1 2 3])\nout"
        );
        row(ex, opt, &src, false);
    }
    // No amount of saturation or later cancellation can make a failed
    // intermediate legal. Conversely, multiplying the largest size by
    // zero is itself safe. These functions need no data from n in the body.
    for (term, fails) in [
        ("min(n + 1, 3)", true),
        ("min(2 * n, 3)", true),
        ("(n + 1) * 0 + 3", true),
        ("n * 0 + 3", false),
        ("min(n, 3)", false),
        ("max(n * 0, 3)", false),
        ("max(3, (n + 1) * 0)", true),
    ] {
        let src = format!(
            "sized(n<u64>, x<[f64]:1,{term}>) => <[f64]:1,3> := x.\n~n<u64> := 3\n~> tick {{ n = 18446744073709551615u64 }}\nout := sized(n, [1 2 3])\nout"
        );
        if fails {
            let closed = format!(
                "sized(n<u64>, x<[f64]:1,{term}>) => <[f64]:1,3> := x.\nout := sized(18446744073709551615u64, [1 2 3])"
            );
            rejects(opt, &closed, "does not fit u64");
        }
        on_routes(ex, opt, &src, |rt| {
            assert_row(rt, &[1., 2., 3.]);
            for _ in 0..2 {
                let step = rt.step_active_program();
                if fails {
                    let err = step.expect_err("an intermediate size overflowed");
                    assert!(format!("{err:?}").contains("Arithmetic"), "{term} {err:?}");
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                } else {
                    step.unwrap();
                }
                assert_row(rt, &[1., 2., 3.]);
            }
        });
    }
}

#[test]
fn result_equations_keep_the_input_witnesses() {
    cpu(check_result_equations);
}

pub fn check_result_equations(ex: &GraphNumericBackend, opt: Optimizations) {
    let half = "half(x<[f64]:1,2 * *n>) => <[f64]:1,n> := [x[1] x[2] x[3]].";
    on_routes(ex, opt, &format!("{half}\nhalf([1 2 3 4 5 6])"), |rt| {
        assert_row(rt, &[1., 2., 3.]);
    });
    rejects(
        opt,
        &format!("{half}\nhalf([1 2 3 4 5])"),
        "no integral size witness",
    );
    for axis in ["*n * *m", "min(*n, 4)"] {
        let data = if axis.starts_with("min") {
            "1 2 3"
        } else {
            "1 2 3 4 5 6 7 8 9 10 11 12"
        };
        let src = format!("f(x<[f64]:1,{axis}>) => <f64> := x[1].\nf([{data}])");
        rejects(opt, &src, "missing a direct size witness");
    }
    let missing = format!(
        "{KEEP}\nconsume(x<[f64]:1,2 * *k + 1>) => <[f64]:1,k> := [x[1]].\n{MASK}\nout<[f64]:1,1> := consume(keep([1 2 3], q))"
    );
    rejects(opt, &missing, "missing a direct size witness");
    let product = "shape(x<[f64]:1,*n * *m>, y<[f64]:1,m>) => <[f64]:1,n> := [x[1] x[2] x[3] x[4]].\nshape([1 2 3 4 5 6 7 8 9 10 11 12], [1 2 3])";
    on_routes(ex, opt, product, |rt| assert_row(rt, &[1., 2., 3., 4.]));
    for (params, args) in [
        ("n<u64>, x<[f64]:1,2 * n>", "n, [1 2 3 4 5 6]"),
        ("x<[f64]:1,2 * n>, n<u64>", "[1 2 3 4 5 6], n"),
    ] {
        let src = format!(
            "pair-up({params}) => <[f64]:1,2 * n> := x.\n~n<u64> := 3\n~> tick {{ n = 2u64 }}\nout := pair-up({args})\nout"
        );
        on_routes(ex, opt, &src, |rt| {
            let original = &[1., 2., 3., 4., 5., 6.];
            assert_row(rt, original);
            for _ in 0..2 {
                let err = rt
                    .step_active_program()
                    .expect_err("the live width must change");
                assert!(format!("{err:?}").contains("LexicalIntegrity"), "{err:?}");
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
                assert_row(rt, original);
            }
        });
    }
    // The sum is a result constraint, never an equation to solve backwards
    // for m or n. Use known cell values independently of the return width.
    let join = "join(x<[f64]:1,*n>, y<[f64]:1,*m>) => <[f64]:1,n + m> := [x[1] x[2] y[1] y[2] y[3]].\nout := join([1 2],[3 4 5])\nout";
    on_routes(ex, opt, join, |rt| assert_row(rt, &[1., 2., 3., 4., 5.]));
    rejects(opt, &join.replace(" y[3]", ""), "shape mismatch");
}

#[test]
fn selected_call_checks_run_only_in_their_own_block() {
    cpu(check_selected_sizes);
}

pub fn check_selected_sizes(ex: &GraphNumericBackend, opt: Optimizations) {
    // Both calls are root matches after an activation. A nested check must
    // belong to its own arm even when an earlier root also had blocks.
    let src = r#"pair-up(n<u64>, x<[f64]:1,2 * n>) => <f64> := x[1].
choose(yes<bool>, n<u64>, xs<[f64]:1,6>) => <f64>
  ├ (true, *, *) => pair-up(n, xs)
  └ (*, *, *) => 0.
~n<u64> := 2
~yes<bool> := false
~> tick { yes = true }
a := choose(false, n, [1 2 3 4 5 6])
b := choose(yes, n, [1 2 3 4 5 6])
a + b"#;
    for (program, succeeds) in [
        (src.to_string(), false),
        (src.replace("yes = true", "n = 3u64\nyes = true"), true),
    ] {
        on_routes(ex, opt, &program, |rt| {
            assert_eq!(output(rt), bits(0.));
            for _ in 0..2 {
                let result = rt.step_active_program();
                if succeeds {
                    result.unwrap();
                    assert_eq!(output(rt), bits(1.));
                } else {
                    let err = result.expect_err("the second match now uses the row");
                    assert!(format!("{err:?}").contains("LexicalIntegrity"), "{err:?}");
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                    assert_eq!(output(rt), bits(0.));
                }
            }
        });
    }
}

#[test]
fn exact_scaling() {
    cpu(check_exact_scaling)
}
pub fn check_exact_scaling(ex: &GraphNumericBackend, opt: Optimizations) {
    let whole = "whole(x<m_u32>) => <m_u32> := x.";
    for value in [
        "out := whole(100<cm_u32>)",
        "c<cm_u32> := 100\nout := whole(c)",
    ] {
        on_routes(ex, opt, &format!("{whole}\n{value}"), |rt| {
            assert_eq!(output(rt), Data::U32(1))
        });
    }
    let indirect = format!(
        "{whole}\n~pick<m_u32 => m_u32> := whole\nc<cm_u32> := 100\n~out<m_u32> := 0\n~> tick {{ out = pick(c) }}\nout"
    );
    on_routes(ex, opt, &indirect, |rt| {
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), Data::U32(1));
    });
    rejects(
        opt,
        &format!("{whole}\nc<cm_u32> := 101\nout := whole(c)"),
        "fractional",
    );
    rejects(
        opt,
        &format!("{whole}\nrelay(c<cm_u32>) => <m_u32> := whole(c)."),
        "unproved scaling or refinement",
    );
}
fn bits(value: f64) -> Data {
    Data::F64(F64Bits::from_f64(value))
}
#[test]
fn callback_in_selector() {
    cpu(check_callback_in_selector)
}
pub fn check_callback_in_selector(ex: &GraphNumericBackend, opt: Optimizations) {
    for (binding, body, result) in [
        ("x", "i := pick(0u64)\n  out = x[i]", "out"),
        ("x", "out = x[pick(0u64)]", "out"),
        ("x", "out = x[pick(0u64)] + 0<m>", "out"),
        ("~x", "x[pick(0u64)] = 7<m>\n  out = x[2]", "out"),
        ("x", "out = 1<m>", "x[pick(0u64)]"),
    ] {
        let src = format!(
            r#"inside(n<u64>) => <u64> := 2u64.
outside(n<u64>) => <u64> := 4u64.
<+ inside
<+ outside
~pick<u64 => u64> := inside
{binding}<[m]:1,3> := [5 7 8]
~out<m> := 0
~> tick {{
  {body}
}}
{result}"#
        );
        on_routes(ex, opt, &src, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), bits(7.));
            rt.select_callback("pick", "main", "outside").unwrap();
            for _ in 0..2 {
                let e = rt.step_active_program().expect_err("invalid selector");
                assert!(
                    format!("{e:?}").contains("IndexOutOfRange { index: 4, upper_bound: 3 }"),
                    "{e:?}"
                );
                assert_eq!(output(rt), bits(7.));
            }
            rt.select_callback("pick", "main", "inside").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), bits(7.));
        });
    }
}
#[test]
fn boolean_table_cell() {
    cpu(check_boolean_table_cell)
}
pub fn check_boolean_table_cell(ex: &GraphNumericBackend, opt: Optimizations) {
    for cell in ["t.ok[i]", "t[i].ok"] {
        let src = format!(
            "t := | ok<bool> | true | false |\n~i<u64> := 1\n~d<m> := 10\n~> tick {{\n  permitted! := {cell}\n  d /= 2\n  i = 2u64\n}}\nd"
        );
        on_routes(ex, opt, &src, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), bits(5.));
            assert_eq!(ex.stats().calls[3], 1);
            assert_float_dispatch(ex);
            let successful = ex.stats().calls;
            for _ in 0..2 {
                let e = rt.step_active_program().expect_err("row 2");
                assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                assert_eq!(output(rt), bits(5.));
                assert_eq!(ex.stats().calls, successful);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
}

#[test]
fn checked_platform_composition() {
    cpu(super::platform_composition::check);
}

#[test]
fn exact_and_rounded_quantity_receivers() {
    cpu(check_quantity_receivers)
}

pub fn check_quantity_receivers(ex: &GraphNumericBackend, opt: Optimizations) {
    let word = |bits| Data::F64(F64Bits::from_bits(bits));
    let exact = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    for source in [
        "f(x<f64>) => <f64> := x.\nf(0.1)",
        "f() => <f64> := 0.1.\nf()",
        "x<[f64]:1,2> := [0.1 1]\nx[1]",
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), word(0x3fb9_9999_9999_999a))
        });
    }
    for (source, result) in [
        (
            "~x<f64> := 1\nout := x * 0.01\nout",
            word(0x3f84_7ae1_47ae_147b),
        ),
        ("x<r64> := 0.1\nx", exact(1, 10)),
        ("x<mm_u64> := 10<ft>\nx", Data::U64(3048)),
        (
            "combine(x<m_f64>, y<m_f64>) => <m_f64> := x + y.\ncombine(-0.9144<m>, 3<ft>)",
            word(0),
        ),
        (
            "high<in_f64> := 7.000000000000001\nhigh",
            word(0x401c_0000_0000_0001),
        ),
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), result, "{source}")
        });
    }
    rejects(opt, "x<u8> := 0.1\nx", "invalid-number-literal");
    rejects(opt, "x<m_u32> := 1<ft>\nx", "fractional result");
    for sum in ["5<m> + 10<ft>", "10<ft> + 5<m>"] {
        for (kind, expected) in [
            ("m_r64", exact(1006, 125)),
            ("m_f64", word(0x4020_1893_74bc_6a7f)),
        ] {
            let source = format!("x<{kind}> := {sum}\nx");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), expected, "{source}")
            });
        }
    }
    let live = "~x<m_r64> := 5\ny<ft_r64> := 10\n~> tick { x += 1<m> }\nz<m_r64> := x + y\nz";
    on_routes(ex, opt, live, |rt| {
        assert_eq!(output(rt), exact(1006, 125));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), exact(1131, 125));
    });
}

#[test]
fn declared_returns_check_the_selected_arm_before_storage() {
    cpu(|ex, opt| {
        let functions = "h(x<u64>) => <f64> := x.\ntake(y<f64>) => <f64> := y.\nnamed(x<u64>) => (y<f64>) :=\n  y := x.\nchoose(k<u8>, x<u64>) => <f64>\n  ├ (0u8, *) => x\n  └ (*, *) => 0.\nn<u64> := 9007199254740993";
        for prefix in ["", "distance<m> := 1\n"] {
            for (call, value) in [
                ("h(n)", 9007199254740992.0),
                ("named(n)", 9007199254740992.0),
                ("choose(0u8, n)", 9007199254740992.0),
                ("choose(1u8, n)", 0.0),
                ("take(h(n))", 9007199254740992.0),
            ] {
                on_routes(ex, opt, &format!("{prefix}{functions}\n{call}"), |rt| {
                    assert_eq!(output(rt), bits(value), "{call}");
                });
            }
            rejects(
                opt,
                &format!("{prefix}{functions}\ntake(n)"),
                "cannot be passed losslessly",
            );
            rejects(
                opt,
                &format!("{prefix}bad(x<u64>) => <f64> := x + 1.0<f64>.\nbad(2u64)"),
                "no lossless",
            );
        }

        let half = "half(x<m_u32>) => <m_u32> := x / 2.";
        let portion =
            "portion(k<u8>, x<m_u32>) => <m_u32>\n  ├ (0u8, *) => x / 2\n  └ (*, *) => x.";
        rejects(
            opt,
            &format!(
                "{}\nportion(0u8,6<m_u32>)",
                portion.replace("(0u8, *)", "0u8").replace("(*, *)", "*")
            ),
            "match all inputs together in a tuple",
        );
        rejects(opt, "x<m_u32> := 5<m_u32> / 2\nx", "fractional result");
        rejects(opt, &format!("{half}\nhalf(5<m_u32>)"), "fractional result");
        on_routes(ex, opt, "x<m_r64> := 5<m_u32> / 2\nx", |rt| {
            assert_eq!(
                output(rt),
                Data::Rational64 {
                    numerator: 5,
                    denominator: 2
                }
            );
        });
        for update in ["d /= 2", "d = d / 2", "d = half(d)", "d = portion(0u8, d)"] {
            for (initial, expected) in [(6, Some(3)), (5, None)] {
                let source =
                    format!("{half}\n{portion}\n~d<m_u32> := {initial}\n~> tick {{ {update} }}\nd");
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), Data::U32(initial));
                    if let Some(result) = expected {
                        rt.step_active_program().unwrap();
                        assert_eq!(output(rt), Data::U32(result));
                    } else {
                        for _ in 0..2 {
                            let err = rt.step_active_program().err().expect("fractional result");
                            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                            assert_eq!(output(rt), Data::U32(initial));
                            assert_eq!(rt.resident_staged_effect_count(), Some(0));
                        }
                    }
                });
            }
        }
        let skipped = format!("{portion}\n~d<m_u32> := 5\n~> tick {{ d = portion(1u8, d) }}\nd");
        on_routes(ex, opt, &skipped, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U32(5));
        });
    });
}

#[test]
fn specified_rounding_points_survive_decoding() {
    use mech_core::snapshot::F32Bits;
    cpu(|ex, opt| {
        for (argument, expected) in [
            ("1<ft>", 0x3fd381d7dbf487fd),
            ("3<ft>", 0x3fed42c3c9eecbfb),
            ("625<ft>", 190.5f64.to_bits()),
            ("1.3<ft>", 0x3fd95bff04577d95),
            ("1.3<ft_f64>", 0x3fd95bff04577d96),
        ] {
            let source = format!("read-length(x<m_f64>) => <m_f64> := x.\nread-length({argument})");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), bits(f64::from_bits(expected)))
            });
        }
        for prefix in ["", "d<m> := 1\n"] {
            for destination in [
                "t += dt\nt",
                "t = t + dt\nt",
                "s<f32> := t + dt\ns",
                "add(x<f32>, y<f64>) => <f32> := x + y.\nadd(t, dt)",
            ] {
                let source =
                    format!("{prefix}~t<f32> := -16777216.0\ndt<f64> := 16777217.0\n{destination}");
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), Data::F32(F32Bits::from_f32(1.0)), "{source}");
                });
            }
        }
    });
}

/// Revised §11.1 outcomes, independently of the historical observations.
/// Every case runs alone and with a declaration that introduces a unit.
#[test]
fn revised_compiler_baseline() {
    cpu(check_revised_baseline);
}

pub fn check_revised_baseline(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "distance<m> := 1\n"] {
        for (program, expected) in [
            ("same(x<*T>) => <T> := x.\nsame(7u8)", Data::U8(7)),
            ("x<u8:1..10> := 2\nx", Data::U8(2)),
            ("i⟨u8:1..10⟩ := 2\nx<u8> := i\nx", Data::U8(2)),
            ("i⟨u8:1..5⟩ := 2\nx<u8:1..10> := i\nx", Data::U8(2)),
            (
                "heading(x<u64>) => <u64:0..=359> := x % 360.\nheading(450u64)",
                Data::U64(90),
            ),
            (
                "h(x<u64>) => <f64> := x.\nh(9007199254740993u64)",
                bits(9007199254740992.0),
            ),
            ("~n<u32> := 5\nn /= 2\nn", Data::U32(2)),
            (
                "choose(k<u8>, x<u64>) => <f64>\n  ├ (0u8, *) => x\n  └ (*, *) => 0.\nchoose(0u8, 3u64)",
                bits(3.0),
            ),
            ("<logger> := <@{:write(line)}>\n1", bits(1.0)),
            (
                "apply(f<f64 => f64>, x<f64>) => <f64> := f(x).\ndouble(x<f64>) => <f64> := x * 2.\napply(double, 3)",
                bits(6.0),
            ),
            ("x⟨u8:1..10⟩ := 2\nx", Data::U8(2)),
        ] {
            let source = format!("{prefix}{program}");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), expected, "{source}");
            });
        }
        for (program, plain, linked) in [
            (
                "take(x<[f64]:1,3>) => <[f64]:1,3> := x.\ntake([1 2])",
                "incompatible-function-argument",
                "shape mismatch",
            ),
            (
                "dot(a<[f64]:1,*n>, b<[f64]:1,n>) => <f64> := a[1] * b[1].\ndot([1 2 3], [1 2])",
                "shape mismatch",
                "shape mismatch",
            ),
            (
                "x<[u8:1..10]> := [2 3 12]\nx",
                "integer-interval-violation",
                "outside interval",
            ),
            (
                "choose(k<u8>, x<u64>) => <f64>\n  ├ 0u8 => x\n  └ * => 0.\nchoose(0u8, 3u64)",
                "incompatible-match-pattern",
                "match all inputs together in a tuple",
            ),
            (
                "<logger> := <@{:write(line<string>)}>\n+> @out := cli/stdout\nlog(@o<logger>, x<string>) => (y<string>) :=\n  @o/line <- x\n  y := x.\nanswers := [log(@out, item) | item <- [\"one\" \"two\"]]\nanswers",
                "external writes forbidden in a comprehension",
                "external writes forbidden in a comprehension",
            ),
            (
                "x<string!> := \"a\"\nx",
                "transfer marker",
                "transfer marker",
            ),
        ] {
            let source = format!("{prefix}{program}");
            rejects(opt, &source, if prefix.is_empty() { plain } else { linked });
        }
    }
}

/// Decimal inputs round to the exact encodings in the second column.
/// The third column is the required encoding after a live division by two.
/// None requests a live overflow instead, with the input retained on retry.
pub fn check_float_edges(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::F32Bits;
    let single = |bits| Data::F32(F32Bits::from_bits(bits));
    let double = |bits| Data::F64(F64Bits::from_bits(bits));
    for (kind, literal, initial, result) in [
        (
            "f32",
            "1.1754943508222875e-38",
            single(0x0080_0000),
            Some(single(0x0040_0000)),
        ),
        ("f32", "1.401298464324817e-45", single(1), Some(single(0))),
        (
            "f32",
            "-1.401298464324817e-45",
            single(0x8000_0001),
            Some(single(0x8000_0000)),
        ),
        ("f32", "4.203895392974451e-45", single(3), Some(single(2))),
        ("f32", "3.4028234663852886e38", single(0x7f7f_ffff), None),
        (
            "f64",
            "2.2250738585072014e-308",
            double(0x0010_0000_0000_0000),
            Some(double(0x0008_0000_0000_0000)),
        ),
        ("f64", "4.9406564584124654e-324", double(1), Some(double(0))),
        (
            "f64",
            "-4.9406564584124654e-324",
            double(0x8000_0000_0000_0001),
            Some(double(0x8000_0000_0000_0000)),
        ),
        ("f64", "1.4821969375237396e-323", double(3), Some(double(2))),
        (
            "f64",
            "1.7976931348623157e308",
            double(0x7fef_ffff_ffff_ffff),
            None,
        ),
    ] {
        let op = if result.is_some() { "/=" } else { "*=" };
        for prefix in ["", "distance<m> := 1\n"] {
            let source = format!("{prefix}~x<{kind}> := {literal}\n~> tick {{ x {op} 2 }}\nx");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), initial, "{source}");
                if let Some(expected) = &result {
                    rt.step_active_program()
                        .unwrap_or_else(|e| panic!("{source}: {e:?}"));
                    assert_eq!(&output(rt), expected, "{source}");
                } else {
                    for _ in 0..2 {
                        let error = rt.step_active_program().err().expect("live overflow");
                        assert!(
                            format!("{error:?}").contains("Arithmetic"),
                            "{source}: {error:?}"
                        );
                        assert_eq!(output(rt), initial, "{source}");
                    }
                }
            });
        }
    }
}

#[test]
fn live_float_edges() {
    cpu(check_float_edges);
}

/// Keep representation checks independent of the scale and of how
/// the argument reaches the call. Expected bits use the exact ratios
/// 381/250 (five feet) and binary64(1.3) * 381/1250 (stored feet).
#[test]
fn call_representations_survive_selection_and_forwarding() {
    cpu(|ex, opt| {
        for unit in ["m", "ft"] {
            let five = match unit {
                "m" => 0x4014_0000_0000_0000,
                _ => 0x3ff8_624d_d2f1_a9fc,
            };
            let stored = match unit {
                "m" => 0x3ff4_cccc_cccc_cccd,
                _ => 0x3fd9_5bff_0457_7d96,
            };
            for (from, to, magnitude, expected) in [
                ("u64", "f64", "0", None),
                ("u64", "f64", "5", None),
                ("u64", "f64", "9007199254740993", None),
                ("f64", "f32", "0", None),
                ("f32", "f64", "5", Some(five)),
                ("u32", "f64", "5", Some(five)),
                ("f64", "f64", "5", Some(five)),
                ("f64", "f64", "1.3", Some(stored)),
            ] {
                let src = format!("{unit}_{from}");
                let dest = format!("m_{to}");
                let live = format!("~v<{src}> := {magnitude}");
                for site in [
                    format!("read-length({magnitude}<{src}>)"),
                    format!("{live}\nread-length(v)"),
                    format!("~row<[{src}]:1,2> := [{magnitude} 0]\nread-length(row[1])"),
                    format!("{live}\npick<{dest} => {dest}> := read-length\npick(v)"),
                ] {
                    let source = format!("read-length(x<{dest}>) => <{dest}> := x.\n{site}");
                    match expected {
                        None => rejects(opt, &source, "cannot be passed losslessly"),
                        Some(raw) => on_routes(ex, opt, &source, |rt| {
                            assert_eq!(output(rt), Data::F64(F64Bits::from_bits(raw)), "{source}");
                        }),
                    }
                }
            }
        }
        for prefix in ["", "d<m> := 1\n"] {
            let live = format!("{prefix}f(x<m_f64>) => <m_f64> := x.\n~feet<ft_f64> := 5\n~> tick {{ feet = 10<ft_f64> }}\nf(feet)");
            on_routes(ex, opt, &live, |rt| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1.524)));
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(3.048)));
            });
            rejects(opt, &live.replace("ft_f64", "ft_u64"), "cannot be passed losslessly");
        }
        let f = "f(x<m_f64>) => <m_f64> := x.\nb<ft_u64> := 5";
        for call in ["f(5<ft>)", "meters<m_f64> := b\nf(meters)"] {
            on_routes(ex, opt, &format!("{f}\n{call}"), |rt| {
                assert_eq!(
                    output(rt),
                    Data::F64(F64Bits::from_bits(0x3ff8_624d_d2f1_a9fc))
                );
            });
        }
        for call in ["f(5<ft_u64>)", "result<m_f64> := f(b)"] {
            rejects(opt, &format!("{f}\n{call}"), "cannot be passed losslessly");
        }
        rejects(opt, &format!("{f}\nf(5<s>)"), "incompatible dimensions");
    });
}

/// A constructor export grants construction. Inspection still belongs to
/// the defining module, including after linking a client from bytecode.
#[test]
fn constructor_imports_do_not_grant_inspection() {
    const OWNER: &str = r#"<month> ::= <u8:1..=12>
<day> ::= <u8:1..=31>
<altitude> ::= <m>
take-month(m<month>) => (v<u8>) :=
  raw<u8:1..=12> := m
  v := raw.
take-day(d<day>) => (v<u8>) :=
  raw<u8:1..=31> := d
  v := raw.
take-altitude(a<altitude>) => (v<m>) :=
  raw<m> := a
  v := raw.
<+ day
<+ altitude
<+ take-month
<+ take-day
<+ take-altitude"#;
    cpu(|ex, opt| {
        let opaque = format!("{OWNER}\n<+ <month>");
        let public = format!("{OWNER}\n<+ month");
        let typed = "+> calendar/{<month>,take-month}\n";
        let all = "+> calendar/{month,day,altitude,take-month,take-day,take-altitude}\n";
        let accept = |module: &str, prelude: &str, body: &str, expected: Data| {
            let source = format!("{prelude}{body}");
            on_modules(
                ex,
                opt,
                &source,
                Default::default(),
                &[("calendar", module)],
                |rt| {
                    assert_eq!(output(rt), expected, "{source}");
                },
            );
        };
        let refuse = |module: &str, prelude: &str, body: &str, category: &str| {
            reject_module(
                opt,
                &format!("{prelude}{body}"),
                &[("calendar", module)],
                category,
            );
        };
        let signature = "same(x<month>) => <month> := x.\n1";
        refuse(OWNER, typed, signature, "missing export <month>");
        accept(&opaque, typed, signature, bits(1.0));
        let forms = |v| {
            [
                format!("m<month> := {v}\ntake-month(m)"),
                format!("take-month(month({v}))"),
                format!("take-month({v}<month>)"),
                format!("take-month({v})"),
            ]
        };
        for (form, reason) in forms(6).iter().zip([
            "private constructor",
            "inaccessible constructor",
            "private constructor",
            "private constructor",
        ]) {
            refuse(&opaque, typed, form, reason);
        }
        for v in [1, 6, 12] {
            for case in forms(v) {
                accept(&public, all, &case, Data::U8(v));
            }
        }
        for v in [0, 13] {
            for case in forms(v) {
                refuse(&public, all, &case, "outside interval 1..=12");
            }
        }
        for (body, expected) in [
            ("j<u8:1..=12> := 6\ntake-month(month(j))", Data::U8(6)),
            ("take-day(6)", Data::U8(6)),
            ("a<altitude> := 100\ntake-altitude(a)", bits(100.)),
            ("take-altitude(altitude(100<m>))", bits(100.)),
            ("take-altitude(altitude(0))", bits(0.)),
        ] {
            accept(&public, all, body, expected);
        }
        for (body, reason) in [
            ("j<u8:1..=12> := 6\ntake-month(j)", "explicit constructor"),
            ("take-month(3 + 3)", "explicit constructor"),
            (
                "take-month(6<day>)",
                "expected calendar/month, found calendar/day",
            ),
            (
                "take-day(6<month>)",
                "expected calendar/day, found calendar/month",
            ),
            (
                "m := month(6)\nraw<u8:1..=12> := m\nraw",
                "cannot unwrap calendar/month",
            ),
            ("m := month(6)\nreal(m)", "requires a numeric value"),
            (
                "take-altitude(altitude(100))",
                "nonzero literal requires a unit",
            ),
            ("take-altitude(100)", "nonzero literal requires a unit"),
            ("take-altitude(altitude(0<s>))", "incompatible dimensions"),
        ] {
            refuse(&public, all, body, reason);
        }
    });
}

#[test]
fn tick_program_result_precedes_interactive_bindings() {
    cpu(check_tick_result);
}

pub fn check_tick_result(ex: &GraphNumericBackend, opt: Optimizations) {
    let explicit = include_str!("../../../../examples/draft16/counter.mec");
    let implicit = explicit.trim_end().strip_suffix("\nrow").unwrap();
    let expression = implicit.replace("row := ", "");
    for body in [explicit, implicit, expression.as_str()] {
        for prefix in ["", "distance<m> := 1\n"] {
            let source = format!("{prefix}{body}");
            on_routes(ex, opt, &source, |rt| {
                if !prefix.is_empty() {
                    let named = rt.root_symbol_value("distance").unwrap();
                    assert_eq!(named.value().canonical_data_draft().unwrap(), bits(1.0));
                }
                for n in 0..=2 {
                    if n > 0 {
                        rt.step_active_program().unwrap();
                    }
                    assert_eq!(
                        output(rt),
                        Data::Matrix(vec![Data::U64(n), Data::U64(2 * n)].into()),
                        "{source}"
                    );
                }
            });
        }
    }
}

/// Constructor rights never include a physical output view. A detached
/// observation still owns its value, so a later step cannot mutate it.
#[test]
fn opaque_results_preserve_kind_and_publication_boundaries() {
    cpu(check_opaque_results);
}

pub fn check_opaque_results(ex: &GraphNumericBackend, opt: Optimizations) {
    use std::cell::RefCell;
    const DECL: &str = "<month> ::= <u8:1..=12>";
    let check = |source: &str, modules: &[(&str, &str)]| {
        let saved = RefCell::new(None);
        on_modules(ex, opt, source, Default::default(), modules, |rt| {
            let snap = rt.program_output_value().unwrap().unwrap();
            assert!(snap.opaque_identity().is_some(), "{source}");
            assert!(!snap.is_empty());
            assert_eq!(snap.value().canonical_data_draft().unwrap(), Data::Atom);
            assert_eq!(snap.format_repl_kind(), "opaque");
            assert_eq!(format!("{snap:?}"), "<opaque>");
            assert_eq!(snap.to_string(), "<opaque>");
            assert_eq!(rt.root_symbol_value("result").unwrap(), snap);
            if let Some(old) = saved.replace(Some(snap.clone())) {
                assert_eq!(old, snap, "source, compiled and decoded identity");
            }
        });
        saved.into_inner().unwrap()
    };
    let local = check(&format!("{DECL}\nm<month> := 6\nm"), &[]);
    assert_eq!(local, check(&format!("{DECL}\nm := month(6)"), &[]));
    let later = check(&format!("{DECL}\nmonth(7)"), &[]);
    assert_eq!(local.opaque_identity(), later.opaque_identity());
    assert_ne!(local, later);
    let owner = format!("{DECL}\n<+ month\npass(m<month>) => <month> := m.\n<+ pass");
    let modules = [("calendar", owner.as_str())];
    let imported = check("+> calendar/{month,pass}\nm := month(6)\npass(m)", &modules);
    assert_ne!(local.opaque_identity(), imported.opaque_identity());
    assert_eq!(
        imported,
        check("+> calendar/{month}\nm<month> := 6\nm", &modules)
    );
    assert_ne!(
        local.opaque_identity(),
        check("<day> ::= <u8:1..=12>\nday(6)", &[]).opaque_identity()
    );
    for tail in ["", "\nm"] {
        let source = format!("{DECL}\n~m := month(6)\n~> tick {{ m = month(7) }}{tail}");
        on_routes(ex, opt, &source, |rt| {
            let before = rt.program_output_value().unwrap().unwrap();
            assert_eq!(before, local);
            rt.step_active_program().unwrap();
            assert_eq!(rt.program_output_value().unwrap().unwrap(), later);
            assert_eq!(before, local);
            assert!(rt.root_symbol_value("m").is_err());
        });
    }
    let fails =
        format!("{DECL}\n~m := month(6)\n~d<m_u32> := 5\n~> tick {{ m = month(7)\n  d /= 2 }}\nm");
    on_routes(ex, opt, &fails, |rt| {
        for _ in 0..2 {
            let err = rt.step_active_program().err().expect("fractional store");
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            assert_eq!(rt.program_output_value().unwrap().unwrap(), local);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
    });
}

/// The exact pair uses real, imaginary order. Each expected fraction and
/// each rounded word below is independent of the quantity planner.
#[test]
fn complex_quantities_survive_publication_and_component_failures() {
    cpu(check_complex_quantities);
}

pub fn check_complex_quantities(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::{Complex32Bits, Complex64Bits, F32Bits};
    let ratio = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    let pair = |a, b| Data::Tuple(Box::new([a, b]));
    let impedance = "voltage<V_cr64> := 3<V> + 4i<V>\namperage<A_cr64> := 1<A> + 2i<A>\nimpedance<Ohm_cr64> := voltage / amperage";
    // The imaginary token has no binary64 rounding point until a concrete
    // representation is selected. Test both the default and exact receivers.
    on_routes(ex, opt, "z := 0.1i<V>\nz", |rt| {
        assert_eq!(
            output(rt),
            Data::Complex64(Complex64Bits::new(
                F64Bits::from_bits(0),
                F64Bits::from_bits(0x3fb9_9999_9999_999a),
            ))
        );
    });
    on_routes(ex, opt, "z<V_cr64> := 0.1i<V>\nz", |rt| {
        assert_eq!(output(rt), pair(ratio(0, 1), ratio(1, 10)));
    });
    let exact = pair(ratio(11, 5), ratio(-2, 5));
    let rounded = Data::Complex64(Complex64Bits::new(
        F64Bits::from_f64(2.2),
        F64Bits::from_f64(-0.4),
    ));
    for (tail, expected) in [
        ("impedance", exact.clone()),
        ("real(impedance)", ratio(11, 5)),
        ("imag(impedance)", ratio(-2, 5)),
        ("conj(impedance)", pair(ratio(11, 5), ratio(2, 5))),
        ("abs2(voltage)", ratio(25, 1)),
        ("approx<Ohm_c64> := impedance", rounded.clone()),
        ("voltage == voltage", Data::Bool(true)),
        ("voltage != conj(voltage)", Data::Bool(true)),
    ] {
        let source = format!("{impedance}\n{tail}");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
    let zw = "z<cr64> := 3 + 4i\nw<cr64> := 1 + 2i\nq<cr64> := z / w";
    let whole = |a, b| pair(ratio(a, 1), ratio(b, 1));
    for (expr, expected) in [
        ("z + w", whole(4, 6)),
        ("z - w", whole(2, 2)),
        ("z * w", whole(-5, 10)),
        ("q", exact.clone()),
        ("real(q)", ratio(11, 5)),
        ("imag(q)", ratio(-2, 5)),
        ("conj(z)", whole(3, -4)),
        ("abs2(z)", ratio(25, 1)),
    ] {
        on_routes(ex, opt, &format!("{zw}\n{expr}"), |rt| {
            assert_eq!(output(rt), expected, "{expr}")
        });
    }
    // Both components of a typed quantity scale together. A scaled equality
    // compares exact inputs, including signs of zero, before receiver rounding.
    let mv = format!("<mV> ::= 0.001<V>\n{impedance}\nscaled<mV_cr64> := voltage");
    on_routes(ex, opt, &mv, |rt| assert_eq!(output(rt), whole(3000, 4000)));
    let start = "z<m_cr64> := 3<m> + 4i<m>\nw<cm_cr64> := z";
    on_routes(ex, opt, start, |rt| assert_eq!(output(rt), whole(300, 400)));
    on_routes(ex, opt, &format!("{start}\nz == w"), |rt| {
        assert_eq!(output(rt), Data::Bool(true))
    });
    for prelude in ["", "d<m> := 1\n"] {
        for (expr, value) in [
            ("1e-3", bits(0.001)),
            ("1E3", bits(1000.)),
            (
                "2e-3i",
                Data::Complex64(Complex64Bits::new(
                    F64Bits::from_f64(0.),
                    F64Bits::from_f64(0.002),
                )),
            ),
        ] {
            let source = format!("{prelude}x := {expr}");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), value, "{source}")
            });
        }
    }
    for prelude in ["", "d<m> := 1\n"] {
        let plain = format!("{prelude}z<c64> := 3 + 4i\nw<c64> := 1 + 2i\nq := z / w");
        on_routes(ex, opt, &plain, |rt| {
            assert_eq!(output(rt), rounded, "{plain}")
        });
        for (expr, expected) in [
            ("real(q)", bits(2.2)),
            ("imag(q)", bits(-0.4)),
            ("abs2(z)", bits(25.0)),
            ("real(conj(z))", bits(3.)),
            ("imag(conj(z))", bits(-4.)),
        ] {
            let program = format!("{plain}\n{expr}");
            on_routes(ex, opt, &program, |rt| {
                assert_eq!(output(rt), expected, "{program}")
            });
        }
        let shadow = format!("{prelude}real(x<f64>) => <f64> := x + 1.\ny := real(2.0)");
        on_routes(ex, opt, &shadow, |rt| {
            assert_eq!(output(rt), bits(3.), "{shadow}")
        });
        let real = format!("{prelude}z<c64> := 2\nx<f64> := z");
        on_routes(ex, opt, &real, |rt| {
            assert_eq!(output(rt), bits(2.), "{real}")
        });
        rejects(opt, &format!("{prelude}z<c64> := 1\nx := z / 0i"), "zero");
        rejects(
            opt,
            &format!("{prelude}z<c64> := 2i\nx<f64> := z"),
            "imaginary",
        );
    }
    let floats = impedance.replace("cr64", "c64");
    on_routes(ex, opt, &floats, |rt| assert_eq!(output(rt), rounded));
    let singles = impedance.replace("cr64", "c32");
    on_routes(ex, opt, &singles, |rt| {
        assert_eq!(
            output(rt),
            Data::Complex32(Complex32Bits::new(
                F32Bits::from_f32(2.2),
                F32Bits::from_f32(-0.4)
            ))
        )
    });
    for (unit, expected) in [("cr64", exact), ("c64", rounded)] {
        let source = format!(
            "~{}\n~> tick {{ amperage = 0 }}\nimpedance",
            impedance
                .replace("\namperage<", "\n~amperage<")
                .replace("cr64", unit)
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected);
            for _ in 0..2 {
                let err = rt.step_active_program().err().expect("zero divisor");
                assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                assert_eq!(output(rt), expected);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
    for (source, initial) in [
        ("~x<cr64> := 1 + 1i\n~> tick { x = x * 2 }\nx", whole(1, 1)),
        ("~x<cr64> := 1 + 1i\n~> tick { x = x + x }\nx", whole(1, 1)),
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(output(rt), initial);
            for value in [2, 4] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), whole(value, value));
            }
        });
    }
    for source in [
        "~z<cr64> := 9223372036854775807 + 1i\n~> tick { z += 1 }\nz",
        "~z<cr64> := 1 + 9223372036854775807i\n~> tick { z += 1i }\nz",
        "~z<V_c32> := 2e38i<V>\n~> tick { z += z }\nz",
        "~z<V_c64> := 1e308<V>\n~> tick { z += z }\nz",
    ] {
        on_routes(ex, opt, source, |rt| {
            let before = output(rt);
            for _ in 0..2 {
                let e = rt.step_active_program().err().expect("component overflow");
                assert!(format!("{e:?}").contains("Arithmetic"), "{source} {e:?}");
                assert_eq!(output(rt), before);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
    let exact_live = "voltage<V_cr64> := 3<V> + 4i<V>\n~current<A_cr64> := 1<A> + 2i<A>\n~> tick { current = 1<A> }\nres<Ohm_cr64> := voltage / current";
    let initial = pair(ratio(11, 5), ratio(-2, 5));
    on_routes(ex, opt, exact_live, |rt| {
        assert_eq!(output(rt), initial);
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), whole(3, 4));
    });
    on_routes(
        ex,
        opt,
        &format!("{exact_live}\napprox<Ohm_c64> := res"),
        |rt| {
            assert_eq!(
                output(rt),
                Data::Complex64(Complex64Bits::new(
                    F64Bits::from_f64(2.2),
                    F64Bits::from_f64(-0.4)
                ))
            );
            rt.step_active_program().unwrap();
            assert_eq!(
                output(rt),
                Data::Complex64(Complex64Bits::new(
                    F64Bits::from_f64(3.),
                    F64Bits::from_f64(4.)
                ))
            );
        },
    );
    // Each lane reaches the arithmetic unit exactly once, including after
    // a live update. Reapplying the cm conversion would produce 401/200.
    let mixed = "a<[m_cr64]:1,2> := [1<m> 2i<m>]\n~b<[cm_cr64]:1,2> := [25<cm> 50i<cm>]\nc := a + b\n~> tick { b[2] = 75i<cm> }\nc[2]";
    let c64 = |n| {
        Data::Complex64(Complex64Bits::new(
            F64Bits::from_bits(0),
            F64Bits::from_f64(n),
        ))
    };
    let c32 = |n| {
        Data::Complex32(Complex32Bits::new(
            F32Bits::from_bits(0),
            F32Bits::from_f32(n),
        ))
    };
    for (repr, before, after) in [
        (
            "cr64",
            pair(ratio(0, 1), ratio(5, 2)),
            pair(ratio(0, 1), ratio(11, 4)),
        ),
        ("c64", c64(2.5), c64(2.75)),
        ("c32", c32(2.5), c32(2.75)),
    ] {
        on_routes(ex, opt, &mixed.replace("cr64", repr), |rt| {
            assert_eq!(output(rt), before);
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), after);
        });
    }
    // Reduced components fit although the products in the quotient do not.
    let large = "z<cr64> := 9223372036854775807 + 9223372036854775807i\nq := z / z";
    on_routes(ex, opt, large, |rt| assert_eq!(output(rt), whole(1, 0)));
    let matrix = "a<[V_cr64]:1,2> := [1<V> 2i<V>]\nb := a + a\nb[2]";
    on_routes(ex, opt, matrix, |rt| assert_eq!(output(rt), whole(0, 4)));
    rejects(
        opt,
        &impedance.replace("1<A> + 2i<A>", "0"),
        "division by zero",
    );
}

#[test]
fn host_scaling_at_binary64_limits() {
    cpu(check_host_scaling)
}

pub fn check_host_scaling(ex: &GraphNumericBackend, opt: Optimizations) {
    use super::sample_feed::{SampleFeed, sample_and_step};
    let feed = SampleFeed {
        base: "sensor://measurement/sample",
        fields: &["value"],
    };
    let read = |rt: &mech_runtime::MechRuntime| {
        let v = rt.root_symbol_value("out").unwrap();
        let ValueData::F64(x) = v.value().data() else {
            panic!("binary64 receiver")
        };
        x.bits()
    };
    for (unit, smaller, factor, last, result) in [
        (
            "m",
            "cm",
            100.,
            0x7f84_7ae1_47ae_147au64,
            0x7fef_ffff_ffff_ffffu64,
        ),
        (
            "s",
            "ms",
            1000.,
            0x7f50_624d_d2f1_a9fb,
            0x7fef_ffff_ffff_fffe,
        ),
    ] {
        let receive = format!("take(x<{smaller}_f64>) => <{smaller}_f64> := x.");
        rejects(
            opt,
            &format!("{receive}\ntake(1.79e308<{unit}_f64>)"),
            "floating overflow",
        );
        rejects(
            opt,
            &format!("narrow(x<{smaller}_f32>) => <{smaller}_f32> := x.\nnarrow(1.25<{unit}_f64>)"),
            "cannot be passed losslessly",
        );
        for (declaration, call) in [
            ("".to_owned(), "take(@feed/value)"),
            (
                format!("~slot<{smaller}_f64 => {smaller}_f64> := take\n"),
                "slot(@feed/value)",
            ),
        ] {
            let source = format!(
                "{receive}\n{declaration}@feed := {}{{:read(value<{unit}_f64>)}}\n~out<{smaller}_f64> := 0\n~> tick {{ out = {call} }}\nout",
                feed.base,
            );
            on_host(
                ex,
                opt,
                &source,
                Default::default(),
                &[],
                Some(feed),
                |rt| {
                    assert_eq!(read(rt), 0);
                    for sign in [0, 1u64 << 63] {
                        sample_and_step(feed, rt, f64::from_bits(last | sign)).unwrap();
                        assert_eq!(read(rt), result | sign, "{source}");
                        for _ in 0..2 {
                            let err = sample_and_step(feed, rt, f64::from_bits((last + 1) | sign))
                                .expect_err("live scale overflow");
                            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                            assert_eq!(read(rt), result | sign, "{source}");
                            assert_eq!(rt.resident_staged_effect_count(), Some(0));
                        }
                        sample_and_step(feed, rt, 1.25).unwrap();
                        assert_eq!(read(rt), (1.25f64 * factor).to_bits());
                    }
                },
            );
        }
        // The body is observable in the numeric dispatch counters. The
        // conversion must remain inside the selected arm and before entry.
        let guarded = format!(
            "compute(x<{smaller}_f64>) => <{smaller}_f64> := x / 2.0.\npositive(x<{unit}_f64>) => <{smaller}_f64>\n  ├ * if x > 0 => compute(x)\n  └ * => 0.\n@feed := {}{{:read(value<{unit}_f64>)}}\n~out<{smaller}_f64> := 0\n~> tick {{ out = positive(@feed/value) }}\nout",
            feed.base
        );
        on_host(
            ex,
            opt,
            &guarded,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                ex.reset_stats();
                sample_and_step(feed, rt, -f64::MAX).unwrap();
                assert_eq!(read(rt), 0);
                assert_eq!(ex.stats().calls[3], 0);
                let err = sample_and_step(feed, rt, f64::MAX).expect_err("fail before body");
                assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                assert_eq!(read(rt), 0);
                assert_eq!(ex.stats().calls[3], 0);
                sample_and_step(feed, rt, 1.25).unwrap();
                assert_eq!(read(rt), (0.625f64 * factor).to_bits());
                assert_eq!(ex.stats().calls[3], 1);
            },
        );
        let reverse = format!(
            "take(x<{unit}_f64>) => <{unit}_f64> := x.\n@feed := {}{{:read(value<{smaller}_f64>)}}\n~out<{unit}_f64> := 0\n~> tick {{ out = take(@feed/value) }}\nout",
            feed.base,
        );
        on_host(
            ex,
            opt,
            &reverse,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                for sign in [0, 1u64 << 63] {
                    sample_and_step(feed, rt, f64::from_bits(f64::MAX.to_bits() | sign)).unwrap();
                    assert_eq!(read(rt), last | sign);
                    sample_and_step(feed, rt, f64::from_bits(1 | sign)).unwrap();
                    assert_eq!(read(rt), sign);
                }
            },
        );
    }

    let division = format!(
        "@feed := {}{{:read(value<f64>)}}\n~out<f64> := 0\n~> tick {{ out = 1.0 / @feed/value }}\nout",
        feed.base,
    );
    on_host(
        ex,
        opt,
        &division,
        Default::default(),
        &[],
        Some(feed),
        |rt| {
            sample_and_step(feed, rt, 2.).unwrap();
            for zero in [0., -0.] {
                let err = sample_and_step(feed, rt, zero).expect_err("live zero divisor");
                assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                assert_eq!(read(rt), 0.5f64.to_bits());
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            sample_and_step(feed, rt, -4.).unwrap();
            assert_eq!(read(rt), (-0.25f64).to_bits());
        },
    );

    let inches = "low<in_f64> := 7\nmiddle<m_f64> := 0.1778\nhigh<in_f64> := 7.000000000000001";
    for (name, value) in [
        ("low", 0x401c_0000_0000_0000),
        ("middle", 0x3fc6_c226_809d_4952),
        ("high", 0x401c_0000_0000_0001),
    ] {
        on_routes(ex, opt, &format!("{inches}\n{name}"), |rt| {
            assert_eq!(output(rt), bits(f64::from_bits(value)))
        });
    }
    for (a, b) in [("low", "middle"), ("middle", "high"), ("low", "high")] {
        for expr in [
            format!("{a} < {b}"),
            format!("{b} > {a}"),
            format!("{b} != {a}"),
        ] {
            on_routes(ex, opt, &format!("{inches}\n{expr}"), |rt| {
                assert_eq!(output(rt), Data::Bool(true), "{expr}")
            });
        }
    }
    for a in ["low", "high"] {
        on_routes(ex, opt, &format!("{inches}\nx<m_f64> := {a}\nx"), |rt| {
            assert_eq!(output(rt), bits(f64::from_bits(0x3fc6_c226_809d_4952)))
        });
    }
    for expr in [
        "x<in_f64> := 4.9406564584124654e-324\ny<m> := 0\nx > y",
        "x<m> := 1.7976931348623157e308\ny<cm> := 1.7976931348623157e308\nx > y",
        "x<m> := 0.0\ny<in> := -0.0\nx == y",
        "x<m> := 0.0\ny<in> := -0.0\ny == x",
        "x<in> := 12\ny<m> := 0.3048\nx < y",
        "x<ft> := 1\ny<m> := 0.3048\nx < y",
        "x<in> := 12\ny<m> := x\nz<m> := 0.3048\ny == z",
        "x<ft> := 1\ny<m> := x\nz<m> := 0.3048\ny == z",
    ] {
        on_routes(ex, opt, expr, |rt| {
            assert_eq!(output(rt), Data::Bool(true), "{expr}")
        });
    }
}

#[test]
fn unit_declarations_are_lexical_before_scale_resolution() {
    cpu(check_unit_declarations)
}

pub fn check_unit_declarations(ex: &GraphNumericBackend, opt: Optimizations) {
    let ratio = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    for definitions in [
        "<ft> ::= 2<m>\n<span> ::= 3<ft>",
        "<span> ::= 3<ft>\n<ft> ::= 2<m>",
        "<span> ::= 3<foot>\n<foot> := <ft>\n<ft> ::= 2<m>",
        "⟨span⟩ ::= 3⟨ft⟩\n⟨ft⟩ ::= 2⟨m⟩",
    ] {
        let expression = "distance<m_r64> := 1<span>\ndistance";
        let six = |rt: &mut mech_runtime::MechRuntime| {
            assert_eq!(output(rt), ratio(6, 1), "{definitions}");
        };
        on_routes(ex, opt, &format!("{definitions}\n{expression}"), six);
        // A later definition in the caller cannot reinterpret a resolved
        // unit in the module interface.
        let module = format!("{definitions}\n<+ <span>");
        on_modules(
            ex,
            opt,
            &format!("+> measures/{{<span>}}\n<ft> ::= 5<m>\n{expression}"),
            Default::default(),
            &[("measures", &module)],
            six,
        );
    }

    // Resolution descends into the matrix element. A formal in that
    // same position shadows a pending module declaration.
    for (source, expected) in [
        (
            "<alias> := <[ft]:1,2>\n<ft> ::= 2<m>\na<alias> := [1 2]\ny<m> := a[1]\ny",
            bits(2.),
        ),
        (
            "<row(*ft)> := <[ft]:1,2>\n<ft> ::= 2<m>\nx<row(u32)> := [4 6]\nx[1]",
            Data::U32(4),
        ),
    ] {
        on_routes(ex, opt, source, |rt| assert_eq!(output(rt), expected));
    }
    let derived = r#"<mm> ::= 0.001<m>
<km> ::= 1000<m>
<yd> ::= 3<ft>
<mi> ::= 5280<ft>
<ms> ::= 0.001<s>
<min> ::= 60<s>
<h> ::= 60<min>
<g> ::= 0.001<kg>
<m/s> := <m / s>
<m/s^2> := <m / s ^ 2>
<m^2> := <m ^ 2>
<m^3> := <m ^ 3>
<ft/s> := <ft / s>
<km/h> := <km / h>
<mi/h> := <mi / h>
<ft/s^2> := <ft / s ^ 2>
<N> := <kg * m/s^2>
<J> := <N * m>
<W> := <J / s>
<V> := <W / A>
<Ohm> := <V / A>
<Hz> := <1 / s>"#;
    // Use base-unit products on the receiving side so a bad definition
    // cannot supply its own reference scale or dimension.
    for (name, base, n, d) in [
        ("mm", "m", 1, 1000),
        ("km", "m", 1000, 1),
        ("yd", "m", 1143, 1250),
        ("mi", "m", 201168, 125),
        ("ms", "s", 1, 1000),
        ("min", "s", 60, 1),
        ("h", "s", 3600, 1),
        ("g", "kg", 1, 1000),
        ("m^2", "m * m", 1, 1),
        ("m^3", "m * m * m", 1, 1),
        ("ft/s", "m / s", 381, 1250),
        ("km/h", "m / s", 5, 18),
        ("mi/h", "m / s", 1397, 3125),
        ("ft/s^2", "m / s / s", 381, 1250),
        ("N", "kg * m / s / s", 1, 1),
        ("J", "kg * m ^ 2 / s ^ 2", 1, 1),
        ("W", "kg * m ^ 2 / s ^ 3", 1, 1),
        ("V", "kg * m ^ 2 / s ^ 3 / A", 1, 1),
        ("Ohm", "kg * m ^ 2 / s ^ 3 / A ^ 2", 1, 1),
        ("Hz", "1 / s", 1, 1),
    ] {
        let source = format!("{derived}\nx<({base})_r64> := 1<{name}>\nx");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), ratio(n, d), "{name} relative to {base}")
        });
    }
    for (definitions, source, expected) in [
        ("<span> ::= 3<ft>", "x<m_r64> := 1<span>", ratio(1143, 1250)),
        ("<half> ::= 1/2<m>", "x<m_r64> := 1<half>", ratio(1, 2)),
        (
            "<double-area> ::= 2<m ^ 2>",
            "x<(m ^ 2)_r64> := 1<double-area>",
            ratio(2, 1),
        ),
        (derived, "x<m^2_r64> := 1<ft ^ 2>", ratio(145161, 1562500)),
        (
            "<information> ::= <dimension>\n<bit> ::= <unit(information)>\n<byte> ::= 8<bit>",
            "x<(bit / s)_r64> := 1<byte / s>",
            ratio(8, 1),
        ),
    ] {
        on_routes(ex, opt, &format!("{definitions}\n{source}\nx"), |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
    for (definitions, expected) in [
        ("<mm> ::= 2<mm>", "unresolved local kind"),
        ("<cm> ::= 10<mm>\n<mm> ::= 0.1<cm>", "unresolved local kind"),
        ("<u> ::= 2<v>\n<v> ::= 3<u>", "unresolved local kind"),
        ("<u> ::= 2<missing>", "unknown kind 'missing'"),
        (
            "<u> ::= 0<m>\n<v> ::= 2<u>",
            "unit scale must be a positive rational",
        ),
        (
            "<u> ::= 2<m>\n<u> ::= 3<m>",
            "duplicate kind 'u' first declared on line 1",
        ),
        ("<u> ::= 0<m>", "unit scale must be a positive rational"),
        ("<u> ::= -1<m>", "unit scale must be a positive rational"),
        // Both attempts at an implicit sqrt(2) meter scale have length
        // dimension. The unit exponent itself must be an integer.
        (
            "<double-area> ::= 2<m ^ 2>\n<diagonal> ::= 1<double-area ^ (1/2)>",
            "expected an integer power, found '(1/2)'",
        ),
        (
            "<double-area> ::= 2<m ^ 2>\n<diagonal> := <double-area ^ 0.5>",
            "expected an integer power, found '0.5'",
        ),
        (
            "<info> ::= <dimension>\n<bit> ::= <unit(info)>\n<octet> ::= <unit(info)>",
            "competing reference unit",
        ),
    ] {
        rejects(opt, &format!("{definitions}\nresult<m> := 1"), expected);
    }
}

#[test]
fn floating_stores_reduce_the_represented_value() {
    cpu(check_float_stores);
}

pub fn check_float_stores(ex: &GraphNumericBackend, opt: Optimizations) {
    let exact = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    for (source, expected) in [
        ("~x<m_f64> := 1.25\ny<cm_u32> := x", Data::U32(125)),
        ("~x<m_f32> := -1.25\ny<cm_i32> := x", Data::I32(-125)),
        ("~x<m_f64> := 1\ny<m_u32:0..=2> := x", Data::U32(1)),
        ("~x<cm_f32> := 125\ny<m_r64> := x", exact(5, 4)),
        ("~x<m_f64> := 1.25\ny<m_r64> := x", exact(5, 4)),
        (
            "~x<m_f64> := 0.1\ny<cm_r64> := x",
            exact(90071992547409925, 9007199254740992),
        ),
        (
            "~x<f64> := 0.1\ny<r64> := x",
            exact(3602879701896397, 36028797018963968),
        ),
        (
            "tag<m> := 1\n~x<f64> := 0.1\ny<r64> := x",
            exact(3602879701896397, 36028797018963968),
        ),
        ("~x<f32> := 0.1\ny<r64> := x", exact(13421773, 134217728)),
    ] {
        on_routes(ex, opt, &format!("{source}\ny"), |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
    for (target, next, expected) in [
        ("cm_u32", "0.1", Data::U32(100)),
        ("m_u32:0..=2", "3", Data::U32(1)),
        ("cm_r64", "1e-100", exact(100, 1)),
        ("cm_r64", "1e100", exact(100, 1)),
    ] {
        let source = format!("~x<m_f64> := 1\n~> tick {{ x = {next}<m> }}\ny<{target}> := x\ny");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected);
            for _ in 0..2 {
                let error = rt
                    .step_active_program()
                    .err()
                    .expect("inexact or out-of-bounds conversion");
                assert!(
                    format!("{error:?}").contains("Arithmetic"),
                    "{source}: {error:?}"
                );
                assert_eq!(output(rt), expected);
            }
        });
    }
    rejects(opt, "x<m_f64> := 0.1\ny<cm_u32> := x", "fractional result");
    rejects(
        opt,
        "take(x<m_r64>) => <m_r64> := x.\ny<m_f64> := 1.25\ntake(y)",
        "cannot be passed losslessly",
    );
    use super::sample_feed::{SampleFeed, sample_and_step};
    let feed = SampleFeed {
        base: "sensor://measurement/sample",
        fields: &["value"],
    };
    for (target, bad, first, next) in [
        ("cm_u32", 0.1, Data::U32(125), Data::U32(250)),
        ("cm_u32:0..=250", 3.0, Data::U32(125), Data::U32(250)),
        ("cm_r64", 1e100, exact(125, 1), exact(250, 1)),
        ("m_r64", 1e-100, exact(5, 4), exact(5, 2)),
    ] {
        let source = format!(
            "@feed := {}{{:read(value<m_f64>)}}\n~out<{target}> := 0\n~> tick {{ out = @feed/value }}\nout",
            feed.base
        );
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(feed),
            |rt| {
                sample_and_step(feed, rt, 1.25).unwrap();
                assert_eq!(output(rt), first);
                for _ in 0..2 {
                    let err =
                        sample_and_step(feed, rt, bad).expect_err("bad scale or destination range");
                    let message = format!("{err:?}");
                    assert!(message.contains("Arithmetic"), "{source}: {message}");
                    assert_eq!(output(rt), first);
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                }
                sample_and_step(feed, rt, 2.5).unwrap();
                assert_eq!(output(rt), next);
            },
        );
    }
}

#[test]
fn reduced_rational_limits_apply_to_literals_and_dynamic_results() {
    cpu(check_rational_limits);
}

pub fn check_rational_limits(ex: &GraphNumericBackend, opt: Optimizations) {
    let ratio = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    for prefix in ["", "tag<m> := 1\n"] {
        for (expression, initial) in [
            ("x * 1/2", ratio(1, 1 << 62)),
            ("x / 2<r64>", ratio(1, 1 << 62)),
            ("x + 1/3", ratio(2305843009213693955, 6917529027641081856)),
            ("x - 1/3", ratio(-2305843009213693949, 6917529027641081856)),
        ] {
            let source = format!(
                "{prefix}~x<r64> := 1/2305843009213693952\n~> tick {{ x = 1/4611686018427387904 }}\ny := {expression}\ny"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), initial, "{source}");
                for _ in 0..2 {
                    let err = rt
                        .step_active_program()
                        .err()
                        .expect("denominator exceeds i64");
                    assert!(
                        format!("{err:?}").contains("Arithmetic"),
                        "{source}: {err:?}"
                    );
                    assert_eq!(output(rt), initial);
                }
            });
        }
        for (literal, expected) in [
            ("2/9223372036854775808", ratio(1, 1 << 62)),
            ("1/9223372036854775807", ratio(1, i64::MAX as u64)),
            ("-9223372036854775808/1", ratio(i64::MIN, 1)),
            ("0/9223372036854775808", ratio(0, 1)),
        ] {
            on_routes(ex, opt, &format!("{prefix}x := {literal}\nx"), |rt| {
                assert_eq!(output(rt), expected, "{literal}")
            });
        }
    }
    rejects(
        opt,
        "x := 1/9223372036854775808\nx",
        "invalid-number-literal",
    );
    rejects(
        opt,
        "tag<m> := 1\nx := 1/9223372036854775808\nx",
        "reduced rational exceeds r64",
    );
}

#[test]
fn exact_receivers_in_rows_and_options() {
    cpu(check_exact_aggregate_stores);
}

pub fn check_exact_aggregate_stores(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::OptionDraft;
    let exact = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    for prefix in ["", "tag<m> := 1\n"] {
        let source = format!("{prefix}~x<f64> := 1.25\np<f64?> := x\ny<r64?> := p\ny");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(
                output(rt),
                Data::Option(OptionDraft {
                    present: true,
                    value: Some(Box::new(exact(5, 4))),
                })
            )
        });
        let source = format!(
            "{prefix}~x<[r64]:1,2> := [1/1 1/2305843009213693952]\nb<[r64]:1,2> := [1/1 1/3]\n~> tick {{ x[2] = 1/4611686018427387904 }}\ny := x + b\ny[2]"
        );
        on_routes(ex, opt, &source, |rt| {
            let before = exact(2305843009213693955, 6917529027641081856);
            assert_eq!(output(rt), before);
            for _ in 0..2 {
                let err = rt
                    .step_active_program()
                    .err()
                    .expect("second lane overflows");
                assert!(
                    format!("{err:?}").contains("Arithmetic"),
                    "{source}: {err:?}"
                );
                assert_eq!(output(rt), before);
            }
        });
    }
    for (target, expected) in [("cm_u32", Data::U32(250)), ("cm_r64", exact(250, 1))] {
        let source = format!("~x<[m_f64]:1,2> := [1.25 2.5]\ny<[{target}]:1,2> := x\ny[2]");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected, "{source}")
        });
    }
}

#[test]
fn fresh_tuple_extents() {
    cpu(check_tuple_extents)
}

pub fn check_tuple_extents(ex: &GraphNumericBackend, opt: Optimizations) {
    let make = "couple(a<[f64]:1,*n>, b<[bool]:1,*r>) => <tuple(matrix(f64, 1, *k), matrix(bool, 1, k))> := (a, b).";
    let filter = "flags(x<[bool]:1,3>, mask<[bool]:1,3>) => <[bool]:1,*j> := [x[j] | j <- 1..=x_length, mask[j]].";
    for (mask, shrink) in [("q", true), ("p", false)] {
        let src = format!(
            "{KEEP}\n{filter}\n{make}\n~p<[bool]:1,3> := [true true true]\n{MASK}\na := keep([1 2 3], q)\nb := flags([true false true], {mask})\npair := couple(a,b)\nout := pair.1\nout"
        );
        row(ex, opt, &src, shrink);
    }
    let values = format!(
        "{KEEP}\n{filter}\n~p<[bool]:1,3> := [true true true]\n{MASK}\na := keep([1 2 3], q)\nb := flags([true false true], p)"
    );
    let project = "first(v<tuple(matrix(f64, 1, *k), matrix(bool, 1, k))>) => <[f64]:1,k> := v.1.";
    row(
        ex,
        opt,
        &format!("{values}\n{project}\nv := (a,b)\nout := first(v)\nout"),
        false,
    );
    let nested = "nest(a<[f64]:1,*n>, b<[bool]:1,*r>) => <tuple(matrix(f64, 1, *k), tuple(bool, matrix(bool, 1, k)))> := (a,(true,b)).";
    row(
        ex,
        opt,
        &format!("{values}\n{nested}\nt := nest(a,b)\nout := t.1\nout"),
        false,
    );
    rejects(
        opt,
        &format!("{make}\nres := couple([1 2 3], [true false])\nres"),
        "shape mismatch",
    );
    let empty = format!(
        "{KEEP}\n{filter}\n{make}\n~q<[bool]:1,3> := [true true true]\n~> tick {{ q = [false false false] }}\na := keep([1 2 3], q)\nb := flags([true false true], q)\npair := couple(a,b)\npair.1"
    );
    on_routes(ex, opt, &empty, |rt| {
        assert_row(rt, &[1., 2., 3.]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[]);
    });
    let module = format!("{make}\n<+ couple");
    let client = format!("+> rows/{{couple}}\n{values}\npair := couple(a,b)\npair.1[3]");
    on_modules(
        ex,
        opt,
        &client,
        Default::default(),
        &[("rows", &module)],
        |rt| {
            assert_eq!(output(rt), bits(3.0));
            for _ in 0..2 {
                let e = rt
                    .step_active_program()
                    .expect_err("check the pair before indexing");
                assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                assert_eq!(output(rt), bits(3.0));
            }
        },
    );
}

#[test]
fn nested_receiver_extents() {
    cpu(check_nested_receiver)
}

pub fn check_nested_receiver(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        "{KEEP}\n~n<u64> := 3\n{MASK}\na := keep([1 2 3], q)\nv<tuple(bool,matrix(f64,1,n))> := (true,a)\nv.2"
    );
    row(ex, opt, &source, false);
}

#[test]
fn absent_payload_has_no_result_axis() {
    cpu(check_optional_extents)
}

pub fn check_optional_extents(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::OptionDraft;
    for bad in [
        "none() => <option(matrix(f64,1,*k))> := _.\nnone()",
        "none() => <tuple(option(matrix(f64,1,*k)),bool)> := (_,true).\nnone()",
    ] {
        rejects(opt, bad, "unobservable result size 'k'");
    }
    for source in [
        "none() => <option(matrix(f64,1,3))> := _.\nnone()",
        "p<[m]:1,3?> := _\np",
        "sibling() => <tuple(option(matrix(m,1,*k)), matrix(bool,1,k))> := (_, [true false]).\nv := sibling()\nv.1",
        "r<[cm]:1,2?> := _\np<[m]:1,2?> := r\np",
    ] {
        on_routes(ex, opt, source, |rt| {
            assert_eq!(
                output(rt),
                Data::Option(OptionDraft {
                    present: false,
                    value: None
                })
            );
        });
    }
    for source in [
        "p<[m]:1,2?> := [1 2]\np",
        "some() => <option(matrix(m,1,*k))> := [1 2].\nsome()",
        "r<[cm]:1,2?> := [100 200]\np<[m]:1,2?> := r\np",
        "a<[m]:1,2> := [1 2]\np<option(matrix(m,1,2))> := a\np",
        "some() => <option(matrix(m,1,2))> := [1 2].\nsome()",
    ] {
        on_routes(ex, opt, source, |rt| {
            let row = Data::Matrix(Box::new([bits(1.), bits(2.)]));
            assert_eq!(
                output(rt),
                Data::Option(OptionDraft {
                    present: true,
                    value: Some(Box::new(row))
                })
            );
        });
    }
    on_routes(ex, opt, "p<[m?]:1,2> := [1 _]\np", |rt| {
        assert_eq!(
            output(rt),
            Data::Matrix(Box::new([
                Data::Option(OptionDraft {
                    present: true,
                    value: Some(Box::new(bits(1.)))
                }),
                Data::Option(OptionDraft {
                    present: false,
                    value: None
                }),
            ]))
        );
    });
    rejects(opt, "p<[m]:1,2?> := [1 2 3]\np", "shape mismatch");
    rejects(opt, "p<[m]:1,2?> := [1 2<s>]\np", "incompatible dimensions");

    let live =
        "~d<m> := 1.25\n~> tick { d = 0.1<m> }\np<[m]:1,2?> := [2 d]\nq<[cm_u32]:1,2?> := p\nq";
    on_routes(ex, opt, live, |rt| {
        let expected = Data::Option(OptionDraft {
            present: true,
            value: Some(Box::new(Data::Matrix(Box::new([
                Data::U32(200),
                Data::U32(125),
            ])))),
        });
        assert_eq!(output(rt), expected);
        for _ in 0..2 {
            let err = rt
                .step_active_program()
                .expect_err("fractional second cell");
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            assert_eq!(output(rt), expected);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
    });
    let absent = "r<[m]:1,2?> := _\np<[cm_u32]:1,2?> := r\np";
    on_routes(ex, opt, absent, |rt| {
        assert_eq!(
            output(rt),
            Data::Option(OptionDraft {
                present: false,
                value: None
            })
        )
    });
    rejects(
        opt,
        "r<[s]:1,2?> := _\np<[m]:1,2?> := r\np",
        "incompatible dimensions",
    );
}

#[test]
fn integer_quantity_quotients_keep_their_result_kinds() {
    cpu(check_quotient_kinds);
}

pub fn check_quotient_kinds(ex: &GraphNumericBackend, opt: Optimizations) {
    let ratio = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    // Use separate annotated controls. Coercing the expression under test
    // could change both the arithmetic unit and the receiving representation.
    for (expr, unit, expected) in [
        ("d / t", Some("(m / s)_r64"), ratio(10, 3)),
        ("6<m_u32> / t", Some("(m / s)_r64"), ratio(2, 1)),
        ("d / 2", Some("m_r64"), ratio(5, 1)),
        ("1u32 / t", Some("(1 / s)_r64"), ratio(1, 3)),
        ("1<m_u32> / 1<ft_u32>", None, ratio(1250, 381)),
        ("1<m_r64> / 1<ft_r64>", None, ratio(1250, 381)),
        // This integer expression has a proven singleton interval.
        ("10u32 / 3u32", Some("u32:3..=3"), Data::U32(3)),
        ("big / big", None, ratio(1, 1)),
    ] {
        let source = format!(
            "d<m_u32> := 10\nt<s_u32> := 3\nbig<m_u64> := 18446744073709551615\nx := {expr}\nx"
        );
        let key = unit.map(|u| semantic_key(&format!("tag<m> := 0\nexpected<{u}> := 3"), opt));
        assert_eq!(optional_semantic_key(&source, opt), key, "{expr}");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), expected, "{expr}")
        });
    }
    let sum = "1<m_u32> + 1<cm_u32>";
    for (unit, expected) in [("m_r64", ratio(101, 100)), ("cm_u32", Data::U32(101))] {
        let source = format!("x<{unit}> := {sum}\nx");
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), expected));
    }
    rejects(opt, &format!("x<m_u32> := {sum}"), "fractional result");
    let definition = RATE.lines().next().unwrap();
    let feet = semantic_key("y<(ft / s)_r64> := 0", opt);
    assert_ne!(feet, semantic_key("y<(m / s)_r64> := 0", opt));
    for (distance, expected) in [("10<ft>", 5), ("10<shoe>", 5), ("0<ft>", 0)] {
        let source = format!("<shoe> := <ft>\n{definition}\nx := rate({distance}, 2<s>)\nx");
        assert_eq!(semantic_key(&source, opt), feet);
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), ratio(expected, 1))
        });
    }
    for input in ["10<s>", "0"] {
        rejects(
            opt,
            &format!("{definition}\nx<(m / s)_r64> := rate({input},2<s>)"),
            "wrong dimension for unit parameter",
        );
    }
    rejects(
        opt,
        &format!("{definition}\nx := rate(10<ft>,0)"),
        "division by zero",
    );
}

#[test]
fn closed_rational_operations_fail_before_activation() {
    cpu(check_closed_rationals)
}

pub fn check_closed_rationals(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for rhs in ["* 1/2", "/ 2<r64>", "+ 1/3", "- 1/3"] {
            for (setup, value) in [
                ("", "1/4611686018427387904"),
                ("x<r64> := 1/4611686018427387904\n", "x"),
                ("x := 1/2305843009213693952 * 1/2\n", "x"),
            ] {
                rejects(
                    opt,
                    &format!("{prefix}{setup}y := {value} {rhs}\ny"),
                    "reduced rational exceeds r64",
                );
            }
        }
        rejects(
            opt,
            &format!("{prefix}x := 1/4611686018427387904 * 1/2 * 2<r64>\nx"),
            "reduced rational exceeds r64",
        );
        rejects(
            opt,
            &format!("{prefix}x := 9223372036854775807/1 + 1/1\nx"),
            "reduced rational exceeds r64",
        );
        let ok = format!("{prefix}x := 1/4611686018427387904 * 2/3\nx");
        on_routes(ex, opt, &ok, |rt| {
            assert_eq!(
                output(rt),
                Data::Rational64 {
                    numerator: 1,
                    denominator: 6917529027641081856
                }
            )
        });
    }
}

#[test]
fn signed_division_faults_abort_before_publication() {
    cpu(check_signed_division);
}

pub fn check_signed_division(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        let negative = format!("{prefix}x<i64> := -450\ny := x % 360\ny");
        on_routes(ex, opt, &negative, |rt| {
            assert_eq!(output(rt), Data::I64(-90))
        });
        for (op, expected) in [("/", i8::MIN), ("%", 0)] {
            for invalid in [-1, 0] {
                // The mathematical remainder fits even when division is invalid.
                // A result interval alone cannot discharge the operand check.
                let source = format!(
                    "{prefix}x<i8> := -128\n~d<i8> := 1\n~> tick {{ d = {invalid} }}\ny := x {op} d\ny"
                );
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), Data::I8(expected));
                    for _ in 0..2 {
                        let failure = rt
                            .step_active_program()
                            .expect_err("invalid signed division");
                        assert!(
                            format!("{failure:?}").contains("Arithmetic"),
                            "{source}: {failure:?}"
                        );
                        assert_eq!(output(rt), Data::I8(expected));
                        assert_eq!(rt.resident_staged_effect_count(), Some(0));
                    }
                });
            }
        }
    }
}

/// A live dividend can change after admission. Prove the receiver with
/// the operation's domain and keep a genuinely narrower check executable.
#[test]
fn proven_integer_receivers_keep_their_declared_range() {
    cpu(check_proven_ranges);
}

pub fn check_proven_ranges(ex: &GraphNumericBackend, opt: Optimizations) {
    for (limit, guards) in [(359, 0), (500, 0), (99, 1)] {
        let expected = semantic_key(&format!("d<m> := 0\ny<u64:0..={limit}> := 1\ny"), opt);
        for prefix in ["", "d<m> := 0\n"] {
            for divisor in ["360", "360u64"] {
                let source = format!(
                    "{prefix}heading(x<u64>) => <u64:0..={limit}> := x % {divisor}.\n~x<u64> := 450\n~> tick {{ x = 460u64 }}\nout := heading(x)\nout"
                );
                check_range_plan(&source, opt, guards, expected);
                on_routes(ex, opt, &source, |rt| {
                    assert_eq!(output(rt), Data::U64(90));
                    if limit == 99 {
                        for _ in 0..2 {
                            let error = rt.step_active_program().expect_err("100 exceeds 99");
                            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                            assert_eq!(output(rt), Data::U64(90));
                            assert_eq!(rt.resident_staged_effect_count(), Some(0));
                        }
                    } else {
                        rt.step_active_program().unwrap();
                        assert_eq!(output(rt), Data::U64(100));
                    }
                });
            }
        }
    }
    for prefix in ["", "d<m> := 0\n"] {
        // The same computation can be published through an inferred binding
        // and through an explicitly widened view without changing either.
        let declared = semantic_key("d<m> := 0\ny<u64:0..=359> := 1\ny", opt);
        for (declaration, key) in [("out", Some(declared)), ("out<u64>", None)] {
            let source = format!(
                "{prefix}~x<u64> := 450\n~> tick {{ x = 460u64 }}\n{declaration} := x % 360\nout"
            );
            assert_eq!(optional_semantic_key(&source, opt), key, "{source}");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U64(90));
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::U64(100));
            });
        }
        // Propagate more than one operation. The constants at the leaves
        // are singletons and the dividend is a live, unrestricted u64.
        let chain = format!(
            "{prefix}scale(x<u64>) => <u64:0..=183> := (x % 91) * 2 + 3.\n~x<u64> := 450\n~> tick {{ x = 460u64 }}\ny := scale(x)\ny"
        );
        check_range_plan(
            &chain,
            opt,
            0,
            semantic_key("d<m> := 0\ny<u64:0..=183> := 1\ny", opt),
        );
        on_routes(ex, opt, &chain, |rt| {
            assert_eq!(output(rt), Data::U64(175));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(13));
        });
        // An initial divisor of 360 is not evidence for future versions.
        let live = format!(
            "{prefix}reduce(x<u64>, by<u64>) => <u64:0..=359> := x % by.\n~den<u64> := 360\n~> tick {{ den = 600u64 }}\ny := reduce(450u64, den)\ny"
        );
        check_range_plan(
            &live,
            opt,
            1,
            semantic_key("d<m> := 0\ny<u64:0..=359> := 1\ny", opt),
        );
        on_routes(ex, opt, &live, |rt| {
            for _ in 0..2 {
                let error = rt.step_active_program().expect_err("450 exceeds 359");
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                assert_eq!(output(rt), Data::U64(90));
            }
        });
    }
    for divisor in ["360", "360u64"] {
        for (x, answer) in [(0, 0), (359, 359), (360, 0), (450, 90), (u64::MAX, 15)] {
            let source = format!("x<u64> := {x}\ny := x % {divisor}\ny");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::U64(answer))
            });
        }
    }
    rejects(
        opt,
        "x<u64> := 450\ny := x % 360<f64>\ny",
        "invalid-modulus-kind",
    );
}

fn check_range_plan(source: &str, opt: Optimizations, guards: usize, expected: [u8; 32]) {
    let product = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(source)
        .unwrap();
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    for graph in [artifact, &decoded] {
        let names = graph
            .nodes()
            .iter()
            .filter_map(|n| n.as_operation())
            .map(|node| node.operation.canonical_name())
            .collect::<Vec<_>>();
        let count = |name: &str| names.iter().filter(|n| n.as_str() == name).count();
        assert_eq!(count("math/mod"), 1, "{source}: {names:?}");
        assert_eq!(
            count("core/quantity-integer"),
            guards,
            "{source}: {names:?}"
        );
        let slot = graph.outputs()[0].source;
        assert_eq!(graph.slot_unit_key(slot), Some(expected), "{source}");
    }
}

#[test]
fn initial_evidence_expires_after_the_first_version() {
    cpu(check_initial_version);
}

pub fn check_initial_version(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for (seed, expression) in [
            ("1/4611686018427387904", "x * 1/2"),
            ("1/2305843009213693952", "x * 1/2 * 1/2"),
            ("1/4611686018427387904", "x + 1/3"),
        ] {
            let source = format!("{prefix}~x<r64> := {seed}\ny := {expression}\ny");
            rejects(opt, &source, "reduced rational exceeds r64");
        }
        // The first quotient is exact. Its value is not a proof that
        // the receiver can store the quotient on the next tick.
        let source =
            format!("{prefix}~x<u64> := 90\n~> tick {{ x = 600u64 }}\ny<u64:0..=100> := x / 2\ny");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::U64(45));
            for _ in 0..2 {
                let error = rt.step_active_program().expect_err("failed live store");
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
                assert_eq!(output(rt), Data::U64(45));
            }
        });
        // The trigger replaces the unsafe seed before performing the
        // operation. Reading the seed in the body would reject this program.
        let skipped = format!(
            "{prefix}~x<r64> := 1/4611686018427387904\n~y<r64> := 0/1\n~> tick {{ x = 1/1\n y = x * 1/2 }}\ny"
        );
        on_routes(ex, opt, &skipped, |rt| {
            assert_eq!(
                output(rt),
                Data::Rational64 {
                    numerator: 0,
                    denominator: 1
                }
            );
            rt.step_active_program().unwrap();
            assert_eq!(
                output(rt),
                Data::Rational64 {
                    numerator: 1,
                    denominator: 2
                }
            );
        });
    }
}

#[path = "checked_activations.rs"]
pub mod checked_activations;

#[path = "suspension.rs"]
pub mod suspension;

#[path = "ownership_parity.rs"]
pub mod ownership_parity;
