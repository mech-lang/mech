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
                // These actions may check tags or compute scalars. They do
                // not test exclusivity, allocate, or dereference an array.
                let pure = match &recipes[site] {
                    Recipe::Aggregate(Aggregate::Project { .. } | Aggregate::Observe { .. }) => {
                        true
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
