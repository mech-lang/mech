//! Direct ownership transfer of final numeric matrix fields into an aggregate.
//! The bound constructor retains the same schema/shape proof as ordinary pack;
//! every incoming buffer still passes the shared typed matrix validation.
use super::*;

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
                numeric_matrix::numeric_matrix_data(schema, shape, kind, words, &self.schemas)?;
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
