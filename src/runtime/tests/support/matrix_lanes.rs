//! The producer determines each extent again on every turn.
use super::*;
use mech_core::snapshot::Complex64Bits;

fn matrix(xs: impl IntoIterator<Item = Data>) -> Data {
    Data::Matrix(xs.into_iter().collect())
}
fn flags(xs: &[bool]) -> Data {
    matrix(xs.iter().copied().map(Data::Bool))
}
fn check(rt: &mech_runtime::MechRuntime, axes: [u64; 2], expected: Data) {
    let view = rt.program_output_value().unwrap().unwrap();
    let value = view.value();
    let schemas = value.schemas().unwrap();
    let mech_core::SchemaBody::Matrix { dimensions, .. } =
        schemas.get(value.schema()).unwrap().body()
    else {
        panic!("expected matrix")
    };
    let actual: Vec<_> = dimensions
        .iter()
        .map(|d| value.shape().resolve_dimension(d).unwrap())
        .collect();
    assert_eq!(actual, axes);
    assert_eq!(output(rt), expected);
}

#[test]
fn coordinate_updates_recheck_the_view_before_publishing() {
    cpu(coordinates)
}
pub fn coordinates(ex: &GraphNumericBackend, opt: Optimizations) {
    let deps = [
        ("length", "scale(x<m>) => <m> := x.\n<+ scale"),
        ("lib", "+> length/scale\n<+ scale"),
    ];
    let body = r#"first(n<i64>) => <i64> := 1i64.
third(n<i64>) => <i64> := 3i64.
<+ first
<+ third
~pick<i64 => i64> := first
~a<[f64]:2,3> := [1 2 3; 4 5 6]
~> tick {
  a[2,2] += 1
  row := pick(0i64)
  a[[(1i64,-1i64) (row,-1i64)]] += [10 20]
}
a[[(1,3) (-1,2)]]"#;
    for prefix in ["", "d<m> := 1\n", "+> lib/scale\n"] {
        let source = format!("{prefix}{body}");
        on_modules(ex, opt, &source, Default::default(), &deps, |rt| {
            assert_row(rt, &[3., 5.]);
            rt.step_active_program().unwrap();
            assert_row(rt, &[33., 6.]);
            rt.select_callback("pick", "main", "third").unwrap();
            for _ in 0..2 {
                let error = rt.step_active_program().err().expect("third row");
                assert!(
                    format!("{error:?}").contains("IndexOutOfRange"),
                    "{error:?}"
                );
                assert_row(rt, &[33., 6.]);
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("pick", "main", "first").unwrap();
            rt.step_active_program().unwrap();
            assert_row(rt, &[63., 7.]);
        });
    }
}

#[test]
fn published_collections_check_the_actual_number_of_keys_and_rows() {
    cpu(collection_counts)
}

pub fn collection_counts(ex: &GraphNumericBackend, opt: Optimizations) {
    let declarations = [
        ("length", "scale(x<m>) => <m> := x.\n<+ scale"),
        ("lib", "+> length/scale\n<+ scale"),
    ];
    let keys = r#"~last<u64> := 2u64
~> tick { last = 1u64 }
unique<{u64}:2> := [1u64 last 1u64]
unique"#;
    let rows = r#"~limit<f64> := 2
~> tick { limit = 1 }
pairs := [(n, 2 * n) | n <- [1 2], n <= limit]
t<|x<f64> y<f64>|:2> := pairs
t.y"#;
    for prefix in ["", "d<m> := 1\n", "+> lib/scale\n"] {
        for (body, table) in [(keys, false), (rows, true)] {
            let source = format!("{prefix}{body}");
            on_modules(ex, opt, &source, Default::default(), &declarations, |rt| {
                if table {
                    assert_rectangle(rt, [2, 1], &[2., 4.]);
                } else {
                    assert_eq!(
                        output(rt),
                        Data::Set(vec![Data::U64(1), Data::U64(2)].into())
                    );
                }
                let before = output(rt);
                for _ in 0..2 {
                    rt.step_active_program()
                        .expect_err("only one distinct key or surviving row");
                    assert_eq!(output(rt), before);
                }
            });
        }
    }
}

#[test]
fn fixed_combination_axes_preserve_snapshot_inputs() {
    cpu(snapshot_pairs)
}
pub fn snapshot_pairs(ex: &GraphNumericBackend, opt: Optimizations) {
    for extra in ["", "d<m> := 1\n"] {
        let source = format!(
            "+> combinatorics\n{extra}samples := 1..=4\nvalues := [x | x <- samples]\ncombinatorics/n-choose-k(values, 2)"
        );
        on_routes(ex, opt, &source, |rt| {
            let pairs = &[1., 1., 1., 2., 2., 3., 2., 3., 4., 3., 4., 4.];
            assert_rectangle(rt, [2, 6], pairs);
            rt.step_active_program().unwrap();
            assert_rectangle(rt, [2, 6], pairs);
        });
    }
}

#[test]
fn filtered_integer_gathers_keep_live_column_lengths() {
    cpu(filtered_positions)
}
pub fn filtered_positions(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = r#"~limit<f64> := 3
~> tick { limit -= 1 }
samples := 1..=3
ids := [x | x <- samples, x <= limit]
values := [10 20 30]
values[ids]"#;
    on_routes(ex, opt, source, |rt| {
        for count in (0..=3).rev() {
            if count < 3 {
                rt.step_active_program().unwrap();
            }
            assert_rectangle(rt, [count as u64, 1], &[10., 20., 30.][..count]);
        }
    });
}

const PAIR: &str = r#"+> sequence
keep(x<[m_f64]:1,3>, mask<[bool]:1,3>) => <[m_f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]].
other(x<[cm_f64]:1,3>, mask<[bool]:1,3>) => <[cm_f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]].
~q<[bool]:1,3> := [true true true]
~> tick { q[2] = false }
a := keep([1<m> 2<m> 3<m>],q)
b := other([200<cm> 100<cm> 400<cm>],q)
out := a < b
out"#;

#[test]
fn independently_selected_rows_use_their_current_widths() {
    cpu(dynamic)
}
pub fn dynamic(ex: &GraphNumericBackend, opt: Optimizations) {
    for (mask, expected) in [
        ("true true true", &[true, false, true][..]),
        ("true false true", &[true, true][..]),
        ("false false false", &[][..]),
    ] {
        for compare in ["a < b", "b > a"] {
            let source = PAIR
                .replace("q[2] = false", &format!("q = [{mask}]"))
                .replace("a < b", compare);
            on_routes(ex, opt, &source, |rt| {
                check(rt, [1, 3], flags(&[true, false, true]));
                rt.step_active_program().unwrap();
                check(rt, [1, expected.len() as u64], flags(expected));
            });
        }
    }
    for (expr, start, end) in [
        ("a / b", [0.5, 2., 0.75], [0.5, 0.75]),
        ("a + b", [3., 3., 7.], [3., 7.]),
        ("b - a", [1., -1., 1.], [1., 1.]),
    ] {
        let source = PAIR.replace("a < b", expr);
        on_routes(ex, opt, &source, |rt| {
            assert_row(rt, &start);
            rt.step_active_program().unwrap();
            assert_row(rt, &end);
        });
    }
    let exact = PAIR.replace("_f64", "_u32").replace("a < b", "a / b");
    let q = |numerator, denominator| Data::Rational64 {
        numerator,
        denominator,
    };
    on_routes(ex, opt, &exact, |rt| {
        check(rt, [1, 3], matrix([q(1, 2), q(2, 1), q(3, 4)]));
        rt.step_active_program().unwrap();
        check(rt, [1, 2], matrix([q(1, 2), q(3, 4)]));
    });
}

#[test]
fn rectangular_units_follow_both_axes() {
    cpu(rectangles)
}
pub fn rectangles(ex: &GraphNumericBackend, opt: Optimizations) {
    let sum = r#"~a<[m]:*,*> := [1 2 3;4 5 6]
~b<[cm]:*,*> := [25 50 75;100 125 150]
~> tick {
 a = [4<m> 3<m>;2<m> 1<m>;0 5<m>]
 b = [25<cm> 50<cm>;75<cm> 100<cm>;125<cm> 150<cm>]
}
out := a + b
out"#;
    on_routes(ex, opt, sum, |rt| {
        assert_rectangle(rt, [2, 3], &[1.25, 2.5, 3.75, 5., 6.25, 7.5]);
        rt.step_active_program().unwrap();
        assert_rectangle(rt, [3, 2], &[4.25, 3.5, 2.75, 2., 1.25, 6.5]);
    });
    let exact = r#"~a<[m_u32]:*,*> := [1 2 3;4 5 6]
b<s_u32> := 2
~> tick { a = [4<m> 3<m>;2<m> 1<m>;0 5<m>] }
out := a / b
out"#;
    let cm = r#"~a<[m_u32]:*,*> := [1 2 3;4 5 6]
b<m_u32> := 2
~> tick { a = [4<m> 3<m>;2<m> 1<m>;0 5<m>] }
out<[cm_u64]:*,*> := a + b
out"#;
    let complex = r#"~a<[m_c64]:*,*> := [1 2 3;4 5 6]
b<m_c64> := 1i<m>
~> tick { a = [4<m> 3<m>;2<m> 1<m>;0 5<m>] }
out := a + b
out"#;
    let half = |x: i64| Data::Rational64 {
        numerator: if x % 2 == 0 { x / 2 } else { x },
        denominator: if x % 2 == 0 { 1 } else { 2 },
    };
    let distance = |x: i64| Data::U64((x as u64 + 2) * 100);
    let imag = |x: i64| {
        Data::Complex64(Complex64Bits::new(
            F64Bits::from_f64(x as f64),
            F64Bits::from_f64(1.),
        ))
    };
    for (src, cell) in [
        (exact, half as fn(i64) -> Data),
        (cm, distance),
        (complex, imag),
    ] {
        on_routes(ex, opt, src, |rt| {
            check(rt, [2, 3], matrix([1, 2, 3, 4, 5, 6].map(cell)));
            rt.step_active_program().unwrap();
            check(rt, [3, 2], matrix([4, 3, 2, 1, 0, 5].map(cell)));
        });
    }
}

#[test]
fn failure_precedes_publication_and_recovers() {
    cpu(rollback)
}
pub fn rollback(ex: &GraphNumericBackend, opt: Optimizations) {
    let src = r#"+> sequence
keep(x<[m_f64]:1,4>, mask<[bool]:1,4>) => <[m_f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]].
other(x<[cm_f64]:1,4>, mask<[bool]:1,4>) => <[cm_f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]].
same(n<u64>) => <u64> := 2u64.
different(n<u64>) => <u64> := 3u64.
<+ same
<+ different
~pick<u64 => u64> := same
~q<[bool]:1,4> := [true true true true]
~r<[bool]:1,4> := [true true true true]
~> tick {
  q[pick(0u64)] = false
  r[2] = false
}
a := keep([1<m> 2<m> 3<m> 4<m>],q)
b := other([200<cm> 100<cm> 400<cm> 100<cm>],r)
out := a < b
out"#;
    on_routes(ex, opt, src, |rt| {
        check(rt, [1, 4], flags(&[true, false, true, false]));
        rt.step_active_program().unwrap();
        let last = flags(&[true, true, false]);
        check(rt, [1, 3], last.clone());
        rt.select_callback("pick", "main", "different").unwrap();
        for _ in 0..2 {
            let failure = rt.step_active_program().expect_err("two versus three");
            assert!(
                format!("{failure:?}").contains("InvalidShape"),
                "{failure:?}"
            );
            check(rt, [1, 3], last.clone());
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("pick", "main", "same").unwrap();
        rt.step_active_program().unwrap();
        check(rt, [1, 3], last);
    });
}

#[test]
fn singleton_axes_do_not_claim_the_other_operands_width() {
    cpu(singletons)
}
pub fn singletons(ex: &GraphNumericBackend, opt: Optimizations) {
    let outer = r#"~a<[m_f64]:1,*> := [1 2 3]
~b<[cm_f64]:*,1> := [200;400]
~> tick {
 a = [3<m> 4<m>]
 b = [250<cm>; 450<cm>;350<cm>]
}
out := a < b
out"#;
    for src in [outer.to_owned(), outer.replace("a < b", "b > a")] {
        on_routes(ex, opt, &src, |rt| {
            check(rt, [2, 3], flags(&[true, false, false, true, true, true]));
            rt.step_active_program().unwrap();
            check(rt, [3, 2], flags(&[false, false, true, true, true, false]));
        });
    }
    let width = r#"+> sequence
keep(x<[m_f64]:1,3>, mask<[bool]:1,3>) => <[m_f64]:1,*k> :=
  [x[j] | j <- 1..=x_length, mask[j]].
~q<[bool]:1,3> := [true true true]
~> tick {q[2]=false}
x := keep([1<m> 2<m> 3<m>],q)
y<[cm]:1,1> := [199]
out := y > x
out"#;
    for src in [width.to_owned(), width.replace("y > x", "x < y")] {
        on_routes(ex, opt, &src, |rt| {
            check(rt, [1, 3], flags(&[true, false, false]));
            rt.step_active_program().unwrap();
            check(rt, [1, 2], flags(&[true, false]));
        });
    }
    let rounded = r#"~a<[m]:1,*> := [0.5 0.5]
b<[ft]:1,*> := [1]
~> tick {a = [0.5<m> 0.5<m> 0.5<m>]}
out<[cm]:1,*> := a + b
out"#;
    on_routes(ex, opt, rounded, |rt| {
        let cm = f64::from_bits(0x40541eb851eb851f);
        assert_row(rt, &[cm; 2]);
        rt.step_active_program().unwrap();
        assert_row(rt, &[cm; 3]);
    });
}
#[test]
fn exact_and_single_precision_components_are_checked() {
    cpu(components)
}
pub fn components(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::snapshot::{Complex32Bits, F32Bits};
    let exact = r#"~a<[m_cr64]:*,*> := [1 2 3;4 5 6]
b<m_cr64> := 1i<m>
~> tick { a = [4<m> 3<m>;2<m> 1<m>;0 5<m>] }
out := a + b
out"#;
    let single = r#"~a<[m_c32]:*,*> := [1 2 3;4 5 6]
b<m_c32> := 1i<m>
~> tick { a = [4<m> 3<m>;2<m> 1<m>;0 5<m>] }
out := a + b
out"#;
    let ratio = |numerator| Data::Rational64 {
        numerator,
        denominator: 1,
    };
    let complex = |x| Data::Tuple(vec![ratio(x), ratio(1)].into_boxed_slice());
    on_routes(ex, opt, exact, |rt| {
        check(rt, [2, 3], matrix([1, 2, 3, 4, 5, 6].map(complex)));
        rt.step_active_program().unwrap();
        check(rt, [3, 2], matrix([4, 3, 2, 1, 0, 5].map(complex)));
    });
    let c = |x| {
        Data::Complex32(Complex32Bits::new(
            F32Bits::from_f32(x),
            F32Bits::from_f32(1.),
        ))
    };
    on_routes(ex, opt, single, |rt| {
        check(rt, [2, 3], matrix([1., 2., 3., 4., 5., 6.].map(c)));
        rt.step_active_program().unwrap();
        check(rt, [3, 2], matrix([4., 3., 2., 1., 0., 5.].map(c)));
    });
}
#[test]
fn late_lane_failures_leave_the_previous_matrix_intact() {
    cpu(late_failure)
}
pub fn late_failure(ex: &GraphNumericBackend, opt: Optimizations) {
    // Proving the destination interval still leaves a physical widening.
    // A partial overlap needs a checked write into that same matrix shape.
    for (source, limit) in [("m_u8", 255), ("m_u8:0..=10", 11)] {
        let program = format!(
            "~a<[{source}]:1,2> := [1 2]\n~> tick {{ a[2] = 3<m> }}\nb<[m_u32:0..={limit}]:1,2> := a\nb"
        );
        on_routes(ex, opt, &program, |rt| {
            check(rt, [1, 2], matrix([Data::U32(1), Data::U32(2)]));
            rt.step_active_program().unwrap();
            check(rt, [1, 2], matrix([Data::U32(1), Data::U32(3)]));
        });
    }
    for (src, shape, last) in [
        (
            r#"~a<[m_u8]:1,2> := [1 2]
~> tick { a[2] = 3<m> }
b<[m_u32:0..=2]:1,2> := a
b"#,
            [1, 2],
            matrix([Data::U32(1), Data::U32(2)]),
        ),
        (
            r#"~a<[m_u32]:*,*> := [4 6;10 14]
~> tick { a[4] = 11<m_u32> }
out<[m_u32]:*,*> := a / 2
out"#,
            [2, 2],
            matrix([2, 3, 5, 7].map(Data::U32)),
        ),
        (
            r#"~a<[m_u32]:*,*> := [1 2 3;4 5 6]
b<m_u32> := 2
~> tick { a = [4294967295<m_u32> 3<m>;2<m> 1<m>;0 5<m>] }
out<[cm_u64]:*,*> := a + b
out"#,
            [2, 3],
            matrix([300, 400, 500, 600, 700, 800].map(Data::U64)),
        ),
    ] {
        on_routes(ex, opt, src, |rt| {
            check(rt, shape, last.clone());
            for _ in 0..2 {
                let failure = rt.step_active_program().expect_err("checked lane");
                assert!(format!("{failure:?}").contains("Arithmetic"), "{failure:?}");
                check(rt, shape, last.clone());
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
}

#[test]
fn a_large_broadcast_is_one_checked_operation() {
    cpu(large_broadcast)
}

pub fn large_broadcast(ex: &GraphNumericBackend, opt: Optimizations) {
    // Two small inputs, 4,225 results. A constant-evaluation budget
    // must not become a limit on the size of a legitimate operation.
    const N: usize = 65;
    let source = format!(
        "~x<[m]:1,{N}> := [{}]\ny<[cm]:{N},1> := [{}]\n~> tick {{ x[{N}] = 2<m> }}\nout := x < y\nout",
        ["1"; N].join(" "),
        ["101"; N].join("; ")
    );
    let product = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(&source)
        .unwrap();
    let artifact = product.artifact();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    for graph in [artifact, &decoded] {
        assert_eq!(
            graph
                .nodes()
                .iter()
                .filter_map(|n| n.as_operation())
                .filter(|node| node.operation.canonical_name() == "core/quantity-compare")
                .count(),
            1
        );
    }
    on_routes(ex, opt, &source, |rt| {
        let axes = [N as u64; 2];
        check(rt, axes, flags(&[true; N * N]));
        rt.step_active_program().unwrap();
        check(
            rt,
            axes,
            matrix((0..N * N).map(|i| Data::Bool(i % N != N - 1))),
        );
    });
}
