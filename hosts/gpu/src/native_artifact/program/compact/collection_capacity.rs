//! Exact output size for an unfiltered scalar range comprehension.
use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
use mech_engine::{
    ComprehensionKind,
    native_artifact::{
        NativeCollectionSource as Source, NativeControlLoop as Loop,
        NativeIterationAction as Action, NativeIterationTerminator as Term,
        NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeProgramFacts,
        NativeScalarOp as Op,
    },
};
use std::collections::BTreeSet;

/// The validated plan owns the builder and prepares the range in this
/// activation. Check that every successful path ends at its sole scalar
/// push, which goes directly to the latch. In particular a filter can
/// jump to the latch without materializing an element. Keep that builder
/// on incremental growth, as well as nested generators and fallible bodies.
pub(super) fn dense_range(facts: &NativeProgramFacts<'_>, collection: u32) -> Option<u32> {
    let plan = facts.plan();
    let row = plan.collections().get(collection as usize)?;
    let &[id] = row.generators() else { return None };
    let Loop::Collection(generator) = plan.iterations().get(id as usize)? else {
        return None;
    };
    if row.kind() != ComprehensionKind::Matrix
        || generator.collection() != collection
        || !matches!(generator.source(), Source::U64Range(_))
    {
        return None;
    }
    let cursor = CollectionProgress::derive(facts, id).ok()?;
    let exit = plan.blocks().get(cursor.exit as usize)?;
    if cursor.exit != row.finish()
        && !(matches!(exit.action(), Action::Scalar(Scalar::None))
            && exit.terminator() == Term::Scalar(Branch::Jump(row.finish())))
    {
        return None;
    }
    if facts.predecessors(cursor.latch).ok()? != [row.push()] {
        return None;
    }
    let push = plan.blocks().get(row.push() as usize)?;
    if push.terminator() != Term::Scalar(Branch::Jump(cursor.latch)) {
        return None;
    }
    let mut done = BTreeSet::from([row.push()]);
    let mut open = BTreeSet::new();
    let mut stack = vec![(cursor.body, false)];
    while let Some((site, returning)) = stack.pop() {
        if returning {
            open.remove(&site);
            done.insert(site);
            continue;
        }
        if done.contains(&site) {
            continue;
        }
        let block = plan.blocks().get(site as usize)?;
        if block.iteration() != Some(id) || !open.insert(site) {
            return None;
        }
        match block.action() {
            Action::CollectionElement { iteration } if *iteration == id => {}
            Action::Scalar(Scalar::None) => {}
            Action::Scalar(Scalar::Copy { source, .. })
                if plan
                    .values()
                    .get(source.get() as usize)?
                    .scalar_kind()
                    .is_some() => {}
            Action::Scalar(Scalar::Primitive {
                op:
                    Op::U64Eq
                    | Op::U64Ne
                    | Op::U64Lt
                    | Op::U64Le
                    | Op::U64Gt
                    | Op::U64Ge
                    | Op::BoolAnd
                    | Op::BoolOr
                    | Op::BoolXor
                    | Op::BoolNot
                    | Op::BoolEq
                    | Op::BoolNe,
                ..
            }) => {}
            _ => return None,
        }
        stack.push((site, true));
        match block.terminator() {
            // A validated exhaustive match retains its fail-closed reject
            // edge. It cannot complete a visit or reach the latch.
            Term::Scalar(Branch::Reject)
                if matches!(block.action(), Action::Scalar(Scalar::None)) => {}
            Term::Scalar(Branch::Jump(next)) => stack.push((next, false)),
            Term::Scalar(
                Branch::Branch { yes, no, .. } | Branch::LiteralBranch { yes, no, .. },
            ) => {
                stack.extend([(yes, false), (no, false)]);
            }
            _ => return None,
        }
    }
    Some(id)
}
