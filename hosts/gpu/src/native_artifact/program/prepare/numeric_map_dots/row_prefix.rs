//! Ordered dots for one masked row with disjoint prefix reads.
use super::*;
use crate::native_artifact::program::prepare::{
    numeric_phase::{
        masks::{Axis, Comparison, domains::Domain},
        matrix_maps::Replacement,
    },
    readonly_numeric::Proof,
};
use mech_engine::native_artifact::NativeScalarOp::F64Sub;

#[derive(Clone, Copy)]
pub(in crate::native_artifact) struct RowPrefix {
    pub array: usize,
    pub pivot: u32,
    pub rows: u64,
    pub columns: u64,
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
        // Coordinates and the pivot are exhaustively checked in this bounded
        // geometry. The source proof never depends on a runtime sample.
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
            || source.elements > 4096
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
        let dot = Dot::derive(plan, &folded.region, Some(region.element))?;
        let [left, right] = &dot.operands;
        let [row_index, left_index] = left.indices.as_slice() else {
            return None;
        };
        let [right_index, column_index] = right.indices.as_slice() else {
            return None;
        };
        if row_index.expr != Expr::Capture(pivot)
            || left_index.expr != Expr::Coordinate(0)
            || right_index.expr != Expr::Coordinate(0)
            || column_index.expr != Expr::Coordinate(1)
        {
            return None;
        }
        // The selected row and all columns at or beyond the pivot are written.
        // The left operand reads its earlier columns. The right operand reads
        // earlier rows. Both therefore keep their original values throughout.
        for operand in &dot.operands {
            let matrix = *child.matrices.get(operand.matrix)?;
            if replacement.arrays.get(matrix) != Some(&bank)
                || region.matrices.get(matrix)?.width != 8
            {
                return None;
            }
        }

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
        let mut proved_paths = BTreeSet::new();
        for current_row in 1..=limit {
            for current_column in current_row..=columns {
                let mut tags = constants.clone();
                tags.insert(pivot, Tag::Known(current_row));
                tags.insert(rectangle.inner_element, Tag::Known(current_row));
                tags.insert(region.element, Tag::Known(current_column));
                let (path, reached_fold) = trace_fixed(plan, region, latch, tags, Some(child))?;
                if reached_fold != (current_row != 1) {
                    return None;
                }
                if !proved_paths.insert((reached_fold, path.sites.clone(), path.total.clone())) {
                    continue;
                }
                let cell =
                    expression(plan, if reached_fold { &with_fold } else { region }, &path)?.cell;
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
                    || cell.values
                        != [
                            CellValue::Read(0),
                            reduction,
                            CellValue::Binary(F64Sub, [0, 1]),
                        ]
                    || cell.result != 2
                {
                    return None;
                }
            }
        }
        Some(Self {
            array: bank,
            pivot,
            rows,
            columns,
        })
    }
}
