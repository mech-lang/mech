//! Concrete implementations keep their own body and scope when viewed through a slot.
use super::*;

const SAME: &str = "same(x<*T>) => <T> := x.";
const ZEROS: &str = "zeros(n<u64>) => <[f64]:1,n> := [0.0 | i <- 1..=n].";

#[test]
fn computed_matrices_preserve_their_kind_before_set_conversion() {
    cpu(|ex, opt| {
        let floats = |a: f64, b: f64| {
            vec![a, b]
                .into_iter()
                .map(|x| Data::F64(F64Bits::from_f64(x)))
                .collect::<Vec<_>>()
        };
        for (expr, element, expected) in [
            ("[1.0 2.0 2.0]", "f64", floats(1., 2.)),
            ("a + a", "f64", floats(2., 4.)),
            ("-a", "f64", floats(-1., -2.)),
            ("a == a", "bool", vec![Data::Bool(true)]),
            ("1u64..=4u64", "u64", (1..=4).map(Data::U64).collect()),
            (
                "[n | n <- 1u64..=4u64]",
                "u64",
                (1..=4).map(Data::U64).collect(),
            ),
        ] {
            for prefix in ["", "tag<m> := 1\n"] {
                for (binding, value) in [(format!("v := {expr}\n"), "v"), (String::new(), expr)] {
                    let source = format!(
                        "{prefix}a := [1.0 2.0 2.0]\n{binding}keys<{{{element}}}> := {value}\nkeys"
                    );
                    on_routes(ex, opt, &source, |rt| {
                        let Data::Set(keys) = output(rt) else {
                            panic!("expected a set from {source}");
                        };
                        assert_eq!(keys.len(), expected.len(), "{source}");
                        assert!(expected.iter().all(|k| keys.contains(k)), "{source}");
                    });
                }
            }
        }
    });
}

#[test]
fn matrix_selections_reach_the_same_set_receiver_as_a_stored_value() {
    cpu(|ex, opt| {
        for selection in ["a[1,:]", "a[[1u64 3u64 5u64]]"] {
            for binding in [
                format!("selected := {selection}\nkeys<{{u64}}> := selected"),
                format!("keys<{{u64}}> := {selection}"),
            ] {
                let source = format!(
                    "tag<m> := 1\n~a<[u64]:2,3> := [1 1 2; 2 2 1]\n~> tick {{ a[1] = 3u64 }}\n{binding}\nkeys"
                );
                on_routes(ex, opt, &source, |rt| {
                    for count in [2, 3] {
                        if count == 3 {
                            rt.step_active_program().unwrap();
                        }
                        let Data::Set(keys) = output(rt) else {
                            panic!("expected a set from {source}");
                        };
                        assert_eq!(keys.len(), count, "{source}");
                        for value in 1..=count {
                            assert!(keys.contains(&Data::U64(value as u64)), "{source}");
                        }
                    }
                });
            }
        }
    });
}

#[test]
fn named_function_values_keep_the_selected_instance() {
    cpu(aliases);
}

pub fn aliases(ex: &GraphNumericBackend, opt: Optimizations) {
    let library = format!("{SAME}\n<+ same");
    for (header, deps) in [
        (SAME, vec![]),
        ("+> funcs/same", vec![("funcs", library.as_str())]),
    ] {
        let src = format!("{header}\nid<f64 => f64> := same\nout := id(3)\nout");
        on_modules(ex, opt, &src, Default::default(), &deps, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(3.0)));
        });
        let src = format!(
            "{header}
apply(f<u8 => u8>, y<u8>) => <u8> := f(y).
id<f64 => f64> := same
as-byte<u8 => u8> := same
alias := as-byte
n := apply(alias, 5u8)
out := id(2) + n
out"
        );
        on_modules(ex, opt, &src, Default::default(), &deps, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(7.0)));
        });
        let live = format!(
            "{header}\nid<f64 => f64> := same\n~n<f64> := 3\n~> tick {{ n = id(n + 1) }}\nn"
        );
        on_modules(ex, opt, &live, Default::default(), &deps, |rt| {
            for expected in [4., 5.] {
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(expected)));
            }
        });
        reject_module(
            opt,
            &format!("{header}\nid := same"),
            &deps,
            "missing specialization for id",
        );
    }
}

#[test]
fn function_storage_preserves_sizes_across_calls() {
    cpu(dependent);
}

pub fn dependent(ex: &GraphNumericBackend, opt: Optimizations) {
    let library = format!("{ZEROS}\n<+ zeros");
    for (header, deps) in [
        (ZEROS, vec![]),
        ("+> rows/zeros", vec![("rows", library.as_str())]),
    ] {
        for target in ["g", "g<(size<u64>) => [f64]:1,size>"] {
            let src = format!(
                "{header}\n{target} := zeros\nfirst<[f64]:1,2> := g(2u64)\nout<[f64]:1,3> := g(3u64)\nout"
            );
            on_modules(ex, opt, &src, Default::default(), &deps, |rt| {
                assert_row(rt, &[0., 0., 0.])
            });
            reject_module(
                opt,
                &src.replace("out<[f64]:1,3>", "out<[f64]:1,2>"),
                &deps,
                "shape mismatch",
            );
        }
    }
    let src = format!(
        "{ZEROS}
g<(size<u64>) => [f64]:1,size> := zeros
~width<u64> := 3
~> tick {{ width = 2u64 }}
out<[f64]:1,3> := g(width)
out"
    );
    on_routes(ex, opt, &src, |rt| {
        assert_row(rt, &[0., 0., 0.]);
        for _ in 0..2 {
            rt.step_active_program()
                .expect_err("the new width must satisfy the receiver");
            assert_row(rt, &[0., 0., 0.]);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
    });
    let src = "identity(x<[f64]:1,*n>) => <[f64]:1,n> := x.\ng := identity\nout := g([1 2])\nout";
    on_routes(ex, opt, src, |rt| assert_row(rt, &[1., 2.]));
}

#[test]
fn later_arguments_select_concrete_callback_bodies() {
    cpu(higher_order);
}

pub fn higher_order(ex: &GraphNumericBackend, opt: Optimizations) {
    let src = format!(
        "{SAME}
map(f<*A => *B>, x<[A]:1,*n>) => <[B]:1,n> := [f(v) | v <- x].
xs<[f64]:1,3> := [1 2 3]
out := map(same, xs)
out"
    );
    on_routes(ex, opt, &src, |rt| assert_row(rt, &[1., 2., 3.]));
    let apply = "apply(f<f64 => f64>, x<f64>) => <f64> := f(x).";
    for (f, answer) in [("x => x + 6", 9.), ("same", 3.)] {
        let src = format!("{SAME}\n{apply}\nout := apply({f}, 3)\nout");
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(answer)))
        });
    }
}

#[test]
fn selected_rows_retain_the_declared_open_width_in_both_arm_orders() {
    cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            for (first, last, a, b) in [("x", "y", 2, 3), ("y", "x", 3, 2)] {
                let source = format!(
                    "{prefix}choose(x<[f64]:1,2>, y<[f64]:1,3>, direct<bool>) => <[f64]:1,*>\n  ├ (*, *, true) => {first}\n  └ (*, *, *) => {last}.\n~direct<bool> := true\n~> tick {{ direct = false }}\nout := choose([1 2], [3 4 5], direct)\nout"
                );
                let row = |n| {
                    if n == 2 {
                        &[1., 2.][..]
                    } else {
                        &[3., 4., 5.][..]
                    }
                };
                on_routes(ex, opt, &source, |rt| {
                    assert_row(rt, row(a));
                    rt.step_active_program().unwrap();
                    assert_row(rt, row(b));
                });
            }
        }
    });
}

#[test]
fn selected_rectangles_keep_both_coordinates_for_equal_element_counts() {
    cpu(|ex, opt| {
        for prefix in ["", "tag<m> := 1\n"] {
            let source = format!(
                "{prefix}choose(x<[f64]:2,3>, y<[f64]:3,2>, direct<bool>) => <[f64]:*,*>
  ├ (*, *, true) => x
  └ (*, *, *) => y.
~direct<bool> := true
~> tick {{ direct = false }}
choose([1 2 3; 4 5 6], [7 8; 9 10; 11 12], direct)"
            );
            on_routes(ex, opt, &source, |rt| {
                assert_rectangle(rt, [2, 3], &[1., 2., 3., 4., 5., 6.]);
                rt.step_active_program().unwrap();
                assert_rectangle(rt, [3, 2], &[7., 8., 9., 10., 11., 12.]);
            });
        }
    });
}

#[test]
fn checked_row_returns_preserve_collection_storage() {
    cpu(collection_results);
}

pub fn collection_results(ex: &GraphNumericBackend, opt: Optimizations) {
    let checked = r#"copy(x<[m]:1,3>) => <[m]:1,3> :=
  valid! := true
  [v | v <- x].
xs<[m]:1,3> := [1 2 3]
out := copy(xs)
out"#;
    on_routes(ex, opt, checked, |rt| assert_row(rt, &[1., 2., 3.]));
    // A dense input and a collection can reach the same result slot.
    // Both arms must provide 1x3 rows with their own values.
    let select = r#"choose(x<[m]:1,3>, direct<bool>) => <[m]:1,3>
  ├ (*, true) => x
  └ (*, *) => [v + 1<m> | v <- x].
xs<[m]:1,3> := [1 2 3]
~direct<bool> := true
~> tick { direct = false }
out := choose(xs, direct)
out"#;
    on_routes(ex, opt, select, |rt| {
        assert_row(rt, &[1., 2., 3.]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[2., 3., 4.]);
    });
}

#[test]
fn imported_generic_observation_requires_a_checked_body() {
    cpu(observe);
}

pub fn observe(ex: &GraphNumericBackend, opt: Optimizations) {
    let observe = "observe(x<*T>) => <u64> := 1u64.\n<+ observe";
    let src = "+> util/observe
<ticket!> ::= <u64>
finish(x<ticket!>) => <u64> := 7u64.
t := ticket(7u64)
n := observe(t)
out := n + finish(t)
out";
    on_modules(
        ex,
        opt,
        src,
        Default::default(),
        &[("util", observe)],
        |rt| assert_eq!(output(rt), Data::U64(8)),
    );
    let bad = "+> util/same\n<ticket!> ::= <u64>\nt := ticket(7u64)\nout := same(t)\nout";
    reject_module(
        opt,
        bad,
        &[("util", &format!("{SAME}\n<+ same"))],
        "cannot transfer observed x",
    );
}

#[test]
fn callback_substitution_preserves_input_output_and_transfer_direction() {
    cpu(variance);
}

pub fn variance(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for (candidate, slot, valid) in [
            ("x<u8>) => <u8>", "u8:1..10 => u8", true),
            ("x<u8:1..5>) => <u8>", "u8:1..10 => u8", false),
            ("x<u8:1..5>) => <u8:1..5>", "u8:1..5 => u8:1..10", true),
            ("x<u8>) => <u8>", "u8 => u8:1..10", false),
        ] {
            let src = format!(
                "{prefix}candidate({candidate} := x.\napply(f<{slot}>) => <u8> := f(3u8).\nout := apply(candidate)\nout"
            );
            if valid {
                on_routes(ex, opt, &src, |rt| assert_eq!(output(rt), Data::U8(3)));
            } else {
                rejects(opt, &src, "incompatible callback");
            }
        }
        for (param, slot) in [("ticket!", "ticket"), ("ticket", "ticket!")] {
            let src = format!(
                "{prefix}<ticket!> ::= <u64>\nignore(x<{param}>) => <u64> := 1u64.\ncb<{slot} => u64> := ignore\nout := 2u64\nout"
            );
            rejects(opt, &src, "transfer mode");
        }
    }
}

#[test]
fn named_arguments_bind_after_source_order_evaluation() {
    cpu(labels);
}

pub fn labels(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "d<m> := 1\n"] {
        let diff = format!("{prefix}diff(a<f64>, b<f64>) => <f64> := a - b.");
        for call in ["diff(10,3)", "diff(b: 3, a: 10)", "diff(b: 3, 10)"] {
            let src = format!("{diff}\nout := {call}\nout");
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(7.)))
            });
        }
        for (call, reason) in [
            ("diff(a: 1,a: 2)", "duplicate-call-argument"),
            ("diff(c: 1,b: 2)", "invalid-call-argument"),
            ("diff(a: 1)", "missing-call-argument"),
        ] {
            rejects(opt, &format!("{diff}\nout := {call}\nout"), reason);
        }
        rejects(
            opt,
            &format!("{prefix}bad(x<u8>,x<u8>) => <u8> := x.\nout := 2\nout"),
            "duplicate parameter 'x'",
        );
        let signature = "(left<f64>, right<f64>) => f64";
        let slot = format!("{diff}\ng<{signature}> := diff");
        let src = format!("{slot}\nout := g(right: 3, left: 10)\nout");
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(7.)))
        });
        rejects(
            opt,
            &format!("{slot}\nout := g(b: 3, a: 10)\nout"),
            "invalid-call-argument",
        );
        let src = format!(
            "{diff}\n~g<{signature}> := diff\n~y<f64> := 0\n~> tick {{ y = g(right: 3, left: 10) }}\ny"
        );
        on_routes(ex, opt, &src, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(7.)));
        });
    }

    let apply = "apply(f<f64 => f64>, y<f64>) => <f64> := f(y).";
    for (f, expected) in [("same", 4.), ("v => v + 1", 5.)] {
        let src = format!("{SAME}\n{apply}\nout := apply(y: 4, f: {f})\nout");
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(expected)))
        });
    }

    let function = "pass(x<[f64]:1,n>, n<u64>) => <[f64]:1,n> := x.";
    let library = format!("{function}\n<+ pass");
    for (declaration, imports) in [
        (function, vec![]),
        ("+> rows/pass", vec![("rows", library.as_str())]),
    ] {
        let src = format!("{declaration}\nout := pass(n: 3u64, x: [4 3 2])\nout");
        on_modules(ex, opt, &src, Default::default(), &imports, |rt| {
            assert_row(rt, &[4., 3., 2.])
        });
        reject_module(
            opt,
            &src.replace("3u64", "2u64"),
            &imports,
            "shape mismatch",
        );
    }
}

#[test]
fn dependent_indices_obey_the_selected_row_width() {
    cpu(indices);
}

pub fn indices(ex: &GraphNumericBackend, opt: Optimizations) {
    let get = "get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].";
    for named in [false, true] {
        for (kind, row, n) in [("1,3", "[1 2 3]", 3), ("1,0", "[]", 0)] {
            for i in [0, 1, 2, 3, 4, u64::MAX] {
                let args = if named {
                    format!("i: {i}u64, x: xs")
                } else {
                    format!("xs, {i}u64")
                };
                let src = format!("{get}\nxs<[f64]:{kind}> := {row}\nout := get({args})\nout");
                if (1..=n).contains(&i) {
                    on_routes(ex, opt, &src, |rt| {
                        assert_eq!(output(rt), Data::F64(F64Bits::from_f64(i as f64)));
                    });
                } else {
                    rejects(
                        opt,
                        &src,
                        if n == 0 {
                            "empty destination interval"
                        } else {
                            "outside interval 1..=3"
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn recursive_frame_rebinds_each_argument() {
    cpu(recursive_entries);
}

pub fn recursive_entries(ex: &GraphNumericBackend, opt: Optimizations) {
    for (kind, seed, next, result_kind, base, expected) in [
        (
            "*T",
            "[4 5 6]",
            "[1 2]",
            "f64",
            "7.0",
            Data::F64(F64Bits::from_f64(7.0)),
        ),
        (
            "f64",
            "[4 5 6]",
            "[8 9]",
            "f64",
            "v[1]",
            Data::F64(F64Bits::from_f64(8.0)),
        ),
        ("*T", "[4 5 6]", "[1 2]", "u64", "v_length", Data::U64(2)),
        (
            "quantity(*L<unit(length)>, f64)",
            "[1<ft> 2<ft>]",
            "[3<ft>]",
            "u64",
            "v_length",
            Data::U64(1),
        ),
    ] {
        for indirect in [false, true] {
            let function = |name: &str, arm: &str| {
                format!(
                    "{name}(v<[{kind}]:1,*n>, done<bool>) => <{result_kind}>\n  ├ (*, true) => {base}\n  └ (*, *) => {arm}.\n"
                )
            };
            let reenter = format!("step({next}, true)");
            let mut functions = String::from("+> sequence\n");
            if indirect {
                functions.push_str(&function("step", &format!("back({next}, false)")));
                functions.push_str(&function("back", &reenter));
            } else {
                functions.push_str(&function("step", &reenter));
            }
            let lib = format!("{functions}<+ step");
            for (head, deps) in [
                (functions.as_str(), vec![]),
                ("+> rows/step", vec![("rows", lib.as_str())]),
            ] {
                let src = format!("{head}\nout := step({seed}, false)\nout");
                on_modules(ex, opt, &src, Default::default(), &deps, |rt| {
                    assert_eq!(output(rt), expected, "{src}");
                });
            }
        }
    }

    // Both declaration orders must allow either body to be the root of
    // the cycle. An unrelated unit cannot affect call-frame selection.
    for prefix in ["", "distance<m> := 1\n"] {
        let step = "step(done<bool>) => <f64>\n  ├ true => 7.0\n  └ * => back(false).";
        let back = "back(done<bool>) => <f64>\n  ├ true => 9.0\n  └ * => step(true).";
        for (first, second) in [(step, back), (back, step)] {
            for entry in ["step", "back"] {
                let src = format!("{prefix}{first}\n{second}\nout := {entry}(false)\nout");
                on_routes(ex, opt, &src, |rt| assert_eq!(output(rt), bits(7.)));
            }
        }
        // The call names the callback parameter in this scope.
        let src = format!(
            "{prefix}inc(x<f64>) => <f64> := x + 1.\napply(apply<f64 => f64>, x<f64>) => <f64> := apply(x).\nout := apply(inc, 3)\nout"
        );
        on_routes(ex, opt, &src, |rt| assert_eq!(output(rt), bits(4.)));
    }

    // The selected ordinal is in range for the seed. Only the width of
    // this visit can justify the selection and its following addition.
    let live = r#"second(n<u64>) => <u64> := 2u64.
third(n<u64>) => <u64> := 3u64.
<+ second
<+ third
~pick<u64 => u64> := second
visit(v<[f64]:1,*n>, i<u64>, done<bool>) => <f64>
  ├ (*, *, true) => v[i] + 1.0
  └ (*, *, *) => visit([8 9], i, true).
~out<f64> := 0
~> tick { out = visit([4 5 6], pick(0u64), false) }
out"#;
    on_routes(ex, opt, live, |rt| {
        assert_eq!(output(rt), bits(0.));
        ex.reset_stats();
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), bits(10.));
        assert_eq!(ex.stats().calls[0], 1);
        assert_float_dispatch(ex);
        eprintln!("recursive visit {} {opt:?} {:?}", ex.name(), ex.stats());
        rt.select_callback("pick", "main", "third").unwrap();
        for _ in 0..2 {
            let error = rt
                .step_active_program()
                .expect_err("third element of a pair");
            assert!(
                format!("{error:?}").contains("IndexOutOfRange { index: 3, upper_bound: 2 }"),
                "{error:?}"
            );
            assert_eq!(output(rt), bits(10.));
            assert_eq!(ex.stats().calls[0], 1);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("pick", "main", "second").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), bits(10.));
        assert_eq!(ex.stats().calls[0], 2);
    });
}

#[test]
fn aliases_follow_the_current_callback_selection_within_their_lexical_scope() {
    cpu(live_aliases);
}

pub fn live_aliases(ex: &GraphNumericBackend, opt: Optimizations) {
    let prelude = r#"add(x<m>) => <m> := x + 1<m>.
twice(x<m>) => <m> := x * 2.
<+ add
<+ twice
~step<m => m> := add"#;
    for expr in [
        "out := step(4<m>)",
        "named := step\nout := named(4<m>)",
        "f(g<m => m>, x<m>) => <m> :=\n  local := g\n  local(x).\nout := f(step, 4<m>)",
        "f(g<m => m>, x<m>) => <m> := g(x).\nnamed := step\nout := f(named, 4<m>)",
    ] {
        let source = format!("{prelude}\n~> tick {{ sync! := true }}\n{expr}\nout");
        on_routes(ex, opt, &source, |rt| {
            for (implementation, expected) in [("add", 5.), ("twice", 8.), ("add", 5.)] {
                rt.select_callback("step", "main", implementation).unwrap();
                rt.step_active_program().unwrap();
                assert_eq!(
                    output(rt),
                    Data::F64(F64Bits::from_f64(expected)),
                    "{source}"
                );
            }
        });
    }
}

#[test]
fn activation_aliases_capture_the_selector_version_before_an_edit() {
    cpu(saved_selector);
}

pub fn saved_selector(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = r#"add(x<m>) => <m> := x + 1<m>.
twice(x<m>) => <m> := x * 2.
~step<m => m> := add
~d<m> := 4
~> tick {
  saved := step
  step = twice
  d = saved(d)
}
d"#;
    on_routes(ex, opt, program, |rt| {
        ex.reset_stats();
        for expected in [5., 10., 20.] {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(expected)));
        }
        assert_eq!(ex.stats().dispatched_lanes + ex.stats().host_lanes, 3);
        assert_float_dispatch(ex);
    });
}

#[test]
fn retained_table_row_and_direct_cells_share_live_selection_and_rollback() {
    cpu(|ex, opt| {
        for (binding, distance, offset) in [
            ("", "t[i].distance", "t.offset[i]"),
            ("picked := t[i]", "picked.distance", "picked.offset"),
        ] {
            let source = format!(
                r#"~t := | distance<m> offset<cm> | 1 200 | 3 500 |
~i<u64> := 1
~> tick {{
  t.distance[2] += 100<cm>
  i += 1u64
}}
{binding}
out<[m]:1,2> := [{distance} {offset}]
out"#
            );
            on_routes(ex, opt, &source, |rt| {
                assert_row(rt, &[1., 2.]);
                let first = rt.program_output_value().unwrap().unwrap();
                let initial = output(rt);
                rt.step_active_program().unwrap();
                assert_row(rt, &[4., 5.]);
                assert_eq!(first.value().canonical_data_draft().unwrap(), initial);
                for _ in 0..2 {
                    let error = rt
                        .step_active_program()
                        .expect_err("row 3 is out of bounds");
                    assert!(
                        format!("{error:?}")
                            .contains("IndexOutOfRange { index: 3, upper_bound: 2 }"),
                        "{error:?}"
                    );
                    assert_row(rt, &[4., 5.]);
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                }
            });
        }
    });
}

#[test]
fn table_receivers_preserve_column_conversions_across_calls_and_selections() {
    cpu(table_results);
}

pub fn table_results(ex: &GraphNumericBackend, opt: Optimizations) {
    let library = r#"<readings> := <| distance<ft> duration<s> |:2>
identity(t<readings>) => <readings> := t."#;
    let exported = format!("{library}\n<+ identity");
    for (header, modules) in [
        (library, vec![]),
        ("+> helpers/identity", vec![("helpers", exported.as_str())]),
    ] {
        let text = format!(
            r#"{header}
~raw := | distance<ft> duration<s> | 100 10 | 200 10 |
~> tick {{ raw[2].distance += 100<ft> }}
pair := (raw, false)
out<[m]:1,4> := [identity(raw)[2].distance identity(raw).distance[2] pair.1[2].distance pair.1.distance[2]]
out"#
        );
        on_modules(ex, opt, &text, Default::default(), &modules, |rt| {
            assert_row(rt, &[60.96; 4]);
            let pinned = rt.program_output_value().unwrap().unwrap();
            let before = output(rt);
            rt.step_active_program().unwrap();
            assert_row(rt, &[91.44; 4]);
            assert_eq!(pinned.value().canonical_data_draft().unwrap(), before);
        });
        for operand in ["raw", "identity(raw)", "identity(identity(raw))", "pair.1"] {
            let text = format!(
                r#"{header}
<journey> := <| distance<m> duration<s> |:2>
~raw := | distance<ft> duration<s> | 100 10 | 200 10 |
~> tick {{ raw[2].distance += 100<ft> }}
pair := (raw, false)
trip<journey> := {operand}
speed<(m / s)_f64> := trip[2].distance / trip[2].duration
speed"#
            );
            on_modules(ex, opt, &text, Default::default(), &modules, |rt| {
                let bits = |v| Data::F64(F64Bits::from_f64(f64::from_bits(v)));
                assert_eq!(output(rt), bits(0x4018624dd2f1a9fc), "{text}");
                ex.reset_stats();
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), bits(0x402249ba5e353f7d), "{text}");
                assert_eq!(ex.stats().calls[3], 1);
                assert_float_dispatch(ex);
            });
        }
    }
}
