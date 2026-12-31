//! Private structural frames with native scalar leaves and admitted managed owners.
//! The complete connected component must have only pack/copy/project uses.
use super::{
    NativeCollectionPrimitive as Primitive, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeMatchValue as Value,
    NativeProgramArtifactPlan as Plan, NativeProgramFacts as Facts,
    NativeProgramProducerRole as Producer, NativeProgramReadRole as Read,
    NativeStructuralObservation as Observation, NativeStructuralStep as Step,
};
use mech_core::{IntegerWidth, SchemaBody, SchemaId};

#[path = "buffer_frames_tagged.rs"]
mod tagged;

#[derive(Clone, Debug, serde::Serialize)]
pub enum NativeBufferFrameOperation {
    Pack {
        output: Value,
    },
    EnumPack {
        output: Value,
        payload: Value,
        ordinal: u32,
    },
    Observe {
        source: Value,
        path: Box<[Step]>,
        observation: Observation,
        output: Value,
    },
    Copy {
        source: Value,
        output: Value,
    },
    Project {
        source: Value,
        ordinal: usize,
        output: Value,
    },
}
#[derive(Clone, Debug, serde::Serialize)]
pub struct NativeBufferFrameAction {
    operation: NativeBufferFrameOperation,
    retire: Box<[Value]>,
}
impl NativeBufferFrameAction {
    pub fn operation(&self) -> &NativeBufferFrameOperation {
        &self.operation
    }
    pub fn retire(&self) -> &[Value] {
        &self.retire
    }
}
/// An immutable field recipe derived from exact same-component leaf schemas.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
pub enum NativeBufferFrameLane {
    Scalar {
        at: usize,
        kind: super::NativeScalarKind,
    },
    Managed {
        at: usize,
    },
    /// A tag and disjoint variant payload spans. The tag has a separate
    /// current-visit validity word, just like a scalar lane.
    Tagged {
        tag: usize,
        at: usize,
        count: usize,
    },
    /// A structural span in this same layout, never a canonical owner lane.
    Composite {
        at: usize,
        count: usize,
    },
}
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct NativeBufferFrameField {
    schema: SchemaId,
    lane: NativeBufferFrameLane,
}
impl NativeBufferFrameField {
    pub fn schema(&self) -> SchemaId {
        self.schema
    }
    pub fn lane(&self) -> NativeBufferFrameLane {
        self.lane
    }
}
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct NativeBufferFrames {
    slots: Box<[Option<(usize, usize)>]>,
    actions: Box<[Option<NativeBufferFrameAction>]>,
    elements: usize,
    fields: Box<[NativeBufferFrameField]>,
    scalar_fields: usize,
    managed_fields: usize,
}
// Immutable compiler recipes only. Keep decoding private and confined by the
// same unsafe checked-build contract as the other native image proofs.
super::program_image_proofs::image_enum!(NativeBufferFrameOperation {
    Pack { output: Value },
    EnumPack { output: Value, payload: Value, ordinal: u32 },
    Observe { source: Value, path: Box<[Step]>, observation: Observation, output: Value },
    Copy { source: Value, output: Value },
    Project { source: Value, ordinal: usize, output: Value },
});
super::program_image_proofs::image_enum!(NativeBufferFrameLane {
    Scalar { at: usize, kind: super::NativeScalarKind },
    Managed { at: usize },
    Tagged { tag: usize, at: usize, count: usize },
    Composite { at: usize, count: usize },
});
super::program_image_proofs::image_struct!(NativeBufferFrameAction {
    operation: NativeBufferFrameOperation,
    retire: Box<[Value]>,
});
super::program_image_proofs::image_struct!(NativeBufferFrameField {
    schema: SchemaId,
    lane: NativeBufferFrameLane,
});
super::program_image_proofs::image_struct!(NativeBufferFrames {
    slots: Box<[Option<(usize, usize)>]>,
    actions: Box<[Option<NativeBufferFrameAction>]>,
    elements: usize,
    fields: Box<[NativeBufferFrameField]>,
    scalar_fields: usize,
    managed_fields: usize,
});
super::program_image_proofs::image_enum!(Step {
    EnumPayload { ordinal: u32 },
    TupleItem { ordinal: u32 },
    OptionPayload {},
});
impl super::program_image_proofs::ImageRead for Observation {
    fn read<'de, D: serde::Deserializer<'de>>(image: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        enum Wire {
            EnumOrdinal { ordinal: u32 },
            U64,
            CanonicalValue,
            OptionPresent,
            StringEqual { peer: u32 },
        }
        Ok(match <Wire as serde::Deserialize>::deserialize(image)? {
            Wire::EnumOrdinal { ordinal } => Self::EnumOrdinal { ordinal },
            Wire::OptionPresent => Self::OptionPresent,
            Wire::U64 => Self::U64,
            Wire::CanonicalValue => Self::CanonicalValue,
            Wire::StringEqual { peer } => Self::StringEqual { peer: Value(peer) },
        })
    }
}
impl NativeBufferFrames {
    /// Restore typed frame recipes without an intermediate JSON object tree.
    ///
    /// # Safety
    /// Keep the result confined until the enclosing loader establishes the
    /// unchanged SAME checked compiler/Object provenance. These indices are
    /// compiler proof output, not fresh runtime owner or visit permission.
    pub unsafe fn from_build_owned_image_bytes(bytes: &[u8]) -> Result<Self, String> {
        let mut reader = serde_json::Deserializer::from_slice(bytes);
        let frames = <Self as super::program_image_proofs::ImageRead>::read(&mut reader)
            .map_err(|e| e.to_string())?;
        reader.end().map_err(|e| e.to_string())?;
        Ok(frames)
    }

    pub fn slot(&self, value: Value) -> Option<(usize, usize)> {
        self.slot_at(value.get() as usize)
    }
    pub fn slot_at(&self, slot: usize) -> Option<(usize, usize)> {
        self.slots.get(slot).copied().flatten()
    }
    pub fn action(&self, site: usize) -> Option<&NativeBufferFrameAction> {
        self.actions.get(site).and_then(Option::as_ref)
    }
    pub fn elements(&self) -> usize {
        self.elements
    }
    pub fn scalar_fields(&self) -> usize {
        self.scalar_fields
    }
    pub fn managed_fields(&self) -> usize {
        self.managed_fields
    }
    pub fn fields(&self, value: Value) -> Option<&[NativeBufferFrameField]> {
        let (at, count) = self.slot(value)?;
        self.fields.get(at..at + count)
    }
    pub fn fields_at(&self, value: usize) -> Option<&[NativeBufferFrameField]> {
        let (at, count) = self.slot_at(value)?;
        self.fields.get(at..at + count)
    }
    pub fn children(&self, field: NativeBufferFrameField) -> Option<&[NativeBufferFrameField]> {
        let (NativeBufferFrameLane::Composite { at, count }
        | NativeBufferFrameLane::Tagged { at, count, .. }) = field.lane
        else {
            return None;
        };
        self.fields.get(at..at.checked_add(count)?)
    }
    pub fn tagged_variant(
        &self,
        field: NativeBufferFrameField,
        ordinal: u32,
    ) -> Option<NativeBufferFrameField> {
        if !matches!(field.lane, NativeBufferFrameLane::Tagged { .. }) {
            return None;
        }
        self.children(field)?.get(ordinal as usize).copied()
    }
}

#[cfg(test)]
mod image_tests {
    use super::*;

    #[test]
    fn frame_wire_covers_scalar_kinds_structural_lanes_and_operations() {
        // Wire-only fixture: never attached to a descriptor or native entry.
        // Private reading here grants no source proof or execution authority.
        let fields = [
            super::super::NativeScalarKind::Bool,
            super::super::NativeScalarKind::U8,
            super::super::NativeScalarKind::U16,
            super::super::NativeScalarKind::U32,
            super::super::NativeScalarKind::U64,
            super::super::NativeScalarKind::I64,
            super::super::NativeScalarKind::F64,
        ]
        .into_iter()
        .enumerate()
        .map(|(at, kind)| NativeBufferFrameField {
            schema: SchemaId::new(at as u32),
            lane: NativeBufferFrameLane::Scalar { at, kind },
        })
        .chain([
            NativeBufferFrameField {
                schema: SchemaId::new(7),
                lane: NativeBufferFrameLane::Managed { at: 0 },
            },
            NativeBufferFrameField {
                schema: SchemaId::new(8),
                lane: NativeBufferFrameLane::Tagged {
                    tag: 7,
                    at: 0,
                    count: 7,
                },
            },
            NativeBufferFrameField {
                schema: SchemaId::new(9),
                lane: NativeBufferFrameLane::Composite { at: 0, count: 8 },
            },
        ])
        .collect();
        let operations = [
            NativeBufferFrameOperation::Pack { output: Value(1) },
            NativeBufferFrameOperation::EnumPack {
                output: Value(1),
                payload: Value(0),
                ordinal: u32::MAX,
            },
            NativeBufferFrameOperation::Copy {
                source: Value(0),
                output: Value(1),
            },
            NativeBufferFrameOperation::Project {
                source: Value(0),
                ordinal: 2,
                output: Value(1),
            },
        ]
        .into_iter()
        .chain(
            [
                Observation::EnumOrdinal { ordinal: 3 },
                Observation::U64,
                Observation::CanonicalValue,
                Observation::StringEqual { peer: Value(1) },
            ]
            .into_iter()
            .map(|observation| NativeBufferFrameOperation::Observe {
                source: Value(0),
                path: Box::new([
                    Step::EnumPayload { ordinal: 1 },
                    Step::TupleItem { ordinal: 2 },
                ]),
                observation,
                output: Value(1),
            }),
        );
        let original = NativeBufferFrames {
            slots: Box::new([Some((0, 10)), None]),
            actions: operations
                .map(|operation| {
                    Some(NativeBufferFrameAction {
                        operation,
                        retire: Box::new([Value(0)]),
                    })
                })
                .collect(),
            elements: 1,
            fields,
            scalar_fields: 8,
            managed_fields: 1,
        };
        let bytes = serde_json::to_vec(&original).unwrap();
        let mut reader = serde_json::Deserializer::from_slice(&bytes);
        let restored = <NativeBufferFrames as super::super::program_image_proofs::ImageRead>::read(
            &mut reader,
        )
        .unwrap();
        reader.end().unwrap();
        assert_eq!(
            serde_json::to_value(&restored).unwrap(),
            serde_json::to_value(&original).unwrap()
        );
        for mode in 0..3 {
            let mut changed = serde_json::to_value(&original).unwrap();
            match mode {
                0 => {
                    changed["fields"][0]["lane"]["Scalar"]["kind"] = "Unknown".into();
                }
                1 => {
                    changed["fields"][0]["extra"] = true.into();
                }
                _ => {
                    changed["actions"][0]["operation"] = serde_json::json!({"Pack": {}});
                }
            }
            assert!(
                <NativeBufferFrames as super::super::program_image_proofs::ImageRead>::read(
                    &changed
                )
                .is_err()
            );
        }
    }
}

// Composition resolves every output axis directly from current leaf shapes.
// Other shape policies retain the existing opaque/canonical constructor path.
fn composable(plan: &Plan, value: Value) -> bool {
    use mech_core::DimensionExpr as D;
    let definition = plan.values()[value.get() as usize].definition();
    if definition.dimension_parameters().iter().any(|p| {
        p.lifetime() != mech_core::DimensionLifetime::Turn
            || p.lower_bound() != &D::Constant(0)
            || p.upper_bound().is_some()
    }) {
        return false;
    }
    fn visit(body: &SchemaBody, bound: &mut [bool]) -> bool {
        match body {
            SchemaBody::Tuple(fields) => fields.iter().all(|f| visit(f, bound)),
            SchemaBody::Record(fields) => fields.iter().all(|f| visit(&f.schema, bound)),
            SchemaBody::Enum { variants, .. } => variants
                .iter()
                .all(|v| v.payload.as_ref().is_some_and(|p| visit(p, bound))),
            SchemaBody::Matrix {
                element,
                dimensions,
            } => {
                // Matrix elements stay opaque; no array-of-record flattening.
                let closed = mech_core::SchemaDraft {
                    body: element.as_ref().clone(),
                    dimension_parameters: Box::new([]),
                }
                .finalize()
                .is_ok();
                closed
                    && dimensions.iter().all(|axis| match axis {
                        D::Constant(_) => true,
                        D::Parameter(id) => bound.get_mut(id.get() as usize).is_some_and(|v| {
                            *v = true;
                            true
                        }),
                        _ => false,
                    })
            }
            _ => true,
        }
    }
    let mut bound = vec![false; definition.dimension_parameters().len()];
    visit(definition.body(), &mut bound) && bound.iter().all(|b| *b)
}

/// The leaf shape recipe cannot resolve parameters hidden in an opaque
/// canonical record. Keep that complete use component on the constructor
/// path. Structural descent also checks names and matrix ranks before a
/// private child can become a span; preparation is not allowed to reject a
/// valid program merely because this optional specialization is unsupported.
fn composition_shape_matches(
    expected: &SchemaBody,
    actual: SchemaId,
    definitions: &std::collections::BTreeMap<SchemaId, &mech_core::Schema>,
    layouts: &std::collections::BTreeMap<SchemaId, Vec<SchemaId>>,
    candidates: &std::collections::BTreeSet<SchemaId>,
) -> bool {
    let Some(definition) = definitions.get(&actual) else {
        return false;
    };
    if candidates.contains(&actual) {
        let expected = match (expected, definition.body()) {
            (SchemaBody::Tuple(a), SchemaBody::Tuple(b)) if a.len() == b.len() => {
                a.iter().collect::<Vec<_>>()
            }
            (SchemaBody::Record(a), SchemaBody::Record(b))
                if a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.name == b.name) =>
            {
                a.iter().map(|f| &f.schema).collect()
            }
            (
                SchemaBody::Enum {
                    key: ak,
                    variants: a,
                },
                SchemaBody::Enum {
                    key: bk,
                    variants: b,
                },
            ) if ak == bk
                && a.len() == b.len()
                && a.iter().zip(b.iter()).all(|(a, b)| a.name == b.name) =>
            {
                let Some(payloads) = a
                    .iter()
                    .map(|v| v.payload.as_ref())
                    .collect::<Option<Vec<_>>>()
                else {
                    return false;
                };
                payloads
            }
            _ => return false,
        };
        let Some(children) = layouts.get(&actual) else {
            return false;
        };
        return children.len() == expected.len()
            && expected
                .into_iter()
                .zip(children)
                .all(|(expected, actual)| {
                    composition_shape_matches(expected, *actual, definitions, layouts, candidates)
                });
    }
    match (expected, definition.body()) {
        (
            SchemaBody::Matrix {
                element: a,
                dimensions: ad,
            },
            SchemaBody::Matrix {
                element: b,
                dimensions: bd,
            },
        ) => a == b && ad.len() == bd.len(),
        _ => definition.dimension_parameters().is_empty() && expected == definition.body(),
    }
}

fn field_shape(plan: &Plan, value: Value) -> Option<(usize, bool)> {
    // Activation shape histories retain their ordinary bound-factory owner.
    // A private frame carries only fixed or freshly resolved Turn geometry.
    if plan.values()[value.get() as usize]
        .definition()
        .dimension_parameters()
        .iter()
        .any(|parameter| parameter.lifetime() != mech_core::DimensionLifetime::Turn)
    {
        return None;
    }
    if let Some(variants) = tagged::schemas(plan, value) {
        return Some((variants.len(), true));
    }
    let fields = match plan.values()[value.get() as usize].definition().body() {
        SchemaBody::Tuple(fields) => fields.iter().collect::<Vec<_>>(),
        SchemaBody::Record(fields) => fields.iter().map(|field| &field.schema).collect(),
        _ => return None,
    };
    let mut eligible = false;
    for field in &fields {
        match field {
            SchemaBody::UnsignedInteger(
                IntegerWidth::W8 | IntegerWidth::W16 | IntegerWidth::W32 | IntegerWidth::W64,
            )
            | SchemaBody::SignedInteger(IntegerWidth::W64)
            | SchemaBody::Bool
            | SchemaBody::FloatingPoint(mech_core::FloatWidth::W64) => {}
            SchemaBody::Matrix { element, .. }
                if matches!(
                    element.as_ref(),
                    SchemaBody::UnsignedInteger(
                        IntegerWidth::W8
                            | IntegerWidth::W16
                            | IntegerWidth::W32
                            | IntegerWidth::W64
                    )
                ) =>
            {
                eligible = true
            }
            // Retain the canonical packed owner just like an unsigned buffer.
            // The frame transports it; numeric access/mutation still uses its
            // independently witnessed leaf and never an unsigned array view.
            SchemaBody::Matrix {
                element,
                dimensions,
            } if dimensions.len() == 2
                && super::NativeScalarKind::from_schema_body(element).is_some() =>
            {
                eligible = true
            }
            // Immutable Strings retain their canonical typed owner. They do
            // not enter the unsigned packed bank, but an invariant String
            // matrix must not force its whole recursive frame to be rebuilt.
            SchemaBody::Matrix {
                element,
                dimensions,
            } if dimensions.len() == 2 && matches!(element.as_ref(), SchemaBody::String) => {
                eligible = true
            }
            body if tagged::opaque_map(body) => eligible = true,
            // Candidate compound siblings may remain opaque canonical Values.
            // The complete shape/use proof below selects structural spans only
            // when the child can stay private through every composition edge.
            SchemaBody::Tuple(_) | SchemaBody::Record(_) => eligible = true,
            // A fixed aggregate matrix remains an admitted immutable Value.
            // It is not a packed buffer, but must not force sibling buffers
            // through canonical snapshot packing and discard their capacity.
            SchemaBody::Matrix {
                element,
                dimensions,
            } if dimensions.len() == 2 && crate::is_control_fixed_aggregate_element(element) => {}
            _ => return None,
        }
    }
    // A closed scalar child may be a structural span of a mixed frame. Its
    // complete copy/composition component must reach an existing mixed-frame
    // root before it is selected below; standalone scalar aggregates retain
    // their ordinary scalar-aggregate owner and instruction recipes.
    (!fields.is_empty()).then_some((fields.len(), eligible))
}
fn fields(plan: &Plan, value: Value) -> Option<usize> {
    field_shape(plan, value).map(|(count, _)| count)
}
fn pack(plan: &Plan, action: &Action) -> Option<(Value, Vec<SchemaId>)> {
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = action
    else {
        return None;
    };
    let count = fields(plan, *output)?;
    if template.primitive() != Primitive::CompositePack(count)
        || operands.len() != count
        || template.inputs().len() != count
        || template.output() != plan.values()[output.get() as usize].definition()
        || operands
            .iter()
            .zip(template.inputs())
            .any(|(value, schema)| plan.values()[value.get() as usize].definition() != schema)
    {
        return None;
    }
    Some((
        *output,
        operands
            .iter()
            .map(|v| plan.values()[v.get() as usize].schema())
            .collect(),
    ))
}
fn movement(plan: &Plan, action: &Action) -> Option<(Value, Value)> {
    match action {
        Action::Scalar(Scalar::Copy { source, output }) => Some((*source, *output)),
        Action::Initialize { iteration } | Action::Latch { iteration } => {
            let init = matches!(action, Action::Initialize { .. });
            match &plan.iterations()[*iteration as usize] {
                Loop::Tail(t) => Some((if init { t.seed() } else { t.next() }, t.carrier())),
                Loop::Iteration(t) => Some((if init { t.seed() } else { t.next() }, t.carrier())),
                _ => None,
            }
        }
        _ => None,
    }
}
fn projection(plan: &Plan, action: &Action) -> Option<(Value, usize, Value)> {
    if matches!(action, Action::LibraryCall { .. }) {
        return super::record_projection::constant_field(plan, action);
    }
    let Action::Structural {
        source,
        path,
        observation,
        output,
    } = action
    else {
        return None;
    };
    let [Step::TupleItem { ordinal }] = path.as_ref() else {
        return None;
    };
    matches!(observation, Observation::U64 | Observation::CanonicalValue).then_some((
        *source,
        *ordinal as usize,
        *output,
    ))
}
/// Reads precede writes. A future definition kills only the old visit's owner.
/// Unlike a fusion Read::Other, loop seed/latch roles retain their exact site.
fn last_use(facts: &Facts<'_>, value: Value, frontier: u32) -> bool {
    !facts
        .old_value_has_future_reads(value, frontier)
        .unwrap_or(true)
}

impl Facts<'_> {
    /// Origin of one unguarded tuple item or constant record field. This
    /// identifies data only. The caller must establish availability in the
    /// current visit and prove storage ownership independently.
    pub fn unique_data_projection(&self, value: Value) -> Option<(Value, usize)> {
        let [definition] = self.definition_sites(value.get()).ok()? else {
            return None;
        };
        if !matches!(definition.role(), Producer::Structural | Producer::Library) {
            return None;
        }
        let action = self
            .plan()
            .blocks()
            .get(definition.site()? as usize)?
            .action();
        let (source, ordinal, output) = projection(self.plan(), action)?;
        (output == value).then_some((source, ordinal))
    }

    /// Recomputed from the same validated plan on independent image loading.
    /// Existing retained-map transport has priority over canonical-owner lanes.
    pub fn buffer_frames(&self) -> NativeBufferFrames {
        #[cfg(feature = "map_ops")]
        {
            self.buffer_frame_owner_layouts()
                .map(|(frames, _)| frames)
                .unwrap_or_default()
        }
        #[cfg(not(feature = "map_ops"))]
        self.buffer_frames_excluding(&[])
    }

    /// Derive both owners from this exact immutable plan borrow. No supplied
    /// or serialized exclusion set can authorize a competing representation.
    /// The map proof grants optional native ownership; a canonical frame may
    /// not simultaneously demand a canonical Value for any private map root.
    #[cfg(feature = "map_ops")]
    pub fn buffer_frame_owner_layouts(
        &self,
    ) -> Result<(NativeBufferFrames, super::NativeMapOwnerWords), &'static str> {
        let owners = self.map_owner_words()?;
        let excluded = owners
            .regions()
            .iter()
            .flat_map(|region| region.values().iter().copied())
            .collect::<Vec<_>>();
        Ok((self.buffer_frames_excluding(&excluded), owners))
    }

    fn buffer_frames_excluding(&self, excluded: &[Value]) -> NativeBufferFrames {
        let plan = self.plan();
        let count = plan.values().len();
        let mut bad = (0..count)
            .map(|v| fields(plan, Value(v as u32)).is_none())
            .collect::<Vec<_>>();
        if bad.iter().all(|bad| *bad) {
            return NativeBufferFrames::default();
        }
        let Ok(actions) = self.actions() else {
            return NativeBufferFrames::default();
        };
        let mut edges = vec![Vec::new(); count];
        let mut schemas = vec![None::<Vec<SchemaId>>; count];
        let mut by_schema = std::collections::BTreeMap::new();
        let mut ambiguous = std::collections::BTreeSet::new();
        for (i, layout) in schemas.iter_mut().enumerate() {
            if let Some(fields) = tagged::schemas(plan, Value(i as u32)) {
                by_schema.insert(plan.values()[i].schema(), fields.clone());
                *layout = Some(fields);
            }
        }
        for action in actions.iter() {
            if let Some((value, fields)) = pack(plan, action) {
                let schema = plan.values()[value.get() as usize].schema();
                if by_schema
                    .insert(schema, fields.clone())
                    .is_some_and(|old| old != fields)
                {
                    ambiguous.insert(schema);
                }
                let slot = value.get() as usize;
                if schemas[slot].as_ref().is_some_and(|old| old != &fields) {
                    bad[slot] = true;
                }
                schemas[slot] = Some(fields);
            }
            if let Some((source, output)) = movement(plan, action) {
                edges[source.get() as usize].push(output.get() as usize);
                edges[output.get() as usize].push(source.get() as usize);
            }
        }
        // Two independent packs can have the same open result schema
        // and different input extents. Their components have independent
        // owners. Only a projection or a nested layout needs to infer a
        // recipe by schema alone. Never guess that recipe on a conflict.
        by_schema.retain(|schema, _| !ambiguous.contains(schema));
        // Establish one exact leaf schema layout across the whole copy component.
        let mut pending = schemas
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.is_some().then_some(i))
            .collect::<Vec<_>>();
        while let Some(i) = pending.pop() {
            for &j in &edges[i] {
                if let Some(other) = &schemas[j] {
                    if Some(other) != schemas[i].as_ref() {
                        bad[i] = true;
                        bad[j] = true;
                    }
                } else {
                    schemas[j] = schemas[i].clone();
                    pending.push(j);
                }
            }
        }
        // A projected child has the exact schema of the corresponding pack
        // operand. Its layout is the same recipe, not a newly inferred owner.
        for (i, layout) in schemas.iter_mut().enumerate() {
            if layout.is_none() && !bad[i] {
                *layout = by_schema.get(&plan.values()[i].schema()).cloned();
            }
        }
        let mut composable = (0..count)
            .map(|i| !bad[i] && composable(plan, Value(i as u32)))
            .collect::<Vec<_>>();
        let definitions = plan
            .values()
            .iter()
            .map(|ty| (ty.schema(), ty.definition()))
            .collect::<std::collections::BTreeMap<_, _>>();
        let candidates = (0..count)
            .filter(|&i| composable[i])
            .map(|i| plan.values()[i].schema())
            .filter(|schema| by_schema.contains_key(schema))
            .collect::<std::collections::BTreeSet<_>>();
        for (i, composable) in composable.iter_mut().enumerate() {
            let ty = &plan.values()[i];
            *composable &= !ambiguous.contains(&ty.schema())
                && composition_shape_matches(
                    ty.definition().body(),
                    ty.schema(),
                    &definitions,
                    &by_schema,
                    &candidates,
                );
        }
        let mut composition = vec![Vec::new(); count];
        let mut link = |parent: Value, child: Value| {
            let (a, b) = (parent.get() as usize, child.get() as usize);
            if composable[a] && composable[b] && schemas[a].is_some() && schemas[b].is_some() {
                composition[a].push(b);
                composition[b].push(a);
            }
        };
        for action in actions.iter() {
            if let Some((output, payload, _)) = tagged::pack(plan, action) {
                link(output, payload);
            }
            if let Some((source, output)) = tagged::observation(plan, action) {
                link(source, output);
            }
            if let Some((output, _)) = pack(plan, action) {
                let Action::LibraryCall { operands, .. } = action else {
                    unreachable!()
                };
                for operand in operands {
                    link(output, *operand);
                }
            }
            if let Some((source, ordinal, output)) = projection(plan, action) {
                if schemas[source.get() as usize]
                    .as_ref()
                    .and_then(|f| f.get(ordinal))
                    == Some(&plan.values()[output.get() as usize].schema())
                {
                    link(source, output);
                }
            }
        }
        // Scalar-only children participate in the same exact shape/use proof,
        // but do not establish an independent buffer-frame component. Keep
        // the scalar-aggregate specialization authoritative unless a selected
        // mixed frame actually embeds the child through composition edges.
        let mut rooted = vec![false; count];
        let mut pending = (0..count)
            .filter(|&i| {
                !bad[i] && field_shape(plan, Value(i as u32)).is_some_and(|(_, mixed)| mixed)
            })
            .collect::<Vec<_>>();
        while let Some(i) = pending.pop() {
            if std::mem::replace(&mut rooted[i], true) {
                continue;
            }
            pending.extend(
                edges[i]
                    .iter()
                    .chain(&composition[i])
                    .copied()
                    .filter(|&j| !bad[j]),
            );
        }
        for (i, rejected) in bad.iter_mut().enumerate() {
            *rejected |= !rooted[i];
        }
        let connected = |parent: Value, child: Value| {
            composition[parent.get() as usize].contains(&(child.get() as usize))
        };
        // Build every shape/copy/composition edge BEFORE applying owner
        // conflicts. Otherwise rejecting a parent early could hide its edge to
        // a child and leave a private child feeding a canonical fallback pack.
        let mut owned = vec![false; count];
        for value in excluded {
            let Some(slot) = owned.get_mut(value.get() as usize) else {
                return NativeBufferFrames::default();
            };
            *slot = true;
        }
        let mut conflicts = owned.clone();
        for action in actions.iter() {
            if let Some((output, _)) = pack(plan, action) {
                let Action::LibraryCall { operands, .. } = action else {
                    unreachable!()
                };
                conflicts[output.get() as usize] |=
                    operands.iter().any(|value| owned[value.get() as usize]);
            }
            if let Some((output, payload, _)) = tagged::pack(plan, action) {
                conflicts[output.get() as usize] |= owned[payload.get() as usize];
            }
            if let Some((source, _, output)) = projection(plan, action) {
                conflicts[source.get() as usize] |= owned[output.get() as usize];
            }
            if let Some((source, output)) = tagged::observation(plan, action) {
                conflicts[source.get() as usize] |= owned[output.get() as usize];
            }
        }
        for (rejected, conflict) in bad.iter_mut().zip(conflicts) {
            *rejected |= conflict;
        }
        for i in 0..count {
            if bad[i] {
                continue;
            }
            let value = Value(i as u32);
            let Some(fields) = schemas[i].as_ref() else {
                bad[i] = true;
                continue;
            };
            let Ok(definitions) = self.definition_sites(i as u32) else {
                return NativeBufferFrames::default();
            };
            if definitions.iter().any(|d| match d.role() {
                Producer::Library | Producer::Structural => d.site().is_none_or(|site| {
                    let action = &actions[site as usize];
                    pack(plan, action).is_none()
                        && tagged::pack(plan, action).is_none()
                        && !tagged::observation(plan, action).is_some_and(|(source, output)| {
                            output == value && connected(source, output)
                        })
                        && !projection(plan, action).is_some_and(|(source, _, output)| {
                            output == value && connected(source, output)
                        })
                }),
                Producer::Scalar | Producer::InitializeCarrier | Producer::LatchCarrier => d
                    .site()
                    .is_none_or(|site| movement(plan, &actions[site as usize]).is_none()),
                _ => true,
            }) {
                bad[i] = true;
            }
            let Ok(reads) = self.read_roles(value) else {
                return NativeBufferFrames::default();
            };
            for read in reads {
                let allowed = match *read {
                    Read::Action(site) => {
                        let action = &actions[site as usize];
                        if let Some((source, output)) = movement(plan, action) {
                            source == value
                                && plan.values()[source.get() as usize]
                                    == plan.values()[output.get() as usize]
                        } else if let Some((source, ordinal, output)) = projection(plan, action) {
                            source == value
                                && fields.get(ordinal).is_some_and(|schema| {
                                    *schema == plan.values()[output.get() as usize].schema()
                                })
                        } else if let Some((source, _)) = tagged::observation(plan, action) {
                            source == value
                        } else if let Some((output, payload, _)) = tagged::pack(plan, action) {
                            payload == value && connected(output, value)
                        } else if let Some((output, _)) = pack(plan, action) {
                            connected(output, value)
                        } else {
                            false
                        }
                    }
                    Read::LoopSeed(_) | Read::LoopNext(_) => {
                        Facts::control_read_site(plan, *read).is_some()
                    }
                    Read::LoopReturned(id) => match &plan.iterations()[id as usize] {
                        // A tail finish only branches to this existing managed
                        // copy. It does not publish a canonical record. Escape
                        // rejection still propagates from the result through
                        // the complete copy component.
                        Loop::Tail(t) => {
                            t.returned() == value
                                && plan.values()[value.get() as usize]
                                    == plan.values()[t.result().get() as usize]
                                && matches!(&actions[t.exit() as usize], Action::Scalar(Scalar::Copy { source, output })
                                if *source == value && *output == t.result())
                        }
                        _ => false,
                    },
                    _ => false,
                };
                if !allowed {
                    bad[i] = true;
                }
            }
        }
        for (copy, composed) in edges.iter_mut().zip(composition) {
            copy.extend(composed);
        }
        let mut pending = bad
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.then_some(i))
            .collect::<Vec<_>>();
        while let Some(i) = pending.pop() {
            for &j in &edges[i] {
                if !bad[j] {
                    bad[j] = true;
                    pending.push(j);
                }
            }
        }
        let kinds = plan
            .values()
            .iter()
            .map(|ty| (ty.schema(), ty.scalar_kind()))
            .collect::<std::collections::BTreeMap<_, _>>();
        let tagged_schemas = (0..count)
            .filter(|&i| !bad[i] && tagged::schemas(plan, Value(i as u32)).is_some())
            .map(|i| plan.values()[i].schema())
            .collect::<std::collections::BTreeSet<_>>();
        let mut scalar_fields = 0;
        let mut managed_fields = 0;
        let mut field_layout = Vec::new();
        let nested = (0..count)
            .filter(|&i| !bad[i] && composable[i])
            .map(|i| plan.values()[i].schema())
            .collect::<std::collections::BTreeSet<_>>();
        fn layout(
            schemas: &[SchemaId],
            compose: bool,
            nested: &std::collections::BTreeSet<SchemaId>,
            tagged_schemas: &std::collections::BTreeSet<SchemaId>,
            by_schema: &std::collections::BTreeMap<SchemaId, Vec<SchemaId>>,
            kinds: &std::collections::BTreeMap<SchemaId, Option<super::NativeScalarKind>>,
            field_layout: &mut Vec<NativeBufferFrameField>,
            scalar_fields: &mut usize,
            managed_fields: &mut usize,
        ) -> (usize, usize) {
            let start = field_layout.len();
            field_layout.extend(schemas.iter().map(|schema| NativeBufferFrameField {
                schema: *schema,
                lane: NativeBufferFrameLane::Managed { at: usize::MAX },
            }));
            for (index, schema) in schemas.iter().enumerate() {
                let lane = if let Some(kind) = kinds[schema] {
                    let at = *scalar_fields;
                    *scalar_fields += 1;
                    NativeBufferFrameLane::Scalar { at, kind }
                } else if compose && nested.contains(schema) {
                    let (at, count) = layout(
                        &by_schema[schema],
                        true,
                        nested,
                        tagged_schemas,
                        by_schema,
                        kinds,
                        field_layout,
                        scalar_fields,
                        managed_fields,
                    );
                    if tagged_schemas.contains(schema) {
                        let tag = *scalar_fields;
                        *scalar_fields += 1;
                        NativeBufferFrameLane::Tagged { tag, at, count }
                    } else {
                        NativeBufferFrameLane::Composite { at, count }
                    }
                } else {
                    let at = *managed_fields;
                    *managed_fields += 1;
                    NativeBufferFrameLane::Managed { at }
                };
                field_layout[start + index].lane = lane;
            }
            (start, schemas.len())
        }
        let slots = (0..count)
            .map(|i| {
                if bad[i] {
                    return None;
                }
                let root = [plan.values()[i].schema()];
                Some(layout(
                    if tagged_schemas.contains(&root[0]) {
                        &root
                    } else {
                        schemas[i].as_ref()?
                    },
                    composable[i],
                    &nested,
                    &tagged_schemas,
                    &by_schema,
                    &kinds,
                    &mut field_layout,
                    &mut scalar_fields,
                    &mut managed_fields,
                ))
            })
            .collect::<Box<[_]>>();
        let elements = field_layout.len();
        let selected = |value: Value| slots[value.get() as usize].is_some();
        let actions = plan
            .blocks()
            .iter()
            .enumerate()
            .map(|(site, block)| {
                let action = block.action();
                let (operation, reads, output) =
                    if let Some((output, _)) = pack(plan, action).filter(|(v, _)| selected(*v)) {
                        let Action::LibraryCall { operands, .. } = action else {
                            unreachable!()
                        };
                        (
                            NativeBufferFrameOperation::Pack { output },
                            operands.to_vec(),
                            output,
                        )
                    } else if let Some((output, payload, ordinal)) =
                        tagged::pack(plan, action).filter(|(v, _, _)| selected(*v))
                    {
                        (
                            NativeBufferFrameOperation::EnumPack {
                                output,
                                payload,
                                ordinal,
                            },
                            vec![payload],
                            output,
                        )
                    } else if let Some((source, output)) =
                        tagged::observation(plan, action).filter(|(v, _)| selected(*v))
                    {
                        let Action::Structural {
                            path, observation, ..
                        } = action
                        else {
                            unreachable!()
                        };
                        (
                            NativeBufferFrameOperation::Observe {
                                source,
                                path: path.clone(),
                                observation: *observation,
                                output,
                            },
                            vec![source],
                            output,
                        )
                    } else if let Some((source, output)) =
                        movement(plan, action).filter(|(_, v)| selected(*v))
                    {
                        (
                            NativeBufferFrameOperation::Copy { source, output },
                            vec![source],
                            output,
                        )
                    } else if let Some((source, ordinal, output)) =
                        projection(plan, action).filter(|(v, _, _)| selected(*v))
                    {
                        (
                            NativeBufferFrameOperation::Project {
                                source,
                                ordinal,
                                output,
                            },
                            vec![source],
                            output,
                        )
                    } else {
                        return None;
                    };
                let retire = reads
                    .into_iter()
                    .filter(|v| {
                        *v != output
                            && plan.values()[v.get() as usize].scalar_kind().is_none()
                            && last_use(self, *v, site as u32)
                    })
                    .collect();
                Some(NativeBufferFrameAction { operation, retire })
            })
            .collect();
        NativeBufferFrames {
            slots,
            actions,
            elements,
            fields: field_layout.into(),
            scalar_fields,
            managed_fields,
        }
    }
}

#[cfg(all(test, feature = "semantic-compiler", feature = "record", feature = "tuple"))]
#[path = "buffer_frames_tests.rs"]
mod tests;
