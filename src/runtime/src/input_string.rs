//! Consume detached text through canonical finalization without a mutable cell.
use super::RuntimeHostStringError;
use mech_core::{
    MResult, MechError, SchemaBody, SchemaDraft, SchemaId, SchemaTable, SchemaTableBuilder, Value,
    ValueCellSnapshotFailure,
    snapshot::{SnapshotValidationContext, StringSnapshotConstructor},
};
use std::sync::{Arc, OnceLock};

static HOST_STRING: OnceLock<(SchemaId, Arc<SchemaTable>)> = OnceLock::new();

pub(super) fn snapshot(text: String) -> MResult<Value> {
    prepare(text.len())?
        .finish(text)
        .map(remember_host_schema)
        .map_err(|(_, error)| snapshot_error(error))
}

fn prepare(length: usize) -> MResult<StringSnapshotConstructor> {
    let owned;
    let (schema, context) = if let Some((schema, shared)) = HOST_STRING.get() {
        (*schema, SnapshotValidationContext::with_shared_schemas(shared))
    } else {
        let (schema, table) = build_host_string_schema()?;
        owned = table;
        (schema, SnapshotValidationContext::new(&owned))
    };
    StringSnapshotConstructor::new(schema, Box::new([]), length, &context).map_err(snapshot_error)
}

fn build_host_string_schema() -> MResult<(SchemaId, SchemaTable)> {
    let mut builder = SchemaTableBuilder::new();
    let handle = builder.insert(
        SchemaDraft {
            dimension_parameters: Box::new([]),
            body: SchemaBody::String,
        }
        .finalize()?,
    )?;
    let built = builder.finish()?;
    let schema = built.resolve(handle)?;
    let (schemas, _) = built.into_parts();
    Ok((schema, schemas))
}

fn remember_host_schema(value: Value) -> Value {
    // The first successful constructor already admitted and allocated this
    // owner. Retain it here without changing its failure or recovery path.
    if HOST_STRING.get().is_none()
        && let Some(schemas) = value.schemas()
    {
        let _ = HOST_STRING.set((value.schema(), schemas));
    }
    value
}

fn snapshot_error(error: mech_core::snapshot::SnapshotValueError) -> MechError {
    MechError::new(ValueCellSnapshotFailure { error }, None).with_compiler_loc()
}

pub(super) fn snapshot_bytes(bytes: &mut Vec<u8>) -> Result<Value, RuntimeHostStringError> {
    snapshot_bytes_with_prepare(bytes, prepare).map(remember_host_schema)
}

fn snapshot_bytes_with_prepare(
    bytes: &mut Vec<u8>,
    prepare: impl FnOnce(usize) -> MResult<StringSnapshotConstructor>,
) -> Result<Value, RuntimeHostStringError> {
    let text = match String::from_utf8(core::mem::take(bytes)) {
        Ok(text) => text,
        Err(error) => {
            let diagnostic = error.utf8_error();
            *bytes = error.into_bytes();
            return Err(RuntimeHostStringError::InvalidUtf8(diagnostic));
        }
    };
    let prepared = match prepare(text.len()) {
        Ok(prepared) => prepared,
        Err(error) => {
            *bytes = text.into_bytes();
            return Err(RuntimeHostStringError::Snapshot(error));
        }
    };
    prepared.finish(text).map_err(|(text, error)| {
        *bytes = text.into_bytes();
        RuntimeHostStringError::Snapshot(snapshot_error(error))
    })
}

#[cfg(test)]
#[path = "input_string_tests.rs"]
mod tests;
