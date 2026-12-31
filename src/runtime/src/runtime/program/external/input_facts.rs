use std::collections::BTreeSet;

use mech_core::{
    ApplicationRequirementId, CellSlotId, MResult, MechError, MechErrorKind, NodeId, SchemaKey,
    SchemaTable, ShapeInstance, Value, ValueHash,
};

use crate::turn_record::{AccountedRecord, InputSequence, InputSequenceRange, sealed::Sealed};

#[derive(Clone, Debug)]
pub struct CapturedInputFact {
    pub sequence: InputSequence,
    pub requirement: ApplicationRequirementId,
    pub node: NodeId,
    pub slot: CellSlotId,
    pub schema_key: SchemaKey,
    pub shape: ShapeInstance,
    pub value: Value,
    /// Whether this observation scheduled activation control in the admitted
    /// turn. Sample-only facts remain part of the retained input snapshot.
    pub trigger: bool,
    /// Attested producer version for this attempt, never the capture sequence.
    pub sample_version: Option<core::num::NonZeroU64>,
    pub payload_hash: ValueHash,
    retained_bytes: usize,
}

impl CapturedInputFact {
    pub fn new(
        sequence: InputSequence,
        requirement: ApplicationRequirementId,
        node: NodeId,
        slot: CellSlotId,
        schema_key: SchemaKey,
        shape: ShapeInstance,
        value: Value,
        schemas: &SchemaTable,
    ) -> MResult<Self> {
        Self::new_with_trigger(
            sequence,
            requirement,
            node,
            slot,
            schema_key,
            shape,
            value,
            true,
            schemas,
        )
    }

    pub fn new_with_trigger(
        sequence: InputSequence,
        requirement: ApplicationRequirementId,
        node: NodeId,
        slot: CellSlotId,
        schema_key: SchemaKey,
        shape: ShapeInstance,
        value: Value,
        trigger: bool,
        schemas: &SchemaTable,
    ) -> MResult<Self> {
        validate_input_shape(&value, schema_key, &shape, schemas)?;
        let payload_hash = hash_input_value(&value, schemas)?;
        let retained_bytes = retained_input_value_bytes(&value, &shape, schemas)?;
        Ok(Self {
            sequence,
            requirement,
            node,
            slot,
            schema_key,
            shape,
            value,
            trigger,
            sample_version: None,
            payload_hash,
            retained_bytes,
        })
    }

    pub const fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }
}

fn validate_input_shape(
    value: &Value,
    schema_key: SchemaKey,
    shape: &ShapeInstance,
    schemas: &SchemaTable,
) -> MResult<()> {
    let schema = schemas
        .entry(value.schema())
        .ok_or_else(|| invalid_error("value schema"))?;
    if schema.key() != schema_key || value.schema_key() != schema_key || value.shape() != shape {
        return Err(invalid_error("schema key or shape"));
    }
    Ok(())
}

fn hash_input_value(value: &Value, schemas: &SchemaTable) -> MResult<ValueHash> {
    value
        .value_hash(schemas)
        .map_err(|_| invalid_error("payload hash"))
}

pub(crate) fn retained_input_value_bytes(
    value: &Value,
    shape: &ShapeInstance,
    schemas: &SchemaTable,
) -> MResult<usize> {
    value
        .canonical_payload_len(schemas)
        .map_err(|_| invalid_error("canonical payload"))?
        .checked_add(shape.parameter_values().len() * size_of::<u64>())
        .and_then(|bytes| bytes.checked_add(size_of::<CapturedInputFact>()))
        .ok_or_else(|| invalid_error("retained byte accounting"))
}

#[derive(Clone, Debug)]
pub struct CapturedInputBatch {
    pub range: InputSequenceRange,
    pub facts: Box<[CapturedInputFact]>,
    pub batch_hash: [u8; 32],
    retained_bytes: usize,
}

impl CapturedInputBatch {
    pub fn new(facts: Vec<CapturedInputFact>) -> MResult<Self> {
        let (range, retained_bytes) = checked_input_batch_layout(
            facts
                .iter()
                .map(|fact| (fact.sequence, fact.node, fact.slot, fact.retained_bytes())),
        )?;
        Ok(Self::with_layout(facts, range, retained_bytes))
    }

    fn with_layout(
        facts: Vec<CapturedInputFact>,
        range: InputSequenceRange,
        retained_bytes: usize,
    ) -> Self {
        let mut hash = blake3::Hasher::new();
        let versioned = facts.iter().any(|f| f.sample_version.is_some());
        hash.update(if versioned {
            b"mech-resident-input-batch-v3"
        } else {
            b"mech-resident-input-batch-v2"
        });
        for fact in &facts {
            hash.update(&fact.sequence.get().to_le_bytes());
            hash.update(&fact.requirement.get().to_le_bytes());
            hash.update(&fact.node.get().to_le_bytes());
            hash.update(&fact.slot.get().to_le_bytes());
            hash.update(fact.schema_key.as_bytes());
            hash.update(fact.payload_hash.as_bytes());
            hash.update(&[u8::from(fact.trigger)]);
            if versioned {
                hash.update(&fact.sample_version.map_or(0, |v| v.get()).to_le_bytes());
            }
        }
        Self {
            range,
            facts: facts.into_boxed_slice(),
            batch_hash: *hash.finalize().as_bytes(),
            retained_bytes,
        }
    }

    pub const fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }
}

fn checked_input_batch_layout(
    facts: impl Iterator<Item = (InputSequence, NodeId, CellSlotId, usize)>,
) -> MResult<(InputSequenceRange, usize)> {
    let mut facts = facts.peekable();
    let (first, _, _, _) = facts
        .peek()
        .copied()
        .ok_or_else(|| invalid_error("empty batch"))?;
    let mut last = first;
    let mut expected = first.get();
    let mut identities = BTreeSet::new();
    let mut retained_bytes = size_of::<CapturedInputBatch>();
    for (sequence, node, slot, fact_bytes) in facts {
        if sequence.get() != expected || !identities.insert((node, slot)) {
            return Err(invalid_error("sequence or duplicate identity"));
        }
        expected = expected
            .checked_add(1)
            .ok_or_else(|| invalid_error("sequence overflow"))?;
        retained_bytes = retained_bytes
            .checked_add(fact_bytes)
            .ok_or_else(|| invalid_error("retained byte accounting"))?;
        last = sequence;
    }
    Ok((InputSequenceRange::new(first, last)?, retained_bytes))
}

/// A live observation, before it is moved into either execution or history.
/// A volatile observation still pays the original input ledger footprint.
pub(super) struct LiveInputFact {
    sequence: InputSequence,
    requirement: ApplicationRequirementId,
    pub(super) node: NodeId,
    pub(super) slot: CellSlotId,
    pub(super) value: Value,
    pub(super) trigger: bool,
    pub(super) sample_version: Option<core::num::NonZeroU64>,
    payload_hash: Option<ValueHash>,
    pub(super) retained_bytes: usize,
}

impl LiveInputFact {
    pub(super) fn new(
        sequence: InputSequence,
        requirement: ApplicationRequirementId,
        node: NodeId,
        slot: CellSlotId,
        schema_key: SchemaKey,
        value: Value,
        trigger: bool,
        schemas: &SchemaTable,
        retain_history: bool,
    ) -> MResult<Self> {
        let shape = value.shape();
        validate_input_shape(&value, schema_key, shape, schemas)?;
        let payload_hash = retain_history
            .then(|| hash_input_value(&value, schemas))
            .transpose()?;
        let retained_bytes = retained_input_value_bytes(&value, shape, schemas)?;
        Ok(Self {
            sequence,
            requirement,
            node,
            slot,
            value,
            trigger,
            sample_version: None,
            payload_hash,
            retained_bytes,
        })
    }

    fn recorded(&self) -> MResult<CapturedInputFact> {
        Ok(CapturedInputFact {
            sequence: self.sequence,
            requirement: self.requirement,
            node: self.node,
            slot: self.slot,
            schema_key: self.value.schema_key(),
            shape: self.value.shape().clone(),
            value: self.value.clone(),
            trigger: self.trigger,
            sample_version: self.sample_version,
            payload_hash: self
                .payload_hash
                .ok_or_else(|| invalid_error("missing retained payload hash"))?,
            retained_bytes: self.retained_bytes,
        })
    }
}

pub(super) struct LiveInputBatch {
    pub(super) range: InputSequenceRange,
    pub(super) facts: Vec<LiveInputFact>,
    pub(super) retained_bytes: usize,
}

impl LiveInputBatch {
    pub(super) fn new(facts: Vec<LiveInputFact>) -> MResult<Self> {
        let (range, retained_bytes) = checked_input_batch_layout(
            facts
                .iter()
                .map(|fact| (fact.sequence, fact.node, fact.slot, fact.retained_bytes)),
        )?;
        Ok(Self { range, facts, retained_bytes })
    }

    pub(super) fn recorded(&self) -> MResult<CapturedInputBatch> {
        let facts = self
            .facts
            .iter()
            .map(LiveInputFact::recorded)
            .collect::<MResult<Vec<_>>>()?;
        Ok(CapturedInputBatch::with_layout(facts, self.range, self.retained_bytes))
    }
}

impl Sealed for CapturedInputBatch {}

impl AccountedRecord for CapturedInputBatch {
    fn validate_for_recording(&self) -> MResult<()> {
        if self.facts.is_empty() {
            return Err(invalid_error("empty batch"));
        }
        Ok(())
    }

    fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvalidCapturedInputFact {
    pub reason: &'static str,
}

impl MechErrorKind for InvalidCapturedInputFact {
    fn name(&self) -> &str {
        "InvalidCapturedInputFact"
    }

    fn message(&self) -> String {
        format!("captured resident input fact is invalid: {}", self.reason)
    }
}

fn invalid_error(reason: &'static str) -> MechError {
    MechError::new(InvalidCapturedInputFact { reason }, None)
}
