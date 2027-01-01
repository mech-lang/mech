//! All-path runtime ownership, independent of current inputs or native selection.
use mech_core::Value;
use mech_engine::native_artifact::NativeProgramFacts;

/// Keep every immutable plan constant for compilation/provenance. A zero bound
/// means its value has no canonical semantic reader, including virtual actions,
/// loop seeds/returns, effects and outputs. Live literals retain the full source allowance even when a separate
/// all-path word/selector proof removes their physical canonical wrapper.
pub(in crate::native_artifact) fn admission_bounds(
    facts: &NativeProgramFacts<'_>,
) -> Result<Box<[u64]>, String> {
    let reads = facts.semantic_use_counts().map_err(str::to_owned)?;
    facts
        .plan()
        .constants()
        .iter()
        .map(|constant| {
            let &count = reads
                .get(constant.value().get() as usize)
                .ok_or("constant ownership value is outside the canonical read inventory")?;
            if count == 0 {
                return Ok(0);
            }
            constant
                .constant()
                .memory_budget_required_bytes()
                .map_err(|e| format!("constant ownership: {e:?}"))?
                .checked_add(Value::memory_budget_claim_metadata_bytes())
                .and_then(|n| n.checked_add(4096))
                .ok_or_else(|| "constant admission overflows".to_owned())
        })
        .collect()
}

/// Resource-only representation is an independently rederived cache, never
/// serialized permission. Unsupported readers retain their canonical owner.
pub(in crate::native_artifact) fn scalar_claims(
    facts: &NativeProgramFacts<'_>,
    routes: &[super::call_routes::LibraryCallRoute],
) -> Result<Box<[Option<mech_core::snapshot::ScalarSnapshotImportWitness>]>, String> {
    use super::call_routes::LibraryCallRoute as Route;
    use mech_engine::native_artifact::{
        NativeControlLoopRef as Control, NativeIterationAction as Action,
        NativeIterationTerminator as Terminator, NativeIterationValueScope as Scope,
        NativeMatchAction as Scalar, NativeMatchTerminator as Term, NativeProgramReadRole as Read,
        NativeScalarKind,
    };
    let plan = facts.plan();
    if routes.len() != plan.blocks().len() {
        return Err("scalar constant call route inventory differs".into());
    }
    plan.constants()
        .iter()
        .map(|constant| {
            let value = constant.value();
            let index = value.get() as usize;
            if plan.values()[index].scalar_kind().is_none()
                || !matches!(
                    plan.value_scopes()[index],
                    Scope::Immutable { iteration: None }
                )
            {
                return Ok(None);
            }
            let reads = facts.read_roles(value).map_err(str::to_owned)?;
            if reads.is_empty() {
                return Ok(None);
            }
            let word_only = reads.iter().all(|role| match *role {
                // These exact shared scalar paths transport native words. Scalar
                // constants have no lexical retirement-table entry.
                Read::Terminator(site) => match plan.blocks()[site as usize].terminator() {
                    Terminator::Scalar(Term::Branch { condition, .. }) => {
                        plan.values()[condition.get() as usize].scalar_kind()
                            == Some(NativeScalarKind::Bool)
                    }
                    Terminator::Scalar(Term::LiteralBranch { left, right, .. }) => {
                        let left = &plan.values()[left.get() as usize];
                        let right = &plan.values()[right.get() as usize];
                        left.scalar_kind().is_some()
                            && left.scalar_kind() == right.scalar_kind()
                            && left.schema_key() == right.schema_key()
                    }
                    _ => false,
                },
                Read::LoopSeed(id) | Read::LoopNext(id) => {
                    let carrier = match plan.iterations()[id as usize].as_ref() {
                        Control::Iteration(loop_) => Some(loop_.carrier()),
                        Control::Tail(loop_) => Some(loop_.carrier()),
                        Control::Collection(_) => None,
                    };
                    carrier.is_some_and(|carrier| {
                        plan.values()[carrier.get() as usize]
                            .scalar_kind()
                            .is_some()
                    })
                }
                Read::LoopReturned(id) => match plan.iterations()[id as usize].as_ref() {
                    Control::Tail(loop_) => plan.values()[loop_.result().get() as usize]
                        .scalar_kind()
                        .is_some(),
                    _ => false,
                },
                Read::Output(index) => plan
                    .outputs()
                    .get(index)
                    .is_some_and(|output| output.ty().scalar_kind().is_some()),
                Read::Action(site) => match plan.blocks()[site as usize].action() {
                    Action::Scalar(
                        Scalar::Copy { output, .. } | Scalar::Primitive { output, .. },
                    ) => plan.values()[output.get() as usize].scalar_kind().is_some(),
                    Action::PrepareU64Range { .. } => true,
                    // Each selected strategy reads scalar operands from words.
                    // Its ordinary declined/cold route reconstructs scalar Values
                    // from those same words, never from a constant arena owner.
                    Action::LibraryCall { .. } => matches!(
                        routes[site as usize],
                        Route::BufferFrame
                            | Route::NumericComposite
                            | Route::UnsignedMatrixElement
                            | Route::ScalarMatrixElement
                            | Route::UnsignedMatrixReplace
                            | Route::ScalarMatrixReplace
                            | Route::UnsignedBuffer
                    ),
                    // Structural and virtual semantic actions need their own
                    // canonical-read proof. Unknown strategies do not inherit one.
                    _ => false,
                },
                Read::CollectionSource(_) | Read::Effect(_) => false,
            });
            if !word_only {
                return Ok(None);
            }
            constant
                .constant()
                .scalar_snapshot_import_witness()
                .map_err(|e| format!("scalar constant claim: {e:?}"))
        })
        .collect()
}

/// An uninterrupted run of live constants already proved to be native words.
#[derive(Debug)]
pub(in crate::native_artifact) struct ScalarRun {
    pub start: usize,
    pub end: usize,
    pub import: mech_core::snapshot::ScalarSnapshotImportRun,
    pub work: u64,
}

fn scalar_runs(
    facts: &NativeProgramFacts<'_>,
    bounds: &[u64],
    claims: &[Option<mech_core::snapshot::ScalarSnapshotImportWitness>],
) -> Box<[ScalarRun]> {
    use mech_core::snapshot::ScalarSnapshotImportRun;
    let constants = facts.plan().constants();
    // Capture pruning can leave an empty recipe for a nonempty literal table.
    if claims.len() != constants.len() || bounds.len() != constants.len() {
        return Box::default();
    }
    let eligible = |i: usize| claims[i].is_some() && bounds[i] != 0;
    let mut runs = Vec::new();
    let mut start = 0;
    while start < constants.len() {
        if !eligible(start) {
            start += 1;
            continue;
        }
        let end = (start + 1..constants.len())
            .find(|&i| !eligible(i))
            .unwrap_or(constants.len());
        if end - start > 1
            && let Some(import) = ScalarSnapshotImportRun::prepare((start..end).map(|i| {
                (constants[i].constant(), claims[i].as_ref().unwrap(), bounds[i])
            }))
            && let Some(work) = bounds[start..end]
                .iter()
                .try_fold(0u64, |sum, bound| sum.checked_add(bound.checked_mul(8)?.checked_add(192)?))
                .and_then(|n| n.checked_add(import.retained_bytes().checked_mul(4)?))
        {
            runs.push(ScalarRun { start, end, import, work });
        }
        start = end;
    }
    runs.into_boxed_slice()
}

/// An Index is resource-only only when EVERY source reader is an exact fixed
/// selector of the selected private EnumPack. Ordinals and calls are rederived
/// from genuine source on all image paths; serialized data grants no authority.
pub(in crate::native_artifact) fn index_claims(
    facts: &NativeProgramFacts<'_>,
    routes: &[super::call_routes::LibraryCallRoute],
    frames: &mech_engine::native_artifact::NativeBufferFrames,
    calls: &[Option<mech_engine::native_artifact::NativePreparedLibraryCall>],
) -> Result<Box<[Option<mech_core::snapshot::ScalarSnapshotImportWitness>]>, String> {
    use super::call_routes::LibraryCallRoute as Route;
    use mech_engine::native_artifact::{
        NativeBufferFrameOperation as Frame, NativeIterationAction as Action,
        NativeIterationValueScope as Scope, NativeProgramReadRole as Read,
    };
    let plan = facts.plan();
    if routes.len() != plan.blocks().len() || calls.len() != routes.len() {
        return Err("Index constant call inventory differs".into());
    }
    plan.constants()
        .iter()
        .map(|constant| {
            let value = constant.value();
            let index = value.get() as usize;
            let mech_core::ValueData::Index(selected) = constant.constant().data() else {
                return Ok(None);
            };
            if *selected == 0
                || !constant.constant().shape().parameter_values().is_empty()
                || !matches!(
                    plan.value_scopes()[index],
                    Scope::Immutable { iteration: None }
                )
            {
                return Ok(None);
            }
            let reads = facts.read_roles(value).map_err(str::to_owned)?;
            if reads.is_empty()
                || !reads.iter().all(|read| {
                    let Read::Action(site) = *read else {
                        return false;
                    };
                    let site = site as usize;
                    if routes[site] != Route::BufferFrame {
                        return false;
                    }
                    let Action::LibraryCall {
                        operands, output, ..
                    } = plan.blocks()[site].action()
                    else {
                        return false;
                    };
                    let Some(Frame::EnumPack {
                        output: target,
                        payload,
                        ordinal,
                    }) = frames.action(site).map(|action| action.operation())
                    else {
                        return false;
                    };
                    operands.len() == 2
                        && operands[0] == value
                        // Read roles group uses by action. A selector that is
                        // ALSO the payload still has an ordinary canonical read.
                        && operands[1] != value
                        && operands[1] == *payload
                        && output == target
                        && selected.checked_sub(1) == Some(u64::from(*ordinal))
                        && calls[site]
                            .as_ref()
                            .is_some_and(|call| call.supports_invariant_tagged_frame(*ordinal))
                })
            {
                return Ok(None);
            }
            constant
                .constant()
                .scalar_snapshot_import_witness()
                .map_err(|error| format!("Index constant claim: {error:?}"))
        })
        .collect()
}

/// Worker capture handoff is a separate canonical reader from source actions.
/// Only a capture inventory derived from the genuine source may remove claims;
/// serialized execution permissions must never suppress this exclusion.
fn retain_uncaptured(
    facts: &NativeProgramFacts<'_>,
    parallel: &super::parallel::Layout,
    words: &mut Box<[Option<mech_core::snapshot::ScalarSnapshotImportWitness>]>,
    indices: &mut Box<[Option<mech_core::snapshot::ScalarSnapshotImportWitness>]>,
) -> Result<(), String> {
    let constants = facts.plan().constants();
    if words.len() != constants.len() || indices.len() != constants.len() {
        return Err("literal capture proof inventory differs".into());
    }
    for (index, constant) in constants.iter().enumerate() {
        if parallel
            .regions
            .iter()
            .any(|region| region.captures.contains(&constant.value().get()))
        {
            words[index] = None;
            indices[index] = None;
        }
    }
    // An empty recipe selects the ordinary constructor without a per-constant lookup.
    if !words.iter().chain(indices.iter()).any(Option::is_some) {
        *words = Box::default();
        *indices = Box::default();
    }
    Ok(())
}

pub(in crate::native_artifact) struct Claims {
    pub scalar: Box<[Option<mech_core::snapshot::ScalarSnapshotImportWitness>]>,
    pub indices: Box<[Option<mech_core::snapshot::ScalarSnapshotImportWitness>]>,
    pub runs: Box<[ScalarRun]>,
}

/// Only a source-derived capture inventory can prune literal imports. For a
/// bound image derive it after the scalar and index checks, in diagnostic order.
pub(in crate::native_artifact) fn claims(
    facts: &NativeProgramFacts<'_>,
    routes: &[super::call_routes::LibraryCallRoute],
    frames: &mech_engine::native_artifact::NativeBufferFrames,
    calls: &[Option<mech_engine::native_artifact::NativePreparedLibraryCall>],
    bounds: &[u64],
    aggregates: &mech_engine::native_artifact::NativeScalarAggregates,
    source_parallel: Option<&super::parallel::Layout>,
) -> Result<Claims, String> {
    let mut scalar = scalar_claims(facts, routes)?;
    let mut indices = index_claims(facts, routes, frames, calls)?;
    let derived;
    let captures = if let Some(layout) = source_parallel {
        layout
    } else {
        derived = super::parallel::Layout::derive(facts, aggregates).map_err(str::to_owned)?;
        &derived
    };
    retain_uncaptured(facts, captures, &mut scalar, &mut indices)?;
    let runs = scalar_runs(facts, bounds, &scalar);
    Ok(Claims { scalar, indices, runs })
}
