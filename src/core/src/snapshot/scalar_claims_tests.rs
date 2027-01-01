use super::*;
use crate::{SchemaDraft, SchemaTableBuilder};

fn scalar(body: SchemaBody, data: ValueDataDraft) -> Value {
    let mut builder = SchemaTableBuilder::new();
    let handle = builder
        .insert(
            SchemaDraft {
                body,
                dimension_parameters: Box::new([]),
            }
            .finalize()
            .unwrap(),
        )
        .unwrap();
    let build = builder.finish().unwrap();
    ValueDraft {
        schema: build.resolve(handle).unwrap(),
        shape_values: Box::new([]),
        data,
    }
    .finalize(&SnapshotValidationContext::with_shared_schemas(&Arc::new(
        build.table,
    )))
    .unwrap()
}
fn kinds() -> Vec<Value> {
    vec![
        scalar(SchemaBody::Index, ValueDataDraft::Index(1)),
        scalar(SchemaBody::Bool, ValueDataDraft::Bool(true)),
        scalar(
            SchemaBody::UnsignedInteger(IntegerWidth::W8),
            ValueDataDraft::U8(255),
        ),
        scalar(
            SchemaBody::UnsignedInteger(IntegerWidth::W16),
            ValueDataDraft::U16(65535),
        ),
        scalar(
            SchemaBody::UnsignedInteger(IntegerWidth::W32),
            ValueDataDraft::U32(u32::MAX),
        ),
        scalar(
            SchemaBody::UnsignedInteger(IntegerWidth::W64),
            ValueDataDraft::U64(u64::MAX),
        ),
        scalar(
            SchemaBody::SignedInteger(IntegerWidth::W64),
            ValueDataDraft::I64(i64::MIN),
        ),
        scalar(
            SchemaBody::FloatingPoint(FloatWidth::W64),
            ValueDataDraft::F64(crate::snapshot::F64Bits::from_f64(-0.0)),
        ),
    ]
}
fn reserve(raw: &Value, budget: &crate::ManagedMemoryBudget) -> crate::ManagedMemoryReservation {
    budget
        .reserve_capacity(raw.unshared_memory_budget_admission_bytes(budget).unwrap())
        .unwrap()
}

#[test]
fn scalar_claims_retain_every_original_byte_node_and_scalar_owner_obligation() {
    for raw in kinds() {
        let witness = raw.scalar_snapshot_import_witness().unwrap().unwrap();
        let ordinary = crate::ManagedMemoryBudget::new(1_000_000);
        let optimized = crate::ManagedMemoryBudget::new(1_000_000);
        let mut a = reserve(&raw, &ordinary);
        let mut b = reserve(&raw, &optimized);
        let canonical = raw.clone().into_independent_memory_budget(&mut a).unwrap();
        let claim = raw
            .claim_scalar_snapshot_import(&witness, &mut b)
            .unwrap()
            .unwrap();
        assert_eq!(
            claim.memory_budget_retained_bytes(&optimized),
            canonical.memory_budget_retained_bytes(&ordinary)
        );
        assert_eq!(
            claim.memory_budget_retained_nodes(&optimized),
            canonical.memory_budget_retained_nodes(&ordinary)
        );
        assert_eq!(
            (
                ordinary.used_bytes(),
                ordinary.retained_nodes(),
                ordinary.retained_snapshot_nodes(),
                a.capacity_bytes()
            ),
            (
                optimized.used_bytes(),
                optimized.retained_nodes(),
                optimized.retained_snapshot_nodes(),
                b.capacity_bytes()
            )
        );
        assert_eq!(claim.admitted_capacity_bytes(), ordinary.used_bytes());
        let foreign = crate::ManagedMemoryBudget::new(1_000_000);
        assert!(claim.memory_budget_retained_bytes(&foreign).is_none());
        // Resource-only admission does not pretend an existing Value or install
        // a canonical import alias. Its source remains the real plan Value.
        assert!(raw.memory_budget_admission_bytes(&optimized).unwrap() > 0);
        drop((canonical, claim, a, b));
        for budget in [ordinary, optimized] {
            assert_eq!(
                (
                    budget.used_bytes(),
                    budget.retained_nodes(),
                    budget.retained_snapshot_nodes()
                ),
                (0, 0, 0)
            );
        }
    }
}

#[test]
fn scalar_claims_preserve_quota_failure_hooks_node_order_and_retry() {
    for raw in kinds() {
        let witness = raw.scalar_snapshot_import_witness().unwrap().unwrap();
        let bytes = raw
            .unshared_memory_budget_admission_bytes(&crate::ManagedMemoryBudget::new(u64::MAX))
            .unwrap();
        for failure in [0, 1] {
            let a = crate::ManagedMemoryBudget::new(bytes);
            let b = crate::ManagedMemoryBudget::new(bytes);
            let mut ar = reserve(&raw, &a);
            let mut br = reserve(&raw, &b);
            a.inject_snapshot_import_failure_after(failure);
            b.inject_snapshot_import_failure_after(failure);
            let old = raw
                .clone()
                .into_independent_memory_budget(&mut ar)
                .unwrap_err();
            let new = raw
                .claim_scalar_snapshot_import(&witness, &mut br)
                .unwrap_err();
            assert_eq!(format!("{old:?}"), format!("{new:?}"));
            assert_eq!(
                (
                    ar.capacity_bytes(),
                    a.retained_nodes(),
                    a.retained_snapshot_nodes()
                ),
                (bytes, 0, 0)
            );
            assert_eq!(
                (
                    br.capacity_bytes(),
                    b.retained_nodes(),
                    b.retained_snapshot_nodes()
                ),
                (bytes, 0, 0)
            );
            b.inject_snapshot_import_failure_after(u32::MAX);
            drop(
                raw.claim_scalar_snapshot_import(&witness, &mut br)
                    .unwrap()
                    .unwrap(),
            );
            drop((ar, br));
            assert_eq!((a.used_bytes(), b.used_bytes()), (0, 0));
        }
        let budget = crate::ManagedMemoryBudget::new(bytes);
        let mut short = budget.reserve_capacity(bytes - 1).unwrap();
        assert!(matches!(
            raw.claim_scalar_snapshot_import(&witness, &mut short),
            Err(crate::MemoryRuntimeError::BudgetExceeded { .. })
        ));
        assert_eq!(
            (short.capacity_bytes(), budget.retained_nodes()),
            (bytes - 1, 0)
        );
        drop(short);
        let nodes = witness.nodes;
        let tight = budget.with_limits(bytes, nodes - 1);
        let mut denied = tight.reserve_capacity(bytes).unwrap();
        assert!(
            raw.claim_scalar_snapshot_import(&witness, &mut denied)
                .is_err()
        );
        assert_eq!(
            (
                denied.capacity_bytes(),
                budget.retained_nodes(),
                budget.retained_snapshot_nodes()
            ),
            (bytes, 0, 0)
        );
        drop(denied);
        let full = budget.retain_snapshot_nodes(u64::MAX).unwrap();
        let mut denied = reserve(&raw, &budget);
        assert!(matches!(
            raw.claim_scalar_snapshot_import(&witness, &mut denied),
            Err(crate::MemoryRuntimeError::AccountingInvariantViolation { .. })
        ));
        assert_eq!(denied.capacity_bytes(), bytes);
        drop((full, denied));
        assert_eq!(
            (
                budget.used_bytes(),
                budget.retained_nodes(),
                budget.retained_snapshot_nodes()
            ),
            (0, 0, 0)
        );
    }
}

#[test]
fn scalar_claims_bind_exact_source_data_schema_shape_and_preserve_existing_aliases() {
    let raw = scalar(SchemaBody::Bool, ValueDataDraft::Bool(true));
    let witness = raw.scalar_snapshot_import_witness().unwrap().unwrap();
    let budget = crate::ManagedMemoryBudget::new(1_000_000);
    let other = scalar(SchemaBody::Bool, ValueDataDraft::Bool(true));
    let mut reservation = reserve(&other, &budget);
    let before = reservation.capacity_bytes();
    assert!(
        other
            .claim_scalar_snapshot_import(&witness, &mut reservation)
            .is_err()
    );
    assert_eq!(reservation.capacity_bytes(), before);
    drop(reservation);
    for change_shape in [false, true] {
        let mut changed = raw.clone();
        if change_shape {
            changed.shape = Arc::new((*raw.shape).clone());
        } else {
            changed.schemas = Some(Arc::new((**raw.schemas.as_ref().unwrap()).clone()));
        }
        let mut reservation = reserve(&changed, &budget);
        assert!(
            changed
                .claim_scalar_snapshot_import(&witness, &mut reservation)
                .is_err()
        );
        drop(reservation);
    }
    let mut reservation = reserve(&raw, &budget);
    let owned = raw
        .clone()
        .into_independent_memory_budget(&mut reservation)
        .unwrap();
    let mut extra = reserve(&raw, &budget);
    let capacity = extra.capacity_bytes();
    budget.inject_snapshot_import_failure_after(0);
    assert!(
        owned
            .claim_scalar_snapshot_import(&witness, &mut extra)
            .unwrap()
            .is_none()
    );
    assert_eq!(extra.capacity_bytes(), capacity);
    assert!(
        budget.check_snapshot_import_allocation(1, 1).is_err(),
        "decline consumes no new failure hook"
    );
    budget.inject_snapshot_import_failure_after(u32::MAX);
    let mut zero = budget.reserve_capacity(0).unwrap();
    let reused = raw.clone().into_memory_budget(&mut zero).unwrap();
    assert!(Arc::ptr_eq(&owned.root, &reused.root));
    drop((owned, reused, reservation, extra, zero));
    assert_eq!(budget.used_bytes(), 0);
    assert!(
        scalar(SchemaBody::Index, ValueDataDraft::Index(1))
            .scalar_snapshot_import_witness()
            .unwrap()
            .is_some()
    );
}

#[test]
fn scalar_claims_scoped_owners_outlive_unrelated_empty_canonical_slots() {
    let budget = crate::ManagedMemoryBudget::new(1_000_000);
    let plan = crate::FixedHostArenaPlan::<Option<Value>>::new(
        3,
        crate::PlannedSlotKind::CanonicalValueHandle,
    )
    .unwrap();
    let (slots, _) = plan.materialize(&budget).unwrap();
    assert!(slots.iter().all(Option::is_none));
    let mut claims = Vec::new();
    for raw in kinds() {
        let witness = raw.scalar_snapshot_import_witness().unwrap().unwrap();
        let mut reservation = reserve(&raw, &budget);
        claims.push(
            raw.claim_scalar_snapshot_import(&witness, &mut reservation)
                .unwrap()
                .unwrap(),
        );
    }
    let retained = budget.retained_snapshot_nodes();
    assert!(retained > 0);
    drop(slots);
    assert_eq!(budget.retained_snapshot_nodes(), retained);
    drop(claims);
    assert_eq!(
        (
            budget.used_bytes(),
            budget.retained_nodes(),
            budget.retained_snapshot_nodes()
        ),
        (0, 0, 0)
    );
}

#[cfg(any(not(feature = "no_std"), feature = "std"))]
#[test]
fn scalar_claims_concurrent_independent_obligations_never_pin_foreign_canonical_owners() {
    let raw = scalar(SchemaBody::Bool, ValueDataDraft::Bool(true));
    let witness = raw.scalar_snapshot_import_witness().unwrap().unwrap();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let (raw, witness) = (&raw, &witness);
            scope.spawn(move || {
                let budget = crate::ManagedMemoryBudget::new(1_000_000);
                for _ in 0..128 {
                    let mut bytes = reserve(raw, &budget);
                    let claim = raw
                        .claim_scalar_snapshot_import(witness, &mut bytes)
                        .unwrap()
                        .unwrap();
                    std::thread::yield_now();
                    drop((claim, bytes));
                    assert_eq!(
                        (
                            budget.used_bytes(),
                            budget.retained_nodes(),
                            budget.retained_snapshot_nodes()
                        ),
                        (0, 0, 0)
                    );
                }
            });
        }
    });
}

#[test]
fn scalar_claims_pool_holds_every_paid_word_and_rejects_a_different_account() {
    let budget = crate::ManagedMemoryBudget::new(10_000_000);
    let foreign = crate::ManagedMemoryBudget::new(10_000_000);
    let counters = |b: &crate::ManagedMemoryBudget| {
        (
            b.used_bytes(),
            b.retained_nodes(),
            b.retained_snapshot_nodes(),
        )
    };
    let mut pooled = crate::ScalarSnapshotClaimPool::default();
    let mut paid = (0, 0, 0);
    for raw in kinds() {
        let witness = raw.scalar_snapshot_import_witness().unwrap().unwrap();
        let mut reservation = reserve(&raw, &budget);
        let claim = raw
            .claim_scalar_snapshot_import(&witness, &mut reservation)
            .unwrap()
            .unwrap();
        paid.0 += claim.admitted_capacity_bytes();
        let nodes = claim.memory_budget_retained_nodes(&budget).unwrap();
        paid.1 += nodes;
        paid.2 += nodes;
        drop(reservation);
        assert_eq!(counters(&budget), paid);
        pooled.retain(claim).unwrap();
        assert_eq!(counters(&budget), paid);

        let mut r = reserve(&raw, &foreign);
        let separate = raw
            .claim_scalar_snapshot_import(&witness, &mut r)
            .unwrap()
            .unwrap();
        drop(r);
        assert!(pooled.retain(separate).is_err());
        assert_eq!(counters(&foreign), (0, 0, 0));
        assert_eq!(counters(&budget), paid);
    }
    drop(pooled);
    assert_eq!(counters(&budget), (0, 0, 0));
}

#[test]
fn scalar_import_run_preserves_peak_capacity_nodes_and_ordered_failure_route() {
    let sources = kinds();
    let sources = &sources[1..];
    let witnesses = sources
        .iter()
        .map(|source| source.scalar_snapshot_import_witness().unwrap().unwrap())
        .collect::<Vec<_>>();
    let bounds = witnesses
        .iter()
        .map(|w| w.retained + 4096)
        .collect::<Vec<_>>();
    let run = ScalarSnapshotImportRun::prepare(
        sources
            .iter()
            .zip(&witnesses)
            .zip(&bounds)
            .map(|((source, witness), &bound)| (source, witness, bound)),
    )
    .unwrap();
    assert_eq!(run.sources.len(), sources.len());
    let old = crate::ManagedMemoryBudget::new(run.peak).with_limits(run.peak, run.nodes);
    let new = crate::ManagedMemoryBudget::new(run.peak).with_limits(run.peak, run.nodes);
    let separate = sources
        .iter()
        .zip(&witnesses)
        .zip(&bounds)
        .map(|((source, witness), &bound)| {
            source
                .claim_scalar_snapshot_import(witness, &mut old.reserve_capacity(bound).unwrap())
                .unwrap()
                .unwrap()
        })
        .collect::<Vec<_>>();
    let grouped = run.try_claim(&new).unwrap();
    let census = |budget: &crate::ManagedMemoryBudget| {
        (
            budget.used_bytes(),
            budget.retained_nodes(),
            budget.retained_snapshot_nodes(),
        )
    };
    assert_eq!(census(&old), census(&new));
    assert_eq!(census(&new), (run.capacity, run.nodes, run.nodes));
    drop((separate, grouped));
    assert_eq!(census(&old), (0, 0, 0));
    assert_eq!(census(&new), (0, 0, 0));

    for cap in [
        crate::ManagedMemoryBudget::new(run.peak - 1),
        crate::ManagedMemoryBudget::new(run.peak).with_limits(run.peak, run.nodes - 1),
    ] {
        assert!(run.try_claim(&cap).is_none());
        assert_eq!(census(&cap), (0, 0, 0));
    }
    new.inject_snapshot_import_failure_after(0);
    assert!(run.try_claim(&new).is_none());
    assert_eq!(census(&new), (0, 0, 0));
    let failure = sources[0]
        .claim_scalar_snapshot_import(&witnesses[0], &mut new.reserve_capacity(bounds[0]).unwrap());
    assert!(matches!(
        failure,
        Err(crate::MemoryRuntimeError::AllocationFailed { .. })
    ));
    let group = run.try_claim(&new).unwrap();
    drop(group);
    assert_eq!(census(&new), (0, 0, 0));
}
