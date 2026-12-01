//! Transport for a source entry that only jumps to the fresh-turn boundary.
use super::ProgramMetadata;
use crate::native_artifact::iteration_abi::Progress;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Terminator,
    NativeMatchAction as Scalar, NativeMatchTerminator as Term,
};

pub(super) fn literal_words(metadata: &ProgramMetadata) -> Option<Box<[(usize, u64)]>> {
    let plan = &metadata.plan;
    let entry = plan.entry() as usize;
    let boundary = plan.activation_boundary()?;
    let block = plan.blocks().get(entry)?;
    let visit = metadata.visits.get(entry)?;
    if plan.has_activation()
        || plan.entry() == boundary
        || block.iteration().is_some()
        || !matches!(block.action(), Action::Scalar(Scalar::None))
        || !matches!(block.terminator(), Terminator::Scalar(Term::Jump(to)) if to == boundary)
        || visit.successors() != [Some(boundary), None]
        || visit.iteration.is_some()
        || visit.progress != Progress::Normal
        || visit.complete
        || visit.reject
        || visit.integrity
        || visit.arithmetic
        || metadata.map_admission.group(entry).is_some()
        || metadata.compositions.boundary(entry).is_some()
    {
        return None;
    }

    // The activation prologue installs literal words before its first visit.
    // Managed constant owners were admitted independently by the session.
    let mut words = Vec::new();
    for constant in plan.constants() {
        let slot = constant.value().get() as usize;
        if let Some(kind) = plan.values().get(slot)?.scalar_kind() {
            let bits = super::super::runtime::bits(constant.constant(), kind).ok()?;
            words.push((slot, bits));
        }
    }
    let locals = metadata.local_words().ok()?;
    for (target, fields) in metadata.scalar_aggregates.constants() {
        let (start, count) = metadata.scalar_aggregates.slot(*target)?;
        if count != fields.len() || start.checked_add(count)? > locals {
            return None;
        }
        words.extend(
            fields
                .iter()
                .enumerate()
                .map(|(index, word)| (start + index, *word)),
        );
    }
    Some(words.into_boxed_slice())
}
