use super::*;
use crate::snapshot::{
    F64Bits, NamedValueDraft, SequenceView, SnapshotValidationContext, ValueDataDraft as Draft,
    ValueDraft,
};
use crate::{DimensionExpr, FloatWidth, SchemaDraft, SchemaField, SchemaTableBuilder};

fn arena(bodies: Vec<SchemaBody>) -> (Arc<SchemaTable>, Vec<SchemaId>) {
    let mut builder = SchemaTableBuilder::new();
    let handles: Vec<_> = bodies
        .into_iter()
        .map(|body| {
            builder
                .insert(
                    SchemaDraft {
                        body,
                        dimension_parameters: Box::new([]),
                    }
                    .finalize()
                    .unwrap(),
                )
                .unwrap()
        })
        .collect();
    let built = builder.finish().unwrap();
    let ids = handles
        .into_iter()
        .map(|handle| built.resolve(handle).unwrap())
        .collect();
    (Arc::new(built.table), ids)
}
fn shape(schemas: &SchemaTable, id: SchemaId) -> ShapeInstance {
    schemas
        .get(id)
        .unwrap()
        .instantiate_shape(Box::new([]))
        .unwrap()
}
fn matrix(kind: SchemaBody, rows: u64, columns: u64) -> SchemaBody {
    SchemaBody::Matrix {
        element: Box::new(kind),
        dimensions: [
            DimensionExpr::Constant(rows),
            DimensionExpr::Constant(columns),
        ]
        .into(),
    }
}
fn kind(at: usize) -> SchemaBody {
    match at {
        0 => SchemaBody::FloatingPoint(FloatWidth::W64),
        1 => SchemaBody::SignedInteger(IntegerWidth::W64),
        2 => SchemaBody::Bool,
        3 => SchemaBody::UnsignedInteger(IntegerWidth::W8),
        4 => SchemaBody::UnsignedInteger(IntegerWidth::W16),
        5 => SchemaBody::UnsignedInteger(IntegerWidth::W32),
        6 => SchemaBody::UnsignedInteger(IntegerWidth::W64),
        _ => unreachable!(),
    }
}
fn buffer(at: usize, count: usize) -> NumericMatrixBuffer {
    let bits = [
        0,
        0x8000_0000_0000_0000,
        1,
        0x000f_ffff_ffff_ffff,
        0x7ff0_0000_0000_0000,
        0xfff0_0000_0000_0000,
        0x7ff8_0000_0000_0042,
        0x7ff0_0000_0000_0067,
    ];
    match at {
        0 => NumericMatrixBuffer::F64(
            (0..count)
                .map(|i| F64Bits::from_bits(bits[i % bits.len()]))
                .collect(),
        ),
        1 => NumericMatrixBuffer::I64(
            (0..count)
                .map(|i| [i64::MIN, -1, 0, 1, i64::MAX][i % 5])
                .collect(),
        ),
        2 => NumericMatrixBuffer::Bool((0..count).map(|i| i % 2 == 0).collect()),
        3 => {
            let mut v = Vec::with_capacity(count + 17);
            v.extend((0..count).map(|i| (i % 251) as u8));
            NumericMatrixBuffer::Unsigned(UnsignedMatrixBuffer::U8(v))
        }
        4 => {
            let mut v = Vec::with_capacity(count + 17);
            v.extend((0..count).map(|i| (257 + i) as u16));
            NumericMatrixBuffer::Unsigned(UnsignedMatrixBuffer::U16(v))
        }
        5 => {
            let mut v = Vec::with_capacity(count + 17);
            v.extend((0..count).map(|i| (65537 + i) as u32));
            NumericMatrixBuffer::Unsigned(UnsignedMatrixBuffer::U32(v))
        }
        6 => {
            let mut v = Vec::with_capacity(count + 17);
            v.extend((0..count).map(|i| u64::MAX - i as u64));
            NumericMatrixBuffer::Unsigned(UnsignedMatrixBuffer::U64(v))
        }
        _ => unreachable!(),
    }
}
fn pointer(view: SequenceView<'_>) -> usize {
    match view {
        SequenceView::F64(v) => v.as_ptr() as usize,
        SequenceView::I64(v) => v.as_ptr() as usize,
        SequenceView::Bool(v) => v.as_ptr() as usize,
        SequenceView::U8(v) => v.as_ptr() as usize,
        SequenceView::U16(v) => v.as_ptr() as usize,
        SequenceView::U32(v) => v.as_ptr() as usize,
        SequenceView::U64(v) => v.as_ptr() as usize,
        _ => panic!("test numeric kind"),
    }
}
fn draft(buffer: &NumericMatrixBuffer) -> Draft {
    let cells: Vec<_> = match buffer.elements() {
        SequenceView::F64(v) => v.iter().copied().map(Draft::F64).collect(),
        SequenceView::I64(v) => v.iter().copied().map(Draft::I64).collect(),
        SequenceView::Bool(v) => v.iter().copied().map(Draft::Bool).collect(),
        SequenceView::U8(v) => v.iter().copied().map(Draft::U8).collect(),
        SequenceView::U16(v) => v.iter().copied().map(Draft::U16).collect(),
        SequenceView::U32(v) => v.iter().copied().map(Draft::U32).collect(),
        SequenceView::U64(v) => v.iter().copied().map(Draft::U64).collect(),
        _ => panic!("test numeric kind"),
    };
    Draft::Matrix(cells.into())
}
fn fields(value: &Value) -> &[ValueData] {
    match value.data() {
        ValueData::Tuple(v) => v,
        ValueData::Record(v) => v.fields(),
        _ => panic!("aggregate"),
    }
}
fn assert_same(actual: &Value, ordinary: &Value, schemas: &SchemaTable) {
    assert_eq!(actual.schema_key(), ordinary.schema_key());
    assert_eq!(actual.shape(), ordinary.shape());
    assert_eq!(
        actual.canonical_data_draft().unwrap(),
        ordinary.canonical_data_draft().unwrap()
    );
    assert_eq!(
        actual.canonical_snapshot_bytes(schemas).unwrap(),
        ordinary.canonical_snapshot_bytes(schemas).unwrap()
    );
    assert_eq!(
        actual.value_hash(schemas).unwrap(),
        ordinary.value_hash(schemas).unwrap()
    );
}

#[test]
fn numeric_composite_direct_fields_keep_all_kinds_bits_storage_and_canonical_encoding() {
    for count in [0, 1, 3, 8, 13] {
        for record in [false, true] {
            let matrices: Vec<_> = (0..7).map(|i| matrix(kind(i), 1, count)).collect();
            let output = if record {
                SchemaBody::Record(
                    matrices
                        .iter()
                        .enumerate()
                        .map(|(i, schema)| SchemaField {
                            name: format!("field-{i}"),
                            schema: schema.clone(),
                        })
                        .collect(),
                )
            } else {
                SchemaBody::Tuple(matrices.clone().into())
            };
            let mut bodies = matrices;
            bodies.push(output);
            let (schemas, ids) = arena(bodies);
            let output = ids[7];
            let headers: Vec<_> = ids[..7]
                .iter()
                .map(|&id| (id, shape(&schemas, id)))
                .collect();
            let constructor = CompositeSnapshotConstructor::bind(
                output,
                shape(&schemas, output),
                &headers,
                schemas.clone(),
            )
            .unwrap();
            let buffers: Vec<_> = (0..7).map(|i| buffer(i, count as usize)).collect();
            let pointers: Vec<_> = buffers.iter().map(|b| pointer(b.elements())).collect();
            let drafts: Vec<_> = buffers.iter().map(draft).collect();
            let data = if record {
                Draft::Record(
                    drafts
                        .into_iter()
                        .enumerate()
                        .map(|(i, value)| NamedValueDraft {
                            name: format!("field-{i}"),
                            value,
                        })
                        .collect(),
                )
            } else {
                Draft::Tuple(drafts.into())
            };
            let ordinary = ValueDraft {
                schema: output,
                shape_values: Box::new([]),
                data,
            }
            .finalize(&SnapshotValidationContext::with_shared_schemas(&schemas))
            .unwrap();
            let actual = constructor
                .construct_numeric_matrices(buffers.into())
                .unwrap();
            assert_same(&actual, &ordinary, &schemas);
            for (i, field) in fields(&actual).iter().enumerate() {
                let ValueData::Matrix(matrix) = field else {
                    panic!("matrix field")
                };
                assert_eq!(pointer(matrix.elements()), pointers[i]);
                if i >= 3 {
                    assert_eq!(matrix.unsigned_buffer_capacity(), Some(count as usize + 17));
                }
            }
        }
    }
}

#[test]
fn numeric_composite_current_shared_shapes_zero_axes_and_huge_empty_domains() {
    use crate::{
        DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
        DimensionParameterOrigin,
    };
    let declarations = || {
        (0..2)
            .map(|i| DimensionParameterDeclaration {
                id: DimensionParameterId::new(i),
                origin: DimensionParameterOrigin::Explicit,
                lifetime: DimensionLifetime::Turn,
                lower_bound: DimensionExpr::Constant(0),
                upper_bound: None,
            })
            .collect()
    };
    let field = SchemaBody::Matrix {
        element: Box::new(kind(0)),
        dimensions: (0..2)
            .map(|i| DimensionExpr::Parameter(DimensionParameterId::new(i)))
            .collect(),
    };
    let mut builder = SchemaTableBuilder::new();
    let child = builder
        .insert(
            SchemaDraft {
                body: field.clone(),
                dimension_parameters: declarations(),
            }
            .finalize()
            .unwrap(),
        )
        .unwrap();
    let output = builder
        .insert(
            SchemaDraft {
                body: SchemaBody::Tuple(vec![field.clone(), field].into()),
                dimension_parameters: declarations(),
            }
            .finalize()
            .unwrap(),
        )
        .unwrap();
    let built = builder.finish().unwrap();
    let child = built.resolve(child).unwrap();
    let output = built.resolve(output).unwrap();
    let schemas = Arc::new(built.table);
    let recipe =
        crate::snapshot::CompositeSnapshotRecipe::derive(output, &[child, child], schemas.clone())
            .unwrap();
    for (rows, columns) in [
        (0, 0),
        (0, 3),
        (3, 0),
        (1, 1),
        (3, 4),
        (0, u64::MAX),
        (u64::MAX, 0),
    ] {
        let shape = schemas
            .get(child)
            .unwrap()
            .instantiate_shape([rows, columns].into())
            .unwrap();
        let headers = [(child, shape.clone()), (child, shape)];
        let constructor = recipe
            .bind(2, |i| Some((headers[i].0, &headers[i].1)))
            .unwrap();
        let count = usize::try_from(rows.checked_mul(columns).unwrap()).unwrap();
        let buffers = vec![buffer(0, count), buffer(0, count)];
        let data = Draft::Tuple(buffers.iter().map(draft).collect());
        let ordinary = ValueDraft {
            schema: output,
            shape_values: [rows, columns].into(),
            data,
        }
        .finalize(&SnapshotValidationContext::with_shared_schemas(&schemas))
        .unwrap();
        let actual = constructor
            .construct_numeric_matrices(buffers.into())
            .unwrap();
        assert_same(&actual, &ordinary, &schemas);
        let direct = || {
            recipe
                .bind_f64_matrices(2, |_| Some((child, [rows, columns])))
                .unwrap()
        };
        let mut words = |_| {
            let NumericMatrixBuffer::F64(words) = buffer(0, count) else {
                unreachable!("F64 test bank");
            };
            Some(words)
        };
        let memory = crate::ManagedMemoryBudget::new(1 << 20);
        let bytes = ordinary.memory_budget_admission_bytes(&memory).unwrap();
        let nodes = ordinary.retained_footprint(&schemas).unwrap().node_count;
        {
            let mut short = memory.reserve_capacity(bytes - 1).unwrap();
            assert!(direct().finish(&mut words, &mut short).is_none());
        }
        let short = memory.with_limits(bytes, nodes - 1);
        {
            let mut capacity = short.reserve_capacity(bytes).unwrap();
            assert!(direct().finish(&mut words, &mut capacity).is_none());
        }
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
        let exact = memory.with_limits(bytes, nodes);
        let mut capacity = exact.reserve_capacity(bytes).unwrap();
        assert!(
            direct()
                .finish(
                    |_| Some(vec![F64Bits::from_bits(0); count + 1].into()),
                    &mut capacity
                )
                .is_none()
        );
        let value = direct().finish(words, &mut capacity).unwrap();
        assert_same(&value, &ordinary, &schemas);
        assert_eq!(memory.used_bytes(), bytes);
        assert_eq!(memory.retained_snapshot_nodes(), nodes);
        drop(value);
        assert_eq!(
            (memory.used_bytes(), memory.retained_snapshot_nodes()),
            (0, 0)
        );
    }
    let left = schemas
        .get(child)
        .unwrap()
        .instantiate_shape([2, 3].into())
        .unwrap();
    let right = schemas
        .get(child)
        .unwrap()
        .instantiate_shape([3, 2].into())
        .unwrap();
    assert!(
        recipe
            .bind(2, |i| Some((child, if i == 0 { &left } else { &right })))
            .is_err()
    );
    assert!(
        recipe
            .bind_f64_matrices(2, |i| Some((child, if i == 0 { [2, 3] } else { [3, 2] })))
            .is_none()
    );
}

#[test]
fn numeric_composite_rejects_arity_kind_cardinality_dynamic_nested_and_nominal_substitution() {
    let field = matrix(kind(0), 1, 2);
    let (schemas, ids) = arena(vec![field.clone(), SchemaBody::Tuple(vec![field].into())]);
    let constructor = CompositeSnapshotConstructor::bind(
        ids[1],
        shape(&schemas, ids[1]),
        &[(ids[0], shape(&schemas, ids[0]))],
        schemas.clone(),
    )
    .unwrap();
    assert!(
        constructor
            .construct_numeric_matrices(Box::new([]))
            .is_err()
    );
    assert!(
        constructor
            .construct_numeric_matrices(vec![buffer(0, 2), buffer(0, 2)].into())
            .is_err()
    );
    for count in [0, 1, 3] {
        assert!(
            constructor
                .construct_numeric_matrices(vec![buffer(0, count)].into())
                .is_err()
        );
    }
    for at in 1..7 {
        assert!(
            constructor
                .construct_numeric_matrices(vec![buffer(at, 2)].into())
                .is_err()
        );
    }
    assert!(
        constructor
            .construct_numeric_matrices(vec![buffer(0, 2)].into())
            .is_ok()
    );
    let nominal = SchemaBody::Atom(crate::NominalKey::from_path(
        crate::NominalKind::Atom,
        &crate::CanonicalNominalPath::new(vec!["Numeric".to_owned()]).unwrap(),
    ));
    for field in [
        SchemaBody::Dynamic,
        SchemaBody::Tuple(vec![matrix(kind(0), 1, 2)].into()),
        matrix(nominal, 1, 2),
    ] {
        let (schemas, ids) = arena(vec![field.clone(), SchemaBody::Tuple(vec![field].into())]);
        let constructor = CompositeSnapshotConstructor::bind(
            ids[1],
            shape(&schemas, ids[1]),
            &[(ids[0], shape(&schemas, ids[0]))],
            schemas.clone(),
        )
        .unwrap();
        assert!(
            constructor
                .construct_numeric_matrices(vec![buffer(0, 2)].into())
                .is_err()
        );
    }
    let field = matrix(kind(0), 1, 2);
    let outer = SchemaBody::Matrix {
        element: Box::new(field.clone()),
        dimensions: vec![DimensionExpr::Constant(1)].into(),
    };
    let (schemas, ids) = arena(vec![field, outer]);
    let constructor = CompositeSnapshotConstructor::bind(
        ids[1],
        shape(&schemas, ids[1]),
        &[(ids[0], shape(&schemas, ids[0]))],
        schemas.clone(),
    )
    .unwrap();
    assert!(
        constructor
            .construct_numeric_matrices(vec![buffer(0, 2)].into())
            .is_err()
    );
}

#[test]
fn numeric_composite_budget_transfer_preserves_field_pointers_aliases_and_cleanup() {
    let field = matrix(kind(0), 2, 3);
    let (schemas, ids) = arena(vec![
        field.clone(),
        SchemaBody::Tuple(vec![field.clone(), field].into()),
    ]);
    let constructor = CompositeSnapshotConstructor::bind(
        ids[1],
        shape(&schemas, ids[1]),
        &[
            (ids[0], shape(&schemas, ids[0])),
            (ids[0], shape(&schemas, ids[0])),
        ],
        schemas.clone(),
    )
    .unwrap();
    let buffers = vec![buffer(0, 6), buffer(0, 6)];
    let pointers: Vec<_> = buffers.iter().map(|b| pointer(b.elements())).collect();
    let actual = constructor
        .construct_numeric_matrices(buffers.into())
        .unwrap();
    let budget = crate::ManagedMemoryBudget::new(1 << 20);
    let bytes = actual.memory_budget_admission_bytes(&budget).unwrap();
    let mut reservation = budget.reserve_capacity(bytes).unwrap();
    let actual = actual.into_memory_budget(&mut reservation).unwrap();
    drop(reservation);
    let alias = actual.clone();
    let identity = actual.frozen_storage_identity();
    let saved = actual.canonical_snapshot_bytes(&schemas).unwrap();
    assert!(budget.used_bytes() > 0);
    for (i, field) in fields(&actual).iter().enumerate() {
        let ValueData::Matrix(matrix) = field else {
            panic!("matrix field")
        };
        assert_eq!(pointer(matrix.elements()), pointers[i]);
    }
    assert!(
        constructor
            .construct_numeric_matrices(vec![buffer(0, 6), buffer(1, 6)].into())
            .is_err()
    );
    assert!(identity.matches(&alias));
    assert_eq!(alias.canonical_snapshot_bytes(&schemas).unwrap(), saved);
    drop(actual);
    assert!(budget.used_bytes() > 0);
    drop(alias);
    assert_eq!((budget.used_bytes(), budget.retained_nodes()), (0, 0));
    let retry = constructor
        .construct_numeric_matrices(vec![buffer(0, 6), buffer(0, 6)].into())
        .unwrap();
    assert_eq!(retry.canonical_snapshot_bytes(&schemas).unwrap(), saved);
}
