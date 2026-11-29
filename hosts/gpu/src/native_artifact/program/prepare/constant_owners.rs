//! All-path runtime ownership, independent of current inputs or native selection.
use mech_core::Value;
use mech_engine::native_artifact::NativeProgramFacts;

/// Keep every immutable plan constant for compilation/provenance. A zero bound
/// means its value has no canonical semantic reader, including virtual actions,
/// loop seeds/returns, effects and outputs. Live scalar-only values retain this full source allowance even when
/// a separate all-path word proof removes their physical canonical wrapper.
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
