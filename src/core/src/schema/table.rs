use super::{CardinalitySpec, Schema, SchemaBody, SchemaField};
use crate::snapshot::SnapshotCanonicalizationBudget;
use crate::{
    DimensionExpr, DimensionParameter, DimensionParameterDeclaration, DimensionParameterId,
    DimensionParameterOrigin, SchemaId, SchemaKey, SemanticIdentityKind, SemanticModelError,
};

#[cfg(feature = "no_std")]
use alloc::{boxed::Box, collections::BTreeMap, sync::Arc, vec, vec::Vec};
#[cfg(not(feature = "no_std"))]
use std::{boxed::Box, collections::BTreeMap, sync::Arc, vec, vec::Vec};

/// A layout overflow is distinct from the caller denying the next prepaid visit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SchemaAllocationBoundError<E> {
    ArithmeticOverflow,
    Precharge(E),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SchemaHandle {
    ordinal: u32,
    key: SchemaKey,
}

#[derive(Clone, Debug, Default)]
pub struct SchemaTableBuilder {
    schemas: Vec<Schema>,
    // Only entries whose entire projection closure was inserted successfully.
    projections: BTreeMap<SchemaKey, SchemaHandle>,
}

#[derive(Clone, Debug)]
pub struct SchemaTableBuild {
    pub table: SchemaTable,
    remap: Box<[SchemaId]>,
    handle_keys: Box<[SchemaKey]>,
}

#[derive(Clone, Debug)]
pub struct SchemaTable {
    // An arena is immutable after construction. Bindings and snapshots keep
    // the same IDs/bytes without copying every unrelated schema per leaf.
    entries: Arc<[SchemaEntry]>,
    // Derived only from these immutable entries and the concrete table layout.
    // This is a retained-size summary, never memory or execution authority.
    clone_allocation_bound: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct SchemaEntry {
    schema: Schema,
    canonical_bytes: Box<[u8]>,
}

impl SchemaTableBuilder {
    pub const fn new() -> Self {
        Self {
            schemas: Vec::new(),
            projections: BTreeMap::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty()
    }

    pub fn insert(&mut self, schema: Schema) -> Result<SchemaHandle, SemanticModelError> {
        self.insert_with_limit(schema, usize::MAX)
    }

    /// Retain one root and all schemas that can be projected by a checked
    /// pattern, including the Boolean result of testing optional presence.
    /// Ordinary insertions still receive a distinct handle per request.
    pub fn insert_with_projections(
        &mut self,
        schema: Schema,
    ) -> Result<SchemaHandle, SemanticModelError> {
        let key = schema.key();
        if let Some(&handle) = self.projections.get(&key) {
            if self.schemas[handle.ordinal as usize] != schema {
                return Err(SemanticModelError::SchemaKeyCollision { key });
            }
            return Ok(handle);
        }
        let handle = self.insert(schema.clone())?;
        let mut retain = |body: &SchemaBody| {
            let child = schema.canonical_component_schema(body)?;
            self.insert_with_projections(child).map(drop)
        };
        if matches!(schema.body(), SchemaBody::Option(_)) {
            retain(&SchemaBody::Bool)?;
        }
        visit_components(schema.body(), &mut retain)?;
        self.projections.insert(key, handle);
        Ok(handle)
    }

    fn insert_with_limit(
        &mut self,
        schema: Schema,
        handle_limit: usize,
    ) -> Result<SchemaHandle, SemanticModelError> {
        if self.schemas.len() >= handle_limit {
            return Err(SemanticModelError::IdentityExhausted {
                identity: SemanticIdentityKind::SchemaHandle,
            });
        }
        let ordinal = u32::try_from(self.schemas.len()).map_err(|_| {
            SemanticModelError::IdentityExhausted {
                identity: SemanticIdentityKind::SchemaHandle,
            }
        })?;
        let handle = SchemaHandle {
            ordinal,
            key: schema.key(),
        };
        self.schemas.push(schema);
        Ok(handle)
    }

    pub fn finish(self) -> Result<SchemaTableBuild, SemanticModelError> {
        self.finish_with(u32::MAX as usize, |_, key| key)
    }

    fn finish_with(
        self,
        unique_limit: usize,
        key_for: impl Fn(&Schema, SchemaKey) -> SchemaKey,
    ) -> Result<SchemaTableBuild, SemanticModelError> {
        let mut pending = self
            .schemas
            .into_iter()
            .enumerate()
            .map(|(handle, schema)| (schema.canonical_bytes(), handle, schema))
            .collect::<Vec<_>>();
        let handle_keys = pending
            .iter()
            .map(|(_, _, schema)| schema.key())
            .collect::<Vec<_>>()
            .into_boxed_slice();
        pending.sort_by(|left, right| left.0.cmp(&right.0).then(left.1.cmp(&right.1)));

        let mut remap = vec![SchemaId::new(0); pending.len()];
        let mut entries: Vec<SchemaEntry> = Vec::new();
        let mut keys: BTreeMap<SchemaKey, Box<[u8]>> = BTreeMap::new();
        for (canonical_bytes, handle, schema) in pending {
            if entries
                .last()
                .is_some_and(|entry| entry.canonical_bytes == canonical_bytes)
            {
                remap[handle] = SchemaId::new((entries.len() - 1) as u32);
                continue;
            }
            if entries.len() >= unique_limit {
                return Err(SemanticModelError::SchemaIdExhausted);
            }
            let id = u32::try_from(entries.len())
                .map(SchemaId::new)
                .map_err(|_| SemanticModelError::SchemaIdExhausted)?;
            let key = key_for(&schema, handle_keys[handle]);
            if let Some(existing) = keys.get(&key) {
                if existing.as_ref() != canonical_bytes.as_ref() {
                    return Err(SemanticModelError::SchemaKeyCollision { key });
                }
            }
            keys.insert(key, canonical_bytes.clone());
            remap[handle] = id;
            entries.push(SchemaEntry {
                schema,
                canonical_bytes,
            });
        }
        Ok(SchemaTableBuild {
            table: SchemaTable::from_entries(entries.into()),
            remap: remap.into_boxed_slice(),
            handle_keys,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CanonicalNominalPath, IntegerWidth, NominalKey, NominalKind, SchemaBody, SchemaDraft,
    };

    fn schema(body: SchemaBody) -> Schema {
        SchemaDraft {
            dimension_parameters: Vec::new().into_boxed_slice(),
            body,
        }
        .finalize()
        .unwrap()
    }

    #[test]
    fn repeated_projections_share_handles_and_preserve_canonical_order() {
        let cell = SchemaBody::UnsignedInteger(IntegerWidth::W64);
        let optional = SchemaBody::Option(Box::new(cell.clone()));
        let pair = SchemaBody::Tuple(vec![optional.clone(), optional.clone()].into_boxed_slice());
        let root = schema(pair);
        let mut builder = SchemaTableBuilder::new();
        let handle = builder.insert_with_projections(root.clone()).unwrap();
        assert_eq!(
            builder.insert_with_projections(root.clone()).unwrap(),
            handle
        );
        assert_eq!(builder.schemas.len(), 4);
        let table = builder.finish().unwrap();
        let mut reference = SchemaTableBuilder::new();
        for body in [cell, optional, SchemaBody::Bool] {
            reference.insert(schema(body)).unwrap();
        }
        let other = reference.insert(root).unwrap();
        let reference = reference.finish().unwrap();
        assert_eq!(table.resolve(handle), reference.resolve(other));
        assert_eq!(table.table.len(), reference.table.len());
        for (entry, other) in table.table.entries().zip(reference.table.entries()) {
            assert_eq!(entry.canonical_bytes(), other.canonical_bytes());
        }
    }

    #[test]
    fn test_only_limit_proves_schema_id_exhaustion() {
        let mut builder = SchemaTableBuilder::new();
        builder.insert(schema(SchemaBody::Bool)).unwrap();
        builder
            .insert(schema(SchemaBody::UnsignedInteger(IntegerWidth::W8)))
            .unwrap();
        assert!(matches!(
            builder.finish_with(1, |_, key| key),
            Err(SemanticModelError::SchemaIdExhausted)
        ));
    }

    #[test]
    fn test_only_limit_proves_schema_handle_identity_exhaustion() {
        let mut builder = SchemaTableBuilder::new();
        builder
            .insert_with_limit(schema(SchemaBody::Bool), 1)
            .unwrap();
        assert!(matches!(
            builder.insert_with_limit(schema(SchemaBody::UnsignedInteger(IntegerWidth::W8)), 1,),
            Err(SemanticModelError::IdentityExhausted {
                identity: SemanticIdentityKind::SchemaHandle,
            })
        ));
        assert_eq!(builder.schemas.len(), 1);
    }

    #[test]
    fn test_only_hash_hook_proves_collision_rejection() {
        let mut builder = SchemaTableBuilder::new();
        builder.insert(schema(SchemaBody::Bool)).unwrap();
        builder
            .insert(schema(SchemaBody::UnsignedInteger(IntegerWidth::W8)))
            .unwrap();
        let forced = SchemaKey::from_bytes([7; 32]);
        assert!(matches!(
            builder.finish_with(u32::MAX as usize, |_, _| forced),
            Err(SemanticModelError::SchemaKeyCollision { key }) if key == forced
        ));
    }

    #[test]
    fn resolve_rejects_out_of_range_and_foreign_handles() {
        let bool_schema = schema(SchemaBody::Bool);
        let string_schema = schema(SchemaBody::String);

        let mut first = SchemaTableBuilder::new();
        let first_bool = first.insert(bool_schema.clone()).unwrap();
        let first = first.finish().unwrap();

        let mut second = SchemaTableBuilder::new();
        let second_string = second.insert(string_schema).unwrap();
        let second = second.finish().unwrap();

        assert!(first.resolve(first_bool).is_ok());
        assert!(matches!(
            first.resolve(second_string),
            Err(SemanticModelError::InvalidSchemaHandleV1)
        ));
        assert!(matches!(
            second.resolve(SchemaHandle {
                ordinal: u32::MAX,
                key: bool_schema.key(),
            }),
            Err(SemanticModelError::InvalidSchemaHandleV1)
        ));
    }

    #[test]
    fn preallocated_merge_preserves_ids_and_checks_collisions() {
        let mut base = SchemaTableBuilder::new();
        base.insert(schema(SchemaBody::Bool)).unwrap();
        let base = base.finish().unwrap().table;
        let mut extension = SchemaTableBuilder::new();
        extension.insert(schema(SchemaBody::Bool)).unwrap();
        extension.insert(schema(SchemaBody::String)).unwrap();
        let extension = extension.finish().unwrap().table;

        let expected = base.extend_preserving_ids(&extension).unwrap();
        let merged = base.extend_preserving_ids_preallocated(&extension).unwrap();
        assert_eq!(merged.len(), expected.len());
        for (actual, expected) in merged.entries().zip(expected.entries()) {
            assert_eq!(actual.key(), expected.key());
            assert_eq!(actual.canonical_bytes(), expected.canonical_bytes());
        }
        assert_eq!(
            merged.entry(SchemaId::new(0)).unwrap().key(),
            base.entry(SchemaId::new(0)).unwrap().key()
        );

        let mut collision = extension.clone();
        Arc::make_mut(&mut collision.entries)[0]
            .schema
            .canonical_key = base.entries[0].key();
        Arc::make_mut(&mut collision.entries)[0].canonical_bytes = Box::new([1]);
        assert!(matches!(
            base.extend_preserving_ids_preallocated(&collision),
            Err(SemanticModelError::SchemaKeyCollision { .. })
        ));
    }

    #[test]
    fn multi_owner_extension_preserves_base_ids_and_deduplicates_once() {
        let mut base = SchemaTableBuilder::new();
        let bool_handle = base.insert(schema(SchemaBody::Bool)).unwrap();
        let base = base.finish().unwrap();
        let bool_id = base.resolve(bool_handle).unwrap();

        let mut first = SchemaTableBuilder::new();
        first.insert(schema(SchemaBody::String)).unwrap();
        let first = first.finish().unwrap().table;
        let mut second = SchemaTableBuilder::new();
        second.insert(schema(SchemaBody::Bool)).unwrap();
        second
            .insert(schema(SchemaBody::UnsignedInteger(IntegerWidth::W8)))
            .unwrap();
        let second = second.finish().unwrap().table;

        let merged = base
            .table
            .extend_many_preserving_ids([&first, &second])
            .unwrap();
        assert_eq!(merged.get(bool_id), base.table.get(bool_id));
        assert_eq!(merged.len(), 3);
        assert!(
            merged
                .find_by_key(schema(SchemaBody::String).key())
                .is_some()
        );
        assert!(
            merged
                .find_by_key(schema(SchemaBody::UnsignedInteger(IntegerWidth::W8)).key())
                .is_some()
        );
    }

    #[test]
    fn component_closure_preserves_ids_and_bounds_its_runtime_construction() {
        let tuple_schema = schema(SchemaBody::Tuple(
            vec![SchemaBody::String, SchemaBody::Bool, SchemaBody::String].into_boxed_slice(),
        ));
        let mut builder = SchemaTableBuilder::new();
        let tuple = builder.insert(tuple_schema.clone()).unwrap();
        let build = builder.finish().unwrap();
        let tuple = build.resolve(tuple).unwrap();
        let retained_bound = build
            .table
            .component_closure_allocation_bound_bytes()
            .unwrap();
        let construction_bound = build
            .table
            .component_closure_construction_bound_bytes()
            .unwrap();
        let entry_bound = build.table.component_closure_entry_count_bound().unwrap();
        let limited = SnapshotCanonicalizationBudget::new(1);
        assert!(
            build
                .table
                .component_closure_bounds_with_budget(&limited)
                .is_none(),
            "closure preflight stops while recursive work is still bounded",
        );
        let metered = SnapshotCanonicalizationBudget::new(u64::MAX);
        assert_eq!(
            build.table.component_closure_bounds_with_budget(&metered),
            Some((retained_bound, construction_bound, entry_bound)),
        );
        assert!(metered.consumed() > 0);
        let closed = build
            .table
            .extend_with_component_closure_preserving_ids()
            .unwrap();

        assert_eq!(closed.get(tuple), Some(&tuple_schema));
        assert!(
            closed
                .entries()
                .any(|entry| entry.schema().body() == &SchemaBody::String)
        );
        assert!(
            closed
                .entries()
                .any(|entry| entry.schema().body() == &SchemaBody::Bool)
        );
        assert_eq!(closed.len(), 3, "duplicate String children share one entry");
        assert!(closed.clone_allocation_bound_bytes().unwrap() <= retained_bound);
        assert!(retained_bound <= construction_bound);
        assert!(closed.len() as u64 <= entry_bound);
    }

    #[test]
    fn rooted_component_closure_excludes_unreachable_arena_entries() {
        let tuple_schema = schema(SchemaBody::Tuple(
            vec![SchemaBody::String, SchemaBody::Bool].into_boxed_slice(),
        ));
        let unrelated_schema = schema(SchemaBody::Atom(NominalKey::from_path(
            NominalKind::Atom,
            &CanonicalNominalPath::new(vec!["unrelated".to_owned()]).unwrap(),
        )));
        let mut builder = SchemaTableBuilder::new();
        let tuple = builder.insert(tuple_schema.clone()).unwrap();
        builder.insert(unrelated_schema.clone()).unwrap();
        let build = builder.finish().unwrap();
        let tuple = build.resolve(tuple).unwrap();
        let budget = SnapshotCanonicalizationBudget::new(u64::MAX);
        let (retained, construction, nodes) = build
            .table
            .component_closure_bounds_for_roots_with_budget(&[tuple], &budget)
            .unwrap();
        let closed = build.table.component_closure_for_roots(&[tuple]).unwrap();
        let admitted = build
            .table
            .component_closure_for_roots_with_capacity(&[tuple], nodes as usize)
            .unwrap();

        assert_eq!(closed.len(), 3);
        assert_eq!(
            admitted
                .entries()
                .map(SchemaEntry::canonical_bytes)
                .collect::<Vec<_>>(),
            closed
                .entries()
                .map(SchemaEntry::canonical_bytes)
                .collect::<Vec<_>>()
        );
        assert!(
            closed
                .entries()
                .any(|entry| entry.schema() == &tuple_schema)
        );
        assert!(
            !closed
                .entries()
                .any(|entry| entry.schema() == &unrelated_schema)
        );
        assert!(closed.clone_allocation_bound_bytes().unwrap() <= retained);
        assert!(retained <= construction);
        assert!(closed.len() as u64 <= nodes);
    }

    #[test]
    fn retained_layout_summary_follows_new_arenas_and_surviving_clones() {
        fn check(table: &SchemaTable) -> u64 {
            let mut contributions = Vec::new();
            let walked = table
                .clone_allocation_bound_bytes_with_precharge(|bytes| {
                    contributions.push(bytes);
                    Ok::<_, ()>(())
                })
                .unwrap();
            assert_eq!(table.clone_allocation_bound_bytes(), Some(walked));
            assert_eq!(contributions.iter().sum::<u64>(), walked);
            assert!(walked >= SchemaTable::clone_metadata_allocation_bound_bytes());
            walked
        }

        let empty = SchemaTableBuilder::new().finish().unwrap().table;
        check(&empty);
        let mut builder = SchemaTableBuilder::new();
        let root = builder
            .insert(schema(SchemaBody::Tuple(
                vec![
                    SchemaBody::Bool,
                    SchemaBody::Matrix {
                        element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W32)),
                        dimensions: vec![DimensionExpr::Constant(7)].into_boxed_slice(),
                    },
                ]
                .into_boxed_slice(),
            )))
            .unwrap();
        let build = builder.finish().unwrap();
        let root = build.resolve(root).unwrap();
        let original = build.table;
        let before = check(&original);
        let bytes = original.entry(root).unwrap().canonical_bytes().to_vec();
        let key = original.entry(root).unwrap().key();
        let mut extra = SchemaTableBuilder::new();
        extra
            .insert(schema(SchemaBody::Tuple(
                vec![SchemaBody::String; 128].into_boxed_slice(),
            )))
            .unwrap();
        let extra = extra.finish().unwrap().table;
        for grown in [
            original.extend_preserving_ids(&extra).unwrap(),
            original
                .extend_many_preserving_ids([&extra, &extra])
                .unwrap(),
            original.extend_preserving_ids_preallocated(&extra).unwrap(),
            original
                .extend_with_component_closure_preserving_ids()
                .unwrap(),
        ] {
            assert!(check(&grown) > before);
            assert_eq!(grown.entry(root).unwrap().canonical_bytes(), bytes);
            assert_eq!(grown.entry(root).unwrap().key(), key);
            let retained = grown.clone();
            drop(grown);
            check(&retained);
            check(&retained.component_closure_for_roots(&[root]).unwrap());
            check(
                &retained
                    .component_closure_for_roots_with_capacity(&[root], 128)
                    .unwrap(),
            );
        }
        assert_eq!(
            check(&original),
            before,
            "extensions must not alter aliases"
        );
    }

    #[test]
    fn prepaid_clone_layout_matches_full_arena_and_stops_at_denied_contribution() {
        let mut builder = SchemaTableBuilder::new();
        builder.insert(schema(SchemaBody::String)).unwrap();
        builder
            .insert(schema(SchemaBody::Tuple(
                vec![
                    SchemaBody::Record(
                        vec![SchemaField {
                            name: "unrelated".into(),
                            schema: SchemaBody::Option(Box::new(SchemaBody::Tuple(
                                vec![SchemaBody::Bool; 2_048].into_boxed_slice(),
                            ))),
                        }]
                        .into_boxed_slice(),
                    ),
                    SchemaBody::Matrix {
                        element: Box::new(SchemaBody::String),
                        dimensions: vec![DimensionExpr::Constant(2)].into_boxed_slice(),
                    },
                ]
                .into_boxed_slice(),
            )))
            .unwrap();
        let table = builder.finish().unwrap().table;
        let expected = table.clone_allocation_bound_bytes().unwrap();
        let mut contributions = Vec::new();
        assert_eq!(
            table.clone_allocation_bound_bytes_with_precharge(|bytes| {
                contributions.push(bytes);
                Ok::<_, ()>(())
            }),
            Ok(expected)
        );
        assert_eq!(contributions.iter().sum::<u64>(), expected);
        for denied in 0..contributions.len() {
            let mut visits = 0;
            let result = table.clone_allocation_bound_bytes_with_precharge(|bytes| {
                let current = visits;
                visits += 1;
                assert_eq!(bytes, contributions[current]);
                if current == denied {
                    Err(current)
                } else {
                    Ok(())
                }
            });
            assert_eq!(result, Err(SchemaAllocationBoundError::Precharge(denied)));
            assert_eq!(
                visits,
                denied + 1,
                "denial must stop before another contribution"
            );
        }
    }

    #[test]
    fn clone_allocation_witness_counts_wide_tuple_nodes_not_encoding_multipliers() {
        const CHILDREN: usize = 2_048;
        let mut builder = SchemaTableBuilder::new();
        builder
            .insert(schema(SchemaBody::Tuple(
                vec![SchemaBody::Bool; CHILDREN].into_boxed_slice(),
            )))
            .unwrap();
        let table = builder.finish().unwrap().table;
        let entry = &table.entries[0];
        let expected = (core::mem::size_of::<SchemaTable>()
            + arc_header_bytes::<SchemaEntry>() as usize
            + core::mem::size_of::<SchemaEntry>()
            + CHILDREN * core::mem::size_of::<SchemaBody>()
            + entry.canonical_bytes.len()) as u64;
        assert_eq!(table.clone_allocation_bound_bytes(), Some(expected));
        let encoding_multiplier = (core::mem::size_of::<SchemaTable>()
            + core::mem::size_of::<SchemaEntry>()
            + entry.canonical_bytes.len() * 4) as u64;
        assert!(
            expected > encoding_multiplier,
            "compact Bool tags do not bound the cloned SchemaBody slice"
        );
        assert_eq!(table.clone().clone_allocation_bound_bytes(), Some(expected));
    }

    #[test]
    fn immutable_table_clones_share_entries_but_keep_full_retention_witnesses() {
        let mut builder = SchemaTableBuilder::new();
        let original = schema(SchemaBody::Tuple(
            vec![SchemaBody::Bool; 2_048].into_boxed_slice(),
        ));
        let handle = builder.insert(original.clone()).unwrap();
        let build = builder.finish().unwrap();
        let id = build.resolve(handle).unwrap();
        let table = build.table;
        let copied = table.clone();
        assert!(Arc::ptr_eq(&table.entries, &copied.entries));
        assert_eq!(table.get(id), copied.get(id));
        assert_eq!(
            table.entry(id).unwrap().canonical_bytes(),
            copied.entry(id).unwrap().canonical_bytes()
        );
        assert_eq!(
            table.clone_allocation_bound_bytes(),
            copied.clone_allocation_bound_bytes()
        );
        assert!(
            table.clone_allocation_bound_bytes().unwrap()
                > SchemaTable::clone_metadata_allocation_bound_bytes()
        );
        drop(table);
        assert_eq!(copied.get(id), Some(&original));

        let mut extension = SchemaTableBuilder::new();
        extension.insert(schema(SchemaBody::String)).unwrap();
        let extended = copied
            .extend_preserving_ids(&extension.finish().unwrap().table)
            .unwrap();
        assert!(!Arc::ptr_eq(&copied.entries, &extended.entries));
        assert_eq!(extended.get(id), copied.get(id));
        assert_eq!(copied.len(), 1);
        assert_eq!(extended.len(), 2);
    }

    #[test]
    fn clone_allocation_witness_counts_names_and_boxed_aggregate_children() {
        let record = SchemaBody::Record(
            vec![
                SchemaField {
                    name: "first".into(),
                    schema: SchemaBody::Option(Box::new(SchemaBody::Bool)),
                },
                SchemaField {
                    name: "second".into(),
                    schema: SchemaBody::Tuple(
                        vec![SchemaBody::String, SchemaBody::Bool].into_boxed_slice(),
                    ),
                },
            ]
            .into_boxed_slice(),
        );
        let record_bytes = (2 * core::mem::size_of::<SchemaField>()
            + "first".len()
            + "second".len()
            + 3 * core::mem::size_of::<SchemaBody>()) as u64;
        assert_eq!(body_clone_heap_bytes(&record), Some(record_bytes));
        let variants = SchemaBody::Enum {
            key: crate::NominalKey::from_bytes([7; 32]),
            variants: vec![
                super::super::EnumVariantSchema {
                    name: "Empty".into(),
                    payload: None,
                },
                super::super::EnumVariantSchema {
                    name: "Record".into(),
                    payload: Some(record.clone()),
                },
            ]
            .into(),
        };
        assert_eq!(
            body_clone_heap_bytes(&variants),
            Some(
                record_bytes
                    + (2 * core::mem::size_of::<super::super::EnumVariantSchema>()
                        + "Empty".len()
                        + "Record".len()) as u64
            )
        );

        let dimension = DimensionExpr::Add(
            vec![
                DimensionExpr::Constant(2),
                DimensionExpr::Parameter(crate::DimensionParameterId::new(0)),
            ]
            .into_boxed_slice(),
        );
        let extent_bytes = (2 * core::mem::size_of::<DimensionExpr>()) as u64;
        let table = SchemaBody::Table {
            columns: vec![SchemaField {
                name: "column".into(),
                schema: SchemaBody::Bool,
            }]
            .into_boxed_slice(),
            rows: CardinalitySpec::Dynamic {
                upper_bound: Some(dimension.clone()),
            },
        };
        assert_eq!(
            body_clone_heap_bytes(&table),
            Some((core::mem::size_of::<SchemaField>() + "column".len()) as u64 + extent_bytes)
        );
        let set = SchemaBody::Set {
            element: Box::new(SchemaBody::Bool),
            cardinality: CardinalitySpec::Exact(dimension.clone()),
        };
        assert_eq!(
            body_clone_heap_bytes(&set),
            Some(core::mem::size_of::<SchemaBody>() as u64 + extent_bytes)
        );
        let map = SchemaBody::Map {
            key: Box::new(SchemaBody::Bool),
            value: Box::new(record),
            cardinality: CardinalitySpec::Exact(dimension.clone()),
        };
        assert_eq!(
            body_clone_heap_bytes(&map),
            Some(2 * core::mem::size_of::<SchemaBody>() as u64 + record_bytes + extent_bytes)
        );
        let matrix = SchemaBody::Matrix {
            element: Box::new(SchemaBody::Bool),
            dimensions: vec![dimension, DimensionExpr::Constant(3)].into_boxed_slice(),
        };
        assert_eq!(
            body_clone_heap_bytes(&matrix),
            Some(core::mem::size_of::<SchemaBody>() as u64 + 2 * extent_bytes)
        );
    }

    #[test]
    fn clone_allocation_witness_counts_recursive_dimension_storage_and_parameters() {
        use crate::{
            DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
            DimensionParameterOrigin,
        };
        let parameter = DimensionExpr::Parameter(DimensionParameterId::new(0));
        let expression = DimensionExpr::Max(
            vec![
                DimensionExpr::Min(
                    vec![DimensionExpr::Constant(1), parameter.clone()].into_boxed_slice(),
                ),
                DimensionExpr::Multiply(
                    vec![
                        parameter.clone(),
                        DimensionExpr::Add(
                            vec![parameter.clone(), DimensionExpr::Constant(2)].into_boxed_slice(),
                        ),
                    ]
                    .into_boxed_slice(),
                ),
            ]
            .into_boxed_slice(),
        );
        assert_eq!(
            dimension_clone_heap_bytes(&expression),
            Some((8 * core::mem::size_of::<DimensionExpr>()) as u64)
        );
        let value = SchemaDraft {
            dimension_parameters: vec![DimensionParameterDeclaration {
                id: DimensionParameterId::new(0),
                origin: DimensionParameterOrigin::Explicit,
                lifetime: DimensionLifetime::Turn,
                lower_bound: DimensionExpr::Constant(1),
                upper_bound: Some(DimensionExpr::Constant(10)),
            }]
            .into_boxed_slice(),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::Bool),
                dimensions: vec![parameter, DimensionExpr::Constant(2)].into_boxed_slice(),
            },
        }
        .finalize()
        .unwrap();
        assert_eq!(
            schema_clone_heap_bytes(&value),
            Some(
                (core::mem::size_of::<DimensionParameter>()
                    + core::mem::size_of::<SchemaBody>()
                    + 2 * core::mem::size_of::<DimensionExpr>()) as u64
            )
        );
        let overflowing_count = u64::MAX / core::mem::size_of::<SchemaBody>() as u64 + 1;
        if let Ok(count) = usize::try_from(overflowing_count) {
            assert_eq!(clone_slice_bytes::<SchemaBody>(count), None);
        }
    }
}

impl SchemaTableBuild {
    pub fn resolve(&self, handle: SchemaHandle) -> Result<SchemaId, SemanticModelError> {
        let ordinal = handle.ordinal as usize;
        if self.handle_keys.get(ordinal) != Some(&handle.key) {
            return Err(SemanticModelError::InvalidSchemaHandleV1);
        }
        self.remap
            .get(ordinal)
            .copied()
            .ok_or(SemanticModelError::InvalidSchemaHandleV1)
    }

    pub fn into_parts(self) -> (SchemaTable, Box<[SchemaId]>) {
        (self.table, self.remap)
    }
}

impl SchemaTable {
    fn from_entries(entries: Arc<[SchemaEntry]>) -> Self {
        let mut table = Self {
            entries,
            clone_allocation_bound: None,
        };
        // Preserve overflow as an unavailable bound instead of rejecting a
        // previously constructible table. Include the summary's own storage
        // through the ordinary visitor's size_of::<Self>() contribution.
        table.clone_allocation_bound = table
            .clone_allocation_bound_bytes_with_precharge(
                |_| Ok::<(), core::convert::Infallible>(()),
            )
            .ok();
        table
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, id: SchemaId) -> Option<&Schema> {
        self.entry(id).map(SchemaEntry::schema)
    }

    pub fn entry(&self, id: SchemaId) -> Option<&SchemaEntry> {
        self.entries.get(id.get() as usize)
    }

    pub fn find_by_key(&self, key: SchemaKey) -> Option<SchemaId> {
        self.entries
            .iter()
            .position(|entry| entry.key() == key)
            .map(|index| SchemaId::new(index as u32))
    }

    pub fn entries(&self) -> impl ExactSizeIterator<Item = &SchemaEntry> {
        self.entries.iter()
    }

    /// Extend this arena with schemas owned by a detached value while keeping
    /// every existing schema ID stable.
    ///
    /// Canonical source linking uses this before rebinding a dependency export
    /// into a dynamic input. Existing program and constant IDs remain valid;
    /// equivalent definitions are deduplicated by their canonical key.
    pub fn extend_preserving_ids(
        &self,
        additional: &SchemaTable,
    ) -> Result<Self, SemanticModelError> {
        self.extend_many_preserving_ids(core::iter::once(additional))
    }

    /// Extends this arena with several detached schema owners in one pass
    /// while keeping every existing schema ID stable. This avoids rebuilding
    /// the key index for every source owner when a retained value contains
    /// several independently owned Dynamic payloads.
    #[doc(hidden)]
    pub fn extend_many_preserving_ids<'a>(
        &self,
        additional: impl IntoIterator<Item = &'a SchemaTable>,
    ) -> Result<Self, SemanticModelError> {
        let mut entries = self.entries.to_vec();
        let mut by_key = entries
            .iter()
            .map(|entry| (entry.key(), entry.canonical_bytes.clone()))
            .collect::<BTreeMap<_, _>>();
        for table in additional {
            for entry in table.entries.iter() {
                if let Some(existing) = by_key.get(&entry.key()) {
                    if existing.as_ref() != entry.canonical_bytes.as_ref() {
                        return Err(SemanticModelError::SchemaKeyCollision { key: entry.key() });
                    }
                    continue;
                }
                u32::try_from(entries.len()).map_err(|_| SemanticModelError::SchemaIdExhausted)?;
                by_key.insert(entry.key(), entry.canonical_bytes.clone());
                entries.push(entry.clone());
            }
        }
        Ok(Self::from_entries(entries.into()))
    }

    /// Merge a rooted closure into a pre-sized entry allocation, without a
    /// second index of cloned canonical bytes or vector growth on insertion.
    #[doc(hidden)]
    pub fn extend_preserving_ids_preallocated(
        &self,
        additional: &SchemaTable,
    ) -> Result<Self, SemanticModelError> {
        let mut new_entries = 0_usize;
        for entry in additional.entries.iter() {
            if let Some(existing) = self
                .entries
                .iter()
                .find(|existing| existing.key() == entry.key())
            {
                if existing.canonical_bytes != entry.canonical_bytes {
                    return Err(SemanticModelError::SchemaKeyCollision { key: entry.key() });
                }
            } else {
                new_entries = new_entries
                    .checked_add(1)
                    .ok_or(SemanticModelError::SchemaIdExhausted)?;
            }
        }
        let final_count = self
            .entries
            .len()
            .checked_add(new_entries)
            .ok_or(SemanticModelError::SchemaIdExhausted)?;
        if final_count > 0 {
            u32::try_from(final_count - 1).map_err(|_| SemanticModelError::SchemaIdExhausted)?;
        }
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(final_count)
            .map_err(|_| SemanticModelError::SchemaIdExhausted)?;
        entries.extend_from_slice(&self.entries);
        for entry in additional.entries.iter() {
            if !self
                .entries
                .iter()
                .any(|existing| existing.key() == entry.key())
            {
                entries.push(entry.clone());
            }
        }
        Ok(Self::from_entries(entries.into()))
    }

    /// Extends this arena with every canonical component schema reachable from
    /// its retained schemas while preserving all existing IDs. Detached
    /// Dynamic values can omit standalone component entries even though a
    /// structural projection needs one to publish the selected child.
    #[doc(hidden)]
    pub fn extend_with_component_closure_preserving_ids(&self) -> Result<Self, SemanticModelError> {
        let capacity = self
            .component_closure_entry_count_bound()
            .and_then(|count| usize::try_from(count).ok())
            .ok_or(SemanticModelError::SchemaIdExhausted)?;
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(capacity)
            .map_err(|_| SemanticModelError::SchemaIdExhausted)?;
        entries.extend_from_slice(&self.entries);
        for entry in self.entries.iter() {
            retain_component_children(&entry.schema, entry.schema.body(), &mut entries)?;
        }
        Ok(Self::from_entries(entries.into()))
    }

    /// Builds the canonical component closure reachable only from the given
    /// root schemas. The returned table is intended for key-based merging;
    /// its local IDs need not match the source arena.
    #[doc(hidden)]
    pub fn component_closure_for_roots(
        &self,
        roots: &[SchemaId],
    ) -> Result<Self, SemanticModelError> {
        let capacity = component_closure_cost_for_roots_with_budget(self, Some(roots), None)
            .and_then(|cost| usize::try_from(cost.entry_count).ok())
            .ok_or(SemanticModelError::SchemaIdExhausted)?;
        self.component_closure_for_roots_with_capacity(roots, capacity)
    }

    /// Builds a rooted closure using the entry bound admitted by the caller.
    #[doc(hidden)]
    pub fn component_closure_for_roots_with_capacity(
        &self,
        roots: &[SchemaId],
        entry_capacity: usize,
    ) -> Result<Self, SemanticModelError> {
        let required = component_closure_cost_for_roots_with_budget(self, Some(roots), None)
            .and_then(|cost| usize::try_from(cost.entry_count).ok())
            .ok_or(SemanticModelError::SchemaIdExhausted)?;
        if entry_capacity < required {
            return Err(SemanticModelError::SchemaIdExhausted);
        }
        let mut entries = Vec::new();
        entries
            .try_reserve_exact(entry_capacity)
            .map_err(|_| SemanticModelError::SchemaIdExhausted)?;
        for root in roots {
            let entry = self
                .entry(*root)
                .ok_or(SemanticModelError::InvalidSchemaHandleV1)?;
            if entries
                .iter()
                .any(|existing: &SchemaEntry| existing.key() == entry.key())
            {
                continue;
            }
            entries.push(entry.clone());
        }
        let root_count = entries.len();
        for index in 0..root_count {
            let schema = entries[index].schema.clone();
            retain_component_children(&schema, schema.body(), &mut entries)?;
        }
        if entries.len() > entry_capacity {
            return Err(SemanticModelError::SchemaIdExhausted);
        }
        Ok(Self::from_entries(entries.into()))
    }

    /// Retained allocation upper bound for the component-closed arena.
    #[doc(hidden)]
    pub fn component_closure_allocation_bound_bytes(&self) -> Option<u64> {
        component_closure_cost(self).map(|cost| cost.retained_bytes)
    }

    /// Construction peak upper bound for the component-closed arena.
    #[doc(hidden)]
    pub fn component_closure_construction_bound_bytes(&self) -> Option<u64> {
        component_closure_cost(self).map(|cost| cost.construction_bytes)
    }

    /// Schema-entry population upper bound for the component-closed arena.
    #[doc(hidden)]
    pub fn component_closure_entry_count_bound(&self) -> Option<u64> {
        component_closure_cost(self).map(|cost| cost.entry_count)
    }

    /// Computes every component-closure bound in one traversal while
    /// enforcing the caller's recursive-work allowance as the traversal is
    /// performed. Resident consumers use this before constructing a foreign
    /// closure so a wide or deeply nested schema cannot consume unmetered
    /// work merely to discover that it exceeds the turn budget.
    #[doc(hidden)]
    pub fn component_closure_bounds_with_budget(
        &self,
        budget: &SnapshotCanonicalizationBudget,
    ) -> Option<(u64, u64, u64)> {
        component_closure_cost_with_budget(self, Some(budget)).map(|cost| {
            (
                cost.retained_bytes,
                cost.construction_bytes,
                cost.entry_count,
            )
        })
    }

    /// Bounds a component closure restricted to the supplied root schema IDs.
    #[doc(hidden)]
    pub fn component_closure_bounds_for_roots_with_budget(
        &self,
        roots: &[SchemaId],
        budget: &SnapshotCanonicalizationBudget,
    ) -> Option<(u64, u64, u64)> {
        component_closure_cost_for_roots_with_budget(self, Some(roots), Some(budget)).map(|cost| {
            (
                cost.retained_bytes,
                cost.construction_bytes,
                cost.entry_count,
            )
        })
    }

    /// Conservative full-retention witness for this canonical schema context.
    /// Clones share immutable entries, but canonical payload ownership must
    /// still fund the entire retained arena, not just a cheap Arc handle.
    /// It includes the table header, shared entry allocation and Arc header,
    /// each concrete cloned schema allocation and the retained canonical byte
    /// buffer. Compact encodings are not a bound on Rust enum/node layouts.
    pub fn clone_allocation_bound_bytes(&self) -> Option<u64> {
        self.clone_allocation_bound
    }

    /// Computes the same full-arena retained-layout bound, prepaying every
    /// shallow allocation contribution before inspecting its children.
    /// No schema, String, canonical buffer, or work authority is allocated.
    /// Callback denial stops this traversal immediately and is not overflow.
    #[doc(hidden)]
    pub fn clone_allocation_bound_bytes_with_precharge<E>(
        &self,
        mut precharge: impl FnMut(u64) -> Result<(), E>,
    ) -> Result<u64, SchemaAllocationBoundError<E>> {
        let mut denied = None;
        let mut charge = |bytes| match precharge(bytes) {
            Ok(()) => Some(()),
            Err(error) => {
                denied = Some(error);
                None
            }
        };
        let measured = (|| {
            let initial = (core::mem::size_of::<Self>() as u64)
                .checked_add(arc_header_bytes::<SchemaEntry>())?
                .checked_add(clone_slice_bytes::<SchemaEntry>(self.entries.len())?)?;
            charge(initial)?;
            self.entries.iter().try_fold(initial, |total, entry| {
                let canonical = u64::try_from(entry.canonical_bytes.len()).ok()?;
                charge(canonical)?;
                total
                    .checked_add(canonical)?
                    .checked_add(schema_clone_heap_bytes_with(&entry.schema, &mut charge)?)
            })
        })();
        match denied {
            Some(error) => Err(SchemaAllocationBoundError::Precharge(error)),
            None => measured.ok_or(SchemaAllocationBoundError::ArithmeticOverflow),
        }
    }

    /// Construction/retirement metadata for a clone while another table
    /// retains its immutable entries. Includes an optional Arc<Table> wrapper;
    /// it MUST NOT replace the full arena witness in payload ownership or in
    /// a new/extended/component-closed arena's construction admission.
    #[doc(hidden)]
    pub const fn clone_metadata_allocation_bound_bytes() -> u64 {
        core::mem::size_of::<Self>() as u64 + arc_header_bytes::<Self>()
    }
}

const fn arc_header_bytes<T>() -> u64 {
    // ArcInner's two counters precede data aligned for T. Include padding,
    // including on targets whose schema enums align more strictly than usize.
    let alignment = core::mem::align_of::<T>();
    let counters = 2 * core::mem::size_of::<usize>();
    ((counters + alignment - 1) / alignment * alignment) as u64
}

fn retain_component(
    parent: &Schema,
    child: &SchemaBody,
    entries: &mut Vec<SchemaEntry>,
) -> Result<(), SemanticModelError> {
    let schema = parent.canonical_component_schema(child)?;
    let key = schema.key();
    let canonical_bytes = schema.canonical_bytes();
    if let Some(existing) = entries.iter().find(|entry| entry.key() == key) {
        if existing.canonical_bytes.as_ref() != canonical_bytes.as_ref() {
            return Err(SemanticModelError::SchemaKeyCollision { key });
        }
    } else {
        u32::try_from(entries.len()).map_err(|_| SemanticModelError::SchemaIdExhausted)?;
        entries.push(SchemaEntry {
            schema,
            canonical_bytes,
        });
    }
    retain_component_children(parent, child, entries)
}

fn retain_component_children(
    parent: &Schema,
    body: &SchemaBody,
    entries: &mut Vec<SchemaEntry>,
) -> Result<(), SemanticModelError> {
    visit_components(body, &mut |child| retain_component(parent, child, entries))
}

fn visit_components(
    body: &SchemaBody,
    visit: &mut impl FnMut(&SchemaBody) -> Result<(), SemanticModelError>,
) -> Result<(), SemanticModelError> {
    match body {
        SchemaBody::IntegerInterval(_) => {}
        SchemaBody::Enum { variants, .. } => {
            for child in variants
                .iter()
                .filter_map(|variant| variant.payload.as_ref())
            {
                visit(child)?;
            }
        }
        SchemaBody::Option(child)
        | SchemaBody::Matrix { element: child, .. }
        | SchemaBody::Set { element: child, .. } => visit(child)?,
        SchemaBody::Tuple(children) => {
            for child in children {
                visit(child)?;
            }
        }
        SchemaBody::Record(fields)
        | SchemaBody::Table {
            columns: fields, ..
        } => {
            for field in fields {
                visit(&field.schema)?;
            }
        }
        SchemaBody::Map { key, value, .. } => {
            visit(key)?;
            visit(value)?;
        }
        SchemaBody::Dynamic
        | SchemaBody::Bool
        | SchemaBody::UnsignedInteger(_)
        | SchemaBody::SignedInteger(_)
        | SchemaBody::FloatingPoint(_)
        | SchemaBody::Complex(_)
        | SchemaBody::Rational64
        | SchemaBody::String
        | SchemaBody::Id
        | SchemaBody::Index
        | SchemaBody::Atom(_)
        | SchemaBody::ReifiedType => {}
    }
    Ok(())
}

impl Schema {
    /// Heap allocation bound for cloning this schema's parameters and body.
    #[doc(hidden)]
    pub fn clone_allocation_bound_bytes(&self) -> Option<u64> {
        schema_clone_heap_bytes(self)
    }

    /// Canonical standalone schema for one component body under this schema's
    /// dimension environment.
    #[doc(hidden)]
    pub fn canonical_component_schema(
        &self,
        body: &SchemaBody,
    ) -> Result<Self, SemanticModelError> {
        super::SchemaDraft {
            body: body.clone(),
            dimension_parameters: self
                .dimension_parameters()
                .iter()
                .enumerate()
                .map(|(id, parameter)| DimensionParameterDeclaration {
                    id: DimensionParameterId::new(id as u32),
                    origin: DimensionParameterOrigin::Explicit,
                    lifetime: parameter.lifetime(),
                    lower_bound: parameter.lower_bound().clone(),
                    upper_bound: parameter.upper_bound().cloned(),
                })
                .collect(),
        }
        .finalize()
    }
}

#[derive(Clone, Copy)]
struct ComponentClosureCost {
    retained_bytes: u64,
    construction_bytes: u64,
    entry_count: u64,
}

fn component_closure_cost(table: &SchemaTable) -> Option<ComponentClosureCost> {
    component_closure_cost_with_budget(table, None)
}

#[derive(Clone, Copy)]
struct CloneEncodingCost {
    clone_bytes: u64,
    encoding_bytes: u64,
}

fn component_closure_cost_with_budget(
    table: &SchemaTable,
    budget: Option<&SnapshotCanonicalizationBudget>,
) -> Option<ComponentClosureCost> {
    component_closure_cost_for_roots_with_budget(table, None, budget)
}

fn component_closure_cost_for_roots_with_budget(
    table: &SchemaTable,
    roots: Option<&[SchemaId]>,
    budget: Option<&SnapshotCanonicalizationBudget>,
) -> Option<ComponentClosureCost> {
    fn charge(budget: Option<&SnapshotCanonicalizationBudget>) -> Option<()> {
        match budget {
            Some(budget) => budget.charge(1).ok(),
            None => Some(()),
        }
    }

    fn dimension_cost(
        dimension: &DimensionExpr,
        budget: Option<&SnapshotCanonicalizationBudget>,
    ) -> Option<CloneEncodingCost> {
        charge(budget)?;
        match dimension {
            DimensionExpr::Hole => None,
            DimensionExpr::Constant(_) => Some(CloneEncodingCost {
                clone_bytes: 0,
                encoding_bytes: 9,
            }),
            DimensionExpr::Parameter(_) => Some(CloneEncodingCost {
                clone_bytes: 0,
                encoding_bytes: 5,
            }),
            DimensionExpr::Add(children)
            | DimensionExpr::Multiply(children)
            | DimensionExpr::Min(children)
            | DimensionExpr::Max(children) => {
                let mut clone_bytes = clone_slice_bytes::<DimensionExpr>(children.len())?;
                let mut encoding_bytes = 5_u64;
                for child in children {
                    let child = dimension_cost(child, budget)?;
                    clone_bytes = clone_bytes.checked_add(child.clone_bytes)?;
                    encoding_bytes = encoding_bytes
                        .checked_add(8)?
                        .checked_add(child.encoding_bytes)?;
                }
                Some(CloneEncodingCost {
                    clone_bytes,
                    encoding_bytes,
                })
            }
        }
    }

    fn parameters_cost(
        parameters: &[DimensionParameter],
        budget: Option<&SnapshotCanonicalizationBudget>,
    ) -> Option<CloneEncodingCost> {
        let mut clone_bytes = clone_slice_bytes::<DimensionParameter>(parameters.len())?;
        let mut encoding_bytes = 5_u64;
        for parameter in parameters {
            charge(budget)?;
            let lower = dimension_cost(parameter.lower_bound(), budget)?;
            clone_bytes = clone_bytes.checked_add(lower.clone_bytes)?;
            encoding_bytes = encoding_bytes
                .checked_add(1 + 8)?
                .checked_add(lower.encoding_bytes)?;
            match parameter.upper_bound() {
                Some(upper) => {
                    let upper = dimension_cost(upper, budget)?;
                    clone_bytes = clone_bytes.checked_add(upper.clone_bytes)?;
                    encoding_bytes = encoding_bytes
                        .checked_add(1 + 8)?
                        .checked_add(upper.encoding_bytes)?;
                }
                None => encoding_bytes = encoding_bytes.checked_add(1)?,
            }
        }
        Some(CloneEncodingCost {
            clone_bytes,
            encoding_bytes,
        })
    }

    fn extent_cost(
        extent: &CardinalitySpec,
        budget: Option<&SnapshotCanonicalizationBudget>,
    ) -> Option<CloneEncodingCost> {
        match extent {
            CardinalitySpec::Exact(value) => dimension_cost(value, budget),
            CardinalitySpec::Dynamic { upper_bound: None } => {
                charge(budget)?;
                Some(CloneEncodingCost {
                    clone_bytes: 0,
                    encoding_bytes: 1,
                })
            }
            CardinalitySpec::Dynamic {
                upper_bound: Some(value),
            } => {
                charge(budget)?;
                let value = dimension_cost(value, budget)?;
                Some(CloneEncodingCost {
                    clone_bytes: value.clone_bytes,
                    encoding_bytes: value.encoding_bytes.checked_add(1 + 8)?,
                })
            }
        }
    }

    fn body_cost(
        body: &SchemaBody,
        parameters: CloneEncodingCost,
        retained: &mut u64,
        maximum_component: &mut u64,
        count: &mut u64,
        budget: Option<&SnapshotCanonicalizationBudget>,
    ) -> Option<CloneEncodingCost> {
        fn child(
            body: &SchemaBody,
            parameters: CloneEncodingCost,
            retained: &mut u64,
            maximum_component: &mut u64,
            count: &mut u64,
            budget: Option<&SnapshotCanonicalizationBudget>,
        ) -> Option<CloneEncodingCost> {
            let cost = body_cost(body, parameters, retained, maximum_component, count, budget)?;
            let component = (core::mem::size_of::<SchemaEntry>() as u64)
                .checked_add(parameters.clone_bytes)?
                .checked_add(cost.clone_bytes)?
                .checked_add(parameters.encoding_bytes)?
                .checked_add(8)?
                .checked_add(cost.encoding_bytes)?;
            *retained = retained.checked_add(component)?;
            *maximum_component = (*maximum_component).max(component);
            *count = count.checked_add(1)?;
            Some(cost)
        }

        charge(budget)?;
        match body {
            SchemaBody::IntegerInterval(_) => Some(CloneEncodingCost {
                clone_bytes: 0,
                encoding_bytes: 37,
            }),
            SchemaBody::Dynamic
            | SchemaBody::Bool
            | SchemaBody::String
            | SchemaBody::Id
            | SchemaBody::Index
            | SchemaBody::ReifiedType => Some(CloneEncodingCost {
                clone_bytes: 0,
                encoding_bytes: 1,
            }),
            SchemaBody::UnsignedInteger(_)
            | SchemaBody::SignedInteger(_)
            | SchemaBody::FloatingPoint(_) => Some(CloneEncodingCost {
                clone_bytes: 0,
                encoding_bytes: 3,
            }),
            SchemaBody::Complex(_) | SchemaBody::Rational64 => Some(CloneEncodingCost {
                clone_bytes: 0,
                encoding_bytes: 5,
            }),
            SchemaBody::Atom(_) => Some(CloneEncodingCost {
                clone_bytes: 0,
                encoding_bytes: 33,
            }),
            SchemaBody::Enum { variants, .. } => {
                let mut clone_bytes =
                    clone_slice_bytes::<super::EnumVariantSchema>(variants.len())?;
                let mut encoding_bytes = 37_u64;
                for variant in variants.iter() {
                    clone_bytes =
                        clone_bytes.checked_add(u64::try_from(variant.name.len()).ok()?)?;
                    encoding_bytes = encoding_bytes
                        .checked_add(8 + u64::try_from(variant.name.len()).ok()?)?
                        .checked_add(1)?;
                    if let Some(payload) = &variant.payload {
                        let payload = child(
                            payload,
                            parameters,
                            retained,
                            maximum_component,
                            count,
                            budget,
                        )?;
                        clone_bytes = clone_bytes.checked_add(payload.clone_bytes)?;
                        encoding_bytes = encoding_bytes
                            .checked_add(8)?
                            .checked_add(payload.encoding_bytes)?;
                    }
                }
                Some(CloneEncodingCost {
                    clone_bytes,
                    encoding_bytes,
                })
            }
            SchemaBody::Option(element) => {
                let element = child(
                    element,
                    parameters,
                    retained,
                    maximum_component,
                    count,
                    budget,
                )?;
                Some(CloneEncodingCost {
                    clone_bytes: (core::mem::size_of::<SchemaBody>() as u64)
                        .checked_add(element.clone_bytes)?,
                    encoding_bytes: element.encoding_bytes.checked_add(1 + 8)?,
                })
            }
            SchemaBody::Tuple(elements) => {
                let mut clone_bytes = clone_slice_bytes::<SchemaBody>(elements.len())?;
                let mut encoding_bytes = 5_u64;
                for element in elements {
                    let element = child(
                        element,
                        parameters,
                        retained,
                        maximum_component,
                        count,
                        budget,
                    )?;
                    clone_bytes = clone_bytes.checked_add(element.clone_bytes)?;
                    encoding_bytes = encoding_bytes
                        .checked_add(8)?
                        .checked_add(element.encoding_bytes)?;
                }
                Some(CloneEncodingCost {
                    clone_bytes,
                    encoding_bytes,
                })
            }
            SchemaBody::Record(fields) => fields_cost(
                fields,
                1,
                parameters,
                retained,
                maximum_component,
                count,
                budget,
            ),
            SchemaBody::Matrix {
                element,
                dimensions,
            } => {
                let element = child(
                    element,
                    parameters,
                    retained,
                    maximum_component,
                    count,
                    budget,
                )?;
                let mut clone_bytes = (core::mem::size_of::<SchemaBody>() as u64)
                    .checked_add(element.clone_bytes)?
                    .checked_add(clone_slice_bytes::<DimensionExpr>(dimensions.len())?)?;
                let mut encoding_bytes = 1_u64
                    .checked_add(8)?
                    .checked_add(element.encoding_bytes)?
                    .checked_add(4)?;
                for dimension in dimensions {
                    let dimension = dimension_cost(dimension, budget)?;
                    clone_bytes = clone_bytes.checked_add(dimension.clone_bytes)?;
                    encoding_bytes = encoding_bytes
                        .checked_add(8)?
                        .checked_add(dimension.encoding_bytes)?;
                }
                Some(CloneEncodingCost {
                    clone_bytes,
                    encoding_bytes,
                })
            }
            SchemaBody::Table { columns, rows } => {
                let fields = fields_cost(
                    columns,
                    1,
                    parameters,
                    retained,
                    maximum_component,
                    count,
                    budget,
                )?;
                let rows = extent_cost(rows, budget)?;
                Some(CloneEncodingCost {
                    clone_bytes: fields.clone_bytes.checked_add(rows.clone_bytes)?,
                    encoding_bytes: fields
                        .encoding_bytes
                        .checked_add(8)?
                        .checked_add(rows.encoding_bytes)?,
                })
            }
            SchemaBody::Set {
                element,
                cardinality,
            } => {
                let element = child(
                    element,
                    parameters,
                    retained,
                    maximum_component,
                    count,
                    budget,
                )?;
                let cardinality = extent_cost(cardinality, budget)?;
                Some(CloneEncodingCost {
                    clone_bytes: (core::mem::size_of::<SchemaBody>() as u64)
                        .checked_add(element.clone_bytes)?
                        .checked_add(cardinality.clone_bytes)?,
                    encoding_bytes: 1_u64
                        .checked_add(8)?
                        .checked_add(element.encoding_bytes)?
                        .checked_add(8)?
                        .checked_add(cardinality.encoding_bytes)?,
                })
            }
            SchemaBody::Map {
                key,
                value,
                cardinality,
            } => {
                let key = child(key, parameters, retained, maximum_component, count, budget)?;
                let value = child(
                    value,
                    parameters,
                    retained,
                    maximum_component,
                    count,
                    budget,
                )?;
                let cardinality = extent_cost(cardinality, budget)?;
                Some(CloneEncodingCost {
                    clone_bytes: (2 * core::mem::size_of::<SchemaBody>() as u64)
                        .checked_add(key.clone_bytes)?
                        .checked_add(value.clone_bytes)?
                        .checked_add(cardinality.clone_bytes)?,
                    encoding_bytes: 1_u64
                        .checked_add(8)?
                        .checked_add(key.encoding_bytes)?
                        .checked_add(8)?
                        .checked_add(value.encoding_bytes)?
                        .checked_add(8)?
                        .checked_add(cardinality.encoding_bytes)?,
                })
            }
        }
    }

    fn fields_cost(
        fields: &[SchemaField],
        encoding_prefix: u64,
        parameters: CloneEncodingCost,
        retained: &mut u64,
        maximum_component: &mut u64,
        count: &mut u64,
        budget: Option<&SnapshotCanonicalizationBudget>,
    ) -> Option<CloneEncodingCost> {
        let mut clone_bytes = clone_slice_bytes::<SchemaField>(fields.len())?;
        let mut encoding_bytes = encoding_prefix.checked_add(4)?;
        for field in fields {
            charge(budget)?;
            let name = u64::try_from(field.name.len()).ok()?;
            let body = body_cost(
                &field.schema,
                parameters,
                retained,
                maximum_component,
                count,
                budget,
            )?;
            let component = (core::mem::size_of::<SchemaEntry>() as u64)
                .checked_add(parameters.clone_bytes)?
                .checked_add(body.clone_bytes)?
                .checked_add(parameters.encoding_bytes)?
                .checked_add(8)?
                .checked_add(body.encoding_bytes)?;
            *retained = retained.checked_add(component)?;
            *maximum_component = (*maximum_component).max(component);
            *count = count.checked_add(1)?;
            clone_bytes = clone_bytes
                .checked_add(name)?
                .checked_add(body.clone_bytes)?;
            encoding_bytes = encoding_bytes
                .checked_add(8 + name)?
                .checked_add(8)?
                .checked_add(body.encoding_bytes)?;
        }
        Some(CloneEncodingCost {
            clone_bytes,
            encoding_bytes,
        })
    }

    let root_count = roots.map_or(table.entries.len(), <[SchemaId]>::len);
    let mut retained = (core::mem::size_of::<SchemaTable>() as u64)
        .checked_add(arc_header_bytes::<SchemaEntry>())?
        .checked_add(clone_slice_bytes::<SchemaEntry>(root_count)?)?;
    let mut maximum_component = 0_u64;
    let mut count = u64::try_from(root_count).ok()?;
    let mut measure_entry = |entry: &SchemaEntry| -> Option<()> {
        charge(budget)?;
        let parameters = parameters_cost(entry.schema().dimension_parameters(), budget)?;
        let body = body_cost(
            entry.schema().body(),
            parameters,
            &mut retained,
            &mut maximum_component,
            &mut count,
            budget,
        )?;
        retained = retained
            .checked_add(u64::try_from(entry.canonical_bytes().len()).ok()?)?
            .checked_add(parameters.clone_bytes)?
            .checked_add(body.clone_bytes)?;
        Some(())
    };
    match roots {
        Some(roots) => {
            for root in roots {
                measure_entry(table.entry(*root)?)?;
            }
        }
        None => {
            for entry in table.entries() {
                measure_entry(entry)?;
            }
        }
    }
    let construction = retained
        .checked_mul(2)?
        .checked_add(maximum_component.checked_mul(5)?)?;
    Some(ComponentClosureCost {
        retained_bytes: retained,
        construction_bytes: construction,
        entry_count: count,
    })
}

impl SchemaBody {
    /// Heap layout bound reused by canonical body closure. Closing dimensions
    /// only replaces expressions with constants, so it cannot exceed a clone.
    #[doc(hidden)]
    pub fn clone_allocation_bound_bytes(&self) -> Option<u64> {
        body_clone_heap_bytes(self)
    }
}

fn clone_slice_bytes<T>(len: usize) -> Option<u64> {
    u64::try_from(len)
        .ok()?
        .checked_mul(core::mem::size_of::<T>() as u64)
}

fn schema_clone_heap_bytes(schema: &Schema) -> Option<u64> {
    schema_clone_heap_bytes_with(schema, &mut |_| Some(()))
}

fn schema_clone_heap_bytes_with(
    schema: &Schema,
    charge: &mut impl FnMut(u64) -> Option<()>,
) -> Option<u64> {
    let parameters = clone_slice_bytes::<DimensionParameter>(schema.dimension_parameters.len())?;
    charge(parameters)?;
    let parameters =
        schema
            .dimension_parameters
            .iter()
            .try_fold(parameters, |total, parameter| {
                total
                    .checked_add(dimension_clone_heap_bytes_with(
                        parameter.lower_bound(),
                        charge,
                    )?)?
                    .checked_add(match parameter.upper_bound() {
                        Some(bound) => dimension_clone_heap_bytes_with(bound, charge)?,
                        None => 0,
                    })
            })?;
    parameters.checked_add(body_clone_heap_bytes_with(&schema.body, charge)?)
}

#[cfg(test)]
fn dimension_clone_heap_bytes(dimension: &DimensionExpr) -> Option<u64> {
    dimension_clone_heap_bytes_with(dimension, &mut |_| Some(()))
}

fn dimension_clone_heap_bytes_with(
    dimension: &DimensionExpr,
    charge: &mut impl FnMut(u64) -> Option<()>,
) -> Option<u64> {
    match dimension {
        DimensionExpr::Hole | DimensionExpr::Constant(_) | DimensionExpr::Parameter(_) => Some(0),
        DimensionExpr::Add(children)
        | DimensionExpr::Multiply(children)
        | DimensionExpr::Min(children)
        | DimensionExpr::Max(children) => {
            let initial = clone_slice_bytes::<DimensionExpr>(children.len())?;
            charge(initial)?;
            children.iter().try_fold(initial, |total, child| {
                total.checked_add(dimension_clone_heap_bytes_with(child, charge)?)
            })
        }
    }
}

fn extent_clone_heap_bytes_with(
    extent: &CardinalitySpec,
    charge: &mut impl FnMut(u64) -> Option<()>,
) -> Option<u64> {
    match extent {
        CardinalitySpec::Exact(value)
        | CardinalitySpec::Dynamic {
            upper_bound: Some(value),
        } => dimension_clone_heap_bytes_with(value, charge),
        CardinalitySpec::Dynamic { upper_bound: None } => Some(0),
    }
}

fn fields_clone_heap_bytes_with(
    fields: &[SchemaField],
    charge: &mut impl FnMut(u64) -> Option<()>,
) -> Option<u64> {
    let initial = clone_slice_bytes::<SchemaField>(fields.len())?;
    charge(initial)?;
    fields.iter().try_fold(initial, |total, field| {
        let name = u64::try_from(field.name.len()).ok()?;
        charge(name)?;
        total
            .checked_add(name)?
            .checked_add(body_clone_heap_bytes_with(&field.schema, charge)?)
    })
}

fn boxed_body_clone_bytes_with(
    body: &SchemaBody,
    charge: &mut impl FnMut(u64) -> Option<()>,
) -> Option<u64> {
    let initial = core::mem::size_of::<SchemaBody>() as u64;
    charge(initial)?;
    initial.checked_add(body_clone_heap_bytes_with(body, charge)?)
}

fn body_clone_heap_bytes(body: &SchemaBody) -> Option<u64> {
    body_clone_heap_bytes_with(body, &mut |_| Some(()))
}

fn body_clone_heap_bytes_with(
    body: &SchemaBody,
    charge: &mut impl FnMut(u64) -> Option<()>,
) -> Option<u64> {
    match body {
        SchemaBody::IntegerInterval(_) => Some(0),
        SchemaBody::Dynamic
        | SchemaBody::Bool
        | SchemaBody::UnsignedInteger(_)
        | SchemaBody::SignedInteger(_)
        | SchemaBody::FloatingPoint(_)
        | SchemaBody::Complex(_)
        | SchemaBody::Rational64
        | SchemaBody::String
        | SchemaBody::Id
        | SchemaBody::Index
        | SchemaBody::Atom(_)
        | SchemaBody::ReifiedType => Some(0),
        SchemaBody::Enum { variants, .. } => {
            let initial = clone_slice_bytes::<super::EnumVariantSchema>(variants.len())?;
            charge(initial)?;
            variants.iter().try_fold(initial, |total, variant| {
                let name = u64::try_from(variant.name.len()).ok()?;
                charge(name)?;
                total
                    .checked_add(name)?
                    .checked_add(match &variant.payload {
                        Some(payload) => body_clone_heap_bytes_with(payload, charge)?,
                        None => 0,
                    })
            })
        }
        SchemaBody::Option(element) => boxed_body_clone_bytes_with(element, charge),
        SchemaBody::Tuple(elements) => {
            let initial = clone_slice_bytes::<SchemaBody>(elements.len())?;
            charge(initial)?;
            elements.iter().try_fold(initial, |total, element| {
                total.checked_add(body_clone_heap_bytes_with(element, charge)?)
            })
        }
        SchemaBody::Record(fields) => fields_clone_heap_bytes_with(fields, charge),
        SchemaBody::Matrix {
            element,
            dimensions,
        } => {
            let element = boxed_body_clone_bytes_with(element, charge)?;
            let dimensions_bytes = clone_slice_bytes::<DimensionExpr>(dimensions.len())?;
            charge(dimensions_bytes)?;
            dimensions.iter().try_fold(
                element.checked_add(dimensions_bytes)?,
                |total, dimension| {
                    total.checked_add(dimension_clone_heap_bytes_with(dimension, charge)?)
                },
            )
        }
        SchemaBody::Table { columns, rows } => fields_clone_heap_bytes_with(columns, charge)?
            .checked_add(extent_clone_heap_bytes_with(rows, charge)?),
        SchemaBody::Set {
            element,
            cardinality,
        } => boxed_body_clone_bytes_with(element, charge)?
            .checked_add(extent_clone_heap_bytes_with(cardinality, charge)?),
        SchemaBody::Map {
            key,
            value,
            cardinality,
        } => boxed_body_clone_bytes_with(key, charge)?
            .checked_add(boxed_body_clone_bytes_with(value, charge)?)?
            .checked_add(extent_clone_heap_bytes_with(cardinality, charge)?),
    }
}

impl SchemaEntry {
    pub const fn schema(&self) -> &Schema {
        &self.schema
    }

    pub const fn key(&self) -> SchemaKey {
        self.schema.key()
    }

    pub fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }
}
