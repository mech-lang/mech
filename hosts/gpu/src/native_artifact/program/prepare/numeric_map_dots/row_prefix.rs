//! Ordered dots for one masked row with disjoint prefix reads.
use super::*;
use crate::native_artifact::program::prepare::numeric_phase::pointwise::Pointwise;
use crate::native_artifact::program::prepare::{
    numeric_phase::{
        masks::{Axis, Comparison, domains::Domain},
        matrix_maps::Replacement,
    },
    readonly_numeric::Proof,
};

#[derive(Clone)]
pub(in crate::native_artifact) struct RowPrefix {
    pub array: usize,
    pub pivot: u32,
    pub rows: u64,
    pub columns: u64,
    pub term: Pointwise<2>,
    pub epilogue: Pointwise<2>,
}

impl RowPrefix {
    pub fn derive(plan: &Plan, proof: &Proof, replacement: &Replacement) -> Option<Self> {
        let source = &replacement.source;
        let region = &source.region;
        let rectangle = region.rectangle.as_ref()?;
        let [child] = region.nested.as_slice() else {
            return None;
        };
        let geometry @ [rows, columns] = source.extents;
        let limit = rows.min(columns);
        if rectangle
            .fixed()
            .is_none_or(|fixed| fixed[0] != 1 || fixed[2] != rows)
            || constant(plan, source.first) != Some(1)
            || !region.range
            || region.reduction.is_some()
            || region.transpose.is_some()
            || region.output_width != 8
            || source.count != columns
            || source.elements != rows.checked_mul(columns)?
            || source.elements == 0
            || limit == 0
        {
            return None;
        }
        let domain = Domain::derive(plan, proof, replacement)?;
        let row = domain.constraint(Axis::Row)?;
        let column = domain.constraint(Axis::Column)?;
        let pivot = row.bound();
        let bank = replacement.target;
        if !domain.rectangular()
            || [domain.rows(), domain.columns()] != geometry
            || domain.base() != bank
            || column.bound() != pivot
            || row.comparison() != Comparison::Eq
            || column.comparison() != Comparison::Ge
            || !region.captures.contains(&pivot)
        {
            return None;
        }

        let folded = &child.source;
        if constant(plan, folded.first) != Some(1)
            || folded.last != pivot
            || folded.inclusive
            || folded.maximum < limit - 1
            || folded.region.rectangle.is_some()
        {
            return None;
        }
        // The term may use either operand first and can share earlier
        // computations. Its two reads are classified by their disjoint
        // physical spans, independently of arithmetic or operand order.
        let term = prefix_term(plan, &folded.region, region.element, pivot, |index| {
            let matrix = *child.matrices.get(index)?;
            (replacement.arrays.get(matrix) == Some(&bank)
                && region.matrices.get(matrix)?.width == 8)
                .then_some(())
        })?;

        let output = child.output(plan).get();
        let mut with_fold = region.clone();
        with_fold.captures.push(output);
        let latch = plan
            .iterations()
            .get(rectangle.inner_iteration as usize)?
            .as_ref()
            .latch();
        let constants = plan
            .constants()
            .iter()
            .filter_map(|entry| {
                let tag = match entry.constant().data() {
                    mech_core::ValueData::Bool(value) => Tag::Bool(*value),
                    mech_core::ValueData::U64(value) => Tag::Known(*value),
                    _ => return None,
                };
                Some((entry.value().get(), tag))
            })
            .collect::<BTreeMap<_, _>>();
        let mut epilogue = None;
        // Domain has already proved identity off the mask. On the mask
        // row = pivot and pivot <= column <= columns. Split only at the
        // empty prefix and the diagonal. This costs at most four traces,
        // regardless of the number of rows, columns, or reduction terms.
        // For 1 <= k < pivot the left read is strictly before every store
        // on this row and the right read is on a strictly earlier row.
        for [lo, hi] in [[1, 1], [2, limit]] {
            for diagonal in [true, false] {
                let end = hi.min(columns - u64::from(!diagonal));
                if lo > end {
                    continue;
                }
                let mut tags = constants.clone();
                let selected = Tag::Span(Span {
                    rank: Rank::Pivot,
                    ..Span::new([lo, end])
                });
                tags.insert(pivot, selected);
                tags.insert(rectangle.inner_element, selected);
                tags.insert(
                    region.element,
                    if diagonal {
                        selected
                    } else {
                        Tag::Span(Span {
                            rank: Rank::LaterColumn,
                            ..Span::new([lo + 1, columns])
                        })
                    },
                );
                let (path, reached_fold) = trace_fixed(plan, region, latch, tags, Some(child))?;
                if reached_fold != (lo != 1) {
                    return None;
                }
                let cell =
                    cell_expression(plan, if reached_fold { &with_fold } else { region }, &path, false, None)?.cell;
                let [read] = cell.reads.as_slice() else {
                    return None;
                };
                let [row, column] = read.indices.as_slice() else {
                    return None;
                };
                let reduction = if reached_fold {
                    CellValue::Capture(output)
                } else {
                    CellValue::Constant(0)
                };
                if replacement.arrays.get(read.matrix) != Some(&bank)
                    || row.expr != Expr::Coordinate(1)
                    || column.expr != Expr::Coordinate(0)
                {
                    return None;
                }
                // Rebind the live fold (or the exact empty-prefix seed) to
                // slot one. All paths must agree on the same arithmetic DAG.
                let mut slots = Vec::new();
                let mut steps = Vec::new();
                for value in &cell.values {
                    let slot = match value {
                        CellValue::Read(0) => 0,
                        v if *v == reduction => 1,
                        CellValue::Binary(op, [left, right]) => {
                            steps.push((*op, [*slots.get(*left)?, *slots.get(*right)?]));
                            1 + steps.len()
                        }
                        _ => return None,
                    };
                    slots.push(slot);
                }
                let current = Pointwise::<2>::prove(steps, *slots.get(cell.result)?, None)?;
                if epilogue.get_or_insert_with(|| current.clone()) != &current {
                    return None;
                }
            }
        }
        Some(Self {
            array: bank,
            pivot,
            rows,
            columns,
            term,
            epilogue: epilogue?,
        })
    }
}

fn prefix_term(
    plan: &Plan,
    region: &Region,
    outer: u32,
    pivot: u32,
    check_bank: impl Fn(usize) -> Option<()>,
) -> Option<Pointwise<2>> {
    if !region.range
        || region.reduction.is_none()
        || !region.nested.is_empty()
        || region.rectangle.is_some()
        || region.reads.len() != 2
    {
        return None;
    }
    let mut builder = affine::Builder::new(plan, region, Some(outer))?;
    let latch = plan
        .iterations()
        .get(region.iteration as usize)?
        .as_ref()
        .latch();
    let mut slots = BTreeMap::new();
    let mut steps = Vec::new();
    let mut pushed = false;
    let mut deferred = Vec::new();
    for (i, &site) in region.body.iter().enumerate() {
        let block = plan.blocks().get(site as usize)?;
        let next = region.body.get(i + 1).copied().unwrap_or(latch);
        if block.terminator() != Terminator::Scalar(Term::Jump(next)) {
            return None;
        }
        match block.action() {
            Action::CollectionElement { .. } | Action::Scalar(Scalar::None) => {}
            Action::CollectionPush { collection, value }
                if *collection == region.collection && value.get() == region.result && !pushed =>
            {
                pushed = true;
            }
            Action::LibraryCall { output, .. } => {
                let read = builder.read(output.get(), 0)?;
                check_bank(read.matrix)?;
                let [y, x] = read.indices.as_slice() else {
                    return None;
                };
                let slot = match (&y.expr, &x.expr) {
                    (Expr::Capture(id), Expr::Coordinate(0)) if *id == pivot => 0,
                    (Expr::Coordinate(0), Expr::Coordinate(1)) => 1,
                    _ => return None,
                };
                slots.insert(output.get(), slot);
            }
            Action::Scalar(Scalar::Copy { source, output })
                if slots.contains_key(&source.get()) =>
            {
                slots.insert(output.get(), slots[&source.get()]);
            }
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) if operands.len() == 2
                && slots.contains_key(&operands[0].get())
                && slots.contains_key(&operands[1].get()) =>
            {
                steps.push((*op, [slots[&operands[0].get()], slots[&operands[1].get()]]));
                slots.insert(output.get(), 1 + steps.len());
            }
            Action::Scalar(Scalar::Primitive { .. } | Scalar::Copy { .. }) => deferred.push(site),
            _ => return None,
        }
    }
    if !pushed || deferred.iter().any(|site| !builder.used.contains(site)) {
        return None;
    }
    Pointwise::prove(steps, *slots.get(&region.result)?, None)
}
