//! Matrix locals and calls must preserve the operands, result and destination
//! separately, including when the same generic body is specialized twice.
use super::*;
use mech_core::{ValueDataDraft as Data, snapshot::F32Bits};

const DIFFERENCE: &str = "difference(a<[m]:1,2>, b<[m]:1,2>) => <[m]:1,2> := a - b.";

pub(super) fn check(executor: &GraphNumericBackend, options: Optimizations) {
    // An unconstrained receiver must retain the producer's actual axes.
    for kind in ["[m]", "[m]:1,*"] {
        let source = format!("a<{kind}> := [1 2]\na");
        on_routes(executor, options, &source, |rt| assert_row(rt, &[1., 2.]));
    }
    let column = "t := | d<m> | 4 | 6 |\nrow := t.d\nout := row";
    on_routes(executor, options, column, |rt| assert_row(rt, &[4., 6.]));
    let unranked = "+> math\nd<m> := 1\nnarrow(x<[f64]>) => (out<[f64]:1,3>) :=\n  out := x.";
    for (shape, values) in [("1,2", "[4 9]"), ("3,1", "[4; 9; 16]")] {
        let bad = format!("{unranked}\na<[f64]:{shape}> := {values}\ny := narrow(math/sqrt(a))");
        rejects(options, &bad, "shape mismatch");
    }
    let good = format!("{unranked}\na<[f64]:1,3> := [4 9 16]\ny := narrow(math/sqrt(a))");
    on_routes(executor, options, &good, |rt| assert_row(rt, &[2., 3., 4.]));

    let rows = "a<[m]:1,2> := [4 6]\nb<[m]:1,2> := [1 2]";
    for (declarations, expression) in [
        ("", "a - b"),
        (DIFFERENCE, "difference(a, b)"),
        (
            "difference(a<[m]:1,*n>, b<[m]:1,n>) => <[m]:1,n> := a - b.",
            "difference(a, b)",
        ),
        (DIFFERENCE, "difference(difference(a, b), b) + b"),
        (
            "difference(a<[m]:1,2>, b<[m]:1,2>) => (out<[m]:1,2>) :=\n  local := a - b\n  out := local.",
            "difference(a, b)",
        ),
    ] {
        let source = format!("{declarations}\n{rows}\nout := {expression}");
        on_routes(executor, options, &source, |rt| assert_row(rt, &[3., 4.]));
    }

    let select = format!("{DIFFERENCE}\n{rows}\ny := difference(a,b)[1]");
    on_routes(executor, options, &select, |rt| {
        assert_eq!(
            output(rt),
            Data::F64(mech_core::snapshot::F64Bits::from_f64(3.))
        )
    });
    let asserted =
        "checked(x<m>) => (y<m>) :=\n  sanity! := x > 0\n  y := x.\nout := checked(2<m>)";
    on_routes(executor, options, asserted, |rt| {
        assert_eq!(
            output(rt),
            Data::F64(mech_core::snapshot::F64Bits::from_f64(2.))
        )
    });

    for (producer, expected) in [
        ("raw[order]", [3., 1.]),
        ("difference(raw[order], adjustment)", [2., 0.]),
    ] {
        let source = format!(
            "{DIFFERENCE}\nraw<[m]:2,2> := [1 2; 3 4]\norder<[u64]:1,2> := [2 1]\nadjustment<[m]:1,2> := [1 1]\nout := {producer}"
        );
        on_routes(executor, options, &source, |rt| assert_row(rt, &expected));
    }

    // A new invocation of keep owns its width. Reusing the name k in
    // a second invocation does not prove equality, even if b is unused.
    let shared = r#"+> sequence
keep(x<[f64]:1,3>, mask<[bool]:1,3>) => <[f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]].
first(a<[*T]:1,*n>, b<[T]:1,n>) => <[T]:1,n> := a.
~p<[bool]:1,3> := [true true true]
~q<[bool]:1,3> := [true true true]
~> tick { q[2] = false }
a := keep([1 2 3], p)
b := keep([1 2 3], q)
out := first(a,b)
out"#;
    on_routes(executor, options, shared, |rt| {
        assert_row(rt, &[1., 2., 3.]);
        for _ in 0..2 {
            let e = rt.step_active_program().expect_err("widths 3 and 2");
            assert!(format!("{e:?}").contains("Integrity"), "{e:?}");
            assert_row(rt, &[1., 2., 3.]);
        }
    });
    let gathered = r#"
inside(n<u64>) => <u64> := 2u64.
outside(n<u64>) => <u64> := 4u64.
<+ inside
<+ outside
~pick<u64 => u64> := inside
~x<[m]:1,3> := [5 7 8]
~left<[u64]:1,2> := [1 2]
right<[u64]:1,2> := [2 3]
~out<[m]:1,2> := [0 0]
"#;
    for body in [
        "dx := x[left] - x[right]",
        "xl := x[left]\n  dx := xl - x[right]",
        "xl<[m]:1,2> := x[left]\n  dx := xl - x[right]",
        "dx := difference(x[left], x[right])",
        "xl := x[left]\n  alias := xl\n  dx := difference(alias, x[right])",
    ] {
        let source = format!(
            "{DIFFERENCE}\n{gathered}~> tick {{\n  left[2] = pick(0u64)\n  {body}\n  out = dx\n}}\nout"
        );
        on_routes(executor, options, &source, |rt| {
            assert_row(rt, &[0., 0.]);
            executor.reset_stats();
            rt.step_active_program().unwrap();
            assert_row(rt, &[-2., -1.]);
            assert_eq!(executor.stats().calls[1], 1, "{body}");
            assert_float_dispatch(executor);
            rt.select_callback("pick", "main", "outside").unwrap();
            for _ in 0..2 {
                let error = rt.step_active_program().expect_err("invalid gather");
                assert!(
                    format!("{error:?}").contains("IndexOutOfRange { index: 4, upper_bound: 3 }"),
                    "{body}: {error:?}"
                );
                assert_row(rt, &[-2., -1.]);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("pick", "main", "inside").unwrap();
            rt.step_active_program().unwrap();
            assert_row(rt, &[-2., -1.]);
        });
    }

    // A call result must narrow only after subtraction. Capturing the first
    // specialization's width or lane kind breaks the other invocation.
    let generic = r#"
difference(a<[*T]:1,*n>, b<[T]:1,n>) => <[T]:1,n> := a - b.
u<[m_f64]:1,2> := [16777217 2]
v<[m_f64]:1,2> := [16777216 3]
p<[s_f32]:1,3> := [5 7 2]
q<[s_f32]:1,3> := [4 8 9]
"#;
    let narrow = "narrow<[m_f32]:1,2> := difference(u, v)";
    let times = "times<[s_f32]:1,3> := difference(p, q)";
    for (first, second, expected) in [
        (narrow, times, &[1., -1., -7.][..]),
        (times, narrow, &[1., -1.][..]),
    ] {
        let source = format!("{generic}{first}\n{second}");
        on_routes(executor, options, &source, |rt| {
            let bits = expected
                .iter()
                .map(|&v| Data::F32(F32Bits::from_f32(v)))
                .collect();
            assert_eq!(output(rt), Data::Matrix(bits), "{source}");
        });
    }

    for (kind, values, reason) in [
        ("[s]:1,2", "[1 2]", "incompatible dimensions"),
        ("[m]:1,3", "[1 2 3]", "shape mismatch"),
    ] {
        let source = format!(
            "{DIFFERENCE}\na<[m]:1,2> := [4 6]\nb<{kind}> := {values}\nout := difference(a, b)"
        );
        rejects(options, &source, reason);
    }
}
