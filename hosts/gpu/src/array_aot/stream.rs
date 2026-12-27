//! A counted tail recurrence over two matrices. Prove the initial carrier,
//! decreasing visit counter, snapshot, and exit. Both update expressions
//! and the map/reduce body are lowered from their actual arithmetic DAGs.
use super::*;
use crate::fused_f64::tile;

pub(super) struct Stream {
    pub n: usize,
    pub width: usize,
    pub source: usize,
    pub column: usize,
    pub scale: usize,
    pub count: usize,
    pub turns: usize,
    pub initial: f64,
    pub pairs: Option<Pairs>,
}
fn unpack(g: &Graph, id: Id, tag: usize) -> Result<Id> {
    let [ordinal, payload] = g.args(id, "core/enum-pack")?;
    require(
        matches!(g.get(ordinal),Expr::Tag(i) if *i==tag+1),
        "unexpected recurrence variant",
    )?;
    Ok(payload)
}

pub(super) fn plan(
    g: &Graph,
    root: Id,
    l: &mut Layout,
    objects: &mut BTreeMap<String, Vec<u8>>,
) -> Result<Stream> {
    let (init, [step, stop, done]) = g.cases(root)? else {
        return Err("expected a counted recurrence".into());
    };
    require(
        step.pattern == Pattern::Tag(0)
            && stop.pattern == Pattern::Tag(0)
            && done.pattern == Pattern::Tag(1)
            && stop.guard.is_none()
            && done.guard.is_none(),
        "unproved termination arms",
    )?;
    let &[p, v, i] = step.vars.as_slice() else {
        return Err("expected two matrices and a counter".into());
    };
    let &[last, _, _] = stop.vars.as_slice() else {
        return Err("invalid exit carrier".into());
    };
    require(
        unpack(g, g.recur(stop.result)?, 1)? == last && done.vars == [done.result],
        "unproved terminal result",
    )?;
    let [test, zero] = g.args(step.guard.ok_or("missing visit guard")?, "compare/gt")?;
    require(test == i, "wrong visit guard")?;
    g.integer(zero, 0)?;
    let [x, y, t] = g.args(unpack(g, init, 0)?, "core/composite-pack")?;
    let [factor, base] = g.args(y, "math/mul")?;
    let Expr::Float(initial) = *g.get(factor) else {
        return Err("expected scaled matrix initializer".into());
    };
    require(base == x, "invalid initial matrix")?;
    let [next_p, next_v, next_i] =
        g.args(unpack(g, g.recur(step.result)?, 0)?, "core/composite-pack")?;
    let [previous, one] = g.args(next_i, "math/sub")?;
    require(previous == i, "wrong visit counter")?;
    g.integer(one, 1)?;

    let (source, n, width) = l.matrix(g, x, "f64")?;
    require(
        width <= 8 && l.inputs.len() == 5,
        "unsupported stream width or signature",
    )?;
    // Resolve the matrix comprehension, broadcast scalar and source column
    // by dependencies. The pointwise updates may be arbitrary expressions.
    let mut maps = vec![];
    let mut scalars = std::collections::BTreeSet::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec![next_p, next_v];
    while let Some(id) = stack.pop() {
        if !seen.insert(id) || id == p || id == v {
            continue;
        }
        match g.get(id) {
            Expr::Call(name, _) if name == "matrix/transpose" => maps.push(id),
            Expr::Call(_, args) => stack.extend(args),
            Expr::Input(_) => {
                scalars.insert(id);
            }
            Expr::Float(_) => (),
            _ => return Err("non-elementwise recurrence".into()),
        }
    }
    let [reduce] = maps[..] else {
        return Err("expected a single reduction map".into());
    };
    require(scalars.len() == 1, "expected one broadcast input")?;
    let dt = *scalars.first().unwrap();
    let (bound, index, sum) = g.row_map(reduce, width)?;
    let [terms] = g.args(sum, "stats/sum/row")?;
    let mut sources = std::collections::BTreeSet::new();
    stack.push(terms);
    while let Some(id) = stack.pop() {
        if !seen.insert(id) || id == p {
            continue;
        }
        match g.get(id) {
            Expr::Call(_, args) => stack.extend(args),
            Expr::Input(_) => {
                sources.insert(id);
            }
            _ => (),
        }
    }
    require(sources.len() == 1, "expected one source column")?;
    let m = *sources.first().unwrap();
    let (column, rows, cols) = l.matrix(g, m, "f64")?;
    require(
        (rows, cols) == (n, 1) && t != bound,
        "incompatible source or loop bounds",
    )?;
    let plan = Stream {
        n,
        width,
        source,
        column,
        scale: l.scalar(g, dt, "f64")?,
        count: l.scalar(g, bound, "u64")?,
        turns: l.scalar(g, t, "u64")?,
        initial,
        pairs: Pairs::prove(g, [p, m, index, terms], n, width, l.workers),
    };
    let (map, update) = tile::lower(
        g,
        width,
        [p, m, index, terms],
        [p, v, reduce, dt],
        [next_p, next_v],
    )?;
    objects.insert("reduce".into(), map);
    objects.insert("update".into(), update);
    l.schedule = "stream-reduce";
    l.output_shape = [n, width];
    l.element = "f64";
    l.output_bytes = n * width * 8;
    // Ping-pong the streamed operand. The second carrier is private to
    // the writer of each tile and can be reused across the barrier.
    l.scratch_bytes = n.next_multiple_of(TILE) * (2 * (width + 1) + width) * 8;
    if plan.pairs.is_some() {
        // Adjacent rows in each column share a SIMD vector. Leave
        // alignment padding for the progress counters in byte scratch.
        l.scratch_bytes += n * width * 8 + 8 + Pairs::COUNTER_STRIDE * l.workers;
    }
    Ok(plan)
}

/// Under exchange of two rows, the difference is odd and the distance
/// is even. Recognize powers by graph identity so that the emitted product
/// uses exactly the source's sequence of rounded multiplies.
#[derive(Clone, Copy)]
pub(super) struct Pairs {
    pub bias: f64,
    pub power: usize,
    pub block: usize,
}

impl Pairs {
    // Put each publishing worker's progress on a separate cache line.
    pub(super) const COUNTER_STRIDE: usize = 128;

    fn prove(
        g: &Graph,
        [matrix, weights, index, terms]: [Id; 4],
        n: usize,
        width: usize,
        workers: usize,
    ) -> Option<Self> {
        if !(2..=3).contains(&width) || !n.is_multiple_of(TILE) || n < 64 * workers {
            return None;
        }
        let [numerator, denominator] = g.args(terms, "math/div").ok()?;
        let [a, b] = g.args(numerator, "math/mul").ok()?;
        let delta = if a == weights {
            b
        } else if b == weights {
            a
        } else {
            return None;
        };
        let [x, row] = g.args(delta, "math/sub").ok()?;
        if x != matrix || g.args(row, "access/rows").ok()? != [matrix, index] {
            return None;
        }
        let (base, power) = match g.args(denominator, "math/mul").ok() {
            Some([a, b]) if a == b => (a, 2),
            Some([sq, b]) if g.args(sq, "math/mul").ok()? == [b, b] => (b, 3),
            None => (denominator, 1),
            _ => return None,
        };
        let [norm, constant] = g.args(base, "math/add").ok()?;
        let Expr::Float(bias) = *g.get(constant) else {
            return None;
        };
        let [sum] = g.args(norm, "math/sqrt").ok()?;
        let [squares] = g.args(sum, "stats/sum/column").ok()?;
        if !(1e-60..=1e60).contains(&bias) || g.args(squares, "math/mul").ok()? != [delta, delta] {
            return None;
        }
        // Keep enough blocks in flight even for short streams.
        let block = (n / (8 * workers)).clamp(16, 128) / TILE * TILE;
        Some(Self { bias, power, block })
    }
}
