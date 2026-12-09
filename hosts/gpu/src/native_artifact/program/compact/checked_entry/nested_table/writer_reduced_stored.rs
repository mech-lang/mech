//! Compose the exclusive stored child with its sampled block traversal.

use super::super::Scalar;
use super::*;

#[derive(Serialize)]
pub(in super::super) struct Resources {
    pub(in super::super) root: u32,
    pub(in super::super) input_port: usize,
    pub(in super::super) scopes: Vec<WriterScope>,
    pub(in super::super) effects: Vec<WriterEffect>,
    pub(in super::super) blocks: Expr,
    pub(in super::super) initial: RowFact,
    pub(in super::super) carried: RowFact,
    pub(in super::super) block_result: FrameRow,
    pub(in super::super) returned: FrameRow,
    pub(in super::super) result: RowFact,
}

pub(in super::super) fn derive(
    shape: &Shape<'_, '_>,
    dag: &mut WorkDag,
    child: u32,
    store: &stored_writer::Proof,
) -> Result<Resources, Missing> {
    let root = store.parent;
    let missing = (
        store.header,
        "stored child must cover each successful caller visit",
    );
    let outer = tail(shape, root)
        .filter(|outer| outer.parent().is_none())
        .ok_or(missing)?;
    let inner = tail(shape, child)
        .filter(|inner| inner.parent() == Some(root))
        .ok_or(missing)?;
    // The local stored proof follows the child result along the final and
    // next-block paths. Require that all successful exits use those paths.
    if ![outer.latch(), outer.finish()]
        .into_iter()
        .all(|at| shape.current_precedes(&[inner.exit()], at, Some(root)))
        || !matches!(shape.action(outer.exit()), Action::Scalar(Scalar::Copy { source, output })
            if (*source, *output) == (outer.returned(), outer.result()))
    {
        return Err(missing);
    }
    let port = |value| {
        shape
            .plan()
            .inputs()
            .iter()
            .position(|input| input.value() == value)
    };
    let input_port = port(store.input).ok_or(missing)?;
    let prefix_port = port(store.initial_prefix).ok_or(missing)?;
    let n = dag
        .row_length(input_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let p = dag
        .row_length(prefix_port, CompactPortKind::U8)
        .ok_or(missing)?;
    let last = dag
        .with_constant(WorkOp::SaturatingSubtract, n, 1)
        .ok_or(missing)?;
    let active = dag
        .with_constant(
            WorkOp::FloorDivide,
            last,
            store.parent_nonterminal_minimum_advance,
        )
        .ok_or(missing)?;
    let zero = dag.constant(0);
    let one = dag.constant(1);
    let blocks = dag.binary(WorkOp::Add, active, one).ok_or(missing)?;
    let growth = affine(dag, n, 1, blocks, store.maximum_header_bytes).ok_or(missing)?;
    let extent = bounded(dag.binary(WorkOp::Add, p, growth).ok_or(missing)?);
    let scopes = vec![
        scope(root, outer, active, one, VisitDomain::WholeCall),
        scope(
            child,
            inner,
            zero,
            dag.constant(store.visits),
            VisitDomain::PerActivation,
        ),
    ];
    let resolver = Resolver::new(shape);
    let reserve = initial_reserve(shape, &resolver, dag, outer, store, n, p).ok_or((
        outer.initialize(),
        "stored prefix reserve must preserve the current public prefix length",
    ))?;
    let initial = reserve.result.ok_or(missing)?;
    let mut effects = vec![reserve];
    let cap = dag.constant(store.maximum_payload_bytes);
    let span = dag.binary(WorkOp::Minimum, n, cap).ok_or(missing)?;
    stored_effects(
        shape,
        dag,
        store,
        extent,
        |value, at| InputSpan {
            row: row(value, at, CompactPortKind::U8, exact(n, 0)),
            begin: store.start,
            end: store.end,
            maximum_bytes: span,
            whole_call_maximum_bytes: n,
        },
        &mut effects,
    )?;
    let returned = frame(outer.result(), outer.exit());
    let publication = literal_publication(shape, &resolver, dag, returned, extent)
        .map_err(|site| (site, "stored writer must publish the exact final prefix"))?;
    let LiteralPublication::Returned { result } = publication else {
        return Err((outer.exit(), "stored writer requires direct publication"));
    };
    Ok(Resources {
        root,
        input_port,
        scopes,
        effects,
        blocks,
        initial,
        carried: row(
            store.prefix,
            shape.site(store.prefix).ok_or(missing)?,
            CompactPortKind::U8,
            extent,
        ),
        block_result: frame(store.result, inner.exit()),
        returned,
        result,
    })
}
