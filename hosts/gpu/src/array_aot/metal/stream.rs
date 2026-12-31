//! Stream a producer contraction into a consumer contraction. Only independent
//! pointwise operations and row factors whose merge rule is known may cross
//! this boundary. The ordinary kernel emitter handles every other legal graph.
use super::*;

use mech_compute::{BinaryOperation as B, ComparisonOperation as C, UnaryOperation as U};
use rows::{Fold, Operation};

// Effect of a later stripe on a previously computed row element. Only
// invariant values and a common multiplier commute with both linear
// accumulators. This is algebra under the finite fast-FP32 contract, not
// a bitwise identity under strict IEEE rounding.
enum Change {
    Stable,
    Translate,
    Scale(String),
}

struct Merge {
    expression: String,
    observe: String,
    rescale: Option<String>,
    combine: Option<&'static str>,
}

fn prove(ops: &[Operation]) -> Option<Merge> {
    let mut expression = "(v)".to_owned();
    let mut observe = "pair(z[i][j])".to_owned();
    let mut change = Change::Stable;
    let mut combine = None;
    let mut bounded = false;
    for (i, &op) in ops.iter().enumerate() {
        match op {
            Operation::Map(u) => {
                let name = match u {
                    U::Exp => "exp",
                    U::Sqrt => "sqrt",
                    U::Sin => "sin",
                    U::Cos => "cos",
                    _ => return None,
                };
                change = match (change, u) {
                    (Change::Stable, _) => Change::Stable,
                    // exp(x + delta) = exp(x) * exp(delta). Increasing
                    // the maximum gives a nonpositive delta and a
                    // nonnegative factor no greater than one.
                    (Change::Translate, U::Exp) => Change::Scale("fast::exp(high[i] - m)".into()),
                    // A square root preserves a nonnegative common scale.
                    (Change::Scale(r), U::Sqrt) => Change::Scale(format!("fast::sqrt({r})")),
                    _ => return None,
                };
                // A subsequent map can hide a nonfinite input, e.g.
                // exp(-inf) is zero. Check each unproved inner map.
                bounded = matches!(u, U::Sin | U::Cos)
                    || matches!(change, Change::Scale(_))
                    || (bounded && u == U::Sqrt);
                expression = format!("fast::{name}({expression})");
                if !matches!(change, Change::Scale(_)) {
                    expression = format!("checked({expression}, fault)");
                }
            }
            Operation::Broadcast(Fold::Select(C::Greater | C::GreaterEqual), B::Subtract)
                if matches!(change, Change::Stable) =>
            {
                // x - new = (x - old) + (old - new). The maximum has
                // to see the same maps as the element being shifted.
                observe = expression.replace("(v)", &observe);
                expression.push_str(" - m");
                change = Change::Translate;
            }
            Operation::Broadcast(Fold::Sum, op) if i + 1 == ops.len() => {
                // Only a final row factor can move across the consumer.
                // The row graph already proved the sum's exact operand.
                combine = Some(match op {
                    // With |x| <= 1 the row sum and the original
                    // pointwise product fit even before factoring.
                    B::Multiply if bounded => "*=",
                    // Starting with exp of a max-shifted row gives
                    // nonnegative terms including one exp(0) = 1.
                    // Square roots preserve this positive-sum witness.
                    B::Divide if matches!(change, Change::Scale(_)) => "/=",
                    _ => return None,
                });
            }
            _ => return None,
        }
    }
    let rescale = match change {
        Change::Stable => None,
        Change::Translate => return None,
        Change::Scale(r) => Some(r),
    };
    Some(Merge {
        expression,
        observe,
        rescale,
        combine,
    })
}

pub(super) fn lower(nodes: &[Node], result: usize) -> Option<Schedule> {
    let chain = rows::chain(nodes, result)?;
    let merge = prove(&chain.ops)?;
    let [a, b, c] = chain.inputs;
    let inputs = chain.inputs.to_vec();
    let [rows, k] = nodes[a].shape;
    let [n, d] = nodes[c].shape;
    // Four 32-lane groups share 32 reduction terms. Keep at most 16 KiB
    // of cached panels and at most 256 persistent floats per row of 8x8
    // fragments across the two register banks. Fall back for partial tiles.
    if k > 128 || k + d > 256 {
        return None;
    }
    let [right_rows, right_width] = nodes[b].shape;
    // Select a complete tile for both contractions. Use the inferred
    // group count directly for dispatch. A partial stripe cannot enter
    // a reduction or an unmasked device load.
    let (m, groups) = [2, 1].into_iter().find_map(|m| {
        if m * (k + d) > 256 {
            return None;
        }
        let [groups, stripes] =
            grid::product([rows, k], [right_width, right_rows], [32 * m, 16, 32]).ok()?;
        if stripes * 32 != n {
            return None;
        }
        let [out_groups, fragments] =
            grid::product([rows, n], nodes[c].shape, [32 * m, 32, 8]).ok()?;
        (groups == out_groups && nodes[result].shape == [rows, fragments * 8])
            .then_some((m, groups))
    })?;
    let cache = (k + d) * 32 * 4 <= 16 * 1024
        && grid::product([rows, n], nodes[c].shape, [32 * m, 32, 16]).is_ok();
    let guarded = bounds::finite(k, n, &chain.ops);
    let source = format!(
        "#define BOUNDED {}\n#define LIMIT_BITS {}u\n#define ROWS {rows}\n#define M {m}\n#define K {k}\n#define D {d}\n#define N {n}\n\
         #define CACHE_LAST {}\n#define SHIFT {}\n#define FACTOR {}\n\
         #define COMBINE {}\n#define TRANSFORM(v) {}\n{}",
        u8::from(guarded),
        bounds::LIMIT_BITS,
        u8::from(cache),
        u8::from(merge.rescale.is_some()),
        u8::from(merge.combine.is_some()),
        merge.combine.unwrap_or(""),
        merge.expression,
        include_str!("contract.metal")
            .replace("@OBSERVE@", &merge.observe)
            .replace("@RESCALE@", merge.rescale.as_deref().unwrap_or("1.0f"))
    );
    Some(Schedule {
        kind: "stream",
        source,
        kernels: vec![Kernel {
            name: "contract".into(),
            inputs,
            output: result,
            groups,
            threads: 128,
            bounds_groups: guarded.then(|| ((rows + n) * k / 4).div_ceil(128)),
        }],
    })
}
