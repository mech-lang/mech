//! Direct ownership transfer of final numeric matrix fields into an aggregate.
//! The bound constructor retains the same schema/shape proof as ordinary pack;
//! every incoming buffer still passes the shared typed matrix validation.
use super::*;
use crate::snapshot::F64Bits;

/// Maximum number of output banks held by the direct F64 pack lease.
pub const MAX_F64_MATRIX_PACK_FIELDS: usize = 4;

/// An exact current aggregate shape and the lengths of its packed F64 fields.
/// The binder checks each source field's schema and every shared output axis.
pub struct F64MatrixPackConstructor {
    pub(super) schema: SchemaId,
    pub(super) shape: ShapeInstance,
    pub(super) lengths: [usize; MAX_F64_MATRIX_PACK_FIELDS],
    pub(super) count: usize,
    pub(super) schemas: Arc<SchemaTable>,
}

impl F64MatrixPackConstructor {
    /// Move each initialized buffer into the final aggregate in field order.
    /// A declined construction leaves no published value or retained charge.
    /// The caller keeps the reservation and controls replay at its source site.
    pub fn finish(
        self,
        mut buffer_at: impl FnMut(usize) -> Option<Box<[F64Bits]>>,
        reservation: &mut crate::ManagedMemoryReservation,
    ) -> Option<Value> {
        let entry = self.schemas.entry(self.schema)?;
        let key = entry.key();
        let mut fields = Vec::with_capacity(self.count);
        let mut payload_bytes = 0u64;
        for (index, &length) in self.lengths[..self.count].iter().enumerate() {
            let words = buffer_at(index)?;
            if words.len() != length {
                return None;
            }
            let bytes = (u64::try_from(length).ok()?)
                .checked_mul(core::mem::size_of::<F64Bits>() as u64)?;
            payload_bytes = payload_bytes.checked_add(bytes)?;
            fields.push(ValueData::Matrix(MatrixValue {
                elements: SequenceStorage::F64(words),
            }));
        }
        let fields = fields.into_boxed_slice();
        let data = match entry.schema().body() {
            SchemaBody::Tuple(items) if items.len() == self.count => ValueData::Tuple(fields),
            SchemaBody::Record(items) if items.len() == self.count => {
                ValueData::Record(RecordValue { fields })
            }
            _ => return None,
        };
        let footprint = super::super::encoding::retained_flat_numeric_footprint(
            &self.shape,
            self.count + 1,
            self.count,
            payload_bytes,
        )
        .ok()?;
        finalized_value_in_memory_budget(
            self.schema,
            key,
            self.shape,
            data,
            self.schemas,
            footprint,
            reservation,
        )
        .ok()
    }
}



impl CompositeSnapshotConstructor {
    /// Construct a flat Tuple/Record directly from caller-admitted initialized
    /// numeric matrix buffers. No intermediate child snapshot or payload clone
    /// is needed. The constructor proves current child identities and shapes;
    /// each buffer must have the exact scalar kind and logical cardinality.
    /// Memory/work admission and eventual publication remain with the caller.
    #[doc(hidden)]
    pub fn construct_numeric_matrices(
        &self,
        buffers: Box<[NumericMatrixBuffer]>,
    ) -> Result<Value, SnapshotValueError> {
        let entry = self
            .schemas
            .entry(self.schema)
            .expect("bound output schema remains present");
        let mismatch = || SnapshotValueError::SnapshotSchemaDefinitionMismatch { key: entry.key() };
        let actual = buffers.len();
        if actual != self.children.len() {
            return Err(SnapshotValueError::AggregateArityMismatchV1 {
                path: SnapshotPath::root(),
                expected: self.children.len() as u64,
                actual: actual as u64,
            });
        }
        match entry.schema().body() {
            SchemaBody::Tuple(items) if items.len() == actual => {}
            SchemaBody::Record(fields) if fields.len() == actual => {}
            _ => return Err(mismatch()),
        }
        let mut fields = Vec::with_capacity(actual);
        for (buffer, (key, shape, dynamic)) in
            buffers.into_vec().into_iter().zip(self.children.iter())
        {
            if *dynamic {
                return Err(mismatch());
            }
            let schema = self.schemas.find_by_key(*key).ok_or_else(mismatch)?;
            let (kind, words) = buffer.into_storage();
            let (current_key, data) =
                numeric_matrix::numeric_matrix_data(schema, shape, &kind, words, &self.schemas)?;
            if current_key != *key {
                return Err(mismatch());
            }
            fields.push(data);
        }
        let fields = fields.into_boxed_slice();
        let data = match entry.schema().body() {
            SchemaBody::Tuple(_) => ValueData::Tuple(fields),
            SchemaBody::Record(_) => ValueData::Record(RecordValue { fields }),
            _ => unreachable!("flat aggregate checked before consuming buffers"),
        };
        Ok(finalized_value(
            self.schema,
            entry.key(),
            self.shape.clone(),
            data,
            Some(Arc::clone(&self.schemas)),
        ))
    }
}

#[cfg(test)]
#[path = "numeric_composite_tests.rs"]
mod tests;
