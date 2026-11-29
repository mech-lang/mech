use super::*;
use crate::{DimensionExpr, SchemaDraft, SchemaTableBuilder};
fn value(case: usize) -> Value {
    let (body, data) = match case {
        0 => (
            SchemaBody::Matrix {
                element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W8)),
                dimensions: vec![DimensionExpr::Constant(1), DimensionExpr::Constant(3)].into(),
            },
            ValueDataDraft::Matrix(
                vec![
                    ValueDataDraft::U8(1),
                    ValueDataDraft::U8(2),
                    ValueDataDraft::U8(3),
                ]
                .into(),
            ),
        ),
        1 => (
            SchemaBody::String,
            ValueDataDraft::String("immutable éACGT".into()),
        ),
        2 => (
            SchemaBody::Tuple(
                vec![
                    SchemaBody::String,
                    SchemaBody::UnsignedInteger(IntegerWidth::W64),
                    SchemaBody::FloatingPoint(FloatWidth::W64),
                ]
                .into(),
            ),
            ValueDataDraft::Tuple(
                vec![
                    ValueDataDraft::String("nested".into()),
                    ValueDataDraft::U64(17),
                    ValueDataDraft::F64(super::super::F64Bits::from_bits(0x7ff8_1234_5678_abcd)),
                ]
                .into(),
            ),
        ),
        n => {
            let bits = [
                0,
                1,
                (-0.0f64).to_bits(),
                f64::MAX.to_bits(),
                f64::INFINITY.to_bits(),
                0x7ff8_1234_5678_abcd,
                0x7ff0_1234_5678_abcd,
            ][n - 3];
            (
                SchemaBody::FloatingPoint(FloatWidth::W64),
                ValueDataDraft::F64(super::super::F64Bits::from_bits(bits)),
            )
        }
    };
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
    let schema = build.resolve(handle).unwrap();
    let schemas = Arc::new(build.table);
    if case == 0 {
        let shape = schemas
            .get(schema)
            .unwrap()
            .instantiate_shape(Box::new([]))
            .unwrap();
        return Value::from_unsigned_matrix_buffer(
            schema,
            shape,
            UnsignedMatrixBuffer::U8(vec![1, 2, 3]),
            schemas,
        )
        .unwrap();
    }
    ValueDraft {
        schema,
        shape_values: Box::new([]),
        data,
    }
    .finalize(&SnapshotValidationContext::with_shared_schemas(&schemas))
    .unwrap()
}

fn import(
    raw: &Value,
    template: &SnapshotImportTemplate,
    prepared: bool,
    bytes: u64,
    nodes: u64,
    failure: u32,
) -> (Result<(ValueDataDraft, u64, u64), String>, (u64, u64)) {
    let memory = crate::ManagedMemoryBudget::new(bytes).with_limits(bytes, nodes);
    memory.inject_snapshot_import_failure_after(failure);
    let bound = raw.unshared_memory_budget_admission_bytes(&memory).unwrap();
    let result = (|| {
        let mut claim = memory.reserve_capacity(bound)?;
        let owned = if prepared {
            template.import_independent(&mut claim)?
        } else {
            raw.clone().into_independent_memory_budget(&mut claim)?
        };
        let result = (
            owned.canonical_data_draft().unwrap(),
            memory.used_bytes(),
            memory.retained_snapshot_nodes(),
        );
        drop((owned, claim));
        Ok::<_, crate::MemoryRuntimeError>(result)
    })()
    .map_err(|error| format!("{error:?}"));
    (
        result,
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
    )
}
#[test]
fn closed_snapshot_import_exact_capacity_nodes_failures_ieee_and_cleanup_match_original() {
    for case in 0..10 {
        let raw = value(case);
        let template = raw.prepare_memory_budget_import().unwrap();
        assert_eq!(
            template.source_required_bytes(),
            raw.memory_budget_required_bytes().unwrap()
        );
        let memory = crate::ManagedMemoryBudget::new(u64::MAX);
        let bound = raw.unshared_memory_budget_admission_bytes(&memory).unwrap();
        let nodes = template.retained.1;
        for (bytes, node_cap, failure) in [
            (bound, nodes, u32::MAX),
            (bound - 1, nodes, u32::MAX),
            (bound, nodes - 1, u32::MAX),
            (bound, nodes, 0),
            (bound, nodes, 1),
            (bound, nodes, u32::MAX),
        ] {
            let old = import(&raw, &template, false, bytes, node_cap, failure);
            let new = import(&raw, &template, true, bytes, node_cap, failure);
            assert_eq!(
                new, old,
                "case{case},bytes{bytes},nodes{node_cap},failure{failure}"
            );
            assert_eq!(
                new.0.is_ok(),
                bytes == bound && node_cap == nodes && failure == u32::MAX
            );
            assert_eq!(new.1, (0, 0));
        }
        assert_eq!(
            raw.canonical_data_draft().unwrap(),
            value(case).canonical_data_draft().unwrap()
        );
    }
}
#[test]
fn closed_snapshot_import_captures_actual_metadata_and_cannot_substitute_foreign_values() {
    let mut raw = value(1);
    let original = raw.clone();
    let template = raw.prepare_memory_budget_import().unwrap();
    raw.shape = Arc::new((*raw.shape).clone());
    raw.schemas = Some(Arc::new((**raw.schemas.as_ref().unwrap()).clone()));
    assert!(!Arc::ptr_eq(&raw.shape, &template.source.shape));
    assert!(!Arc::ptr_eq(
        raw.schemas.as_ref().unwrap(),
        template.source.schemas.as_ref().unwrap()
    ));
    drop(raw);
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let bound = original
        .unshared_memory_budget_admission_bytes(&memory)
        .unwrap();
    let mut claim = memory.reserve_capacity(bound).unwrap();
    let actual = template.import_independent(&mut claim).unwrap();
    assert!(Arc::ptr_eq(&actual.shape, &original.shape));
    assert!(Arc::ptr_eq(
        actual.schemas.as_ref().unwrap(),
        original.schemas.as_ref().unwrap()
    ));
    assert!(actual.shares_frozen_storage(&original));
    let foreign = value(2);
    let foreign_template = foreign.prepare_memory_budget_import().unwrap();
    let mut foreign_claim = memory
        .reserve_capacity(
            foreign
                .unshared_memory_budget_admission_bytes(&memory)
                .unwrap(),
        )
        .unwrap();
    let other = foreign_template
        .import_independent(&mut foreign_claim)
        .unwrap();
    assert_eq!(
        actual.canonical_data_draft().unwrap(),
        original.canonical_data_draft().unwrap()
    );
    assert_eq!(
        other.canonical_data_draft().unwrap(),
        foreign.canonical_data_draft().unwrap()
    );
    assert_ne!(
        actual.canonical_data_draft().unwrap(),
        other.canonical_data_draft().unwrap()
    );
    drop((actual, other, claim, foreign_claim));
    assert_eq!(
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
        (0, 0)
    );
}
#[test]
fn closed_snapshot_import_preserves_independent_aliases_same_and_foreign_accounts() {
    let raw = value(2);
    let template = raw.prepare_memory_budget_import().unwrap();
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let bound = raw.unshared_memory_budget_admission_bytes(&memory).unwrap();
    let mut a_claim = memory.reserve_capacity(bound).unwrap();
    let a = template.import_independent(&mut a_claim).unwrap();
    let mut b_claim = memory.reserve_capacity(bound).unwrap();
    let b = template.import_independent(&mut b_claim).unwrap();
    assert!(!Arc::ptr_eq(&a.root, &b.root));
    assert!(a.shares_frozen_storage(&b));
    let funded = a.prepare_memory_budget_import().unwrap();
    let mut same_claim = memory.reserve_capacity(bound).unwrap();
    let same = funded.import_independent(&mut same_claim).unwrap();
    assert!(Arc::ptr_eq(&a.root, &same.root));
    let foreign = crate::ManagedMemoryBudget::new(1_000_000);
    let mut foreign_claim = foreign.reserve_capacity(bound).unwrap();
    let moved = funded.import_independent(&mut foreign_claim).unwrap();
    assert!(moved.shares_frozen_storage(&raw));
    assert_eq!(
        moved.canonical_data_draft().unwrap(),
        raw.canonical_data_draft().unwrap()
    );
    drop((
        a,
        b,
        same,
        moved,
        funded,
        a_claim,
        b_claim,
        same_claim,
        foreign_claim,
    ));
    assert_eq!(
        (
            memory.used_bytes(),
            foreign.used_bytes(),
            memory.retained_snapshot_nodes(),
            foreign.retained_snapshot_nodes()
        ),
        (0, 0, 0, 0)
    );
}
#[test]
fn closed_snapshot_import_strong_source_budget_lifetime_and_clones_are_explicit() {
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let owned = value(1).admit_into_memory_budget(&memory).unwrap();
    let held = (memory.used_bytes(), memory.retained_snapshot_nodes());
    assert!(held.0 > 0 && held.1 > 0);
    let root = Arc::downgrade(&owned.root);
    let data = Arc::downgrade(&owned.root.data);
    let template = owned.prepare_memory_budget_import().unwrap();
    assert!(Arc::ptr_eq(&owned.root, &template.source.root));
    assert_eq!(format!("{template:?}"), "SnapshotImportTemplate { .. }");
    let clone = template.clone();
    drop(owned);
    assert_eq!(
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
        held
    );
    assert!(root.upgrade().is_some() && data.upgrade().is_some());
    drop(template);
    assert_eq!(
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
        held
    );
    drop(clone);
    assert_eq!(
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
        (0, 0)
    );
    assert!(root.upgrade().is_none() && data.upgrade().is_none());
}
#[test]
fn closed_snapshot_import_preparation_caches_no_account_or_denial_and_retries_same_budget() {
    let raw = value(0);
    let template = raw.prepare_memory_budget_import().unwrap();
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let bound = raw.unshared_memory_budget_admission_bytes(&memory).unwrap();
    let nodes = template.retained.1;
    let short = memory.with_limits(bound, nodes - 1);
    let mut claim = short.reserve_capacity(bound).unwrap();
    assert!(template.import_independent(&mut claim).is_err());
    drop(claim);
    assert_eq!(
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
        (0, 0)
    );
    for failure in [0, 1] {
        memory.inject_snapshot_import_failure_after(failure);
        let mut claim = memory.reserve_capacity(bound).unwrap();
        assert!(matches!(
            template.import_independent(&mut claim),
            Err(crate::MemoryRuntimeError::AllocationFailed { .. })
        ));
        drop(claim);
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
    memory.inject_snapshot_import_failure_after(u32::MAX);
    for _ in 0..3 {
        let mut claim = memory.reserve_capacity(bound).unwrap();
        let output = template.import_independent(&mut claim).unwrap();
        assert_eq!(
            output.canonical_data_draft().unwrap(),
            raw.canonical_data_draft().unwrap()
        );
        drop((output, claim));
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
}
