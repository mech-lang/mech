use super::*;
use crate::{FloatWidth, IntegerWidth, PlannedSlotKind as Slot, ScalarMemoryKind as Scalar};

fn word_plan(count: usize) -> FixedHostArenaPlan<u64> {
    FixedHostArenaPlan::new(
        count,
        Slot::FixedScalar(Scalar::Unsigned(IntegerWidth::W64)),
    )
    .unwrap()
}
fn lanes(
    budget: &crate::ManagedMemoryBudget,
    physical: usize,
) -> [Option<FixedHostArenaAdmission>; 6] {
    core::array::from_fn(|_| Some(word_plan(65).admit_prefix(physical, budget).unwrap()))
}

#[test]
fn fixed_workspace_preserves_layout_and_fits_original_authorities() {
    assert_eq!(
        core::mem::size_of::<GroupHandle>(),
        core::mem::size_of::<Rc<FixedHostArenaAuthority>>()
    );
    assert!(
        core::mem::size_of::<GroupAuthority<6>>()
            <= 6 * core::mem::size_of::<FixedHostArenaAuthority>()
    );
    assert_eq!(
        core::mem::size_of::<PlannedHostArenaAllocator>(),
        2 * core::mem::size_of::<usize>()
    );
}

#[test]
fn fixed_workspace_keeps_all_claims_until_last_typed_owner_and_fresh_ids() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let bytes = word_plan(65).admission_bytes().unwrap() * 6;
    let mut workspace = FixedHostArenaWorkspace::new(lanes(&budget, 65));
    assert!(workspace.is_grouped());
    let mut projections = core::array::from_fn::<_, 6, _>(|i| workspace.project::<u64>(i).unwrap());
    assert_eq!(budget.used_bytes(), bytes);
    for i in 0..6 {
        assert!(projections[i].0.iter().all(|v| *v == 0));
        for j in 0..i {
            assert_ne!(projections[i].1, projections[j].1);
            assert_ne!(projections[i].0.as_ptr(), projections[j].0.as_ptr());
        }
        projections[i].0.fill(i as u64 + 1);
    }
    for (i, (values, _)) in projections.iter().enumerate() {
        assert!(values.iter().all(|v| *v == i as u64 + 1));
    }
    assert!(workspace.project::<u64>(0).is_err());
    drop(workspace);
    let [a, b, c, d, e, f] = projections;
    drop((a, c, e));
    assert_eq!(budget.used_bytes(), bytes);
    drop((b, d));
    assert_eq!(budget.used_bytes(), bytes);
    drop(f);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn fixed_workspace_rejects_wrong_type_before_consuming_exclusive_projection() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let mut workspace = FixedHostArenaWorkspace::new(lanes(&budget, 9));
    assert!(workspace.is_grouped());
    assert!(workspace.project::<f64>(0).is_err());
    assert!(workspace.project::<u64>(6).is_err());
    let (values, _) = workspace.project::<u64>(0).unwrap();
    assert_eq!(values.len(), 9);
    assert!(workspace.project::<u64>(0).is_err());
    drop((workspace, values));
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn fixed_workspace_zero_physical_prefixes_keep_full_claim_and_single_issuance() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let mut workspace = FixedHostArenaWorkspace::new(lanes(&budget, 0));
    assert!(workspace.is_grouped());
    let (empty, _) = workspace.project::<u64>(0).unwrap();
    assert!(empty.is_empty());
    assert!(workspace.project::<u64>(0).is_err());
    drop(workspace);
    assert_eq!(
        budget.used_bytes(),
        word_plan(65).admission_bytes().unwrap() * 6
    );
    drop(empty);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn fixed_workspace_partial_projection_and_unprojected_drop_release_exactly_once() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    for issued in 0..=6 {
        let mut workspace = FixedHostArenaWorkspace::new(lanes(&budget, 7));
        let mut outputs = Vec::new();
        for i in 0..issued {
            outputs.push(workspace.project::<u64>(i).unwrap());
        }
        drop(workspace);
        if issued != 0 {
            assert!(budget.used_bytes() > 0);
        }
        drop(outputs);
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn fixed_workspace_mixed_types_align_disjoint_views_and_destroy_initialized_strings() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let byte = FixedHostArenaPlan::<u8>::new(13, Slot::FixedScalar(Scalar::Bool)).unwrap();
    let float =
        FixedHostArenaPlan::<f64>::new(7, Slot::FixedScalar(Scalar::Floating(FloatWidth::W64)))
            .unwrap();
    let string = FixedHostArenaPlan::<String>::new(3, Slot::StringHeader).unwrap();
    let value =
        FixedHostArenaPlan::<Option<crate::Value>>::new(9, Slot::CanonicalValueHandle).unwrap();
    let mut workspace = FixedHostArenaWorkspace::new([
        Some(byte.admit_prefix(13, &budget).unwrap()),
        Some(word_plan(5).admit_prefix(5, &budget).unwrap()),
        Some(float.admit_prefix(7, &budget).unwrap()),
        Some(string.admit_prefix(3, &budget).unwrap()),
        Some(value.admit_prefix(9, &budget).unwrap()),
        Some(word_plan(1).admit_prefix(1, &budget).unwrap()),
    ]);
    assert!(workspace.is_grouped());
    let (mut bytes, _) = workspace.project::<u8>(0).unwrap();
    let (mut words, _) = workspace.project::<u64>(1).unwrap();
    let (mut floats, _) = workspace.project::<f64>(2).unwrap();
    let (mut strings, _) = workspace.project::<String>(3).unwrap();
    let (values, _) = workspace.project::<Option<crate::Value>>(4).unwrap();
    let (tail, _) = workspace.project::<u64>(5).unwrap();
    assert_eq!(words.as_ptr() as usize % core::mem::align_of::<u64>(), 0);
    assert_eq!(
        strings.as_ptr() as usize % core::mem::align_of::<String>(),
        0
    );
    let spans = [
        (bytes.as_ptr() as usize, 13),
        (words.as_ptr() as usize, 40),
        (floats.as_ptr() as usize, 56),
        (
            strings.as_ptr() as usize,
            3 * core::mem::size_of::<String>(),
        ),
        (
            values.as_ptr() as usize,
            9 * core::mem::size_of::<Option<crate::Value>>(),
        ),
        (tail.as_ptr() as usize, 8),
    ];
    for pair in spans.windows(2) {
        assert!(pair[0].0 + pair[0].1 <= pair[1].0);
    }
    bytes.fill(1);
    words.fill(23);
    floats.fill(3.25);
    assert!(strings.iter().all(String::is_empty));
    strings[1] = "initialized Rust object with separately owned backing".into();
    assert!(values.iter().all(Option::is_none));
    drop(workspace);
    assert_eq!(
        &strings[1],
        "initialized Rust object with separately owned backing"
    );
    assert!(words.iter().all(|v| *v == 23));
    drop((bytes, words, floats, strings, values, tail));
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn fixed_workspace_preserves_sequential_quota_denial_and_tighter_views() {
    let plan = word_plan(65);
    let admitted = plan.admission_bytes().unwrap();
    let budget = crate::ManagedMemoryBudget::new(admitted * 6);
    let mut receipts: [Option<FixedHostArenaAdmission>; 6] = core::array::from_fn(|_| None);
    for failed in 0..6 {
        let tight = budget.with_limits(admitted * (failed as u64 + 1) - 1, u64::MAX);
        let result = plan.admit_prefix(0, &tight);
        assert!(
            matches!(result, Err(MemoryRuntimeError::BudgetExceeded {requested, limit, ..})
            if requested == admitted * (failed as u64 + 1) && limit == requested - 1)
        );
        assert_eq!(budget.used_bytes(), admitted * failed as u64);
        receipts[failed] = Some(plan.admit_prefix(0, &budget).unwrap());
    }
    let mut workspace = FixedHostArenaWorkspace::new(receipts);
    assert!(workspace.is_grouped());
    assert_eq!(budget.used_bytes(), admitted * 6);
    assert!(plan.admit_prefix(1, &budget).is_err());
    let (empty, _) = workspace.project::<u64>(0).unwrap();
    drop((workspace, empty));
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn fixed_workspace_foreign_accounts_use_independent_claims_without_rehoming() {
    let a = crate::ManagedMemoryBudget::new(1 << 20);
    let b = crate::ManagedMemoryBudget::new(1 << 20);
    let mut receipts = lanes(&a, 7);
    receipts[3] = Some(word_plan(65).admit_prefix(7, &b).unwrap());
    let mut workspace = FixedHostArenaWorkspace::new(receipts);
    assert!(!workspace.is_grouped());
    assert_eq!(a.used_bytes(), word_plan(65).admission_bytes().unwrap() * 5);
    let (x, _) = workspace.project::<u64>(3).unwrap();
    drop(workspace);
    assert_eq!(a.used_bytes(), 0);
    assert_eq!(b.used_bytes(), word_plan(65).admission_bytes().unwrap());
    drop(x);
    assert_eq!(b.used_bytes(), 0);
}

#[test]
fn fixed_workspace_small_missing_and_zero_logical_lanes_keep_standalone_behavior() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let mut workspace =
        FixedHostArenaWorkspace::new([Some(word_plan(65).admit_prefix(7, &budget).unwrap()), None]);
    assert!(!workspace.is_grouped());
    assert!(workspace.project::<u64>(1).is_err());
    assert!(workspace.project::<f64>(0).is_err());
    let (values, _) = workspace.project::<u64>(0).unwrap();
    drop((workspace, values));
    assert_eq!(budget.used_bytes(), 0);
    let mut workspace = FixedHostArenaWorkspace::new(core::array::from_fn::<_, 6, _>(|_| {
        Some(word_plan(0).admit_prefix(0, &budget).unwrap())
    }));
    assert!(!workspace.is_grouped());
    let (_, first) = workspace.project::<u64>(0).unwrap();
    let (_, next) = workspace.project::<u64>(1).unwrap();
    assert_ne!(first, next);
    drop(workspace);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn fixed_workspace_failed_group_allocation_falls_back_without_recharging_or_losing_receipts() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let expected = word_plan(65).admission_bytes().unwrap() * 6;
    let mut workspace =
        FixedHostArenaWorkspace::new_with_allocator(lanes(&budget, 7), |bytes, alignment| {
            Err(MemoryRuntimeError::AllocationFailed {
                object: Some(MemoryObjectId::new(0)),
                requested: bytes,
                alignment,
                space: MemorySpace::Host,
            })
        });
    assert!(!workspace.is_grouped());
    assert_eq!(budget.used_bytes(), expected);
    let (values, _) = workspace.project::<u64>(0).unwrap();
    assert_eq!(values.len(), 7);
    assert_eq!(budget.used_bytes(), expected);
    drop(workspace);
    assert_eq!(budget.used_bytes(), expected / 6);
    drop(values);
    assert_eq!(budget.used_bytes(), 0);
}

#[test]
fn fixed_workspace_value_projection_drops_admitted_owners_and_preserves_external_aliases() {
    use crate::snapshot::{SnapshotValidationContext, ValueDataDraft, ValueDraft};
    use crate::{SchemaBody, SchemaDraft, SchemaTableBuilder};
    let mut builder = SchemaTableBuilder::new();
    let handle = builder
        .insert(
            SchemaDraft {
                body: SchemaBody::String,
                dimension_parameters: Box::new([]),
            }
            .finalize()
            .unwrap(),
        )
        .unwrap();
    let build = builder.finish().unwrap();
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let value = ValueDraft {
        schema: build.resolve(handle).unwrap(),
        shape_values: Box::new([]),
        data: ValueDataDraft::String("live admitted alias".into()),
    }
    .finalize(&SnapshotValidationContext::new(&build.table))
    .unwrap()
    .admit_into_memory_budget(&budget)
    .unwrap();
    let alias = value.clone();
    let baseline = (budget.used_bytes(), budget.retained_snapshot_nodes());
    let plan =
        FixedHostArenaPlan::<Option<crate::Value>>::new(65, Slot::CanonicalValueHandle).unwrap();
    let receipts =
        core::array::from_fn::<_, 6, _>(|_| Some(plan.admit_prefix(2, &budget).unwrap()));
    let mut workspace = FixedHostArenaWorkspace::new(receipts);
    assert!(workspace.is_grouped());
    let (mut values, _) = workspace.project::<Option<crate::Value>>(0).unwrap();
    values[0] = Some(value);
    values[1] = Some(alias.clone());
    drop(workspace);
    assert_eq!(budget.retained_snapshot_nodes(), baseline.1);
    drop(values);
    assert_eq!(
        (budget.used_bytes(), budget.retained_snapshot_nodes()),
        baseline
    );
    assert_eq!(
        alias.canonical_data_draft().unwrap(),
        ValueDataDraft::String("live admitted alias".into())
    );
    drop(alias);
    assert_eq!((budget.used_bytes(), budget.retained_nodes()), (0, 0));
}

#[test]
fn fixed_workspace_grouped_empty_and_missing_lanes_remain_distinct_and_exclusive() {
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    for missing in [false, true] {
        let receipts = core::array::from_fn::<_, 8, _>(|i| {
            if i == 3 {
                if missing {
                    None
                } else {
                    Some(word_plan(0).admit_prefix(0, &budget).unwrap())
                }
            } else {
                Some(word_plan(65).admit_prefix(7, &budget).unwrap())
            }
        });
        let mut workspace = FixedHostArenaWorkspace::new(receipts);
        assert!(workspace.is_grouped());
        let expected = word_plan(65).admission_bytes().unwrap() * 7;
        let (word, first_id) = workspace.project::<u64>(0).unwrap();
        assert!(workspace.project::<f64>(3).is_err());
        if missing {
            assert!(workspace.project::<u64>(3).is_err());
            drop((workspace, word));
        } else {
            let (empty, empty_id) = workspace.project::<u64>(3).unwrap();
            assert!(empty.is_empty());
            assert_ne!(first_id, empty_id);
            assert!(workspace.project::<u64>(3).is_err());
            drop((workspace, word));
            assert_eq!(budget.used_bytes(), expected);
            drop(empty);
        }
        assert_eq!(budget.used_bytes(), 0);
    }
}

#[test]
fn fixed_workspace_combined_layout_overflow_retains_unmaterialized_separate_receipts() {
    let budget = crate::ManagedMemoryBudget::new(u64::MAX);
    let count = isize::MAX as usize / 2 + 1;
    let plan = FixedHostArenaPlan::<u8>::new(count, Slot::FixedScalar(Scalar::Bool)).unwrap();
    let a = plan.admit_prefix(count, &budget).unwrap();
    let b = plan.admit_prefix(count, &budget).unwrap();
    let workspace = FixedHostArenaWorkspace::new([Some(a), Some(b)]);
    assert!(!workspace.is_grouped());
    assert_eq!(budget.used_bytes(), plan.admission_bytes().unwrap() * 2);
    drop(workspace);
    assert_eq!(budget.used_bytes(), 0);
}
