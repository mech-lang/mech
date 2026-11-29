//! Complete-call fixed banks. No projection escapes Prepared::finish, and no
//! admission takes place after any of these private containers is destroyed.
use super::*;
use mech_core::FixedHostArenaWorkspace;

/// The six-slot cohort can fit its original metadata envelope only when all
/// six logical banks are funded. Skip its planning entirely for smaller source
/// layouts, including ordinary scalar calls. Core validates the full geometry
/// again before acquiring any combined backing.
pub(super) fn eligible(descriptor: &NativeProgramDescriptor) -> bool {
    let metadata = descriptor.metadata();
    !metadata.types.is_empty()
        && metadata.max_library_inputs != 0
        && metadata.buffer_frames.managed_fields() != 0
        && metadata.buffer_frames.scalar_fields() != 0
}

pub(super) fn prepare<'a>(
    descriptor: &'a NativeProgramDescriptor,
    words: usize,
    physical_words: usize,
    limit: u64,
    memory: &ManagedMemoryBudget,
    work: &mut NativeWorkMeter,
) -> Result<
    (
        NativeWordStorage,
        NativeValueArena<'a>,
        super::super::buffer_frames::BufferFrames,
        super::super::call_inputs::CallInputs,
    ),
    NativeProgramExecutionError,
> {
    // Exactly the old admission order: words, immutable table work, both arena
    // lanes and ledger binding, frame metadata/nodes/banks, canonical arguments.
    let word_lane = NativeWordStorage::admit_compact(words, physical_words, limit, memory)?;
    work.charge(
        NativeExecutionPhase::Setup,
        amount(descriptor.metadata().retirements.words().len(), 16, 128)?,
    )?;
    let (arena, [values, generations]) =
        NativeValueArena::admit_full(&descriptor.metadata().types, limit, memory, work)?;
    let (frames, [owners, frame_words]) = super::super::buffer_frames::BufferFrames::admit(
        &descriptor.metadata().buffer_frames,
        limit,
        memory,
        work,
    )?;
    let arguments = super::super::call_inputs::CallInputs::admit(
        descriptor.metadata().max_library_inputs,
        descriptor.metadata().max_call_values,
        limit,
        memory,
    )?;
    let mut workspace = FixedHostArenaWorkspace::new([
        Some(word_lane),
        Some(values),
        Some(generations),
        owners,
        frame_words,
        Some(arguments),
    ]);
    let words = NativeWordStorage::from_workspace(&mut workspace, 0)?;
    let values = NativeTypedStorage::from_workspace(&mut workspace, 1)?;
    let generations = NativeWordStorage::from_workspace(&mut workspace, 2)?;
    let owners = frames
        .has_lanes()
        .then(|| NativeTypedStorage::from_workspace(&mut workspace, 3))
        .transpose()?;
    let frame_words = frames
        .has_lanes()
        .then(|| NativeWordStorage::from_workspace(&mut workspace, 4))
        .transpose()?;
    let frames = frames.materialize(owners, frame_words);
    let arguments = NativeTypedStorage::from_workspace(&mut workspace, 5)?;
    let arguments = super::super::call_inputs::CallInputs::from_admitted(
        arguments,
        descriptor.metadata().max_library_inputs,
    );
    Ok((
        words,
        arena.materialize(values, generations),
        frames,
        arguments,
    ))
}
