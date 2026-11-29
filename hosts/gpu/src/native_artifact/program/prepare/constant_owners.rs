//! All-path runtime ownership, independent of current inputs or native selection.
use mech_core::Value;
use mech_engine::native_artifact::NativeProgramFacts;

/// Keep every immutable plan constant for compilation/provenance. A zero bound
/// means its value has no canonical semantic reader, including virtual actions,
/// loop seeds/returns, effects and outputs. Live scalar-only values still own
/// their ordinary canonical representation; that is a separate optimization.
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

/// One source-owned entry; runtime reads this rather than three separate
/// constant-value, bound and quotation tables. No serialized authority.
#[derive(Debug)]
pub(in crate::native_artifact) struct Import {
    pub(in crate::native_artifact) destination: u32,
    pub(in crate::native_artifact) admission_bytes: u64,
    pub(in crate::native_artifact) source: mech_core::snapshot::SnapshotImportTemplate,
}
/// Keep original source constant ordinals for worker capture recipes. Only
/// all-path unread constants omit an entry, exactly as their zero bound does.
pub(in crate::native_artifact) fn import_recipes(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    bytes: &[u64],
) -> Result<Box<[Option<Import>]>, String> {
    if bytes.len() != plan.constants().len() {
        return Err("constant import inventory differs".into());
    }
    plan.constants()
        .iter()
        .zip(bytes)
        .map(|(constant, &bound)| {
            if bound == 0 {
                return Ok(None);
            }
            let source = constant
                .constant()
                .prepare_memory_budget_import()
                .map_err(|error| format!("constant closed import: {error:?}"))?;
            Ok(Some(Import {
                destination: constant.value().get(),
                admission_bytes: bound,
                source,
            }))
        })
        .collect()
}
