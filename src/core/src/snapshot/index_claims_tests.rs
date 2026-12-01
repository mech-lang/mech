use super::*;
use crate::{SchemaDraft, SchemaTableBuilder};
fn index(ordinal: u64) -> Value {
    let mut schemas = SchemaTableBuilder::new();
    let ty = schemas
        .insert(
            SchemaDraft {
                body: SchemaBody::Index,
                dimension_parameters: Box::new([]),
            }
            .finalize()
            .unwrap(),
        )
        .unwrap();
    let schema = schemas.finish().unwrap();
    ValueDraft {
        schema: schema.resolve(ty).unwrap(),
        shape_values: Box::new([]),
        data: ValueDataDraft::Index(ordinal),
    }
    .finalize(&SnapshotValidationContext::with_shared_schemas(&Arc::new(
        schema.table,
    )))
    .unwrap()
}
fn reserve(source: &Value, memory: &crate::ManagedMemoryBudget) -> crate::ManagedMemoryReservation {
    memory
        .reserve_capacity(
            source
                .unshared_memory_budget_admission_bytes(memory)
                .unwrap(),
        )
        .unwrap()
}
fn account(memory: &crate::ManagedMemoryBudget) -> (u64, u64, u64) {
    (
        memory.used_bytes(),
        memory.retained_nodes(),
        memory.retained_snapshot_nodes(),
    )
}
#[test]
fn index_claims_exact_source_same_account_observation_retains_full_original_obligations() {
    for ordinal in [1, 2, 3, u64::MAX] {
        let source = index(ordinal);
        let witness = source.scalar_snapshot_import_witness().unwrap().unwrap();
        let old = crate::ManagedMemoryBudget::new(1_000_000);
        let new = crate::ManagedMemoryBudget::new(1_000_000);
        let mut a = reserve(&source, &old);
        let mut b = reserve(&source, &new);
        let canonical = source
            .clone()
            .into_independent_memory_budget(&mut a)
            .unwrap();
        let claim = source
            .claim_index_snapshot_import(&witness, &mut b)
            .unwrap()
            .unwrap();
        let observed = claim.observe(&source).unwrap();
        assert_eq!(
            observed.retained_in(&new),
            Some((
                canonical.memory_budget_retained_bytes(&old).unwrap(),
                canonical.memory_budget_retained_nodes(&old).unwrap()
            ))
        );
        assert_eq!(account(&old), account(&new));
        assert_eq!(a.capacity_bytes(), b.capacity_bytes());
        assert!(matches!(observed.source().data(),ValueData::Index(v)if *v==ordinal));
        assert_eq!(observed.source().schema_key(), source.schema_key());
        let foreign = crate::ManagedMemoryBudget::new(1_000_000);
        assert!(observed.retained_in(&foreign).is_none());
        assert!(
            source.memory_budget_retained_bytes(&new).is_none(),
            "observation does not register or tag its source Value"
        );
        assert!(source.memory_budget_admission_bytes(&new).unwrap() > 0);
        drop((canonical, claim, a, b));
        assert_eq!(account(&old), (0, 0, 0));
        assert_eq!(account(&new), (0, 0, 0));
    }
}
#[test]
fn index_claims_refuse_equal_content_other_data_schema_shape_and_foreign_witnesses() {
    let source = index(2);
    let other = index(2);
    let witness = source.scalar_snapshot_import_witness().unwrap().unwrap();
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let mut bad = reserve(&other, &memory);
    let capacity = bad.capacity_bytes();
    assert!(
        other
            .claim_index_snapshot_import(&witness, &mut bad)
            .is_err()
    );
    assert_eq!(bad.capacity_bytes(), capacity);
    drop(bad);
    let mut reservation = reserve(&source, &memory);
    let claim = source
        .claim_index_snapshot_import(&witness, &mut reservation)
        .unwrap()
        .unwrap();
    assert!(claim.observe(&other).is_none());
    let alias = source.clone();
    assert!(claim.observe(&alias).is_some());
    let mut shape = source.clone();
    shape.shape = Arc::new((*source.shape).clone());
    assert!(claim.observe(&shape).is_none());
    let mut schemas = source.clone();
    schemas.schemas = Some(Arc::new((**source.schemas.as_ref().unwrap()).clone()));
    assert!(claim.observe(&schemas).is_none());
    drop((claim, reservation, alias, shape, schemas));
    assert_eq!(account(&memory), (0, 0, 0));
}
#[test]
fn index_claims_keep_both_import_failure_hooks_quota_release_and_retry() {
    let source = index(3);
    let witness = source.scalar_snapshot_import_witness().unwrap().unwrap();
    for after in [0, 1] {
        let old = crate::ManagedMemoryBudget::new(1_000_000);
        let new = crate::ManagedMemoryBudget::new(1_000_000);
        let mut a = reserve(&source, &old);
        let mut b = reserve(&source, &new);
        let capacity = a.capacity_bytes();
        old.inject_snapshot_import_failure_after(after);
        new.inject_snapshot_import_failure_after(after);
        let expected = source
            .clone()
            .into_independent_memory_budget(&mut a)
            .unwrap_err();
        let actual = source
            .claim_index_snapshot_import(&witness, &mut b)
            .unwrap_err();
        assert_eq!(format!("{expected:?}"), format!("{actual:?}"));
        assert_eq!(account(&old), account(&new));
        assert_eq!(a.capacity_bytes(), capacity);
        assert_eq!(b.capacity_bytes(), capacity);
        new.inject_snapshot_import_failure_after(u32::MAX);
        let claim = source
            .claim_index_snapshot_import(&witness, &mut b)
            .unwrap()
            .unwrap();
        assert!(claim.observe(&source).unwrap().retained_in(&new).is_some());
        drop((claim, a, b));
        assert_eq!(account(&old), (0, 0, 0));
        assert_eq!(account(&new), (0, 0, 0));
    }
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let mut reservation = reserve(&source, &memory);
    let owned = source
        .clone()
        .into_independent_memory_budget(&mut reservation)
        .unwrap();
    let mut extra = reserve(&source, &memory);
    let capacity = extra.capacity_bytes();
    memory.inject_snapshot_import_failure_after(0);
    assert!(
        owned
            .claim_index_snapshot_import(&witness, &mut extra)
            .unwrap()
            .is_none()
    );
    assert_eq!(extra.capacity_bytes(), capacity);
    assert!(
        memory.check_snapshot_import_allocation(1, 1).is_err(),
        "canonical decline does not consume a fresh failure hook"
    );
    memory.inject_snapshot_import_failure_after(u32::MAX);
    drop((owned, reservation, extra));
    assert_eq!(account(&memory), (0, 0, 0));
}
