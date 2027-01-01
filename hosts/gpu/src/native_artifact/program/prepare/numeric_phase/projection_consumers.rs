//! Prove which consumers can share an ordered column reduction. Storage
//! adapters decide separately whether they can publish the resulting banks.
use super::super::{
    numeric_maps::dots::{Batch, CellPath, CellProgram, CellValue, Expr, Index},
    numeric_plan::Operation,
    readonly_numeric::{ArrayStorage, Proof, ResultRecipe},
};
use super::{matrix_maps::Replacement, pointwise::Pointwise};
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarOp as Op};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::native_artifact) enum Columns {
    All,
    After(u32),
}

pub(in crate::native_artifact) struct ColumnReduction {
    pub producer: usize,
    pub result: usize,
    pub factor: usize,
    pub data: usize,
    pub domain: Columns,
    pub rows: u64,
    pub columns: u64,
    pub factor_first: bool,
}

pub(in crate::native_artifact) struct MaskedStore {
    pub site: usize,
    pub target: usize,
    pub height: u64,
    pub row: u32,
    pub diagonal: Option<u32>,
}

pub(in crate::native_artifact) struct Mutation {
    pub site: usize,
    pub expression: Pointwise<3>,
}

pub(in crate::native_artifact) struct ReductionGroup {
    pub reduction: ColumnReduction,
    pub stores: Vec<MaskedStore>,
    pub mutation: Option<Mutation>,
    // The last reached use is the emission point. Source site numbers are
    // identifiers and have no significance for execution order.
    pub sites: Vec<usize>,
    pub last: usize,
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

// A comparison partitions an axis into positions before, at or after the
// bound. Intersect all predicates, including redundant or reordered tests.
const LT: u8 = 1;
const EQ: u8 = 2;
const GT: u8 = 4;
const ALL: u8 = LT | EQ | GT;

fn relation(op: Op) -> Option<u8> {
    Some(match op {
        Op::U64Lt => LT,
        Op::U64Le => LT | EQ,
        Op::U64Eq => EQ,
        Op::U64Ne => LT | GT,
        Op::U64Ge => EQ | GT,
        Op::U64Gt => GT,
        _ => return None,
    })
}

fn axes(path: &CellPath, bounds: [Option<u32>; 2]) -> Option<[u8; 2]> {
    let mut masks = [ALL; 2];
    for predicate in &path.predicates {
        let axis = predicate.axis as usize;
        if *bounds.get(axis)? != Some(predicate.bound) {
            return None;
        }
        masks[axis] &= relation(predicate.op)?;
    }
    (!masks.contains(&0)).then_some(masks)
}

impl ColumnReduction {
    fn prove(plan: &Plan, proof: &Proof, producer: usize, map: &Replacement) -> Option<Self> {
        let result = map.target;
        let ArrayStorage::PhaseLocal {
            extents: [1, columns],
            ..
        } = proof.arrays.get(result)?.storage
        else {
            return None;
        };
        if columns < 2
            || map.source.extents != [1, columns]
            || !is_one(plan, map.source.first)
            || map.source.count != columns
            || !map.source.shape_guards.is_empty()
            || map.arrays.contains(&result)
        {
            return None;
        }
        let batch = Batch::derive(plan, &map.source.region)?;
        if !is_one(plan, batch.first) || !batch.constant_count {
            return None;
        }
        let domain = match batch.predicate {
            None if batch.alternative.is_none() => Columns::All,
            Some(p)
                if ((p.op == Op::U64Gt && p.dot_when_true)
                    || (p.op == Op::U64Le && !p.dot_when_true))
                    && is_zero(plan, batch.alternative?) =>
            {
                Columns::After(p.bound)
            }
            _ => return None,
        };
        let rows = batch.maximum;
        let mut factor = None;
        let mut data = None;
        for (i, operand) in batch.dot.operands.iter().enumerate() {
            let root = *map.arrays.get(*batch.matrices.get(operand.matrix)?)?;
            match operand.indices.as_slice() {
                [row] if coordinate(row, 0) && factor.is_none() => factor = Some((root, i == 0)),
                [row, col] if coordinate(row, 0) && coordinate(col, 1) && data.is_none() => {
                    data = Some(root);
                }
                _ => return None,
            }
        }
        let (factor, factor_first) = factor?;
        let data = data?;
        let readable = |root: usize, extents| {
            let array = proof.arrays.get(root)?;
            if array.width != 8 || array.appends {
                return None;
            }
            if array.immutable_capture() {
                return Some(());
            }
            proof
                .map_banks
                .iter()
                .find(|b| b.array == root && b.extents == extents)?;
            Some(())
        };
        if rows == 0
            || data == factor
            || rows.checked_mul(columns)?.checked_mul(8)? > isize::MAX as u64
        {
            return None;
        }
        readable(factor, [rows, 1])?;
        readable(data, [rows, columns])?;
        Some(Self {
            producer,
            result,
            factor,
            data,
            domain,
            rows,
            columns,
            factor_first,
        })
    }
}

impl MaskedStore {
    fn prove(
        plan: &Plan,
        site: usize,
        map: &Replacement,
        reduction: &ColumnReduction,
    ) -> Option<Self> {
        let program = CellProgram::derive(plan, &map.source.region)?;
        let row = program
            .paths
            .iter()
            .flat_map(|p| &p.predicates)
            .find(|p| p.axis == 1)?
            .bound;
        let bound = match reduction.domain {
            Columns::After(cutoff) => Some(cutoff),
            Columns::All => None,
        };
        // Classify every rectangle by effect. A row may copy an entire
        // reduction, a suffix alone, or a suffix and an independent scalar.
        let mut covered = [0u8; 3];
        let mut diagonal = None;
        for path in &program.paths {
            let [columns, rows] = axes(path, [bound, Some(row)])?;
            if path.values.len() != 1 {
                return None;
            }
            for (i, mask) in [LT, EQ, GT].into_iter().enumerate() {
                if rows & mask == 0 {
                    continue;
                }
                if covered[i] & columns != 0 {
                    return None;
                }
                covered[i] |= columns;
                let active = if bound.is_some() { GT } else { ALL };
                if mask == EQ && columns & active != 0 {
                    if columns & !active != 0
                        || path.reads.len() != 1
                        || !read(path, path.result, map, reduction.result, &[0])
                    {
                        return None;
                    }
                } else if mask == EQ && columns == EQ && path.reads.is_empty() {
                    let CellValue::Capture(word) = *path.values.get(path.result)? else {
                        return None;
                    };
                    if diagonal.replace(word).is_some() {
                        return None;
                    }
                } else if path.reads.len() != 1
                    || !read(path, path.result, map, map.target, &[1, 0])
                {
                    return None;
                }
            }
        }
        (covered == [ALL; 3]).then_some(Self {
            site,
            target: map.target,
            height: map.source.extents[0],
            row,
            diagonal,
        })
    }
}

impl Mutation {
    fn prove(
        plan: &Plan,
        site: usize,
        map: &Replacement,
        reduction: &ColumnReduction,
    ) -> Option<Self> {
        let program = CellProgram::derive(plan, &map.source.region)?;
        let (cutoff, active) = match reduction.domain {
            Columns::After(word) => (Some(word), GT),
            Columns::All => (None, ALL),
        };
        let mut covered = 0;
        let mut expression = None;
        for path in &program.paths {
            let [cols, _] = axes(path, [cutoff, None])?;
            if covered & cols != 0 {
                return None;
            }
            covered |= cols;
            if cols & active == 0 {
                if path.values.len() != 1
                    || path.reads.len() != 1
                    || !read(path, path.result, map, map.target, &[1, 0])
                {
                    return None;
                }
                continue;
            }
            if cols != active || expression.is_some() {
                return None;
            }
            // Binding to these coordinates proves that no store can destroy
            // a source for another cell or for a future column reduction.
            let mut slots = Vec::new();
            let mut steps = Vec::new();
            let mut reads = BTreeSet::new();
            for (at, node) in path.values.iter().enumerate() {
                let slot = match *node {
                    CellValue::Read(index) => {
                        reads.insert(index);
                        if read(path, at, map, map.target, &[1, 0]) {
                            0
                        } else if read(path, at, map, reduction.factor, &[1]) {
                            1
                        } else if read(path, at, map, reduction.result, &[0]) {
                            2
                        } else {
                            return None;
                        }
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
            expression = Some(Pointwise::prove(steps, *slots.get(path.result)?, None)?);
        }
        (covered == ALL).then_some(Self {
            site,
            expression: expression?,
        })
    }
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
    proof
        .action(exit.to)
        .and_then(Operation::summary_after)
        .is_some()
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
        || proof.exits.iter().any(|exit| {
            !replays_before_projection(proof, exit)
                && exit.aliases.iter().any(|&(_, root)| root == array)
        })
}

/// Deferring a producer to the last consumer is legal only within a
/// single-entry linear part of the summarized CFG. A write may pass over
/// an independent map but cannot pass an observer of its destination.
fn lifetime(
    plan: &Plan,
    proof: &Proof,
    reduction: &ColumnReduction,
    mut uses: BTreeMap<usize, usize>,
    captures: BTreeSet<u32>,
) -> Option<Vec<usize>> {
    let facts = plan.facts();
    let sites: BTreeSet<_> = proof.sites.iter().copied().collect();
    let next = |at: usize| -> Option<[Option<u32>; 2]> {
        if let Some(after) = proof.action(at).and_then(Operation::summary_after) {
            Some([Some(after), None])
        } else {
            facts.successors(at as u32).ok()
        }
    };
    let mut predecessors = BTreeMap::<usize, BTreeSet<usize>>::new();
    for &site in &sites {
        for dest in next(site)?.into_iter().flatten() {
            predecessors.entry(dest as usize).or_default().insert(site);
        }
    }
    let mut previous = reduction.producer;
    let mut seen = BTreeSet::from([previous]);
    let mut writes = BTreeSet::new();
    let mut ordered = vec![previous];
    let mut skipped = BTreeSet::new();
    while !uses.is_empty() {
        let [Some(at), None] = next(previous)? else {
            return None;
        };
        let at = at as usize;
        if !sites.contains(&at)
            || !seen.insert(at)
            || predecessors.get(&at)? != &BTreeSet::from([previous])
            || proof
                .exits
                .iter()
                .any(|exit| exit.from == at && !replays_before_projection(proof, exit))
        {
            return None;
        }
        match proof.action(at) {
            Some(Operation::Map { replacement }) => {
                if replacement.arrays.iter().any(|root| writes.contains(root)) {
                    return None;
                }
                if let Some(target) = uses.remove(&at) {
                    if target != replacement.target || !writes.insert(target) {
                        return None;
                    }
                    ordered.push(at);
                } else if [reduction.data, reduction.factor, reduction.result]
                    .contains(&replacement.target)
                    || writes.contains(&replacement.target)
                    || uses.values().any(|&root| root == replacement.target)
                {
                    return None;
                }
                skipped.extend(replacement.source.source_sites());
            }
            Some(Operation::Frame | Operation::ArrayCopy) | None => {}
            _ => return None,
        }
        previous = at;
    }
    for word in captures {
        if facts.definition_sites(word).ok()?.iter().any(|d| {
            d.site()
                .is_some_and(|s| seen.contains(&(s as usize)) || skipped.contains(&s))
        }) {
            return None;
        }
    }
    Some(ordered)
}

impl ReductionGroup {
    pub fn derive(plan: &Plan, proof: &Proof) -> Option<Self> {
        proof.actions.iter().find_map(|(site, operation)| {
            let Operation::Map { replacement } = operation else {
                return None;
            };
            let reduction = ColumnReduction::prove(plan, proof, *site, replacement)?;
            Self::consume(plan, proof, reduction)
        })
    }

    fn consume(plan: &Plan, proof: &Proof, reduction: ColumnReduction) -> Option<Self> {
        let result = reduction.result;
        if exits_with(proof, result)
            || proof.actions.iter().any(|(site, op)| {
                *site != reduction.producer && op.replacement_array() == Some(result)
            })
        {
            return None;
        }
        let mut stores = Vec::new();
        let mut mutation = None;
        let mut uses = BTreeMap::new();
        let mut targets = BTreeSet::from([result, reduction.factor]);
        let mut captures = BTreeSet::new();
        if let Columns::After(word) = reduction.domain {
            captures.insert(word);
        }
        for &(site, ref action) in &proof.actions {
            let map = match action {
                Operation::Map { replacement } if replacement.arrays.contains(&result) => {
                    replacement
                }
                Operation::Reduce { fold } if fold.arrays.contains(&result) => return None,
                Operation::Map { .. }
                | Operation::Reduce { .. }
                | Operation::Frame
                | Operation::ArrayCopy
                | Operation::Fallback => continue,
                _ => return None,
            };
            let [rows, columns] = map.source.extents;
            let array = proof.arrays.get(map.target)?;
            let bank = proof.map_banks.iter().find(|b| b.array == map.target)?;
            if !targets.insert(map.target)
                || !array.writable
                || array.appends
                || array.width != 8
                || !matches!(
                    array.storage,
                    ArrayStorage::TaggedCarrier { .. } | ArrayStorage::Carrier { .. }
                )
                || rows == 0
                || columns != reduction.columns
                || bank.extents != [rows, columns]
                || bank.elements != rows.checked_mul(columns)?
                || !fixed_rectangle(plan, map, rows, columns)
                || !map.source.shape_guards.is_empty()
            {
                return None;
            }
            uses.insert(site, map.target);
            if map.target == reduction.data {
                if rows != reduction.rows {
                    return None;
                }
                mutation = Some(Mutation::prove(plan, site, map, &reduction)?);
            } else {
                let store = MaskedStore::prove(plan, site, map, &reduction)?;
                captures.insert(store.row);
                captures.extend(store.diagonal);
                stores.push(store);
            }
        }
        if uses.is_empty() {
            return None;
        }
        let sites = lifetime(plan, proof, &reduction, uses, captures)?;
        let last = *sites.last()?;
        Some(Self {
            reduction,
            stores,
            mutation,
            sites,
            last,
        })
    }

    /// Only the two-bank journal and triangular first-write adapter need
    /// this layout. The private phase consumes the whole group directly.
    pub fn paired(&self, proof: &Proof) -> Option<ProjectionConsumers> {
        let r = &self.reduction;
        let Columns::After(pivot) = r.domain else {
            return None;
        };
        let [store] = self.stores.as_slice() else {
            return None;
        };
        let mutation = self.mutation.as_ref()?;
        if store.height != r.columns
            || store.row != pivot
            || self.last != mutation.site
            || !matches!(
                proof.arrays.get(r.factor)?.storage,
                ArrayStorage::PhaseLocal { .. }
            )
        {
            return None;
        }
        Some(ProjectionConsumers {
            producer: r.producer,
            row_store: store.site,
            column_update: mutation.site,
            normalized: r.factor,
            data: r.data,
            upper: store.target,
            pivot,
            norm: store.diagonal?,
            rows: r.rows,
            columns: r.columns,
            normalized_is_left_operand: r.factor_first,
            update: mutation.expression.clone(),
        })
    }
}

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

impl ProjectionConsumers {
    pub(in crate::native_artifact) fn derive(plan: &Plan, proof: &Proof) -> Option<Self> {
        ReductionGroup::derive(plan, proof)?.paired(proof)
    }
}
