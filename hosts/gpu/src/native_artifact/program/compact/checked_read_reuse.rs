//! Reuse the scalar from a successful checked read on a single incoming path.
//! The earlier read keeps its original checks, source location, and effects.
use super::{
    flow::Flow,
    layout::{Layout, LayoutKind},
    recipes::Recipe,
};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeProgramArtifactPlan as Plan,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_PREFIX_SITES: usize = 32;

pub(super) fn derive<'a>(
    plan: &Plan,
    layout: &Layout,
    flow: &Flow,
    recipes: &[Recipe],
    incoming: &[usize],
    emitted_successors: impl Fn(usize) -> &'a [usize],
) -> BTreeMap<usize, usize> {
    let mut predecessors = vec![Vec::new(); recipes.len()];
    for (site, successors) in flow.successors.iter().enumerate() {
        if flow.reachable[site] {
            for &next in successors {
                predecessors[next].push(site);
            }
        }
    }
    let mut reused = BTreeMap::new();
    for (site, recipe) in recipes.iter().enumerate() {
        let Recipe::Read {
            source,
            index,
            column,
            output,
        } = recipe
        else {
            continue;
        };
        let result = layout.ty(output.get());
        if !flow.reachable[site]
            || flow.skip_action[site]
            || !matches!(result.kind, LayoutKind::Scalar { .. })
        {
            continue;
        }
        let mut cursor = site;
        let mut overwritten = BTreeSet::new();
        for _ in 0..MAX_PREFIX_SITES {
            // Require the same sole incoming edge in both the source and the
            // emitted CFG. A routed continuation or a join can bypass the read.
            let &[previous] = predecessors[cursor].as_slice() else {
                break;
            };
            if cursor == flow.entry
                || incoming[cursor] != 1
                || previous >= cursor
                || !emitted_successors(previous).contains(&cursor)
                || flow.skip_action[previous]
                || flow.complete[previous]
            {
                break;
            }
            let block = &plan.blocks()[previous];
            if !matches!(block.terminator(), Term::Scalar(_)) {
                break;
            }
            let writes = &flow.defs[previous];
            if writes.contains(&source.get())
                || writes.contains(&index.get())
                || column.is_some_and(|column| writes.contains(&column.get()))
            {
                break;
            }
            match &recipes[previous] {
                Recipe::Read {
                    source: earlier_source,
                    index: earlier_index,
                    column: earlier_column,
                    output: earlier,
                } => {
                    if earlier_source == source
                        && earlier_index == index
                        && earlier_column == column
                        && !overwritten.contains(&earlier.get())
                        && layout.ty(earlier.get()) == result
                    {
                        reused.insert(site, layout.slot(earlier.get()));
                        break;
                    }
                }
                Recipe::Length { .. } => {}
                Recipe::Aggregate(_)
                    if writes
                        .iter()
                        .all(|&value| layout.ty(value).owners.is_empty()) => {}
                Recipe::None
                    if matches!(
                        block.action(),
                        Action::Scalar(Scalar::None | Scalar::Primitive { .. })
                    ) => {}
                _ => break,
            }
            overwritten.extend(writes.iter().copied());
            cursor = previous;
        }
    }
    reused
}
