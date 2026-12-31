//! Input-sized zero rows. A checked range and its filter determine the
//! initialized count. Keep the public length expression for work and the
//! guard-derived limits for proving arithmetic and selectors.
use super::super::super::production_entry::RowExtent;
use super::super::{CompactPortKind, Initializer, reduced_literal_entry::InitializerBudget};
use super::{
    Guards, Op, Place, Primitive, Shape, Site, Transport, Value, binary, operands_for,
    scan_selectors::Range,
};
use crate::native_artifact::program::compact_invocation::production_work::{
    Expr, Op as WorkOp, WorkDag,
};

pub(in super::super) fn count(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    dag: &mut WorkDag,
    limit: Value,
    at: Site,
) -> Option<(Range, Expr)> {
    let shape = rows.shape;
    let (value, cap, at) = match shape.clipped_limit(limit, shape.scope(at), at) {
        Some((quantity, maximum, guard)) => (quantity, Some(maximum), guard),
        None => (limit, None, at),
    };
    let (length, operation, by) = if let Some([n, shift]) = binary(shape, value, Op::U64ShrWrap, at)
    {
        let bits = u32::try_from(shape.u64(shift)?).ok()?;
        (n, WorkOp::FloorDivide, 1_u64.checked_shl(bits)?)
    } else if let Some([n, divisor]) = binary(shape, value, Op::U64Div, at) {
        (n, WorkOp::FloorDivide, shape.u64(divisor)?)
    } else {
        let [n, amount] = binary(shape, value, Op::U64Sub, at)?;
        (n, WorkOp::SaturatingSubtract, shape.u64(amount)?)
    };
    let use_site = shape.site(value)?;
    let sources = rows.sources(Place::value(length, use_site))?;
    let [source] = sources.as_slice() else {
        return None;
    };
    if !source.fields.is_empty() {
        return None;
    }
    let (measure, [row]) = operands_for(shape, source.value, Primitive::SequenceLength, source.at)?;
    let public = shape.borrowed_row(row, measure)?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == public)?;
    let mut range = public_bounds(shape, guards, public, use_site)?;
    let mut exact = dag.row_length(port, CompactPortKind::U8)?;
    let apply = |n: u64| match operation {
        WorkOp::FloorDivide => n.checked_div(by),
        WorkOp::SaturatingSubtract => n.checked_sub(by),
        _ => None,
    };
    // The subtraction is ordinary U64 arithmetic in the program. It must
    // be nonnegative even though the contract also runs on bypass inputs.
    range.minimum = apply(range.minimum)?;
    range.maximum = apply(range.maximum)?;
    exact = dag.with_constant(operation, exact, by)?;
    if let Some(cap) = cap {
        range.minimum = range.minimum.min(cap);
        range.maximum = range.maximum.min(cap);
        let maximum = dag.constant(cap);
        exact = dag.binary(WorkOp::Minimum, exact, maximum)?;
    }
    Some((range, exact))
}

pub(super) fn public_bounds(shape: &Shape<'_, '_>, guards: &Guards, public: Value, at: Site) -> Option<Range> {
    let mut minimum = 0;
    let mut maximum = isize::MAX as u64;
    for guard in guards.within(shape.scope(at)) {
        let measures = |value| {
            operands_for(shape, value, Primitive::SequenceLength, guard.comparison)
                .is_some_and(|(site, [row])| shape.borrowed_row(row, site) == Some(public))
        };
        if let Some(floor) = guard.minimum(shape, guard.upper)
            && measures(guard.upper)
            && guard.reaches(shape, at)
        {
            minimum = minimum.max(floor);
        }
        if let Some(limit) = shape.u64(guard.upper)
            && measures(guard.lower)
            && guard.reaches(shape, at)
        {
            maximum = maximum.min(limit.checked_sub(u64::from(guard.strict))?);
        }
    }
    (minimum <= maximum).then_some(Range { minimum, maximum })
}

pub(in super::super) fn budget(
    dag: &mut WorkDag,
    kind: CompactPortKind,
    init: &Initializer,
    limits: Range,
    exact: Option<Expr>,
) -> Option<InitializerBudget> {
    let extra = init.yields.checked_sub(limits.maximum)?;
    let minimum = limits.minimum.checked_add(extra)?;
    if let Some(count) = exact {
        let one = dag.constant(1);
        let visits = dag.binary(WorkOp::Add, count, one)?;
        let extent = match extra {
            0 => count,
            1 => visits,
            _ => return None,
        };
        let width = dag.constant(kind.element_bytes()?);
        let copy_bytes = dag.binary(WorkOp::Multiply, extent, width)?;
        return Some(InitializerBudget {
            extent: RowExtent {
                exact: Some(extent),
                minimum,
                upper: extent,
                reservation: None,
            },
            visits,
            copy_bytes,
        });
    }
    let upper = dag.constant(init.yields);
    Some(InitializerBudget {
        extent: RowExtent {
            exact: (minimum == init.yields).then_some(upper),
            minimum,
            upper,
            reservation: None,
        },
        visits: dag.constant(init.visits),
        copy_bytes: dag.constant(init.maximum_copy_bytes_per_push),
    })
}
