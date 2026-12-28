//! Production module composition. Expected bits and shapes are independent of the compiler.
use super::*;
use mech_core::ValueDataDraft as Data;

const MATRIX: &str = r#"a<[m_f64]:1,2> := [1 2]
~b<[cm_f64]:1,2> := [25 50]
out<[m_f64]:1,2> := a + b
~> tick { b[2] = 75<cm> }
out"#;

const CALLBACK: &str = r#"add-lengths(x<m_f64>, y<cm_f64>) => <m_f64> := x + y.
invoke(f<(m_f64, cm_f64) => m_f64>, x<m_f64>, y<cm_f64>) => <m_f64> := f(x, y).

a<[m_f64]:1,2> := [1 2]
~b<[cm_f64]:1,2> := [25 50]
out<[m_f64]:1,2> := [invoke(add-lengths, a[j], b[j]) | j <- 1..=a_length]
~> tick { b[2] = 75<cm> }
out"#;

const COMPOSE: &str = r#"map(f<*A => *B>, x<[A]:1,*n>) => <[B]:1,n> := [f(v) | v <- x].
shift(x<m_f64>) => <m_f64> := x + 25<cm_f64>.

~packet<{lengths<[m_f64]:1,2>}> := {lengths: [1<m_f64> 2<m_f64>]}
~> tick {
  packet = {lengths: map(shift, packet.lengths)}
}
packet.lengths"#;

const ROLLBACK: &str = r#"half(x<m_u32>) => <m_u32> := x / 2u32.

~distances<[m_u32]:1,2> := [12 10]
~> tick {
  distances = [half(d) | d <- distances]
}
distances"#;

const DIMENSION_ERROR: &str = r#"a<[m_f64]:1,2> := [1 2]
~b<[s_f64]:1,2> := [25 50]
out<[m_f64]:1,2> := a + b
~> tick { b[2] = 75<s> }
out"#;

const ORDINARY: &str = r#"~counter<u64> := 9007199254740992u64
~> tick { counter += 1 }
counter"#;

const NEIGHBOR: &str = r#"distance<m> := 1
~counter<u64> := 9007199254740992u64
~> tick { counter += 1 }
counter"#;

const ROUNDING: &str = r#"a<m_f64> := 0.5
b<ft_f64> := 1
direct<cm_f64> := a + b
middle<m_f64> := a + b
via<cm_f64> := middle
[direct via]"#;

pub fn check(ex: &GraphNumericBackend, opt: Optimizations) {
    opaque_scan(ex, opt);
    checked_scatter(ex, opt);
    static_axes(ex, opt);
    // Projection and explicit call share the same selected operation, even
    // when the input is local to an independently checked specialization.
    for len in ["row_length", "sequence/length(row)"] {
        let source = format!(
            "+> sequence\nsize(row<[m]:1,*n>) => <u64> := {len}.\nx<[m]:1,3> := [1 2 3]\nsize(x)"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::U64(3));
        });
    }
    fn lengths(rt: &mut mech_runtime::MechRuntime) {
        assert_row(rt, &[1.25, 2.5]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[1.25, 2.75]);
    }
    rejects(
        opt,
        "a<[m]:1,2> := [1 2]\na[[1<f64> 2<f64>]]",
        "gather requires integer selectors",
    );
    for (update, expected) in [
        ("a = a + b", [1.25, 2.5]),
        ("a += b", [1.25, 2.5]),
        ("a[[1 2]] += b", [1.25, 2.5]),
        ("a[[1 1]] += b", [1.75, 2.]),
        ("a[[2u64 2u64]] -= b", [1., 1.25]),
    ] {
        let source = format!(
            "~a<[m_f64]:1,2> := [1 2]\nb<[cm_f64]:1,2> := [25 50]\n~> tick {{ {update} }}\na"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_row(rt, &[1., 2.]);
            rt.step_active_program().unwrap();
            assert_row(rt, &expected);
        });
    }
    for source in [MATRIX, CALLBACK] {
        on_routes(ex, opt, source, lengths);
    }
    let sum = "sum(x<[m_f64]:1,2>, y<[cm_f64]:1,2>) => <[m_f64]:1,2> := x + y.";
    let client = MATRIX.replace("a + b", "sum(a, b)");
    on_routes(ex, opt, &format!("{sum}\n{client}"), lengths);
    on_modules(
        ex,
        opt,
        &format!("+> rows/{{sum}}\n{client}"),
        Default::default(),
        &[("rows", &format!("{sum}\n<+ sum"))],
        lengths,
    );
    let (functions, client) = CALLBACK.split_once("\n\n").unwrap();
    on_modules(
        ex,
        opt,
        &format!("+> rows/{{add-lengths,invoke}}\n{client}"),
        Default::default(),
        &[("rows", &format!("{functions}\n<+ add-lengths\n<+ invoke"))],
        lengths,
    );
    on_routes(ex, opt, COMPOSE, |rt| {
        assert_row(rt, &[1., 2.]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[1.25, 2.25]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[1.5, 2.5]);
    });
    on_routes(ex, opt, ROLLBACK, |rt| {
        let row = |a, b| Data::Matrix(vec![Data::U32(a), Data::U32(b)].into());
        assert_eq!(output(rt), row(12, 10));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), row(6, 5));
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(output(rt), row(6, 5));
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
    });
    for source in [DIMENSION_ERROR, &CALLBACK.replace("cm", "s")] {
        rejects(opt, source, "arithmetic requires matching dimensions");
    }
    fn increment(rt: &mut mech_runtime::MechRuntime) {
        assert_eq!(output(rt), Data::U64(9_007_199_254_740_992));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), Data::U64(9_007_199_254_740_993));
    }
    for source in [ORDINARY, NEIGHBOR] {
        on_routes(ex, opt, source, increment);
    }
    on_modules(
        ex,
        opt,
        &format!("+> bridge/{{identity}}\n{ORDINARY}"),
        Default::default(),
        &[
            (
                "bridge",
                "+> lengths/{<distance>}\nidentity(x<distance>) => <distance> := x.\n<+ identity",
            ),
            ("lengths", "<distance> := <m>\n<+ <distance>"),
        ],
        increment,
    );
    let expected = [80.48, 80.47999999999999];
    on_routes(ex, opt, ROUNDING, |rt| assert_row(rt, &expected));
    let live = ROUNDING.replace("b<ft_f64> := 1", "~b<ft_f64> := 0\n~> tick { b = 1<ft> }");
    on_routes(ex, opt, &live, |rt| {
        assert_row(rt, &[50., 50.]);
        rt.step_active_program().unwrap();
        assert_row(rt, &expected);
    });
    let local = r#"+> sequence
xs<[m_f64]:1,3> := [1 2 3]
~q<[bool]:1,3> := [true true true]
~out<[m_f64]:1,3> := [1 2 3]
~> tick {
  q[2] = false
  out = [xs[j] | j <- 1..=xs_length, q[j]]
}
out"#;
    on_routes(ex, opt, local, |rt| {
        assert_row(rt, &[1., 2., 3.]);
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(
                format!("{error:?}").contains("LexicalIntegrity"),
                "{error:?}"
            );
            assert_row(rt, &[1., 2., 3.]);
        }
    });
}

fn opaque_scan(ex: &GraphNumericBackend, opt: Optimizations) {
    let scans = r#"<reading> := <mm_u16:0..=30000>
<row> := <[reading]:1,1080>
<scan!> ::= <row>

pack(x<row>) => <scan> := scan(x).
first(s<scan>) => <reading> := s[1].
pass(s<scan!>) => <scan> := s.

<+ <scan>
<+ pack
<+ first
<+ pass"#;
    let row = format!("2 {}", vec!["30000"; 1079].join(" "));
    let source = format!(
        "+> scans/{{<scan>,pack,first,pass}}\nxs<[mm_u16:0..=30000]:1,1080> := [{row}]\na<scan> := pack(xs)\ndistance := first(a)\nb := pass(a)\nagain := first(b)\nagain"
    );
    // Observe each read as the public result in its own artifact. This
    // catches a stale or omitted read before the transfer even if the
    // successor happens to have the right payload. The row is copyable.
    let client = source.strip_suffix("\nagain").unwrap();
    for last in [
        "distance",
        "again",
        "another := pack(xs)\nc := pass(another)\nfirst(c)",
    ] {
        on_modules(
            ex,
            opt,
            &format!("{client}\n{last}"),
            Default::default(),
            &[("scans", scans)],
            |rt| assert_eq!(output(rt), Data::U16(2), "{last}"),
        );
    }

    for (invalid, reason) in [
        (format!("{source}\nbad := first(a)"), "stale owner a"),
        (format!("{source}\nbad := b[1]"), "cannot inspect opaque"),
        (
            format!("{source}\nbad := scan(xs)"),
            "inaccessible constructor scan",
        ),
        (format!("{source}\nbad := first(xs)"), "private constructor"),
        (
            source.replace("1,1080", "1,1079").replacen("[2 ", "[", 1),
            "shape mismatch",
        ),
        (source.replacen("[2 ", "[30001 ", 1), "outside interval"),
    ] {
        reject_module(opt, &invalid, &[("scans", scans)], reason);
    }
}

// §3.4.1. Every occurrence keeps its own witnesses, including two
// different instantiations in the same checked document.
fn static_axes(ex: &GraphNumericBackend, opt: Optimizations) {
    let signature = "take(x<[m]:1,2 * *n + 1>) => <[m]:1,n> := [x[1] x[2]].";
    let source = format!("{signature}\nx<[m]:1,5> := [7 8 9 10 11]\nanswer := take(x)\nanswer");
    on_routes(ex, opt, &source, |rt| assert_row(rt, &[7., 8.]));
    rejects(
        opt,
        &source.replace("1,5> := [7 8 9 10 11]", "1,4> := [7 8 9 10]"),
        "no integral size witness",
    );
    // Two independent unresolved variables cannot be inferred from one
    // product. A direct static witness makes inversion well determined.
    for (formal, actual) in [
        ("x<[m]:1,*n * *k>, y<[m]:1,k>", "a, b"),
        ("y<[m]:1,k>, x<[m]:1,*n * *k>", "b, a"),
    ] {
        let src = format!(
            "shape({formal}) => <[m]:1,n> := [x[1] x[2]].\na<[m]:1,6> := [1 2 3 4 5 6]\nb<[m]:1,3> := [4 5 6]\nout := shape({actual})\nout"
        );
        on_routes(ex, opt, &src, |rt| assert_row(rt, &[1., 2.]));
    }
    // No direct k here. The first equation only becomes affine after
    // solving the second one, so this exercises the fixed point.
    let cascade = r#"cascade(x<[m]:1,*n * *k>, y<[m]:1,k + 1>) => <[m]:1,n> := [x[1] x[2]].
a<[m]:1,6> := [1 2 3 4 5 6]
b<[m]:1,4> := [4 5 6 7]
out := cascade(a,b)
out"#;
    on_routes(ex, opt, cascade, |rt| assert_row(rt, &[1., 2.]));
    let distinct = r#"first(x<[m]:1,2 * *n + 1>) => <m> := x[1].
a<[m]:1,3> := [7 8 9]
b<[m]:1,5> := [4 5 6 7 8]
[first(a) first(b)]"#;
    on_routes(ex, opt, distinct, |rt| assert_row(rt, &[7., 4.]));
    // Identical element counts do not witness equal axes.
    rejects(
        opt,
        r#"pair(x<[m]:*n,*k>, y<[m]:n,k>) => <m> := x[1] + y[1].
a<[m]:2,3> := [1 2 3; 4 5 6]
b<[m]:3,2> := [4 5; 6 7; 8 9]
pair(a,b)"#,
        "shape mismatch",
    );
    for axis in ["*n * *k", "min(*n, 4)"] {
        rejects(
            opt,
            &format!("measure(x<[m]:1,{axis}>) => <m> := x[1].\na<[m]:1,3> := [1 2 3]\nmeasure(a)"),
            "missing a direct size witness",
        );
    }
}

fn checked_scatter(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::F32Bits;
    let row = |a, b| Data::Matrix(Box::new([a, b].map(|n| Data::F32(F32Bits::from_f32(n)))));
    // Half an ulp is lost at EACH store. Combining the increments before
    // narrowing advances the lane by one ulp. A f32 RHS cast is also wrong.
    for (initial, rhs, expected) in [
        (16777216.0, "100 100", 16777216.0),
        (-16777216.0, "1677721700 100", 2.0),
    ] {
        let source = format!(
            "~a<[m_f32]:1,2> := [{initial} 2]\nb<[cm_f64]:1,2> := [{rhs}]\n~> tick {{ a[[1 1]] += b }}\na"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), row(initial, 2.));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), row(expected, 2.));
        });
    }
    // The unannotated-unit control follows ordinary selected assignment.
    // An unrelated declaration must preserve the same operator and stores.
    for prefix in ["", "d<m> := 1\n"] {
        let source = format!(
            "{prefix}~a<[f32]:1,2> := [-16777216 2]\nb<[f64]:1,2> := [16777217 1]\n~> tick {{ a[[1 1]] += b }}\na"
        );
        on_routes(ex, opt, &source, |rt| {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), row(2., 2.));
        });
    }
    // Resolve both captured row edges once per turn. A later change to
    // the selector affects only the next turn.
    let live = "~a<[m_f32]:1,2> := [1 2]\n~idx<[u64]:1,2> := [1 1]\nb<[cm_f64]:1,2> := [25 50]\n~> tick { a[idx] += b\n  idx[2] = 2u64 }\na";
    on_routes(ex, opt, live, |rt| {
        for expected in [row(1.75, 2.), row(2., 2.5)] {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), expected);
        }
    });
    let division = "~a<[m_u32]:1,2> := [20 2]\nb<[u32]:1,2> := [2 2]\n~> tick { a[[1 1]] /= b }\na";
    on_routes(ex, opt, division, |rt| {
        rt.step_active_program().unwrap();
        let five = Data::Matrix(Box::new([Data::U32(5), Data::U32(2)]));
        assert_eq!(output(rt), five);
        for _ in 0..2 {
            let err = rt.step_active_program().err().expect("fractional lane");
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            assert_eq!(output(rt), five);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
    });
    // A compensating second occurrence cannot hide a failed first store.
    let bad =
        "~a<[m_f32]:1,2> := [1 2]\nb<[m_f64]:1,2> := [1e39 -1e39]\n~> tick { a[[1 1]] += b }\na";
    on_routes(ex, opt, bad, |rt| {
        for _ in 0..2 {
            let err = rt
                .step_active_program()
                .err()
                .expect("overflow at first store");
            assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
            assert_eq!(output(rt), row(1., 2.));
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
    });
}
