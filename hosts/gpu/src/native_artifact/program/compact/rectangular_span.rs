//! Exact source interval for a complete one-based rectangular collection.
use super::collections::one_based_end;
use crate::native_artifact::program::prepare::numeric_maps::Region;
use mech_engine::native_artifact::{
    NativeCollectionSource, NativeControlLoop as Loop, NativeIterationAction as Action,
    NativeIterationTerminator as Terminator, NativeMatchAction as Scalar,
    NativeMatchTerminator as Term, NativeMatchValue as Id, NativeProgramArtifactPlan as Plan,
};
use mech_engine::{ComprehensionKind, MatrixBlockRows};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(super) enum RowCount {
    Fixed(u64),
    InputElements(Id),
}

pub(super) struct RectangleSpan {
    pub entry: usize,
    pub exit: usize,
    pub sites: BTreeSet<usize>,
    pub finish: usize,
    pub output: Id,
    pub ends: [u32; 2],
    pub declared_rows: Option<RowCount>,
}

pub(super) fn jump(plan: &Plan, site: usize) -> Option<usize> {
    let Terminator::Scalar(Term::Jump(next)) = plan.blocks().get(site)?.terminator() else {
        return None;
    };
    Some(next as usize)
}

impl RectangleSpan {
    pub fn derive(plan: &Plan, region: &Region, entry: Option<usize>) -> Option<Self> {
        let rect = region.rectangle.as_ref()?;
        if !region.range || region.transpose.is_some() {
            return None;
        }
        let Loop::Collection(outer) = plan.iterations().get(region.iteration as usize)? else {
            return None;
        };
        let Loop::Collection(inner) = plan.iterations().get(rect.inner_iteration as usize)? else {
            return None;
        };
        let ends = [one_based_end(plan, outer)?, one_based_end(plan, inner)?];
        let NativeCollectionSource::U64Range(range) = outer.source() else {
            return None;
        };
        let collection = plan.collections().get(region.collection as usize)?;
        let ComprehensionKind::MatrixHorizontalBlocks { rows } = collection.kind() else {
            return None;
        };
        let declared_rows = match rows {
            MatrixBlockRows::InferOrZero => None,
            MatrixBlockRows::Fixed(rows) => Some(RowCount::Fixed(rows)),
            MatrixBlockRows::InputMatrixElements { input } => Some(RowCount::InputElements(
                plan.inputs().get(input as usize)?.value(),
            )),
        };
        if outer.parent().is_some()
            || collection.parent_collection().is_some()
            || collection.output().get() != region.output
        {
            return None;
        }
        let setup = [
            range.prepare() as usize,
            collection.begin() as usize,
            outer.initialize() as usize,
        ];
        let starts = entry
            .as_ref()
            .map_or(setup.as_slice(), std::slice::from_ref);
        let (entry, mut sites) = starts.iter().find_map(|&start| {
            let mut sites: BTreeSet<usize> =
                region.sites.iter().map(|&site| site as usize).collect();
            let mut next = start;
            while next != region.header as usize {
                if !sites.insert(next)
                    || !(setup.contains(&next)
                        || matches!(
                            plan.blocks().get(next)?.action(),
                            Action::Scalar(Scalar::None)
                        ))
                {
                    return None;
                }
                next = jump(plan, next)?;
            }
            setup
                .iter()
                .all(|site| sites.contains(site))
                .then_some((start, sites))
        })?;
        let finish = collection.finish() as usize;
        let mut next = region.exit as usize;
        while next != finish {
            if !sites.insert(next)
                || !matches!(
                    plan.blocks().get(next)?.action(),
                    Action::Scalar(Scalar::None)
                )
            {
                return None;
            }
            next = jump(plan, next)?;
        }
        sites.insert(finish);
        let exit = jump(plan, finish)?;
        Some(Self {
            entry,
            exit,
            sites,
            finish,
            output: collection.output(),
            ends,
            declared_rows,
        })
    }
}
