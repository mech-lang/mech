//! A closed projection with one row-store consumer and one column-update consumer.
use super::super::{
    numeric_maps::dots::{Batch, CellPath, CellProgram, CellValue, Expr, Index},
    numeric_plan::Operation,
    readonly_numeric::{ArrayStorage, Proof, ResultRecipe},
};
use super::matrix_maps::Replacement;
use super::pointwise::Pointwise;
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarOp as Op};
use std::collections::BTreeSet;

pub(in crate::native_artifact) struct ProjectionConsumers {
    pub producer: usize,
    pub row_store: usize,
    pub column_update: usize,
    pub normalized: usize,
    pub data: usize,
    pub upper: usize,
    pub pivot: u32,
    pub norm: u32,
    pub rows: u64,
    pub columns: u64,
    pub normalized_is_left_operand: bool,
    pub update: Pointwise<3>,
}

fn coordinate(index: &Index, axis: u8) -> bool {
    index.expr == Expr::Coordinate(axis)
}

fn read(path: &CellPath, value: usize, map: &Replacement, array: usize, axes: &[u8]) -> bool {
    let Some(CellValue::Read(read)) = path.values.get(value) else {
        return false;
    };
    let operand = &path.reads[*read];
    map.arrays[operand.matrix] == array
        && operand.indices.len() == axes.len()
        && operand
            .indices
            .iter()
            .zip(axes)
            .all(|(i, &axis)| coordinate(i, axis))
}

fn is_one(plan: &Plan, value: u32) -> bool {
    plan.constants().iter().any(|constant| {
        constant.value().get() == value
            && matches!(constant.constant().data(), mech_core::ValueData::U64(1))
    })
}

fn is_zero(plan: &Plan, value: u32) -> bool {
    plan.constants().iter().any(|constant| {
        constant.value().get() == value
            && matches!(constant.constant().data(), mech_core::ValueData::F64(bits) if bits.bits() == 0)
    })
}

fn predicates(path: &CellPath, pivot: u32, expected: &[(u8, Op)]) -> bool {
    path.predicates.len() == expected.len()
        && expected.iter().all(|&(axis, op)| {
            path.predicates
                .iter()
                .any(|p| p.axis == axis && p.op == op && p.bound == pivot)
        })
}

fn column_update(
    plan: &Plan,
    update: &Replacement,
    normalized: usize,
    projection: usize,
    pivot: u32,
) -> Option<Pointwise<3>> {
    let recipe = CellProgram::derive(plan, &update.source.region)?;
    let mut updated = None;
    let mut unchanged = false;
    for path in &recipe.paths {
        if predicates(path, pivot, &[(0, Op::U64Le)]) {
            if unchanged || path.values.len() != 1 || path.reads.len() != 1
                || !read(path, path.result, update, update.target, &[1, 0])
            {
                return None;
            }
            unchanged = true;
            continue;
        }
        if updated.is_some() || !predicates(path, pivot, &[(0, Op::U64Gt)]) {
            return None;
        }
        // The old cell, row factor and reduced column are the only inputs
        // available in this tile. Bind by coordinates, never by read order.
        let mut slots = Vec::new();
        let mut steps = Vec::new();
        let mut reads = BTreeSet::new();
        for (at, node) in path.values.iter().enumerate() {
            let slot = match *node {
                CellValue::Read(index) => {
                    reads.insert(index);
                    if read(path, at, update, update.target, &[1, 0]) { 0 }
                    else if read(path, at, update, normalized, &[1]) { 1 }
                    else if read(path, at, update, projection, &[0]) { 2 }
                    else { return None }
                }
                CellValue::Binary(op, [a, b]) => {
                    steps.push((op, [*slots.get(a)?, *slots.get(b)?]));
                    2 + steps.len()
                }
                _ => return None,
            };
            slots.push(slot);
        }
        if reads.len() != path.reads.len() {
            return None;
        }
        updated = Some(Pointwise::prove(steps, *slots.get(path.result)?, None)?);
    }
    unchanged.then_some(updated)?
}

fn row_store(plan: &Plan, row: &Replacement, projection: usize, pivot: u32) -> Option<u32> {
    let recipe = CellProgram::derive(plan, &row.source.region)?;
    let mut norm = None;
    let mut coefficient = false;
    for path in &recipe.paths {
        if path.values.len() != 1 {
            return None;
        }
        if read(path, path.result, row, row.target, &[1, 0]) {
            if predicates(path, pivot, &[(1, Op::U64Ne)])
                || predicates(
                    path,
                    pivot,
                    &[(1, Op::U64Eq), (0, Op::U64Ne), (0, Op::U64Le)],
                )
            {
                continue;
            }
            return None;
        }
        if predicates(path, pivot, &[(1, Op::U64Eq), (0, Op::U64Eq)]) {
            let CellValue::Capture(word) = path.values[path.result] else {
                return None;
            };
            if norm.replace(word).is_some() {
                return None;
            }
        } else if !coefficient
            && predicates(
                path,
                pivot,
                &[(1, Op::U64Eq), (0, Op::U64Ne), (0, Op::U64Gt)],
            )
            && read(path, path.result, row, projection, &[0])
        {
            coefficient = true;
        } else {
            return None;
        }
    }
    coefficient.then_some(norm?)
}

fn fixed_rectangle(plan: &Plan, replacement: &Replacement, rows: u64, columns: u64) -> bool {
    replacement.source.extents == [rows, columns]
        && replacement.source.region.output_width == 8
        && replacement.source.count == columns
        && is_one(plan, replacement.source.first)
        && replacement
            .source
            .region
            .rectangle
            .as_ref()
            .and_then(|r| r.fixed())
            .is_some_and(|[first, _, length]| first == 1 && length == rows)
}

/// A speculative summary miss resumes before the root transaction's first
/// mutation. Only the ordinary body can hand off its partially materialized views.
fn replays_before_projection(proof: &Proof, exit: &super::super::numeric_plan::Exit) -> bool {
    proof.action(exit.to).and_then(Operation::summary_after).is_some()
}

pub(in crate::native_artifact) fn exits_with(proof: &Proof, array: usize) -> bool {
    match &proof.result {
        ResultRecipe::Array { array: root } if *root == array => return true,
        ResultRecipe::Frame { arrays, .. } if arrays.iter().any(|&(_, root)| root == array) => {
            return true;
        }
        _ => {}
    }
    proof
        .frames
        .iter()
        .any(|frame| frame.arrays.contains(&Some(array)))
        || proof
            .cold_aliases
            .iter()
            .any(|(_, aliases)| aliases.iter().any(|a| a.array == array))
        || proof
            .exits
            .iter()
            .any(|exit| {
            !replays_before_projection(proof, exit)
                && exit.aliases.iter().any(|&(_, root)| root == array)
        })
}

fn linear_segment(plan: &Plan, proof: &Proof, recipe: &ProjectionConsumers) -> Option<()> {
    let facts = plan.facts();
    let sites = proof.sites.iter().copied().collect::<BTreeSet<_>>();
    let next = |at: usize| -> Option<[Option<u32>; 2]> {
        if let Some(after) = proof.action(at).and_then(Operation::summary_after) {
            Some([Some(after), None])
        } else {
            facts.successors(at as u32).ok()
        }
    };
    let mut previous = recipe.producer;
    let mut seen = BTreeSet::new();
    let mut saw_row = false;
    while previous != recipe.column_update {
        let [Some(at), None] = next(previous)? else {
            return None;
        };
        let at = at as usize;
        if !sites.contains(&at) || !seen.insert(at) {
            return None;
        }
        // Each reached summary has the same predecessor in both schedules.
        // This excludes branches entering after an elided producer or store.
        for &other in &proof.sites {
            if other != previous
                && next(other)?
                    .into_iter()
                    .flatten()
                    .any(|dest| dest as usize == at)
            {
                return None;
            }
        }
        if proof.exits.iter().any(|exit| exit.from == at && !replays_before_projection(proof, exit)) {
            return None;
        }
        match proof.action(at) {
            Some(Operation::Map { .. }) if at == recipe.row_store => saw_row = true,
            Some(Operation::Map { .. }) if at == recipe.column_update => {}
            Some(Operation::Map { replacement })
                if ![recipe.normalized, recipe.data, recipe.upper]
                    .contains(&replacement.target)
                    && (!saw_row || !replacement.arrays.contains(&recipe.upper)) => {}
            Some(Operation::Frame | Operation::ArrayCopy) | None => {}
            _ => return None,
        }
        previous = at;
    }
    if !saw_row {
        return None;
    }
    for value in [recipe.pivot, recipe.norm] {
        if facts
            .definition_sites(value)
            .ok()?
            .iter()
            .any(|d| d.site().is_some_and(|site| seen.contains(&(site as usize))))
        {
            return None;
        }
    }
    Some(())
}

impl ProjectionConsumers {
    pub(in crate::native_artifact) fn derive(plan: &Plan, proof: &Proof) -> Option<Self> {
        proof.actions.iter().find_map(|(site, operation)| {
            let Operation::Map { replacement } = operation else {
                return None;
            };
            Self::from_producer(plan, proof, *site, replacement)
        })
    }

    fn from_producer(
        plan: &Plan,
        proof: &Proof,
        producer: usize,
        projection: &Replacement,
    ) -> Option<Self> {
        let result = projection.target;
        let ArrayStorage::PhaseLocal {
            extents: [1, columns],
            ..
        } = proof.arrays.get(result)?.storage
        else {
            return None;
        };
        if columns < 2
            || projection.source.extents != [1, columns]
            || proof
                .actions
                .iter()
                .filter(|(_, action)| action.replacement_array() == Some(result))
                .count()
                != 1
            || !is_one(plan, projection.source.first)
            || projection.source.count != columns
            || exits_with(proof, result)
        {
            return None;
        }
        let batch = Batch::derive(plan, &projection.source.region)?;
        let predicate = batch.predicate?;
        if predicate.op != Op::U64Gt
            || !predicate.dot_when_true
            || !is_zero(plan, batch.alternative?)
            || !is_one(plan, batch.first)
            || !batch.constant_count
        {
            return None;
        }
        let pivot = predicate.bound;
        let rows = batch.maximum;
        let mut normalized = None;
        let mut data = None;
        for (i, operand) in batch.dot.operands.iter().enumerate() {
            let array = projection.arrays[batch.matrices[operand.matrix]];
            match operand.indices.as_slice() {
                [row] if coordinate(row, 0) => {
                    if normalized.replace((array, i == 0)).is_some() {
                        return None;
                    }
                }
                [row, col] if coordinate(row, 0) && coordinate(col, 1) => {
                    if data.replace(array).is_some() {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        let (normalized, normalized_is_left_operand) = normalized?;
        let data = data?;
        let ArrayStorage::PhaseLocal { extents, .. } = proof.arrays.get(normalized)?.storage else {
            return None;
        };
        if extents != [rows, 1] || rows == 0 || data == result || data == normalized {
            return None;
        }

        // Complete matrix consumers in the current version of this phase.
        let mut consumers = Vec::new();
        for (site, action) in &proof.actions {
            match action {
                Operation::Map { replacement } if replacement.arrays.contains(&result) => {
                    consumers.push((*site, replacement.as_ref()));
                }
                Operation::Reduce { fold } if fold.arrays.contains(&result) => return None,
                Operation::Map { .. }
                | Operation::Reduce { .. }
                | Operation::Frame
                | Operation::ArrayCopy
                | Operation::Fallback => {}
                _ => return None,
            }
        }
        let [(first, upper), (second, update)] = consumers.as_slice() else {
            return None;
        };
        if *first <= producer
            || *second <= *first
            || update.target != data
            || [data, normalized, result].contains(&upper.target)
            || !fixed_rectangle(plan, upper, columns, columns)
            || !fixed_rectangle(plan, update, rows, columns)
            || [data, normalized, upper.target]
                .iter()
                .any(|&root| proof.map_bank(root).is_none())
        {
            return None;
        }
        let norm = row_store(plan, upper, result, pivot)?;
        let update = column_update(plan, update, normalized, result, pivot)?;
        let recipe = Self {
            producer,
            row_store: *first,
            column_update: *second,
            normalized,
            data,
            upper: upper.target,
            pivot,
            norm,
            rows,
            columns,
            normalized_is_left_operand,
            update,
        };
        linear_segment(plan, proof, &recipe)?;
        Some(recipe)
    }
}
