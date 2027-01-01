//! Two source rows can share one traversal only when every control word is
//! lane-uniform and every varying array has a proved read or private write.
use super::{Region, banks, matrix, rows, seed_banks};
use crate::native_artifact::program::prepare::{
    PreparedNativeProgram, numeric_binary::Kind, readonly_numeric::Operation,
};
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as Frame, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeMatchValue as Value,
    NativeProgramFacts, NativeProgramReadRole as Read, NativeScalarKind, NativeScalarOp,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, serde::Serialize)]
pub(in crate::native_artifact) struct FinalPointwise {
    pub producer: u32,
    pub push: u32,
}

#[derive(serde::Serialize)]
pub(in crate::native_artifact) struct Pairing {
    /// The same cell of the next pinned row is this many bytes away.
    pub row_read_strides: BTreeMap<u32, i32>,
    pub scratch_cells: u64,
    pub final_pointwise: Option<FinalPointwise>,
}

pub(super) fn packed_float(op: NativeScalarOp) -> bool {
    use NativeScalarOp::*;
    matches!(op, F64Add | F64Sub | F64Mul | F64Div | F64Neg | F64Sqrt)
}

fn exact_private_source(
    prepared: &PreparedNativeProgram,
    facts: &NativeProgramFacts<'_>,
    mut value: Value,
    before: u32,
    private: &BTreeSet<u32>,
) -> bool {
    let mut use_site = before;
    let frames = &prepared.metadata().buffer_frames;
    while !private.contains(&value.get()) {
        let Ok([definition]) = facts.definition_sites(value.get()) else {
            return false;
        };
        let Some(site) = definition.site() else {
            return false;
        };
        if facts.strictly_dominates(site, use_site).ok() != Some(true) {
            return false;
        }
        let copy = frames
            .action(site as usize)
            .and_then(|action| match action.operation() {
                Frame::Copy { source, output } if *output == value => Some(*source),
                _ => None,
            });
        let Some(source) = copy.or_else(|| facts.unique_identity_copy(value)) else {
            return false;
        };
        value = source;
        use_site = site;
    }
    true
}

pub(in crate::native_artifact) fn prove(
    prepared: &PreparedNativeProgram,
    root: &Region,
    banks: &banks::Layout,
) -> Option<Pairing> {
    let [length, lane] = root.block_extents;
    if length == 0 || lane != 1 || root.count < 2 || root.extents != [length, root.count] {
        return None;
    }
    let m = prepared.metadata();
    let plan = prepared.plan();
    let facts = plan.facts();
    let Loop::Collection(outer) = &plan.iterations()[root.iteration as usize] else {
        return None;
    };
    let element = outer.element()?;
    let seeds = seed_banks::derive(prepared, root, banks, true);
    // Pair storage has no initial scalar snapshot. Every writable child bank
    // must have the existing complete-overwrite certificate and seed loan.
    if banks.children.is_empty()
        || banks.children.iter().any(|&(_, _, bank)| {
            seeds.reused.get(&bank).is_none_or(|seed_bank| {
                !seeds
                    .overwritten
                    .values()
                    .any(|seed| seed.bank == *seed_bank)
            })
        })
    {
        return None;
    }

    let mut row_reads = BTreeSet::new();
    let mut replaced = BTreeSet::new();
    let mut row_strides = BTreeMap::new();
    for (map, bridge) in root.maps.iter().zip(&root.map_bridges) {
        if let Some(seed) = seeds.overwritten.get(&map.entry) {
            replaced.extend(seed.sites.iter().copied());
        } else {
            let row = rows::prove(&facts, root, banks, map, bridge)?;
            row_reads.insert(map.region.reads[0].site);
            row_strides.insert(map.output, i32::try_from(row.columns.checked_mul(8)?).ok()?);
            replaced.extend(row.sites);
        }
    }
    // The row number is allowed to affect only the two pinned addresses for
    // a row loan. Captured scalars, indices, tags and branches are common.
    if row_reads.is_empty()
        || facts
            .read_roles(element)
            .ok()?
            .iter()
            .any(|r| !matches!(r, Read::Action(site) if row_reads.contains(site)))
    {
        return None;
    }

    let mut row_read_strides = BTreeMap::new();
    let mut private = BTreeSet::new();
    let mut child_sites = BTreeSet::new();
    for child in &root.children {
        let tail = &m.closed_tails.regions[child.region];
        let proof = tail.numeric.as_ref()?;
        private.insert(tail.tail.result().get());
        for &(site, ref operation) in &proof.actions {
            match operation {
                Operation::Read { .. } | Operation::CellRead { .. } => {
                    let Action::LibraryCall { operands, .. } = plan.blocks()[site].action() else {
                        return None;
                    };
                    let stride = *row_strides.get(&operands.first()?.get())?;
                    row_read_strides.insert(site as u32, stride);
                }
                Operation::Write { array, .. } | Operation::CellWrite { array, .. } => {
                    // A replacement on any other array would change a shared
                    // view or leave an unsupported lane-varying descriptor.
                    if !banks
                        .children
                        .iter()
                        .any(|&(owner, at, _)| owner == child.region && at == *array)
                    {
                        return None;
                    }
                }
                Operation::Frame
                | Operation::Aggregate
                | Operation::ArrayCopy
                | Operation::Length { .. } => {}
                _ => return None,
            }
            child_sites.insert(site as u32);
        }
    }
    if row_read_strides.is_empty() {
        return None;
    }

    let is_float = |value: Value| {
        plan.values()[value.get() as usize].scalar_kind() == Some(NativeScalarKind::F64)
    };
    for &site in &root.sites {
        if replaced.contains(&site) {
            continue;
        }
        let block = &plan.blocks()[site as usize];
        if let Term::Scalar(Branch::LiteralBranch { left, right, .. }) = block.terminator()
            && (is_float(left) || is_float(right))
        {
            return None;
        }
        if let Action::Scalar(Scalar::Primitive {
            op,
            operands,
            output,
        }) = block.action()
            && (is_float(*output) || operands.iter().copied().any(is_float))
            && *op != NativeScalarOp::F64RequireFinite
            && !packed_float(*op)
        {
            return None;
        }
    }
    // Parent pointwise operators require exact packed operands and output.
    // Process the proved order so later operators can consume their banks.
    for &site in &root.order {
        if replaced.contains(&site) || child_sites.contains(&site) {
            continue;
        }
        match plan.blocks()[site as usize].action() {
            Action::LibraryCall {
                operands,
                output,
                template,
            } => {
                if template.primitive() == super::Primitive::MatrixRequireFinite {
                    // Generator admission restricts this to the sole use of
                    // a private pointwise result. Check both packed lanes.
                    if operands.len() != 1 || !private.contains(&operands[0].get()) {
                        return None;
                    }
                    private.insert(output.get());
                } else if let Some(op) = m.numeric_binary.at(site as usize) {
                    if !matches!(op.kind, Kind::Elementwise(_))
                        || matrix(plan.values()[output.get() as usize].definition().body())
                            != Some(root.block_extents)
                        || operands.len() != 2
                        || operands.iter().any(|&operand| {
                            matrix(plan.values()[operand.get() as usize].definition().body())
                                != Some(root.block_extents)
                                || !exact_private_source(prepared, &facts, operand, site, &private)
                        })
                    {
                        return None;
                    }
                    private.insert(output.get());
                } else if m.buffer_frames.action(site as usize).is_none()
                    && m.scalar_aggregates.action(site as usize).is_none()
                {
                    return None;
                }
            }
            Action::CollectionPush { collection, value } => {
                if *collection != root.collection
                    || !exact_private_source(prepared, &facts, *value, site, &private)
                {
                    return None;
                }
            }
            _ => {}
        }
    }

    let scratch_cells = banks.elements.checked_mul(2)?;
    (scratch_cells <= isize::MAX as u64 / 8).then_some(Pairing {
        row_read_strides,
        scratch_cells,
        final_pointwise: final_pointwise(prepared, root),
    })
}

fn final_pointwise(prepared: &PreparedNativeProgram, root: &Region) -> Option<FinalPointwise> {
    let plan = prepared.plan();
    let push = plan.collections()[root.collection as usize].push();
    let Action::CollectionPush { value, .. } = plan.blocks()[push as usize].action() else {
        return None;
    };
    let facts = plan.facts();
    let (result, producer) = seed_banks::sole_definition(
        prepared, &facts, *value, Read::Action(push), push,
    )?;
    let numeric = prepared.metadata().numeric_binary.at(producer as usize)?;
    if numeric.output != result.get()
        || !matches!(numeric.kind, Kind::Elementwise(op) if packed_float(op))
        || !root.order.contains(&producer)
    {
        return None;
    }

    // Move a speculative pointwise operation only across identity roles.
    // Both the operands and the eventual collection write remain private.
    let mut at = producer;
    for _ in &root.order {
        let Term::Scalar(Branch::Jump(next)) = plan.blocks()[at as usize].terminator() else {
            return None;
        };
        if next == push {
            return Some(FinalPointwise { producer, push });
        }
        if !root.order.contains(&next) {
            return None;
        }
        let block = &plan.blocks()[next as usize];
        let identity = matches!(block.action(), Action::Scalar(Scalar::None | Scalar::Copy { .. }))
            || prepared.metadata().buffer_frames.action(next as usize).is_some_and(|action| {
                matches!(action.operation(), Frame::Copy { .. })
            });
        if !identity {
            return None;
        }
        at = next;
    }
    None
}
