//! Borrowed sequence reads and exact typed scalar collection storage.
use super::{Error, invalid};
use mech_core::{
    Value, ValueData,
    snapshot::{F32Bits, F64Bits, SequenceView, UnsignedMatrixBuffer},
};
use mech_engine::native_artifact::NativeScalarKind;

// Collected scalars stay in their exact storage width, without an intermediate
// draft array or per-element repacking. Canonical unsigned storage retains the
// vector's spare capacity for U8 through U64. Bool, I64, F32, F64, and U128 use boxed slices;
// their possible shrinking copy is admitted before finalization.
pub(super) enum CollectedValues {
    U8(Vec<u8>),
    U16(Vec<u16>),
    U32(Vec<u32>),
    U64(Vec<u64>),
    U128(Vec<u128>),
    Bool(Vec<bool>),
    I64(Vec<i64>),
    F32(Vec<F32Bits>),
    F64(Vec<F64Bits>),
    // Complete, preadmitted UTF-8 projection; the ordinary finish publishes it.
    ProjectedStrings(Box<[Box<str>]>),
    Draft(Vec<mech_core::ValueDataDraft>),
}
impl Default for CollectedValues {
    fn default() -> Self {
        Self::Draft(Vec::new())
    }
}
impl CollectedValues {
    pub(super) fn unsigned_pointer(&mut self) -> Result<u64, Error> {
        Ok(match self {
            Self::U8(v) => v.as_mut_ptr() as u64,
            Self::U16(v) => v.as_mut_ptr() as u64,
            Self::U32(v) => v.as_mut_ptr() as u64,
            Self::U64(v) => v.as_mut_ptr() as u64,
            Self::U128(_)
            | Self::Bool(_)
            | Self::I64(_)
            | Self::F32(_)
            | Self::F64(_)
            | Self::ProjectedStrings(_)
            | Self::Draft(_) => {
                return Err(invalid("word kernel requires unsigned storage"));
            }
        })
    }
    /// # Safety
    /// The same-build checked kernel initialized exactly this prefix through
    /// the unique admitted sink loan. No initialized length was exposed before
    /// it returned successfully; every unsigned bit pattern is a valid value.
    pub(super) unsafe fn initialize_unsigned(&mut self, count: usize) -> Result<(), Error> {
        unsafe fn finish<T>(values: &mut Vec<T>, count: usize) -> Result<(), Error> {
            if !values.is_empty() || count > values.capacity() {
                return Err(invalid("word kernel initialized extent exceeds its loan"));
            }
            // SAFETY: inherited from the typed successful kernel's exact
            // prefix contract; the capacity bound was checked above.
            unsafe {
                values.set_len(count);
            }
            Ok(())
        }
        // SAFETY: each selected unsigned lane has the caller's same initialized
        // prefix. This never treats draft/managed values as native words.
        unsafe {
            match self {
                Self::U8(v) => finish(v, count),
                Self::U16(v) => finish(v, count),
                Self::U32(v) => finish(v, count),
                Self::U64(v) => finish(v, count),
                Self::U128(_)
                | Self::Bool(_)
                | Self::I64(_)
                | Self::F32(_)
                | Self::F64(_)
                | Self::ProjectedStrings(_)
                | Self::Draft(_) => Err(invalid("word kernel has no unsigned sink")),
            }
        }
    }
    pub(super) fn new(body: &mech_core::SchemaBody) -> Self {
        use mech_core::{FloatWidth, IntegerWidth as W, SchemaBody as B};
        match body {
            B::Set { element, .. } if element.as_ref() == &B::UnsignedInteger(W::W64) => {
                Self::U64(Vec::new())
            }
            B::Matrix { element, .. } => match element.as_ref() {
                B::UnsignedInteger(W::W8) => Self::U8(Vec::new()),
                B::UnsignedInteger(W::W16) => Self::U16(Vec::new()),
                B::UnsignedInteger(W::W32) => Self::U32(Vec::new()),
                B::UnsignedInteger(W::W64) => Self::U64(Vec::new()),
                B::UnsignedInteger(W::W128) => Self::U128(Vec::new()),
                B::Bool => Self::Bool(Vec::new()),
                B::SignedInteger(W::W64) => Self::I64(Vec::new()),
                B::FloatingPoint(FloatWidth::W32) => Self::F32(Vec::new()),
                B::FloatingPoint(FloatWidth::W64) => Self::F64(Vec::new()),
                _ => Self::default(),
            },
            _ => Self::default(),
        }
    }
    pub(super) fn packed_width(&self) -> Option<u64> {
        match self {
            Self::Bool(_) | Self::U8(_) => Some(1),
            Self::U16(_) => Some(2),
            Self::U32(_) | Self::F32(_) => Some(4),
            Self::U64(_) | Self::I64(_) | Self::F64(_) => Some(8),
            Self::U128(_) => Some(16),
            Self::ProjectedStrings(_) | Self::Draft(_) => None,
        }
    }
    pub(super) fn len(&self) -> usize {
        match self {
            Self::U8(v) => v.len(),
            Self::U16(v) => v.len(),
            Self::U32(v) => v.len(),
            Self::U64(v) => v.len(),
            Self::U128(v) => v.len(),
            Self::Bool(v) => v.len(),
            Self::I64(v) => v.len(),
            Self::F32(v) => v.len(),
            Self::F64(v) => v.len(),
            Self::ProjectedStrings(v) => v.len(),
            Self::Draft(v) => v.len(),
        }
    }
    pub(super) fn capacity(&self) -> usize {
        match self {
            Self::U8(v) => v.capacity(),
            Self::U16(v) => v.capacity(),
            Self::U32(v) => v.capacity(),
            Self::U64(v) => v.capacity(),
            Self::U128(v) => v.capacity(),
            Self::Bool(v) => v.capacity(),
            Self::I64(v) => v.capacity(),
            Self::F32(v) => v.capacity(),
            Self::F64(v) => v.capacity(),
            Self::ProjectedStrings(v) => v.len(),
            Self::Draft(v) => v.capacity(),
        }
    }
    pub(super) fn element_bytes(&self) -> u64 {
        match self {
            Self::ProjectedStrings(_) => core::mem::size_of::<Box<str>>() as u64,
            _ => self
                .packed_width()
                .unwrap_or(core::mem::size_of::<mech_core::ValueDataDraft>() as u64),
        }
    }
    pub(super) fn backing_bytes(&self, capacity: usize, payload: u64) -> Result<u64, Error> {
        let bytes = super::mul(capacity as u64, self.element_bytes())?;
        if self.packed_width().is_some() {
            Ok(bytes)
        } else {
            super::add(bytes, payload)
        }
    }
    pub(super) fn output_bytes(
        &self,
        payload: u64,
        count: u64,
        capacity: usize,
        shape_parameters: usize,
    ) -> Result<u64, Error> {
        let retained_payload = match self {
            Self::ProjectedStrings(_) => {
                return mech_core::snapshot::prospective_string_value_footprint(
                    shape_parameters,
                    true,
                    count,
                    payload,
                )
                .map(|footprint| footprint.retained_bytes)
                .map_err(|_| invalid("String projection footprint overflow"));
            }
            Self::U8(_) | Self::U16(_) | Self::U32(_) | Self::U64(_) => {
                self.backing_bytes(capacity, payload)?
            }
            // Canonical boxed slices retain only initialized elements.
            Self::Bool(_) | Self::I64(_) | Self::F32(_) | Self::F64(_) | Self::U128(_) => {
                super::mul(count, self.element_bytes())?
            }
            Self::Draft(_) => payload,
        };
        let metadata = if self.packed_width().is_some() {
            super::add(
                (core::mem::size_of::<Value>() + core::mem::size_of::<ValueData>()) as u64,
                super::mul(shape_parameters as u64, 8)?,
            )?
        } else {
            super::add(super::mul(count, 32)?, 256)?
        };
        super::add(retained_payload, metadata)
    }
    pub(super) fn finalization_cloned_bytes(&self, payload: u64) -> u64 {
        match self {
            Self::U8(_)
            | Self::U16(_)
            | Self::U32(_)
            | Self::U64(_)
            | Self::ProjectedStrings(_) => 0,
            Self::Bool(_) | Self::I64(_) | Self::F32(_) | Self::F64(_) | Self::U128(_)
                if self.capacity() == self.len() => 0,
            // Vec::into_boxed_slice may move a bank with spare capacity. Fund
            // that complete copy even if this allocator can shrink in place.
            Self::Bool(_) | Self::I64(_) | Self::F32(_) | Self::F64(_) | Self::U128(_) | Self::Draft(_) => payload,
        }
    }
    pub(super) fn retained_nodes(&self) -> Result<u64, Error> {
        super::add(
            if self.packed_width().is_some() {
                0
            } else {
                self.len() as u64
            },
            2,
        )
    }
    pub(super) fn unsigned_capacity_pointer(&mut self) -> Result<u64, Error> {
        Ok(match self {
            Self::U8(v) => v.as_mut_ptr() as u64,
            Self::U16(v) => v.as_mut_ptr() as u64,
            Self::U32(v) => v.as_mut_ptr() as u64,
            Self::U64(v) => v.as_mut_ptr() as u64,
            Self::U128(_)
            | Self::Bool(_)
            | Self::I64(_)
            | Self::F32(_)
            | Self::F64(_)
            | Self::ProjectedStrings(_)
            | Self::Draft(_) => {
                return Err(invalid("native fill requires packed unsigned storage"));
            }
        })
    }
    /// Exact typed sink for a checked scalar map. This is separate from the
    /// unsigned-only word/fill loans; a width match alone grants no access.
    pub(super) fn scalar_capacity_pointer(&mut self, kind: NativeScalarKind) -> Result<u64, Error> {
        use NativeScalarKind as K;
        Ok(match (self, kind) {
            (Self::U8(v), K::U8) => v.as_mut_ptr() as u64,
            (Self::U16(v), K::U16) => v.as_mut_ptr() as u64,
            (Self::U32(v), K::U32) => v.as_mut_ptr() as u64,
            (Self::U64(v), K::U64) => v.as_mut_ptr() as u64,
            (Self::Bool(v), K::Bool) => v.as_mut_ptr() as u64,
            (Self::I64(v), K::I64) => v.as_mut_ptr() as u64,
            (Self::F64(v), K::F64) => v.as_mut_ptr() as u64,
            _ => return Err(invalid("native scalar sink kind differs")),
        })
    }
    /// # Safety
    /// The successful same-build scalar kernel initialized the complete exact
    /// capacity in its precise kind. Bool stores must have been guarded <=1.
    /// A failed/partial kernel must leave the vector's length at zero.
    pub(super) unsafe fn set_initialized_scalar_len(
        &mut self,
        count: usize,
        kind: NativeScalarKind,
    ) -> Result<(), Error> {
        self.scalar_capacity_pointer(kind)?;
        if self.len() != 0 || self.capacity() != count {
            return Err(invalid("native scalar sink initialized extent differs"));
        }
        // SAFETY: exact kind, complete capacity and zero previous length were
        // checked above; the caller supplies the successful initialized loan.
        unsafe {
            match self {
                Self::U8(v) => v.set_len(count),
                Self::U16(v) => v.set_len(count),
                Self::U32(v) => v.set_len(count),
                Self::U64(v) => v.set_len(count),
                Self::Bool(v) => v.set_len(count),
                Self::I64(v) => v.set_len(count),
                Self::F64(v) => v.set_len(count),
                Self::F32(_) | Self::U128(_) | Self::ProjectedStrings(_) | Self::Draft(_) => {
                    unreachable!("exact scalar kind checked")
                }
            }
        }
        Ok(())
    }
    /// Caller proves that generated stores initialized exactly the complete
    /// capacity. A partially filled vector must retain its zero length.
    pub(super) unsafe fn set_initialized_unsigned_len(
        &mut self,
        count: usize,
    ) -> Result<(), Error> {
        if self.len() != 0 || self.capacity() != count {
            return Err(invalid(
                "native fill initialized length exceeds its exact bank",
            ));
        }
        match self {
            Self::U8(v) => unsafe { v.set_len(count) },
            Self::U16(v) => unsafe { v.set_len(count) },
            Self::U32(v) => unsafe { v.set_len(count) },
            Self::U64(v) => unsafe { v.set_len(count) },
            Self::U128(_)
            | Self::Bool(_)
            | Self::I64(_)
            | Self::F32(_)
            | Self::F64(_)
            | Self::ProjectedStrings(_)
            | Self::Draft(_) => {
                return Err(invalid("native fill initialized nonunsigned storage"));
            }
        }
        Ok(())
    }
    pub(super) fn fill_unsigned(
        &mut self,
        count: usize,
        kind: NativeScalarKind,
        word: u64,
    ) -> Result<(), Error> {
        if self.len() != 0 || self.capacity() != count {
            return Err(invalid("uniform fill outside its admitted capacity"));
        }
        match (self, kind) {
            (Self::U8(values), NativeScalarKind::U8) => values.resize(
                count,
                u8::try_from(word).map_err(|_| invalid("uniform U8 exceeds its kind"))?,
            ),
            (Self::U16(values), NativeScalarKind::U16) => {
                let value =
                    u16::try_from(word).map_err(|_| invalid("uniform U16 exceeds its kind"))?;
                if value == 0 {
                    values.resize_with(count, || 0);
                } else {
                    values.resize(count, value);
                }
            }
            (Self::U32(values), NativeScalarKind::U32) => {
                let value =
                    u32::try_from(word).map_err(|_| invalid("uniform U32 exceeds its kind"))?;
                if value == 0 {
                    values.resize_with(count, || 0);
                } else {
                    values.resize(count, value);
                }
            }
            (Self::U64(values), NativeScalarKind::U64) => {
                if word == 0 {
                    values.resize_with(count, || 0);
                } else {
                    values.resize(count, word);
                }
            }
            _ => return Err(invalid("uniform fill differs from its packed kind")),
        }
        Ok(())
    }
    pub(super) fn reserve(&mut self, capacity: usize) -> Result<(), Error> {
        fn grow<T>(values: &mut Vec<T>, capacity: usize) -> Result<(), Error> {
            values
                .try_reserve_exact(
                    capacity
                        .checked_sub(values.len())
                        .ok_or_else(|| invalid("collection capacity"))?,
                )
                .map_err(|_| invalid("collection allocation"))?;
            *values = super::allocation::exact_capacity(
                core::mem::take(values),
                capacity,
                "collection exceeds admitted capacity",
            )?;
            Ok(())
        }
        match self {
            Self::U8(v) => grow(v, capacity),
            Self::U16(v) => grow(v, capacity),
            Self::U32(v) => grow(v, capacity),
            Self::U64(v) => grow(v, capacity),
            Self::U128(v) => grow(v, capacity),
            Self::Bool(v) => grow(v, capacity),
            Self::I64(v) => grow(v, capacity),
            Self::F32(v) => grow(v, capacity),
            Self::F64(v) => grow(v, capacity),
            Self::ProjectedStrings(_) => Err(invalid("completed String projection cannot grow")),
            Self::Draft(v) => grow(v, capacity),
        }
    }
    pub(super) fn push(&mut self, value: mech_core::ValueDataDraft) -> Result<(), Error> {
        use mech_core::ValueDataDraft as D;
        if self.len() == self.capacity() {
            return Err(invalid("collection push lacks admitted capacity"));
        }
        match (self, value) {
            (Self::U8(v), D::U8(x)) => v.push(x),
            (Self::U16(v), D::U16(x)) => v.push(x),
            (Self::U32(v), D::U32(x)) => v.push(x),
            (Self::U64(v), D::U64(x)) => v.push(x),
            (Self::U128(v), D::U128(x)) => v.push(x),
            (Self::Bool(v), D::Bool(x)) => v.push(x),
            (Self::I64(v), D::I64(x)) => v.push(x),
            (Self::F64(v), D::F64(x)) => v.push(x),
            (Self::Draft(v), x) => v.push(x),
            _ => return Err(invalid("collected word kind differs")),
        }
        Ok(())
    }
    pub(super) fn finalize(
        self,
        schema: mech_core::SchemaId,
        shape: mech_core::ShapeInstance,
        schemas: std::sync::Arc<mech_core::SchemaTable>,
    ) -> Result<Value, Error> {
        match self {
            Self::U8(v) => Value::from_unsigned_matrix_buffer(
                schema,
                shape,
                UnsignedMatrixBuffer::U8(v),
                schemas,
            ),
            Self::U16(v) => Value::from_unsigned_matrix_buffer(
                schema,
                shape,
                UnsignedMatrixBuffer::U16(v),
                schemas,
            ),
            Self::U32(v) => Value::from_unsigned_matrix_buffer(
                schema,
                shape,
                UnsignedMatrixBuffer::U32(v),
                schemas,
            ),
            Self::U64(v) => Value::from_unsigned_matrix_buffer(
                schema,
                shape,
                UnsignedMatrixBuffer::U64(v),
                schemas,
            ),
            Self::U128(v) => Value::from_u128_matrix(schema, shape, v.into_boxed_slice(), schemas),
            Self::Bool(v) => Value::from_bool_matrix(schema, shape, v.into_boxed_slice(), schemas),
            Self::I64(v) => Value::from_i64_matrix(schema, shape, v.into_boxed_slice(), schemas),
            Self::F32(v) => Value::from_f32_matrix(schema, shape, v.into_boxed_slice(), schemas),
            Self::F64(v) => Value::from_f64_matrix(schema, shape, v.into_boxed_slice(), schemas),
            Self::ProjectedStrings(v) => {
                mech_core::snapshot::StringMatrixSnapshotConstructor::bind(schema, shape, schemas)
                    .and_then(|constructor| constructor.construct(v))
            }
            Self::Draft(v) => mech_core::ValueDraft {
                schema,
                shape_values: shape.parameter_values().to_vec().into_boxed_slice(),
                data: mech_core::ValueDataDraft::Matrix(v.into_boxed_slice()),
            }
            .finalize(
                &mech_core::snapshot::SnapshotValidationContext::with_shared_schemas(&schemas),
            ),
        }
        .map_err(Error::Snapshot)
    }
}

#[cfg(test)]
#[path = "data_tests.rs"]
mod tests;

pub(super) fn output_nodes(schema: &mech_core::SchemaBody, count: u64) -> Result<u64, Error> {
    let mech_core::SchemaBody::Matrix { element, .. } = schema else {
        return Err(invalid("collected output is not a matrix"));
    };
    if let Some(nodes) = mech_core::snapshot::prospective_packed_matrix_node_count(element, count) {
        return Ok(nodes);
    }
    fn entry_nodes(body: &mech_core::SchemaBody) -> Result<u64, Error> {
        use mech_core::SchemaBody as B;
        match body {
            B::Tuple(fields) => fields
                .iter()
                .try_fold(1, |nodes, field| super::add(nodes, entry_nodes(field)?)),
            B::Enum { variants, .. } => {
                // Every entry owns its tag and at most one variant's payload.
                let payload_nodes = variants
                    .iter()
                    .filter_map(|variant| variant.payload.as_ref())
                    .try_fold(0, |max, payload| Ok::<_, Error>(max.max(entry_nodes(payload)?)))?;
                super::add(1, payload_nodes)
            }
            _ => Ok(1),
        }
    }
    if !matches!(
        element.as_ref(),
        mech_core::SchemaBody::Tuple(_) | mech_core::SchemaBody::Enum { .. }
    ) {
        return Err(invalid("collected node footprint is not a supported matrix"));
    }
    super::add(3, super::mul(count, entry_nodes(element)?)?)
}

pub(super) fn aggregate_footprint(
    schema: &mech_core::SchemaBody,
    data: &ValueData,
) -> Result<(u64, u64), Error> {
    let footprint = mech_core::snapshot::canonical_data_retained_footprint(schema, data)
        .map_err(|_| invalid("collected aggregate footprint overflow"))?;
    // Fund the transient draft and its owned payload as well as the canonical
    // element before materializing a selected field or variant.
    let draft = super::mul(footprint.node_count, core::mem::size_of::<mech_core::ValueDataDraft>() as u64)?;
    Ok((super::add(footprint.retained_bytes, draft)?, footprint.node_count.max(1)))
}

pub(in crate::native_artifact::program::runtime::collections) enum Element<'a> {
    Scalar(NativeScalarKind, u64),
    // Index keeps its canonical identity; it is not U64 arithmetic transport.
    Index(u64),
    U128(u128),
    OptionalU64(Option<u64>),
    Text(&'a str),
    Aggregate { data: &'a ValueData, bytes: u64 },
}
impl Element<'_> {
    pub(in crate::native_artifact::program::runtime::collections) fn bytes(&self) -> u64 {
        match self {
            Self::Scalar(NativeScalarKind::Bool | NativeScalarKind::U8, _) => 1,
            Self::Scalar(NativeScalarKind::U16, _) => 2,
            Self::Scalar(NativeScalarKind::U32, _) => 4,
            Self::Scalar(_, _) => 8,
            Self::Index(_) => 8,
            Self::U128(_) => 16,
            Self::OptionalU64(n) => if n.is_some() {
                core::mem::size_of::<ValueData>() as u64 + 8
            } else { 1 },
            Self::Text(text) => text.len() as u64,
            Self::Aggregate { bytes, .. } => *bytes,
        }
    }
}
pub(in crate::native_artifact::program::runtime::collections) fn count(
    value: &Value,
) -> Result<u64, Error> {
    let count = match value.data() {
        ValueData::Matrix(matrix) => matrix.elements().len(),
        ValueData::Set(set) => set.elements().len(),
        ValueData::String(text) => mech_engine::intrinsics::text_graphemes::count(text),
        _ => return Err(invalid("native generator source is not a sequence")),
    };
    u64::try_from(count).map_err(|_| invalid("generator count exceeds u64"))
}
fn scalar(value: &ValueData) -> Result<Element<'_>, Error> {
    Ok(match value {
        ValueData::Bool(value) => Element::Scalar(NativeScalarKind::Bool, u64::from(*value)),
        ValueData::Index(value) => Element::Index(*value),
        ValueData::U8(value) => Element::Scalar(NativeScalarKind::U8, u64::from(*value)),
        ValueData::U16(value) => Element::Scalar(NativeScalarKind::U16, u64::from(*value)),
        ValueData::U32(value) => Element::Scalar(NativeScalarKind::U32, u64::from(*value)),
        ValueData::U64(value) => Element::Scalar(NativeScalarKind::U64, *value),
        ValueData::U128(value) => Element::U128(*value),
        ValueData::I64(value) => Element::Scalar(NativeScalarKind::I64, *value as u64),
        ValueData::F64(value) => Element::Scalar(NativeScalarKind::F64, value.bits()),
        ValueData::String(value) => Element::Text(value),
        ValueData::Option(value) => Element::OptionalU64(match value.as_deref() {
            None => None,
            Some(ValueData::U64(n)) => Some(*n),
            Some(_) => return Err(invalid("unsupported optional generator payload")),
        }),
        _ => return Err(invalid("unsupported native generator element")),
    })
}
fn matrix_or_set_element<'a>(value: &Value, data: &'a ValueData) -> Result<Element<'a>, Error> {
    if !matches!(data, ValueData::Tuple(_) | ValueData::Enum(_)) {
        return scalar(data);
    }
    let owner = value
        .schemas()
        .ok_or_else(|| invalid("aggregate generator source schema"))?;
    let schema = owner
        .get(value.schema())
        .ok_or_else(|| invalid("aggregate generator source schema"))?;
    let element = match schema.body() {
        mech_core::SchemaBody::Matrix { element, .. }
        | mech_core::SchemaBody::Set { element, .. } => element,
        _ => return Err(invalid("aggregate generator source must be a collection")),
    };
    let (bytes, _) = aggregate_footprint(element, data)?;
    Ok(Element::Aggregate { data, bytes })
}

pub(in crate::native_artifact::program::runtime::collections) fn element(
    value: &Value,
    ordinal: u64,
    offset: usize,
) -> Result<(Element<'_>, usize), Error> {
    let index =
        usize::try_from(ordinal).map_err(|_| invalid("generator index exceeds address range"))?;
    let item = match value.data() {
        ValueData::Matrix(matrix) => match matrix.elements() {
            SequenceView::Index(values) => Element::Index(
                *values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))?,
            ),
            SequenceView::Bool(values) => Element::Scalar(
                NativeScalarKind::Bool,
                u64::from(
                    *values
                        .get(index)
                        .ok_or_else(|| invalid("generator index"))?,
                ),
            ),
            SequenceView::U8(values) => Element::Scalar(
                NativeScalarKind::U8,
                u64::from(
                    *values
                        .get(index)
                        .ok_or_else(|| invalid("generator index"))?,
                ),
            ),
            SequenceView::U16(values) => Element::Scalar(
                NativeScalarKind::U16,
                u64::from(
                    *values
                        .get(index)
                        .ok_or_else(|| invalid("generator index"))?,
                ),
            ),
            SequenceView::U32(values) => Element::Scalar(
                NativeScalarKind::U32,
                u64::from(
                    *values
                        .get(index)
                        .ok_or_else(|| invalid("generator index"))?,
                ),
            ),
            SequenceView::U64(values) => Element::Scalar(
                NativeScalarKind::U64,
                *values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))?,
            ),
            SequenceView::U128(values) => Element::U128(
                *values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))?,
            ),
            SequenceView::I64(values) => Element::Scalar(
                NativeScalarKind::I64,
                *values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))? as u64,
            ),
            SequenceView::F64(values) => Element::Scalar(
                NativeScalarKind::F64,
                values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))?
                    .bits(),
            ),
            SequenceView::String(values) => Element::Text(
                values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))?,
            ),
            SequenceView::OptionalU64(values) => Element::OptionalU64(
                *values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))?,
            ),
            SequenceView::Values(values) => matrix_or_set_element(
                value,
                values
                    .get(index)
                    .ok_or_else(|| invalid("generator index"))?,
            )?,
            _ => return Err(invalid("native generator storage kind differs")),
        },
        ValueData::Set(set) => matrix_or_set_element(
            value,
            set.elements()
                .get(index)
                .ok_or_else(|| invalid("generator index"))?
                .data(),
        )?,
        ValueData::String(text) => {
            let rest = text
                .get(offset..)
                .ok_or_else(|| invalid("generator UTF8 cursor"))?;
            let item = grapheme::Graphemes::from_usvs(rest)
                .iter()
                .next()
                .ok_or_else(|| invalid("generator grapheme cursor"))?
                .as_str();
            return Ok((
                Element::Text(item),
                offset
                    .checked_add(item.len())
                    .ok_or_else(|| invalid("generator cursor overflow"))?,
            ));
        }
        _ => return Err(invalid("native generator source is not a sequence")),
    };
    Ok((item, offset))
}
