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
    let (mut plan, expressions) = resolve(g, root, l, TILE)?;
    let (map, update) = expressions.objects()?;
    plan.pairs = expressions
        .pairs
        .and_then(|map| Pairs::schedule(map, plan.n, l.workers));
    let (n, width) = (plan.n, plan.width);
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

pub(super) fn resolve(
    g: &Graph,
    root: Id,
    l: &Layout,
    lanes: usize,
) -> Result<(Stream, tile::Expressions)> {
    resolve_typed(g, root, l, lanes, "f64")
}

pub(super) fn resolve_typed(
    g: &Graph,
    root: Id,
    l: &Layout,
    lanes: usize,
    element: &str,
) -> Result<(Stream, tile::Expressions)> {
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
    // The entry checks all lanes of the initializer. The reduction
    // below checks the sum itself in addition to every guarded term.
    let [y] = g.args(y, "core/require-finite").unwrap_or([y]);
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

    let (source, n, width) = l.matrix(g, x, element)?;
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
    let [sum] = g.args(sum, "core/require-finite").unwrap_or([sum]);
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
    let (column, rows, cols) = l.matrix(g, m, element)?;
    require(
        (rows, cols) == (n, 1) && t != bound,
        "incompatible source or loop bounds",
    )?;
    let expressions = tile::lower(
        lanes,
        g,
        n,
        width,
        [p, m, index, terms],
        [p, v, reduce, dt],
        [next_p, next_v],
    )?;
    let plan = Stream {
        n,
        width,
        source,
        column,
        scale: l.scalar(g, dt, element)?,
        count: l.scalar(g, bound, "u64")?,
        turns: l.scalar(g, t, "u64")?,
        initial,
        pairs: None,
    };
    Ok((plan, expressions))
}

pub(super) struct Pairs {
    pub map: tile::pairs::PairMap,
    pub block: usize,
}

impl Pairs {
    // Put each publishing worker's progress on a separate cache line.
    pub(super) const COUNTER_STRIDE: usize = 128;

    fn schedule(map: tile::pairs::PairMap, n: usize, workers: usize) -> Option<Self> {
        if !n.is_multiple_of(TILE) || n < 64 * workers {
            return None;
        }
        // Keep enough blocks in flight even for short streams.
        let block = (n / (8 * workers)).clamp(16, 128) / TILE * TILE;
        Some(Self { map, block })
    }
}
