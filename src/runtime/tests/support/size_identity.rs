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
    cpu(check_fixed_strips);
}

pub fn check_fixed_strips(ex: &GraphNumericBackend, opt: Optimizations) {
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
}

#[test]
fn opaque_live_widths() {
    cpu(check_opaque_order);
}

pub fn check_opaque_order(ex: &GraphNumericBackend, opt: Optimizations) {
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
    cpu(check_opaque_receiver);
}

pub fn check_opaque_receiver(ex: &GraphNumericBackend, opt: Optimizations) {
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
}

#[test]
fn each_call_substitutes_its_kind_unit_and_size_together() {
    cpu(check_substitutions)
}

pub fn check_substitutions(ex: &GraphNumericBackend, opt: Optimizations) {
    let producer = r#"sample(keys<[*T]:1,*n>, lengths<[quantity(*L<unit(length)>, f64)]:1,n>) => <(T, quantity(L, f64))> := (keys[1], lengths[1]).
<+ sample"#;
    let client = r#"+> measures/{sample}
ids<[u8]:1,2> := [7 8]
labels<[u32]:1,3> := [99 100 101]
a<[ft]:1,2> := [100 200]
b<[m]:1,3> := [25 35 45]
first := sample(ids,a)
second := sample(labels,b)
d<m> := first.2
e<cm> := second.2
out := (first.1, d, second.1, e)
out"#;
    let modules = [("measures", producer)];
    on_modules(ex, opt, client, Default::default(), &modules, |rt| {
        assert_eq!(
            output(rt),
            Data::Tuple(Box::new([
                Data::U8(7),
                bits(30.48),
                Data::U32(99),
                bits(2500.)
            ]))
        );
    });
    reject_module(
        opt,
        &client.replace("sample(ids,a)", "sample(ids,b)"),
        &modules,
        "shape mismatch",
    );
    reject_module(
        opt,
        &client.replace("a<[ft]", "a<[s]"),
        &modules,
        "wrong dimension for unit parameter",
    );
}

const DOT: &str = "dot(a<[f64]:1,*n>, b<[f64]:1,n>) => <f64> := stats/sum(a * b).";

const CHOICE: &str = r#"keep-width(n<u64>) => <u64> := 1u64.
change-width(n<u64>) => <u64> := 0u64.
<+ keep-width
<+ change-width
~choose<u64 => u64> := change-width"#;

fn expect_recovery(rt: &mut mech_runtime::MechRuntime, value: f64) {
    assert_eq!(output(rt), bits(value));
    for _ in 0..2 {
        let error = rt
            .step_active_program()
            .expect_err("selected widths must match");
        assert!(
            format!("{error:?}").contains("LexicalIntegrity"),
            "{error:?}"
        );
        assert_eq!(output(rt), bits(value));
        assert_eq!(rt.resident_staged_effect_count(), Some(0));
    }
    rt.select_callback("choose", "main", "keep-width").unwrap();
    rt.step_active_program().unwrap();
    assert_eq!(output(rt), bits(value));
}

#[test]
fn one_version_of_a_filtered_row() {
    cpu(check_same_version);
}

pub fn check_same_version(ex: &GraphNumericBackend, opt: Optimizations) {
    for (binding, second) in [("", "a"), ("alias := a\n", "alias")] {
        let source = format!(
            "+> stats\n{KEEP}\n{DOT}\n{MASK}\na := keep([1 2 3],q)\n{binding}dot(a,{second})"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(14.));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), bits(10.));
        });
    }
}

#[test]
fn independent_version_of_a_filtered_row() {
    cpu(check_independent)
}

pub fn check_independent(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        r#"+> stats
{KEEP}
{DOT}
{CHOICE}
~p<[bool]:1,3> := [true true true]
~q<[bool]:1,3> := [true true true]
~> tick {{ q[2] = choose(0u64) == 1u64 }}
a := keep([1 2 3],q)
b := keep([1 2 3],p)
dot(a,b)"#
    );
    on_routes(ex, opt, &source, |rt| expect_recovery(rt, 14.));
}

#[test]
fn fixed_consumer_rechecks_width() {
    cpu(check_fixed_consumer)
}

pub fn check_fixed_consumer(ex: &GraphNumericBackend, opt: Optimizations) {
    for edit in ["q[1] = valid\n  q[3] = valid", "q[2] = valid == false"] {
        let source = format!(
            r#"{KEEP}
two(x<[f64]:1,2>) => <f64> := x[1] + x[2].
{CHOICE}
~q<[bool]:1,3> := [true false true]
~> tick {{
  valid := choose(0u64) == 1u64
  {edit}
}}
a := keep([1 2 3],q)
two(a)"#
        );
        on_routes(ex, opt, &source, |rt| expect_recovery(rt, 4.));
    }
}

#[test]
fn unselected_width_mismatch_is_not_evaluated() {
    cpu(check_selected_call)
}

pub fn check_selected_call(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!(
        r#"+> stats
{KEEP}
{DOT}
{CHOICE}
maybe(enabled<bool>,u<[f64]:1,*m>,v<[f64]:1,*n>) => <f64>
  ├ (*, *, *) if enabled => dot(u,v)
  └ (*, *, *) => 99.
~flag<bool> := false
~p<[bool]:1,3> := [true true true]
~q<[bool]:1,3> := [true false true]
~> tick {{ flag = choose(0u64) == 0u64 }}
a := keep([1 2 3],q)
b := keep([1 2 3],p)
maybe(flag,a,b)"#
    );
    on_routes(ex, opt, &source, |rt| expect_recovery(rt, 99.));
}

// These programs have no user invariants. Each local assertion in the
// difference between the two graphs must come from a width obligation.
#[test]
fn known_indices_need_no_separate_width_assertion() {
    cpu(|ex, opt| {
        for (args, initial, next) in [("xs, 1u64", 1., 4.), ("i: 3u64, x: xs", 3., 6.)] {
            let source = format!(
                "get(x<[f64]:1,*n>, i<u64:1..=n>) => <f64> := x[i].\n~xs<[f64]:1,3> := [1 2 3]\n~> tick {{ xs = [4 5 6] }}\nout := get({args})\nout"
            );
            assert_width_checks(opt, &source, 0);
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), bits(initial));
                rt.step_active_program().unwrap();
                assert_eq!(output(rt), bits(next));
            });
        }
    })
}

pub(super) fn assert_width_checks(opt: Optimizations, source: &str, expected: usize) {
    use mech_engine::{ControlOperationBody, ExecutableNodeBody, MatchDeclaration};
    fn guards(control: &MatchDeclaration) -> usize {
        control
            .arms
            .iter()
            .flat_map(|a| a.guard.iter().chain([&a.body]))
            .flat_map(|b| b.operations.iter())
            .map(|op| match &op.body {
                ControlOperationBody::Assert => 1,
                ControlOperationBody::Match(nested) => guards(nested),
                _ => 0,
            })
            .sum()
    }
    let product = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(source)
        .unwrap();
    let original = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(original).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    for graph in [original, &decoded] {
        let count: usize = graph
            .nodes()
            .iter()
            .map(|node| match &node.body {
                ExecutableNodeBody::Match(block) | ExecutableNodeBody::Activation(block) => {
                    guards(block)
                }
                _ => 0,
            })
            .sum();
        assert_eq!(count, expected, "{source}");
    }
}

#[test]
fn only_distinct_axes_need_a_width_check() {
    cpu(|_, opt| {
        let head = format!(
            "+> stats\n{KEEP}\n{DOT}\n{MASK}\n~p<[bool]:1,3> := [true true true]\na := keep([1 2 3],q)\nb := keep([1 2 3],p)"
        );
        for (body, count) in [
            ("dot(a,b)", 1),
            ("dot(a,a)", 0),
            ("alias := a\ndot(alias,a)", 0),
        ] {
            assert_width_checks(opt, &format!("{head}\n{body}"), count);
        }
    })
}

#[test]
fn size_witness_intervals_must_overlap() {
    cpu(check_size_intervals);
}

pub fn check_size_intervals(ex: &GraphNumericBackend, opt: Optimizations) {
    for (term, interval, expected) in [
        ("n + 1", "3..=5", "outside 4..=6"),
        ("2 * n", "2..=5", "outside 4..=10"),
        ("min(n, 2)", "1..=4", "outside 1..=2"),
        ("max(4, n)", "1..=5", "outside 4..=5"),
    ] {
        let initial = interval.split('.').next().unwrap();
        let source = format!(
            "take(n<u64>, xs<[f64]:1,{term}>) => <f64> := xs[1].\n~n<u64:{interval}> := {initial}\n~> tick {{ n = {initial}u64 }}\nout := take(n, [1 2 3])\nout"
        );
        rejects(opt, &source, expected);
    }
    for (params, args) in [
        ("n<u64>, xs<[f64]:1,n>", "n, [1 2 3]"),
        ("xs<[f64]:1,n>, n<u64>", "[1 2 3], n"),
    ] {
        let source = format!(
            r#"take({params}) => <f64> := xs[1].
~n<u64:1..=3> := 3
~> tick {{ n = 2u64 }}
out := take({args})
out"#
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), bits(1.));
            for _ in 0..2 {
                let e = rt.step_active_program().expect_err("the witness changed");
                assert!(format!("{e:?}").contains("LexicalIntegrity"), "{e:?}");
                assert_eq!(output(rt), bits(1.));
            }
        });
        for interval in ["1..=2", "4..=8"] {
            let initial = interval.split('.').next().unwrap();
            let impossible = source
                .replace("1..=3> := 3", &format!("{interval}> := {initial}"))
                .replace("n = 2u64", &format!("n = {initial}u64"));
            rejects(opt, &impossible, "shape mismatch");
        }
    }
}

#[test]
fn size_identifiers_and_arithmetic_have_separate_scopes() {
    cpu(|ex, opt| {
        let good = r#"n<u64> := 1
n+1<u64> := 3
a<[m]:1,n+1> := [4 5 6]
b<[m]:1,n + 1> := [7 8]
out := a[3] + b[2]
out"#;
        on_routes(ex, opt, good, |rt| assert_eq!(output(rt), bits(14.)));
        rejects(opt, &good.replace("1,n+1>", "1,n + 1>"), "shape mismatch");
        for (params, why) in [
            ("x<[m]:1,*n>, y<[m]:1,*n>", "duplicate size binder 'n'"),
            ("x<[m]:1,n>", "missing or wrong-role size 'n'"),
            ("n<string>, x<[m]:1,n>", "missing or wrong-role size 'n'"),
            ("n<u64>, x<[m]:1,*n>", "duplicate size binder 'n'"),
        ] {
            rejects(
                opt,
                &format!("probe({params}) => <m> := x[1].\nresult<m> := 0"),
                why,
            );
        }
    });
}
