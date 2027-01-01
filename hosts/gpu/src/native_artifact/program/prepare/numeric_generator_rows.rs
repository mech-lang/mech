//! A nonescaping range of cells from one pinned F64 row.
use super::{banks, numeric_phase::matrix_maps::MatrixMap, *};
use mech_engine::native_artifact::NativeProgramFacts;

pub(in crate::native_artifact) struct Row {
    pub matrix: u32,
    pub columns: u64,
    pub first_column: u64,
    pub visits: u64,
    pub previous_limit: u64,
    pub sites: BTreeSet<u32>,
}

pub(in crate::native_artifact) fn prove(
    facts: &NativeProgramFacts<'_>,
    parent: &Region,
    banks: &banks::Layout,
    map: &MatrixMap,
    bridge: &[u32],
) -> Option<Row> {
    let plan = facts.plan();
    let inner = &map.region;
    let [read] = inner.reads.as_slice() else {
        return None;
    };
    if inner.steps != [read.site]
        || inner.result != read.output
        || read.indices != [parent.element, inner.element]
        || !inner.nested.is_empty()
        || inner.rectangle.is_some()
        || inner.reduction.is_some()
        || inner.body.iter().any(|&site| {
            !matches!(
                plan.blocks()[site as usize].terminator(),
                Term::Scalar(Branch::Jump(_))
            )
        })
    {
        return None;
    }
    // The admitted generator checks this input's shape and full address span,
    // and keeps it pinned and disjoint from both writable banks until finish.
    let matrix = inner.matrices.get(read.matrix)?.value;
    let input = banks.inputs.iter().find(|input| input.value == matrix)?;
    let first = plan
        .constants()
        .iter()
        .find(|c| c.value().get() == map.first)?;
    let first_column = constant(plan, first.value())?.checked_sub(1)?;
    if first_column.checked_add(map.count)? > input.extents[1]
        || parent.start.checked_sub(1)?.checked_add(parent.count)? > input.extents[0]
    {
        return None;
    }
    let [binding] = facts.definition_sites(parent.element).ok()? else {
        return None;
    };
    if !facts.strictly_dominates(binding.site()?, map.entry).ok()? {
        return None;
    }

    let (_, result) = row_result(facts, map)?;
    let uses = facts.read_roles(result).ok()?;
    if uses.is_empty() || !uses.iter().all(|role| {
        let Read::Action(site) = *role else { return false };
        parent.sites.binary_search(&site).is_ok()
            && matches!(plan.blocks()[site as usize].action(),
                Action::LibraryCall { template, operands, .. }
                if matches!(template.primitive(), Primitive::MatrixCellAccess | Primitive::MatrixScalarAccess)
                    && operands.first() == Some(&result))
    }) {
        return None;
    }

    let sites = replacement_sites(facts, map, bridge)?;
    let visits = map.count.checked_add(1)?;
    let previous_limit = parent.count.checked_sub(1)?.checked_mul(visits)?;
    previous_limit.checked_add(visits)?;
    Some(Row {
        matrix,
        columns: input.extents[1],
        first_column,
        visits,
        previous_limit,
        sites,
    })
}

pub(super) fn replacement_sites(
    facts: &NativeProgramFacts<'_>,
    map: &MatrixMap,
    bridge: &[u32],
) -> Option<BTreeSet<u32>> {
    // Keep alternate parent branches and the original continuation.
    let sites: BTreeSet<_> = map.source_sites().chain(bridge.iter().copied()).collect();
    let terminal = *map.completion.last()?;
    for &site in &sites {
        if site != map.entry
            && facts
                .predecessors(site)
                .ok()?
                .iter()
                .any(|p| !sites.contains(p))
        {
            return None;
        }
        if facts
            .successors(site)
            .ok()?
            .into_iter()
            .flatten()
            .any(|next| !sites.contains(&next) && !(site == terminal && next == map.after))
        {
            return None;
        }
    }
    Some(sites)
}

/// A materialized row and its shape-only transpose share one bank only
/// while the original row's sole consumer is that exact transpose.
pub(super) fn row_result(
    facts: &NativeProgramFacts<'_>,
    map: &MatrixMap,
) -> Option<(Value, Value)> {
    let plan = facts.plan();
    let raw = plan.collections()[map.region.collection as usize].output();
    let result = if let Some(t) = &map.region.transpose {
        let Action::LibraryCall {
            template,
            operands,
            output,
            ..
        } = plan.blocks()[t.transpose as usize].action()
        else {
            return None;
        };
        if t.continuation != [t.transpose]
            || template.primitive() != Primitive::MatrixTranspose
            || operands[..] != [raw]
            || facts.read_roles(raw).ok()? != [Read::Action(t.transpose)]
        {
            return None;
        }
        *output
    } else {
        raw
    };
    (result.get() == map.output).then_some((raw, result))
}
