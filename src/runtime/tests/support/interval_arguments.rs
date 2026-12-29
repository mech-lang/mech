//! An interval names a witness in the declaring scope. Callers can use
//! different names, widths and argument order at each specialization.
use super::*;

const GET: &str = "get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].";
const TAKE: &str = "take(width<u64>, i<u64:1..=width>) => <u64> := i.";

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
