//! An interval names a witness in the declaring scope. Callers can use
//! different names, widths and argument order at each specialization.
use super::*;

const GET: &str = "get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].";
const TAKE: &str = "take(width<u64>, i<u64:1..=width>) => <u64> := i.";

#[test]
fn interval_membership_tracks_live_both_polarities_across_modules() {
    cpu(|ex, opt| {
        let deps = [
            ("length", "scale(x<m>) => <m> := x.\n<+ scale"),
            ("lib", "+> length/scale\n<+ scale"),
        ];
        for prefix in ["", "d<m> := 1\n", "+> lib/scale\n"] {
            for (op, inverse) in [("∈", false), ("∉", true)] {
                let source = format!(
                    "{prefix}⟨display⟩ := ⟨u64:2..4⟩\n~n<u64> := 1\n~> tick {{ n += 1u64 }}\nresult := n {op} ⟨display⟩\nresult"
                );
                on_modules(ex, opt, &source, Default::default(), &deps, |rt| {
                    for (turn, inside) in [false, true, true, false].into_iter().enumerate() {
                        if turn > 0 {
                            rt.step_active_program().unwrap();
                        }
                        assert_eq!(output(rt), Data::Bool(inside != inverse), "{source}");
                    }
                });
            }
        }
    });
}

#[test]
fn forwarding_preserves_the_input_axis_across_modules() {
    cpu(forwarded)
}

pub fn forwarded(ex: &GraphNumericBackend, opt: Optimizations) {
    for limit in ["1..=m", "2..=m", "1..m"] {
        let function =
            format!("pick(row<[f64]:1,*m>, j<u64:{limit}>) => <f64> := get(i: j, x: row).");
        let local = format!("{GET}\n{function}");
        let library = format!("{GET}\n<+ get");
        let helper = format!("+> rows/get\n{function}\n<+ pick");
        for (prefix, modules) in [
            (local.as_str(), vec![]),
            (
                "+> client/pick",
                vec![("rows", library.as_str()), ("client", helper.as_str())],
            ),
        ] {
            let src =
                format!("{prefix}\na := pick([1 2 3], 2u64)\nb := pick([4 5 6 7], 3u64)\n[a b]");
            on_modules(ex, opt, &src, Default::default(), &modules, |rt| {
                assert_row(rt, &[2., 6.]);
            });
        }
    }
    let src =
        format!("{GET}\nadd(x<[f64]:1,*n>, i<u64:1..=n>) => <u64> := i + 1u64.\nadd([1 2], 2u64)");
    on_routes(ex, opt, &src, |rt| assert_eq!(output(rt), Data::U64(3)));
}

#[test]
fn a_checked_local_index_witness_guards_the_call_and_its_retry() {
    cpu(local_index)
}

pub fn local_index(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        r#"{GET}
pick(row<[f64]:1,*m>, i<u64>) => <f64> :=
  j<u64:1..=m> := i
  get(row, j).
advance(n<u64>) => <u64> := n + 1u64.
restart(n<u64>) => <u64> := 1u64.
<+ advance
<+ restart
~step<u64 => u64> := advance
~i<u64> := 2
~> tick {{ i = step(i) }}
out := pick([10 20 30], i) * 2.0
out"#
    );
    on_routes(ex, opt, &source, |rt| {
        let expect = |rt: &mech_runtime::MechRuntime, n| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(n)));
        };
        expect(rt, 40.);
        ex.reset_stats();
        rt.step_active_program().unwrap();
        assert_float_dispatch(ex);
        eprintln!("{} checked index success {:?}", ex.name(), ex.stats());
        for _ in 0..2 {
            ex.reset_stats();
            let why = rt.step_active_program().unwrap_err();
            // This specialization has a fixed width of three. Its interval
            // conversion must fail before the selected load and multiplication.
            assert!(format!("{why:?}").contains("error: Arithmetic"), "{why:?}");
            assert_eq!(ex.stats().dispatched_lanes, 0);
            assert_eq!(ex.stats().host_lanes, 0);
            expect(rt, 60.);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("step", "main", "restart").unwrap();
        rt.step_active_program().unwrap();
        expect(rt, 20.);
    });
}

#[test]
fn dependent_arguments_follow_the_callers_scalar_in_formal_order() {
    cpu(scalar)
}

pub fn scalar(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        r#"{TAKE}
pass(w<u64>, j<u64:1..=w>) => <u64> := take(i: j, width: w).
~count<u64> := 4
j<u64:1..=count> := 2
out := pass(count, j)
out"#
    );
    on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(2)));
}

#[test]
fn a_coincidental_witness_name_cannot_discharge_a_different_input() {
    cpu(|_, opt| {
        for (decl, body) in [
            (
                TAKE,
                "bad(width<u64>, actual<u64>, j<u64:1..=width>) => <u64> := take(actual, j).",
            ),
            (
                GET,
                "bad(left<[f64]:1,*m>, x<[f64]:1,*k>, j<u64:1..=m>) => <f64> := get(x, j).",
            ),
            (
                GET,
                "bad(x<[f64]:1,*m>, j<u64:0..=m>) => <f64> := get(x, j).",
            ),
            (
                GET,
                "bad(x<[f64]:1,*m>, j<u64:1..=m + 1>) => <f64> := get(x, j).",
            ),
        ] {
            rejects(opt, &format!("{decl}\n{body}\n0"), "argument 2 of");
        }
        let src = format!(
            "{TAKE}\n~width<u64> := 4\n~> tick {{\n  j<u64:1..=width> := 3\n  width -= 1u64\n  take(width, j)\n}}"
        );
        rejects(opt, &src, "argument 2 of take");
    });
}

#[test]
fn returning_an_index_keeps_its_checked_interval() {
    cpu(results)
}

pub fn results(ex: &GraphNumericBackend, opt: Optimizations) {
    for declaration in [
        "index(xs<[f64]:1,*n>, v<u64>) => <u64:1..=n> := v.",
        "index(xs<[f64]:1,*n>, v<u64>) => <u64:1..=n>\n  ├ (*, 0u64) => 1u64\n  └ (*, *) => v.",
    ] {
        let src = |n| format!("{declaration}\nz := index([11 22 33], {n}u64)\nz");
        on_routes(ex, opt, &src(2), |rt| assert_eq!(output(rt), Data::U64(2)));
        rejects(opt, &src(4), "outside interval 1..=3");
    }
    let src = format!(
        "{GET}\nindex(x<[f64]:1,*n>, i<u64:1..=n>) => <u64:1..=n> := i.\nindex([4 5],2u64)"
    );
    on_routes(ex, opt, &src, |rt| assert_eq!(output(rt), Data::U64(2)));
}

#[test]
fn a_live_return_uses_the_selected_arm_and_current_bound() {
    cpu(live_return)
}
pub fn live_return(ex: &GraphNumericBackend, opt: Optimizations) {
    for (initial, source) in [
        (3, "limit(w<u64>, x<u64>) => <u64:1..=w> := x."),
        (3, "limit(w<u64>, x<u64>) => (v<u64:1..=w>) := v := x."),
        (
            1,
            "limit(w<u64>, x<u64>) => <u64:1..=w>\n  ├ (4u64, *) => 1u64\n  └ (*, *) => x.",
        ),
    ] {
        let src = format!(
            r#"{source}
shrink(n<u64>) => <u64> := n - 1u64.
reset(n<u64>) => <u64> := 4u64.
<+ shrink
<+ reset
~step<u64 => u64> := shrink
~width<u64> := 4
~> tick {{ width = step(width) }}
result := limit(width, 3u64)
result"#
        );
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), Data::U64(initial));
            rt.step_active_program().unwrap();
            for _ in 0..2 {
                let why = rt.step_active_program().unwrap_err();
                assert!(format!("{why:?}").contains("LexicalIntegrity"), "{why:?}");
                assert_eq!(output(rt), Data::U64(3));
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("step", "main", "reset").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(initial));
        });
    }
}

#[test]
fn a_proven_result_can_fill_the_next_parameter() {
    cpu(result_to_argument)
}
pub fn result_to_argument(ex: &GraphNumericBackend, opt: Optimizations) {
    let index = "index(x<[f64]:1,*n>, i<u64>) => <u64:1..=n> := i.";
    for expr in [
        "get(row, index(row, i))",
        "j := index(i: i, x: row)\n  get(row, j)",
        "j := index(row, i)\n  k := j\n  get(row, k)",
    ] {
        let source = format!(
            "{GET}\n{index}\npick(row<[f64]:1,*m>, i<u64>) => <f64> :=\n  {expr}.\npick([10 20 30],2u64)"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(20.)))
        });
    }
    // The call checked the new value against the row. The returned
    // index depends on that width, independently of later input changes.
    let src = format!(
        r#"{GET}
{index}
~xs<[f64]:1,*> := [10 20 30]
~v<u64> := 2
~out<f64> := 0
~> tick {{
  j := index(xs,v)
  v += 1u64
  out = get(xs,j)
}}
out"#
    );
    on_routes(ex, opt, &src, |rt| {
        for n in [20., 30.] {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(n)));
        }
    });
    rejects(
        opt,
        &src.replace("v += 1u64", "xs = [10]"),
        "argument 2 of get",
    );
    let wrong = format!(
        "{GET}
{index}
bad(a<[f64]:1,*m>, b<[f64]:1,*k>, i<u64>) => <f64> := get(a, index(b,i)).\n0"
    );
    rejects(opt, &wrong, "argument 2 of get");
}

#[test]
fn a_width_alias_preserves_the_exact_axis_version() {
    cpu(width_alias)
}
pub fn width_alias(ex: &GraphNumericBackend, opt: Optimizations) {
    for width in ["row_length", "sequence/length(row)"] {
        let source = format!(
            "+> sequence\n{GET}\npick(row<[f64]:1,*m>, i<u64>) => <f64> :=\n  w := {width}\n  j<u64:1..=w> := i\n  get(row,j).\npick([20 30 40],2u64)"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(30.)))
        });
    }
    let wrong = format!(
        "+> sequence\n{GET}\nbad(a<[f64]:1,*m>, b<[f64]:1,*k>, i<u64>) => <f64> :=\n  w := b_length\n  j<u64:1..=w> := i\n  get(a,j).\n0"
    );
    rejects(opt, &wrong, "argument 2 of get");
}

#[test]
fn selected_index_guards_depend_on_the_tested_axis() {
    cpu(selected_guard)
}
pub fn selected_guard(ex: &GraphNumericBackend, opt: Optimizations) {
    for guard in ["i <= row_length", "row_length >= i", "i < row_length"] {
        let src = format!(
            "+> sequence\n{GET}\npick(row<[f64]:1,*m>, i<u64:1..=10>) => <f64>\n  ├ (*, *) if {guard} => get(row,i)\n  └ (*, *) => 0.\n~i<u64:1..=10> := 2\n~> tick {{ i += 1u64 }}\nout := pick([10 20 30],i)\nout"
        );
        super::size_identity::assert_width_checks(opt, &src, 0);
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(20.)));
            rt.step_active_program().unwrap();
            let expected = if guard == "i < row_length" { 0. } else { 30. };
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(expected)));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(0.)));
        });
    }
    // Keep the index and select again after the row shrinks. The arm
    // establishes the bound for the current row only.
    let shrink = format!(
        r#"+> sequence
{GET}
pick(row<[f64]:1,*m>, i<u64:1..=10>) => <f64>
  ├ (*, *) if i <= row_length => get(row,i)
  └ (*, *) => 0.
~xs<[f64]:1,*> := [1 2 3 4 5 6 7 8 9 10]
~i<u64:1..=10> := 8
~> tick {{ xs = [1 2 3 4 5] }}
out := pick(xs,i)
out"#
    );
    super::size_identity::assert_width_checks(opt, &shrink, 0);
    on_routes(ex, opt, &shrink, |rt| {
        assert_eq!(output(rt), Data::F64(F64Bits::from_f64(8.)));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), Data::F64(F64Bits::from_f64(0.)));
    });
    for (guard, yes, no) in [
        ("i <= b_length", "get(a,i)", "0"),
        ("i >= a_length", "get(a,i)", "0"),
        ("i <= a_length", "0", "get(a,i)"),
    ] {
        let src = format!(
            "+> sequence\n{GET}\nbad(a<[f64]:1,*m>, b<[f64]:1,*k>, i<u64:1..=10>) => <f64>\n  ├ (*, *, *) if {guard} => {yes}\n  └ (*, *, *) => {no}.\n0"
        );
        rejects(opt, &src, "argument 2 of get");
    }
}

#[test]
fn indexing_a_changing_row_observes_the_checked_width() {
    cpu(live_width)
}
pub fn live_width(ex: &GraphNumericBackend, opt: Optimizations) {
    let change = r#"up(n<u64>) => <u64> := n + 1u64.
down(n<u64>) => <u64> := n - 1u64.
<+ up
<+ down
~step<u64 => u64> := up
~v<u64> := 2
~xs<[f64]:1,*> := [10 20 30]"#;
    for read in [
        "w := xs_length\nj<u64:1..=w> := v\nout := get(xs,j)",
        "out := get(xs,index(xs,v))",
    ] {
        let source = format!(
            "+> sequence\n{GET}\nindex(x<[f64]:1,*n>, i<u64>) => <u64:1..=n> := i.\n{change}\n~> tick {{ v = step(v) }}\n{read}\nout"
        );
        super::size_identity::assert_width_checks(opt, &source, 1);
        on_routes(ex, opt, &source, |rt| {
            let check = |rt: &mech_runtime::MechRuntime, n| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(n)))
            };
            check(rt, 20.);
            rt.step_active_program().unwrap();
            for _ in 0..2 {
                let fail = rt.step_active_program().unwrap_err();
                assert!(format!("{fail:?}").contains("LexicalIntegrity"), "{fail:?}");
                check(rt, 30.);
            }
            rt.select_callback("step", "main", "down").unwrap();
            rt.step_active_program().unwrap();
            check(rt, 20.);
        });
    }
    let stale = format!(
        "+> sequence\n{GET}\n{change}\n~> tick {{\n  w := xs_length\n  j<u64:1..=w> := v\n  xs = [10]\n  get(xs, j)\n}}\nv"
    );
    rejects(opt, &stale, "argument 2 of get");
}

#[test]
fn a_retained_refinement_can_supply_a_checked_parameter() {
    cpu(retained_argument)
}
pub fn retained_argument(ex: &GraphNumericBackend, opt: Optimizations) {
    for body in [
        "out = take(limit,i)",
        "i = 2u64\n  out = take(limit,i)",
        "limit -= 1u64\n  out = take(limit,i)",
    ] {
        let source = format!(
            "{TAKE}\n~limit<u64> := 3\n~i<u64:1..=limit> := 2\n~out<u64> := 0\n~> tick {{\n  {body}\n}}\nout"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::U64(0));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(2));
        });
    }
}

#[test]
fn a_changed_input_requires_the_retained_check_before_calling() {
    cpu(updated_argument)
}
pub fn updated_argument(ex: &GraphNumericBackend, opt: Optimizations) {
    for restore in ["", "\n  limit = 3u64"] {
        let src = format!(
            r#"{TAKE}
shrink(x<u64>) => <u64> := x - 1u64.
hold(x<u64>) => <u64> := x.
<+ shrink
<+ hold
~step<u64 => u64> := shrink
~limit<u64> := 2
~i<u64:1..=limit> := 2
~out<u64> := 0
~> tick {{
  limit = step(limit)
  out = take(limit,i){restore}
}}
out"#
        );
        on_routes(ex, opt, &src, |rt| {
            for _ in 0..2 {
                let why = rt.step_active_program().unwrap_err();
                assert!(format!("{why:?}").contains("LexicalIntegrity"), "{why:?}");
                assert_eq!(output(rt), Data::U64(0));
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("step", "main", "hold").unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(2));
        });
    }
}
