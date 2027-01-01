//! Typed compiler coordinates, not managed Value slots or runtime authority.
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::compiler::backend;
use crate::native_artifact::program::prepare::PreparedNativeProgram;
use mech_core::{CardinalitySpec, DimensionExpr, FloatWidth, IntegerWidth, Schema, SchemaBody};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeControlLoop, NativeIterationAction as Action,
    NativeProgramArtifactPlan,
};
use std::sync::Arc;

/// Parameter ordinals are local to a single schema. Even a singleton
/// parameter remains a parameter when matching or packing an operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Axis {
    Fixed(u64),
    Parameter {
        ordinal: u32,
        minimum: u64,
        maximum: Option<u64>,
    },
}
impl Axis {
    pub(super) fn decode(schema: &Schema, axis: &DimensionExpr) -> Option<Self> {
        match axis {
            DimensionExpr::Constant(value) => Some(Self::Fixed(*value)),
            DimensionExpr::Parameter(id) => {
                let parameter = schema.dimension_parameters().get(id.get() as usize)?;
                let DimensionExpr::Constant(minimum) = parameter.lower_bound() else {
                    return None;
                };
                let maximum = match parameter.upper_bound() {
                    Some(DimensionExpr::Constant(value)) => Some(*value),
                    Some(_) => return None,
                    None => None,
                };
                Some(Self::Parameter {
                    ordinal: id.get(),
                    minimum: *minimum,
                    maximum,
                })
            }
            _ => None,
        }
    }

    pub(super) fn same_parameter(self, other: Self) -> bool {
        matches!((self, other),
            (Self::Parameter { ordinal: a, .. }, Self::Parameter { ordinal: b, .. }) if a == b)
    }

    fn exact(self) -> Option<u64> {
        match self {
            Self::Fixed(n) => Some(n),
            Self::Parameter {
                minimum,
                maximum: Some(hi),
                ..
            } if minimum == hi => Some(hi),
            _ => None,
        }
    }
}

/// Exact source dimensions, including parameters with singleton bounds.
/// Users still have to admit the corresponding runtime storage.
pub(super) fn fixed_input_shape(plan: &NativeProgramArtifactPlan, id: u32) -> Option<[u64; 2]> {
    let schema = plan.values().get(id as usize)?.definition();
    let SchemaBody::Matrix { dimensions, .. } = schema.body() else {
        return None;
    };
    let [rows, columns] = dimensions.as_ref() else {
        return None;
    };
    Some([
        Axis::decode(schema, rows)?.exact()?,
        Axis::decode(schema, columns)?.exact()?,
    ])
}

// pointer, initialized length, capacity, rows, columns, concrete owner
pub(in crate::native_artifact) const ARRAY_WORDS: usize = 6;
pub(in crate::native_artifact) const ARRAY_OWNER: usize = 5;
pub(super) const ARRAY_ROWS: usize = 3;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum LayoutKind {
    /// Immutable UTF8 bytes borrowed for the complete native invocation.
    /// Constants borrow their Object data; input spans borrow admitted input
    /// storage. Neither a managed String nor an owner token enters this ABI.
    Utf8,
    Scalar {
        bytes: u8,
        signed: bool,
        float: bool,
    },
    Product(Vec<Field>),
    Tagged(Vec<Variant>),
    Array {
        element: Arc<Type>,
    },
    /// Sorted canonical entries and an optional native ordinal hash index.
    /// Map lanes are entries/count/capacity/index/mask/owner. Immutable Object
    /// constants have no index; keys borrow invocation UTF8 storage.
    SortedMap {
        entry: Arc<Type>,
    },
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Field {
    pub name: Option<String>,
    pub offset: usize,
    pub packed_offset: Option<usize>,
    pub ty: Arc<Type>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Variant {
    pub name: String,
    pub offset: usize,
    pub ty: Option<Arc<Type>>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Type {
    pub kind: LayoutKind,
    pub words: usize,
    // Array leaves are concrete owner references, never canonical identities.
    // Tagged payloads may share lanes of the same owner kind. Owners outside
    // the active payload are zero.
    pub owners: Vec<usize>,
    pub packed_bytes: Option<usize>,
    pub packed_align: usize,
}
fn align(n: usize, a: usize) -> Result<usize, NativeCompileError> {
    n.checked_add(a - 1)
        .map(|n| n & !(a - 1))
        .ok_or_else(|| backend("compact element layout overflow"))
}
fn integer(width: IntegerWidth, signed: bool) -> Result<Type, NativeCompileError> {
    let bytes = match width {
        IntegerWidth::W8 => 1,
        IntegerWidth::W16 => 2,
        IntegerWidth::W32 => 4,
        IntegerWidth::W64 => 8,
        IntegerWidth::W128 => {
            return Err(backend(
                "compact native computation does not support 128-bit integers",
            ));
        }
    };
    Ok(Type {
        kind: LayoutKind::Scalar {
            bytes,
            signed,
            float: false,
        },
        words: 1,
        owners: vec![],
        packed_bytes: Some(bytes.into()),
        packed_align: bytes.into(),
    })
}
impl Type {
    /// Walk only inline fields. Array elements live in a separate allocation.
    pub(super) fn visit_inline(&self, base: usize, visit: &mut impl FnMut(usize, &LayoutKind)) {
        match &self.kind {
            LayoutKind::Product(fields) => {
                for f in fields {
                    f.ty.visit_inline(base + f.offset, visit);
                }
            }
            LayoutKind::Tagged(variants) => {
                for v in variants {
                    if let Some(payload) = &v.ty {
                        payload.visit_inline(base + v.offset, visit);
                    }
                }
            }
            leaf => visit(base, leaf),
        }
    }

    pub fn derive(body: &SchemaBody) -> Result<Arc<Self>, NativeCompileError> {
        let result = match body {
            SchemaBody::String => Self {
                kind: LayoutKind::Utf8,
                words: 2,
                owners: vec![],
                packed_bytes: Some(16),
                packed_align: 8,
            },
            SchemaBody::Bool => integer(IntegerWidth::W8, false)?,
            SchemaBody::UnsignedInteger(width) => integer(*width, false)?,
            SchemaBody::SignedInteger(width) => integer(*width, true)?,
            SchemaBody::IntegerInterval(interval) => return Self::derive(&interval.base_body()),
            SchemaBody::Id | SchemaBody::Index => integer(IntegerWidth::W64, false)?,
            SchemaBody::FloatingPoint(FloatWidth::W64) => Self {
                kind: LayoutKind::Scalar {
                    bytes: 8,
                    signed: false,
                    float: true,
                },
                words: 1,
                owners: vec![],
                packed_bytes: Some(8),
                packed_align: 8,
            },
            SchemaBody::Tuple(items) => return Self::product(items.iter().map(|b| (None, b))),
            SchemaBody::Record(fields) => {
                return Self::product(fields.iter().map(|f| (Some(f.name.clone()), &f.schema)));
            }
            SchemaBody::Enum { variants, .. } => {
                let mut words = 1usize;
                let mut owners = vec![];
                let mut result = Vec::with_capacity(variants.len());
                for variant in variants.iter() {
                    let ty = variant.payload.as_ref().map(Self::derive).transpose()?;
                    let offset = words;
                    if let Some(ty) = &ty {
                        owners.extend(ty.owners.iter().map(|n| offset + n));
                        words = words
                            .checked_add(ty.words)
                            .ok_or_else(|| backend("compact tagged layout overflow"))?;
                    }
                    result.push(Variant {
                        name: variant.name.clone(),
                        offset,
                        ty,
                    });
                }
                Self {
                    kind: LayoutKind::Tagged(result),
                    words,
                    owners,
                    packed_bytes: None,
                    packed_align: 8,
                }
            }
            SchemaBody::Map { key, value, .. } => {
                if key.as_ref() != &SchemaBody::String {
                    return Err(backend("compact native Map requires String keys"));
                }
                let entry = Self::product(
                    [key.as_ref(), value.as_ref()]
                        .into_iter()
                        .map(|b| (None, b)),
                )?;
                if !entry.owners.is_empty() || entry.packed_bytes.is_none() {
                    return Err(backend(
                        "compact native Map requires fixed borrowed/scalar values",
                    ));
                }
                Self {
                    kind: LayoutKind::SortedMap { entry },
                    words: ARRAY_WORDS,
                    owners: vec![ARRAY_OWNER],
                    packed_bytes: None,
                    packed_align: 8,
                }
            }
            SchemaBody::Matrix {
                element,
                dimensions,
            } => {
                if dimensions.len() != 2 {
                    return Err(backend("compact typed views require two matrix dimensions"));
                }
                let element = Self::derive(element)?;
                if !element.owners.is_empty() || element.packed_bytes.is_none() {
                    return Err(backend(
                        "compact matrix element requires a fixed scalar/product layout",
                    ));
                }
                Self {
                    kind: LayoutKind::Array { element },
                    words: ARRAY_WORDS,
                    owners: vec![ARRAY_OWNER],
                    packed_bytes: None,
                    packed_align: 8,
                }
            }
            other => {
                return Err(backend(format!(
                    "compact native computation has unsupported schema: {other:?}"
                )));
            }
        };
        Ok(Arc::new(result))
    }
    fn product<'a>(
        fields: impl Iterator<Item = (Option<String>, &'a SchemaBody)>,
    ) -> Result<Arc<Self>, NativeCompileError> {
        let mut result = vec![];
        let mut owners = vec![];
        let mut words = 0usize;
        let mut packed = Some(0usize);
        let mut alignment = 1;
        for (name, body) in fields {
            let ty = Self::derive(body)?;
            let offset = words;
            words = words
                .checked_add(ty.words)
                .ok_or_else(|| backend("compact product word count overflow"))?;
            owners.extend(ty.owners.iter().map(|n| offset + n));
            alignment = alignment.max(ty.packed_align);
            let packed_offset = packed.map(|n| align(n, ty.packed_align)).transpose()?;
            packed = packed_offset
                .zip(ty.packed_bytes)
                .map(|(a, b)| {
                    a.checked_add(b)
                        .ok_or_else(|| backend("compact product byte size overflow"))
                })
                .transpose()?;
            result.push(Field {
                name,
                offset,
                packed_offset,
                ty,
            });
        }
        let packed_bytes = packed.map(|n| align(n, alignment)).transpose()?;
        Ok(Arc::new(Self {
            kind: LayoutKind::Product(result),
            words,
            owners,
            packed_bytes,
            packed_align: alignment,
        }))
    }
    /// Mutually exclusive payloads can occupy the same prefix. Every occupied
    /// lane must agree with the largest payload about whether it holds an
    /// owner, since retirement operates on physical owner lanes.
    fn shared_tagged_payload(&self) -> Option<Self> {
        let LayoutKind::Tagged(variants) = &self.kind else {
            return None;
        };
        let longest = variants
            .iter()
            .filter_map(|variant| variant.ty.as_ref())
            .max_by_key(|payload| payload.words)?;
        let words = 1 + longest.words;
        if words == self.words
            || longest.owners.is_empty()
            || variants
                .iter()
                .filter_map(|variant| variant.ty.as_ref())
                .any(|payload| {
                    !longest
                        .owners
                        .iter()
                        .copied()
                        .take_while(|&lane| lane < payload.words)
                        .eq(payload.owners.iter().copied())
                })
        {
            return None;
        }
        let mut variants = variants.clone();
        for variant in &mut variants {
            variant.offset = 1;
        }
        Some(Self {
            kind: LayoutKind::Tagged(variants),
            words,
            owners: longest.owners.iter().map(|lane| lane + 1).collect(),
            packed_bytes: self.packed_bytes,
            packed_align: self.packed_align,
        })
    }

    fn contains_layout(&self, target: &Self) -> bool {
        self == target
            || match &self.kind {
                LayoutKind::Product(fields) => {
                    fields.iter().any(|field| field.ty.contains_layout(target))
                }
                LayoutKind::Tagged(variants) => variants
                    .iter()
                    .filter_map(|variant| variant.ty.as_ref())
                    .any(|payload| payload.contains_layout(target)),
                LayoutKind::Array { element } | LayoutKind::SortedMap { entry: element } => {
                    element.contains_layout(target)
                }
                _ => false,
            }
    }

    pub(in crate::native_artifact) fn leaves(self: &Arc<Self>) -> Vec<(usize, Arc<Type>)> {
        fn visit(ty: &Arc<Type>, base: usize, out: &mut Vec<(usize, Arc<Type>)>) {
            match &ty.kind {
                LayoutKind::Product(fields) => {
                    for field in fields {
                        visit(&field.ty, base + field.offset, out);
                    }
                }
                _ => out.push((base, Arc::clone(ty))),
            }
        }
        let mut out = Vec::new();
        visit(self, 0, &mut out);
        out
    }
    pub(in crate::native_artifact) fn at_path(
        &self,
        path: &[usize],
    ) -> Result<(usize, &Type), NativeCompileError> {
        let mut ty = self;
        let mut offset = 0;
        for &ordinal in path {
            let field = ty
                .fields()?
                .get(ordinal)
                .ok_or_else(|| backend("native scalar path outside typed fields"))?;
            offset += field.offset;
            ty = &field.ty;
        }
        Ok((offset, ty))
    }
    pub fn fields(&self) -> Result<&[Field], NativeCompileError> {
        match &self.kind {
            LayoutKind::Product(fields) => Ok(fields),
            _ => Err(backend("compact operation requires product fields")),
        }
    }
    pub fn element(&self) -> Result<&Arc<Type>, NativeCompileError> {
        match &self.kind {
            LayoutKind::Array { element } => Ok(element),
            _ => Err(backend("compact operation requires an array view")),
        }
    }
    pub fn map_entry(&self) -> Result<&Arc<Type>, NativeCompileError> {
        match &self.kind {
            LayoutKind::SortedMap { entry } => Ok(entry),
            _ => Err(backend("compact operation requires a native Map")),
        }
    }
    pub fn summary(&self) -> serde_json::Value {
        let kind = match &self.kind {
            LayoutKind::Utf8 => {
                serde_json::json!({"utf8":"immutable invocation borrow","lanes":["pointer","byte_length"]})
            }
            LayoutKind::Scalar {
                bytes,
                signed,
                float,
            } => serde_json::json!({"scalar_bytes":bytes,"signed":signed,"float":float}),
            LayoutKind::Product(fields) => {
                serde_json::json!({"product":fields.iter().map(|f|serde_json::json!({"name":f.name,"offset":f.offset,"packed_offset":f.packed_offset,"type":f.ty.summary()})).collect::<Vec<_>>()})
            }
            LayoutKind::Tagged(variants) => {
                serde_json::json!({"tagged":variants.iter().map(|v|serde_json::json!({"name":v.name,"offset":v.offset,"payload":v.ty.as_ref().map(|t|t.summary())})).collect::<Vec<_>>()})
            }
            LayoutKind::Array { element } => serde_json::json!({"array_element":element.summary()}),
            LayoutKind::SortedMap { entry } => {
                serde_json::json!({"sorted_map_entry":entry.summary(),"lanes":["entries","count","entry_capacity","index","index_mask","owner"]})
            }
        };
        serde_json::json!({"kind":kind,"words":self.words,"owners":self.owners,"packed_bytes":self.packed_bytes,"packed_align":self.packed_align})
    }
}

pub(in crate::native_artifact) struct Layout {
    pub types: Vec<Arc<Type>>,
    pub base: Vec<usize>,
    pub words: usize,
}
impl Layout {
    pub fn derive(plan: &NativeProgramArtifactPlan) -> Result<Self, NativeCompileError> {
        Self::derive_scoped(plan, |_| true)
    }
    pub(super) fn derive_for_entry(
        prepared: &PreparedNativeProgram,
    ) -> Result<Self, NativeCompileError> {
        let plan = prepared.plan();
        let mut layout = Self::derive(plan)?;
        let ports = plan
            .inputs()
            .iter()
            .map(|port| port.value())
            .chain(plan.outputs().iter().map(|port| port.value()));
        let mut protected = ports
            .map(|value| layout.ty(value.get()))
            .collect::<Vec<_>>();
        // The ordinary state uses the compact representation throughout. A
        // prepared numeric phase can share the carrier with another emitter.
        protected.extend(
            prepared
                .metadata()
                .closed_tails
                .regions
                .iter()
                .filter(|region| region.numeric.is_some())
                .map(|region| layout.ty(region.tail.carrier().get())),
        );
        let mut candidates = Vec::new();
        for control in plan.iterations() {
            let NativeControlLoop::Tail(tail) = control else {
                continue;
            };
            let original = layout.ty(tail.carrier().get());
            if candidates.iter().any(|(ty, _)| ty == original) {
                continue;
            }
            let Some(packed) = original.shared_tagged_payload() else {
                continue;
            };
            // Embedded values and public ports retain their established
            // layouts, including projections across aggregate boundaries.
            if protected.iter().any(|&ty| ty == original)
                || layout
                    .types
                    .iter()
                    .any(|ty| ty != original && ty.contains_layout(original))
            {
                continue;
            }
            candidates.push((Arc::clone(original), Arc::new(packed)));
        }
        if candidates.is_empty() {
            return Ok(layout);
        }
        for ty in &mut layout.types {
            if let Some((_, packed)) = candidates.iter().find(|(original, _)| original == ty) {
                *ty = Arc::clone(packed);
            }
        }
        // This only shrinks previously checked coordinates.
        let mut at = layout.types.len();
        for (base, ty) in layout.base.iter_mut().zip(&layout.types) {
            if !matches!(ty.kind, LayoutKind::Scalar { .. }) {
                *base = at;
                at += ty.words;
            }
        }
        layout.words = at;
        Ok(layout)
    }

    /// Only the source-closed unit's values require a native layout. Unrelated
    /// schemas cannot prevent a numeric unit from compiling inside a program.
    pub fn derive_scoped(
        plan: &NativeProgramArtifactPlan,
        selected: impl Fn(u32) -> bool,
    ) -> Result<Self, NativeCompileError> {
        let mut schemas: Vec<(&SchemaBody, Arc<Type>)> = vec![];
        let inline = inline_tables(plan, &selected)?;
        let mut types = Vec::with_capacity(plan.values().len());
        let mut base = vec![];
        let mut words = plan.values().len();
        for (value, ty) in plan.values().iter().enumerate() {
            if !selected(value as u32) {
                types.push(Type::derive(&SchemaBody::UnsignedInteger(
                    IntegerWidth::W64,
                ))?);
                base.push(usize::MAX);
                continue;
            }
            let body = ty.definition().body();
            let layout = if let Some(ty) = inline.get(&(value as u32)) {
                Arc::clone(ty)
            } else if let Some((_, layout)) = schemas.iter().find(|(s, _)| *s == body) {
                Arc::clone(layout)
            } else {
                let layout = Type::derive(body)?;
                schemas.push((body, Arc::clone(&layout)));
                layout
            };
            if matches!(layout.kind, LayoutKind::Scalar { .. }) {
                base.push(value)
            } else {
                base.push(words);
                words = words
                    .checked_add(layout.words)
                    .ok_or_else(|| backend("compact native coordinates overflow"))?
            }
            types.push(layout);
        }
        // Backend offsets remain representable; this is a real representation
        // bound, not an arbitrary generated-program allowance.
        crate::native_artifact::compiler::offset(words)?;
        Ok(Self { types, base, words })
    }
    /// F64 SSA lanes of this exact scoped layout. Array/map pointees are not
    /// local words; their pointers, extents and owner lanes remain integral.
    pub(in crate::native_artifact) fn f64_slots(&self) -> std::collections::BTreeSet<usize> {
        let mut out = std::collections::BTreeSet::new();
        for (&base, ty) in self.base.iter().zip(&self.types) {
            if base != usize::MAX {
                ty.visit_inline(base, &mut |slot, kind| {
                    if matches!(kind, LayoutKind::Scalar { bytes: 8, float: true, .. }) {
                        out.insert(slot);
                    }
                });
            }
        }
        out
    }
    pub fn ty(&self, value: u32) -> &Arc<Type> {
        &self.types[value as usize]
    }
    /// Resolve the current canonical array provenance into this native layout.
    /// Captures keep their own typed value coordinates; they are never treated
    /// as carrier fields or reconstructed from managed physical home numbers.
    pub fn array_field(
        &self,
        array: &crate::native_artifact::program::prepare::readonly_numeric::Array,
        carrier: u32,
    ) -> Result<(usize, Arc<Type>), NativeCompileError> {
        let (value, field) = match array.storage {
            crate::native_artifact::program::prepare::readonly_numeric::ArrayStorage::Carrier { field, .. } => (carrier, Some(field)),
            crate::native_artifact::program::prepare::readonly_numeric::ArrayStorage::TaggedCarrier { .. } => return Err(backend("tagged root requires its current native enum bank")),
            crate::native_artifact::program::prepare::readonly_numeric::ArrayStorage::PhaseLocal { .. } => return Err(backend("local map result requires its admitted phase bank")),
            crate::native_artifact::program::prepare::readonly_numeric::ArrayStorage::Capture { value } => (value, None),
            crate::native_artifact::program::prepare::readonly_numeric::ArrayStorage::FrameCapture { value, field, .. } => (value, Some(field)),
        };
        let ty = self.ty(value);
        if let Some(field) = field {
            let leaves = ty.leaves();
            let (offset, ty) = leaves
                .get(field)
                .ok_or_else(|| backend("native array provenance leaves typed fields"))?;
            Ok((self.slot(value) + offset, Arc::clone(ty)))
        } else {
            Ok((self.slot(value), Arc::clone(ty)))
        }
    }
    pub fn slot(&self, value: u32) -> usize {
        self.base[value as usize]
    }
}
impl crate::native_artifact::codegen::common::aggregates::AggregateLayout for Layout {
    fn slot(
        &self,
        value: mech_engine::native_artifact::NativeMatchValue,
    ) -> Option<(usize, usize)> {
        self.base
            .get(value.get() as usize)
            .copied()
            .zip(self.types.get(value.get() as usize).map(|t| t.words))
    }
}

/// A fixed table assembled from scalar cells already has one SSA lane per
/// cell in column order. Keep column projections in that same layout. This
/// is a property of these edges, never of all matrices of the same shape.
fn inline_tables(
    plan: &NativeProgramArtifactPlan,
    selected: &impl Fn(u32) -> bool,
) -> Result<std::collections::BTreeMap<u32, Arc<Type>>, NativeCompileError> {
    let mut layouts = std::collections::BTreeMap::new();
    for block in plan.blocks() {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            continue;
        };
        if !selected(output.get()) || !matches!(template.primitive(), Primitive::CompositePack(_)) {
            continue;
        }
        let SchemaBody::Table {
            columns,
            rows: CardinalitySpec::Exact(DimensionExpr::Constant(n)),
        } = template.output().body()
        else {
            continue;
        };
        let count = usize::try_from(*n).map_err(|_| backend("compact table extent overflow"))?;
        // Validate against the physical operands before expanding a decoded extent.
        if columns.is_empty()
            || count == 0
            || template.inputs().len() != operands.len()
            || columns.len().checked_mul(count) != Some(operands.len())
            || template
                .inputs()
                .iter()
                .enumerate()
                .any(|(i, input)| input.body() != &columns[i / count].schema)
        {
            return Err(backend("compact table requires a fixed pack of cells"));
        }
        let bodies: Vec<_> = columns
            .iter()
            .map(|c| SchemaBody::Tuple(vec![c.schema.clone(); count].into()))
            .collect();
        let table = Type::product(
            columns
                .iter()
                .zip(&bodies)
                .map(|(c, body)| (Some(c.name.clone()), body)),
        )?;
        layouts.insert(output.get(), table);
    }
    if layouts.is_empty() {
        return Ok(layouts);
    }
    for block in plan.blocks() {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            continue;
        };
        if !selected(output.get()) || template.primitive() != Primitive::RecordFieldAccess {
            continue;
        }
        let [source, key] = operands.as_ref() else {
            continue;
        };
        let SchemaBody::Table {
            columns,
            rows: CardinalitySpec::Exact(rows),
        } = template.inputs()[0].body()
        else {
            continue;
        };
        let table = layouts
            .get(&source.get())
            .ok_or_else(|| backend("compact table projection requires a fixed pack"))?;
        let field = super::recipes::selected_field(plan, *key, table)?;
        let SchemaBody::Matrix {
            element,
            dimensions,
        } = template.output().body()
        else {
            return Err(backend("compact table column requires a matrix"));
        };
        if !columns
            .iter()
            .any(|c| Some(&c.name) == field.name.as_ref() && c.schema == **element)
            || dimensions.as_ref() != [rows.clone(), DimensionExpr::Constant(1)]
        {
            return Err(backend(
                "compact column has incompatible extent or element type",
            ));
        }
        layouts.insert(output.get(), Arc::clone(&field.ty));
    }
    Ok(layouts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_axes_keep_equal_bounds_distinct_and_unbounded_parameters_open() {
        use mech_core::{DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
            DimensionParameterOrigin, SchemaDraft};
        use DimensionExpr::{Constant, Parameter};
        let id = DimensionParameterId::new;
        let matrix = |bounded: bool| SchemaDraft {
            dimension_parameters: [0, 1].map(|index| DimensionParameterDeclaration {
                id: id(index),
                origin: DimensionParameterOrigin::Explicit,
                lifetime: DimensionLifetime::Turn,
                lower_bound: Constant(4),
                upper_bound: bounded.then_some(Constant(4)),
            }).into(),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::FloatingPoint(FloatWidth::W64)),
                dimensions: Box::new([Parameter(id(0)), Parameter(id(1))]),
            },
        }.finalize().unwrap();
        let schema = matrix(true);
        let [a, b] = [0, 1].map(|index| Axis::decode(&schema, &Parameter(id(index))).unwrap());
        let open = Axis::decode(&matrix(false), &Parameter(id(1))).unwrap();
        assert_eq!([a.exact(), b.exact(), open.exact()], [Some(4), Some(4), None]);
        assert_ne!(a, b);
        assert_ne!(a, Axis::Fixed(4));
        assert!(a.same_parameter(a));
        assert!(!a.same_parameter(b));
        assert!(!Axis::Fixed(4).same_parameter(Axis::Fixed(4)));
        assert!(matches!(open, Axis::Parameter { ordinal: 1, maximum: None, .. }));
        assert!(Axis::decode(&schema, &Parameter(id(2))).is_none());
        assert!(Axis::decode(&schema, &DimensionExpr::Add(
            vec![Parameter(id(0)), Constant(1)].into())).is_none());
    }

    fn tagged(payloads: &[Arc<Type>]) -> Type {
        let mut words = 1;
        let mut owners = Vec::new();
        let variants = payloads
            .iter()
            .enumerate()
            .map(|(ordinal, payload)| {
                let offset = words;
                owners.extend(payload.owners.iter().map(|lane| offset + lane));
                words += payload.words;
                Variant {
                    name: format!("State{ordinal}"),
                    offset,
                    ty: Some(Arc::clone(payload)),
                }
            })
            .collect();
        Type {
            kind: LayoutKind::Tagged(variants),
            words,
            owners,
            packed_bytes: None,
            packed_align: 8,
        }
    }

    #[test]
    fn shared_payload_preserves_the_owner_mask_for_every_variant() {
        let scalar = |width| SchemaBody::UnsignedInteger(width);
        let matrix = SchemaBody::Matrix {
            element: Box::new(scalar(IntegerWidth::W16)),
            dimensions: vec![
                mech_core::DimensionExpr::Constant(7),
                mech_core::DimensionExpr::Constant(11),
            ]
            .into_boxed_slice(),
        };
        let mut fields = vec![matrix.clone(), matrix];
        let short = Type::derive(&SchemaBody::Tuple(fields[..1].into())).unwrap();
        let long = Type::derive(&SchemaBody::Tuple(fields.clone().into())).unwrap();
        let shared = tagged(&[Arc::clone(&short), Arc::clone(&long)])
            .shared_tagged_payload()
            .unwrap();
        assert_eq!(shared.words, 1 + 2 * ARRAY_WORDS);
        assert_eq!(
            shared.owners,
            [1 + ARRAY_OWNER, 1 + ARRAY_WORDS + ARRAY_OWNER]
        );
        let LayoutKind::Tagged(variants) = shared.kind else {
            panic!("expected tagged layout");
        };
        assert!(variants.iter().all(|variant| variant.offset == 1));

        // A scalar in the narrower variant must never be retired as an owner.
        fields[0] = scalar(IntegerWidth::W64);
        let conflict = Type::derive(&SchemaBody::Tuple(fields.into())).unwrap();
        assert!(tagged(&[long, conflict]).shared_tagged_payload().is_none());
    }
}
