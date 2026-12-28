//! Stream a producer contraction into a consumer contraction. Only independent
//! pointwise operations and row factors whose merge rule is known may cross
//! this boundary. The ordinary kernel emitter handles every other legal graph.
use super::*;

fn pair(nodes: &[Node], id: usize, op: &str) -> Option<(usize, usize)> {
    let n = &nodes[id];
    let &[a, b] = n.args.as_slice() else {
        return None;
    };
    (n.op == op).then_some((a, b))
}

fn single(nodes: &[Node], id: usize, op: &str) -> Option<usize> {
    let n = &nodes[id];
    let &[a] = n.args.as_slice() else { return None };
    (n.op == op).then_some(a)
}

// Distributivity allows a common per-row factor to move outside the
// contraction. The same register must feed both uses. Accumulate its sum
// alongside the product, never from a different map or axis.
fn factor(nodes: &[Node], id: usize) -> (usize, Option<&'static str>) {
    for (op, symbol) in [("div", "/="), ("mul", "*=")] {
        if let Some((v, s)) = pair(nodes, id, op)
            && single(nodes, s, "sum") == Some(v)
        {
            return (v, Some(symbol));
        }
    }
    (id, None)
}

// For exp(x - max(x)), advancing the maximum from p to q scales every
// earlier term by exp(p - q). Apply the same factor to every linear
// accumulator. This works with or without a separate sum. Other unary maps
// can stream directly but cannot absorb a change in their argument.
fn transform(nodes: &[Node], mut v: usize) -> Option<(usize, String, bool)> {
    if let Some(arg) = single(nodes, v, "exp")
        && let Some((x, shift)) = pair(nodes, arg, "sub")
        && single(nodes, shift, "max") == Some(x)
    {
        return Some((x, "fast::exp((v) - m)".into(), true));
    }
    let mut ops = vec![];
    while matches!(nodes[v].op, "exp" | "sqrt" | "sin" | "cos") {
        let op = nodes[v].op;
        ops.push(op);
        v = single(nodes, v, op)?;
    }
    let mut expr = "(v)".to_string();
    for op in ops.into_iter().rev() {
        expr = format!("fast::{op}({expr})");
    }
    Some((v, expr, false))
}

pub(super) fn lower(nodes: &[Node], result: usize) -> Option<Schedule> {
    let (operand, c) = pair(nodes, result, "matmul")?;
    let (map, scale) = factor(nodes, operand);
    let (producer, expr, shift) = transform(nodes, map)?;
    let (a, bt) = pair(nodes, producer, "matmul")?;
    let b = single(nodes, bt, "transpose")?;
    let inputs = vec![a, b, c];
    if !inputs.iter().all(|&i| nodes[i].op == "input") {
        return None;
    }
    let [rows, k] = nodes[a].shape;
    let [n, d] = nodes[c].shape;
    // Four 32-lane groups share 32 reduction terms. Keep at most 16 KiB
    // of cached panels and at most 256 persistent floats per row of 8x8
    // fragments across the two register banks. Fall back for partial tiles.
    if k % 16 != 0
        || d % 8 != 0
        || n % 32 != 0
        || rows % 32 != 0
        || k > 128
        || k + d > 256
        || nodes[b].shape != [n, k]
        || nodes[producer].shape != [rows, n]
        || nodes[result].shape != [rows, d]
    {
        return None;
    }
    let m = if rows % 64 == 0 && 2 * (k + d) <= 256 {
        2
    } else {
        1
    };
    let cache = d % 16 == 0 && (k + d) * 32 * 4 <= 16 * 1024;
    let source = format!(
        "#define M {m}\n#define K {k}\n#define D {d}\n#define N {n}\n\
         #define CACHE_LAST {}\n#define SHIFT {}\n#define FACTOR {}\n\
         #define COMBINE {}\n#define TRANSFORM(v) {}\n{}",
        u8::from(cache),
        u8::from(shift),
        u8::from(scale.is_some()),
        scale.unwrap_or(""),
        expr,
        include_str!("contract.metal")
    );
    Some(Schedule {
        kind: "stream",
        source,
        kernels: vec![Kernel {
            name: "contract".into(),
            inputs,
            output: result,
            groups: rows / (32 * m),
            threads: 128,
        }],
    })
}
