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
    fn lengths(rt: &mut mech_runtime::MechRuntime) {
        assert_row(rt, &[1.25, 2.5]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[1.25, 2.75]);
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
