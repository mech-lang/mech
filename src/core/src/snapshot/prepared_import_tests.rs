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
    recipe: &PreparedSnapshotImport,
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
            raw.clone()
                .into_independent_memory_budget_prepared(&mut claim, recipe)?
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
fn prepared_snapshot_import_exact_capacity_nodes_failures_ieee_and_cleanup_match_original() {
    for case in 0..10 {
        let raw = value(case);
        let recipe = raw.prepare_memory_budget_import().unwrap();
        let memory = crate::ManagedMemoryBudget::new(u64::MAX);
        let bound = raw.unshared_memory_budget_admission_bytes(&memory).unwrap();
        let nodes = recipe.retained.1;
        for (bytes, node_cap, failure) in [
            (bound, nodes, u32::MAX),
            (bound - 1, nodes, u32::MAX),
            (bound, nodes - 1, u32::MAX),
            (bound, nodes, 0),
            (bound, nodes, 1),
            (bound, nodes, u32::MAX),
        ] {
            let old = import(&raw, &recipe, false, bytes, node_cap, failure);
            let new = import(&raw, &recipe, true, bytes, node_cap, failure);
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
fn prepared_snapshot_import_foreign_equal_roots_rebound_shapes_and_schema_owners_use_full_measurement()
 {
    let raw = value(1);
    let mut recipe = raw.prepare_memory_budget_import().unwrap();
    assert!(recipe.matches(&raw) && recipe.matches(&raw.clone()));
    let mut different_shape = raw.clone();
    different_shape.shape = Arc::new((*raw.shape).clone());
    let mut different_schemas = raw.clone();
    different_schemas.schemas = Some(Arc::new((**raw.schemas.as_ref().unwrap()).clone()));
    for other in [value(1), different_shape, different_schemas, value(2)] {
        assert!(!recipe.matches(&other));
        // Deliberately poison a FOREIGN private test quotation. A mismatch must
        // not use these numbers, even when the canonical payload is equal.
        recipe.retained = (0, 0);
        let memory = crate::ManagedMemoryBudget::new(1_000_000);
        let bound = other
            .unshared_memory_budget_admission_bytes(&memory)
            .unwrap();
        assert_eq!(
            import(&other, &recipe, true, bound, u64::MAX, u32::MAX),
            import(&other, &recipe, false, bound, u64::MAX, u32::MAX)
        );
    }
}
#[test]
fn prepared_snapshot_import_preserves_independent_aliases_same_and_foreign_accounts() {
    let raw = value(2);
    let recipe = raw.prepare_memory_budget_import().unwrap();
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let bound = raw.unshared_memory_budget_admission_bytes(&memory).unwrap();
    let mut a_claim = memory.reserve_capacity(bound).unwrap();
    let a = raw
        .clone()
        .into_independent_memory_budget_prepared(&mut a_claim, &recipe)
        .unwrap();
    let mut b_claim = memory.reserve_capacity(bound).unwrap();
    let b = raw
        .clone()
        .into_independent_memory_budget_prepared(&mut b_claim, &recipe)
        .unwrap();
    assert!(!Arc::ptr_eq(&a.root, &b.root));
    assert!(a.shares_frozen_storage(&b));
    let mut same_claim = memory.reserve_capacity(bound).unwrap();
    let same = a
        .clone()
        .into_independent_memory_budget_prepared(&mut same_claim, &recipe)
        .unwrap();
    assert!(Arc::ptr_eq(&a.root, &same.root));
    let foreign = crate::ManagedMemoryBudget::new(1_000_000);
    let mut foreign_claim = foreign.reserve_capacity(bound).unwrap();
    let moved = same
        .into_independent_memory_budget_prepared(&mut foreign_claim, &recipe)
        .unwrap();
    assert!(moved.shares_frozen_storage(&raw));
    assert_eq!(
        moved.canonical_data_draft().unwrap(),
        raw.canonical_data_draft().unwrap()
    );
    drop((a, b, moved, a_claim, b_claim, same_claim, foreign_claim));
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
fn prepared_snapshot_import_weak_shells_cannot_retain_payload_budget_or_match_new_allocations() {
    let raw = value(1);
    let recipe = raw.prepare_memory_budget_import().unwrap();
    let expected = core::mem::size_of::<PreparedSnapshotImport>() as u64
        + Value::shared_owner_allocation_bytes(
            core::mem::size_of::<FrozenSnapshotStorage>(),
            core::mem::align_of::<FrozenSnapshotStorage>(),
        )
        + Value::shared_owner_allocation_bytes(
            core::mem::size_of::<SchemaTable>(),
            core::mem::align_of::<SchemaTable>(),
        )
        + Value::shared_owner_allocation_bytes(
            core::mem::size_of::<ShapeInstance>(),
            core::mem::align_of::<ShapeInstance>(),
        );
    assert_eq!(recipe.retained_metadata_bytes(), expected);
    assert_eq!(format!("{recipe:?}"), "PreparedSnapshotImport { .. }");
    let memory = crate::ManagedMemoryBudget::new(1_000_000);
    let mut claim = memory
        .reserve_capacity(raw.unshared_memory_budget_admission_bytes(&memory).unwrap())
        .unwrap();
    let owned = raw
        .clone()
        .into_independent_memory_budget_prepared(&mut claim, &recipe)
        .unwrap();
    drop((raw, owned, claim));
    assert_eq!(
        (memory.used_bytes(), memory.retained_snapshot_nodes()),
        (0, 0)
    );
    assert!(
        recipe.root.upgrade().is_none()
            && recipe.shape.upgrade().is_none()
            && recipe.schemas.upgrade().is_none()
    );
    for _ in 0..128 {
        assert!(!recipe.matches(&value(1)));
    }
}
