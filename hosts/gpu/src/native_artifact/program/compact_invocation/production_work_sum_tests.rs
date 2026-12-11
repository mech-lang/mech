use super::*;
use crate::native_artifact::CompactPortKind;

fn eval(dag: &WorkDag, live: &[bool], inputs: [u64; 2]) -> Option<u64> {
    let mut values = vec![0_u64; live.len()];
    for (at, &needed) in live.iter().enumerate() {
        if !needed {
            continue;
        }
        let [tag, l, r] = dag.nodes[at];
        values[at] = match Op::decode(tag)? {
            Op::Constant => l,
            Op::RowLength => inputs[l as usize],
            Op::Add => values[l as usize].checked_add(values[r as usize])?,
            Op::Multiply => values[l as usize].checked_mul(values[r as usize])?,
            Op::Minimum => values[l as usize].min(values[r as usize]),
            Op::Maximum => values[l as usize].max(values[r as usize]),
            Op::FloorDivide => values[l as usize].checked_div(r)?,
            Op::SaturatingSubtract => values[l as usize].saturating_sub(r),
        };
    }
    values.last().copied()
}

fn check(dag: &WorkDag, root: Expr) -> (usize, usize) {
    let before = dag.live_nodes(root).unwrap();
    let (out, after) = dag.factor_sums(&before).unwrap();
    let m = u64::MAX;
    let cases = [0, 1, 2, 7, 9, 33, m / 7, m / 3, m / 2, m - 1, m];
    for x in cases {
        for y in cases {
            assert_eq!(
                eval(dag, &before, [x, y]),
                eval(&out, &after, [x, y]),
                "{x},{y}"
            );
        }
    }
    let count = |a: &[bool]| a.iter().filter(|&&n| n).count();
    (count(&before), count(&after))
}

#[test]
fn positive_weights_and_shared_maxima_preserve_dynamic_work() {
    let mut dag = WorkDag::default();
    let x = dag.row_length(0, CompactPortKind::U8).unwrap();
    let y = dag.row_length(1, CompactPortKind::U8).unwrap();
    let three = dag.constant(3);
    let sum = pair(&mut dag, Op::Add, x, y);
    let doubled = pair(&mut dag, Op::Add, sum, sum);
    let left = pair(&mut dag, Op::Add, doubled, x);
    let right = pair(&mut dag, Op::Add, y, doubled);
    let common = pair(&mut dag, Op::Maximum, left, right);
    let dominant = pair(&mut dag, Op::Maximum, common, sum);
    let triple = pair(&mut dag, Op::Multiply, sum, three);
    let root = pair(&mut dag, Op::Maximum, dominant, triple);
    let (before, after) = check(&dag, root);
    assert!(after < before);
    check(&dag, common);
}

#[test]
fn factoring_retains_checked_overflows_behind_opaque_operations() {
    let mut dag = WorkDag::default();
    let x = dag.row_length(0, CompactPortKind::U8).unwrap();
    let y = dag.row_length(1, CompactPortKind::U8).unwrap();
    let huge = dag.constant(u64::MAX);
    let zero = dag.constant(0);
    let two = dag.constant(2);
    let scaled = pair(&mut dag, Op::Multiply, x, huge);
    let product = pair(&mut dag, Op::Multiply, scaled, two);
    let quotient = dag.with_constant(Op::FloorDivide, product, 7).unwrap();
    let diff = dag
        .with_constant(Op::SaturatingSubtract, quotient, 10)
        .unwrap();
    let small = pair(&mut dag, Op::Minimum, diff, y);
    let hidden = pair(&mut dag, Op::Multiply, small, zero);
    let overflow = pair(&mut dag, Op::Add, huge, two);
    let always = pair(&mut dag, Op::Multiply, zero, overflow);
    for root in [product, small, hidden, always] {
        check(&dag, root);
    }
    let live = dag.live_nodes(hidden).unwrap();
    assert_eq!(eval(&dag, &live, [0, 0]), Some(0));
    assert_eq!(eval(&dag, &live, [1, 0]), None);
}

#[test]
fn wider_sums_keep_exact_subexpressions() {
    let mut dag = WorkDag::default();
    let x = dag.row_length(0, CompactPortKind::U8).unwrap();
    let mut root = x;
    for divisor in 2..=(MAX_TERMS as u64 + 4) {
        let term = dag.with_constant(Op::FloorDivide, x, divisor).unwrap();
        root = pair(&mut dag, Op::Add, term, root);
    }
    check(&dag, root);
}
