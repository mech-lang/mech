//! Delay a projected array's ownership until a scalar branch selects its use.
//! The descriptor and its checked projection remain at the original source site.
use super::{OwnerFlow, contains};
use crate::native_artifact::program::compact::{
    flow::Flow,
    layout::{Layout, LayoutKind},
    recipes::Recipe,
};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch,
    NativeProgramArtifactPlan as Plan, NativeScalarAggregateAction as Aggregate,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_PREFIX_SITES: usize = 32;

#[derive(Default)]
pub(in crate::native_artifact::program::compact) struct ProjectedOwners {
    pub deferred: BTreeMap<usize, usize>,
    pub acquisitions: BTreeMap<(usize, usize), Vec<(usize, usize)>>,
}

impl OwnerFlow {
    pub(in crate::native_artifact::program::compact) fn defer_projected_owners(
        &self,
        plan: &Plan,
        layout: &Layout,
        flow: &Flow,
        recipes: &[Recipe],
        transfers: &[Vec<(usize, usize)>],
        incoming: &[usize],
        routed: &BTreeSet<usize>,
    ) -> ProjectedOwners {
        let mut projected = ProjectedOwners::default();
        for (first, recipe) in recipes.iter().enumerate() {
            let Recipe::Aggregate(Aggregate::Project { output, .. }) = recipe else {
                continue;
            };
            let &[(destination, source)] = self.copies[first].as_slice() else {
                continue;
            };
            let Term::Scalar(Branch::Jump(next)) = plan.blocks()[first].terminator() else {
                continue;
            };
            if !matches!(layout.ty(output.get()).kind, LayoutKind::Array { .. })
                || flow.skip_action[first]
                || routed.contains(&first)
                || self.definitions[first].contains(&source)
                || self.post_uses[first].contains(&destination)
                || !self.live_at_entry(first, self.slots[source])
                || !transfers[first].is_empty()
            {
                continue;
            }
            let mut previous = first;
            let mut site = next as usize;
            for _ in 0..MAX_PREFIX_SITES {
                // A single actual predecessor ensures that the checked projection
                // ran on every path to the branch. Keep its exact source home
                // alive through settlement, including the branch's common retire.
                if site <= previous
                    || site == flow.entry
                    || incoming[site] != 1
                    || routed.contains(&site)
                    || self.definitions[site].contains(&source)
                    || self.definitions[site].contains(&destination)
                    || self.reads[site].contains(&destination)
                    || self.post_uses[site].contains(&destination)
                    || !self.live_after(site, self.slots[source])
                    || transfers[site]
                        .iter()
                        .any(|&(_, from)| from == self.slots[source])
                {
                    break;
                }
                let block = &plan.blocks()[site];
                // None of these actions tests exclusivity or acquires storage.
                // A scalar read keeps its bounds check and failure site. The
                // checks above exclude reads of the pending destination and
                // keep the source claim live, even if the arrays alias.
                let pure = match &recipes[site] {
                    Recipe::Aggregate(Aggregate::Project { .. } | Aggregate::Observe { .. }) => {
                        true
                    }
                    Recipe::Read { source, output, .. } => {
                        matches!(layout.ty(source.get()).kind, LayoutKind::Array { .. })
                            && matches!(layout.ty(output.get()).kind, LayoutKind::Scalar { .. })
                    }
                    Recipe::None => matches!(
                        block.action(),
                        Action::Scalar(Scalar::None | Scalar::Primitive { .. })
                    ),
                    _ => false,
                };
                if !pure {
                    break;
                }
                match block.terminator() {
                    Term::Scalar(Branch::Jump(next)) => {
                        previous = site;
                        site = next as usize;
                    }
                    Term::Scalar(
                        Branch::Branch { yes, no, .. } | Branch::LiteralBranch { yes, no, .. },
                    ) => {
                        let yes = yes as usize;
                        let no = no as usize;
                        let next = match (
                            contains(&self.live_in[yes], destination),
                            contains(&self.live_in[no], destination),
                        ) {
                            (true, false) => yes,
                            (false, true) => no,
                            _ => break,
                        };
                        projected.deferred.insert(first, self.slots[destination]);
                        projected
                            .acquisitions
                            .entry((site, next))
                            .or_default()
                            .push((self.slots[destination], self.slots[source]));
                        break;
                    }
                    _ => break,
                }
            }
        }
        projected
    }
}

/// The checked projection has already copied the descriptor. This is
/// the reference-count work left on the branch which consumes it.
pub(in crate::native_artifact::program::compact) struct Acquisition {
    pub destination: usize,
    pub source: usize,
    pub transfer: bool,
}

impl ProjectedOwners {
    /// An owner which dies on this exact edge can supply one reference.
    /// Keep the source slot until the last copy, retaining earlier aliases.
    /// Distinct slots can name the same backing and each owns its own claim.
    pub(in crate::native_artifact::program::compact) fn settle_edge<'a>(
        &'a self,
        edge: (usize, usize),
        retiring: &'a mut Vec<usize>,
    ) -> impl Iterator<Item = Acquisition> + 'a {
        let copies = self.acquisitions.get(&edge).map_or(&[][..], Vec::as_slice);
        // A projected destination is live at this successor by construction.
        debug_assert!(copies.iter().all(|(to, _)| !retiring.contains(to)));
        copies
            .iter()
            .enumerate()
            .map(move |(i, &(destination, source))| {
                let mut transfer = false;
                if !copies[i + 1..].iter().any(|&(_, from)| from == source)
                    && let Some(index) = retiring.iter().position(|&slot| slot == source)
                {
                    retiring.remove(index);
                    transfer = true;
                }
                Acquisition {
                    destination,
                    source,
                    transfer,
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dying_projection_source_transfers_once_on_its_selected_edge() {
        let mut plan = ProjectedOwners::default();
        plan.acquisitions
            .insert((4, 5), vec![(20, 1), (21, 2), (22, 1), (23, 3)]);
        // 1 fans out, 2 remains live and 3 is retired alongside unrelated slots.
        let mut retired = vec![4, 1, 7, 3, 6];
        assert_eq!(plan.settle_edge((4, 6), &mut retired).count(), 0);
        assert_eq!(retired, [4, 1, 7, 3, 6]);
        let actions: Vec<_> = plan
            .settle_edge((4, 5), &mut retired)
            .map(|a| (a.destination, a.source, a.transfer))
            .collect();
        assert_eq!(
            actions,
            [(20, 1, false), (21, 2, false), (22, 1, true), (23, 3, true)]
        );
        assert_eq!(retired, [4, 7, 6]);
        // The same copies cannot move anything when the sources stay live.
        assert!(plan.settle_edge((4, 5), &mut retired).all(|a| !a.transfer));
    }
}
