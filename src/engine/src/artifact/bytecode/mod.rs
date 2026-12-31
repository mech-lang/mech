//! Bytecode-v1 representation of the deterministic semantic program artifact.

use std::collections::{BTreeMap, BTreeSet};

use core::fmt;
use mech_core::snapshot::{SnapshotCanonicalizationBudget, SnapshotValidationContext};
use mech_core::{
    ApplicationRequirement, ApplicationRequirementId, BindingId, BytecodeArtifactSections,
    BytecodeProgram, CellSlotId, ComputePlacement, ConstantId, ConstantStore, ConstantStoreBuilder,
    DimensionParameterDeclaration, DimensionParameterId, DimensionParameterOrigin,
    ExecutionHostFunctionRequest, ExecutionResourceRequest, InputId, IntegrityConstraintId,
    MechError, NodeId, OperationContractId, OperationContractTable, OutputId, ResourceDelivery,
    ResourceIntent, SchemaDraft, SchemaId, SchemaTable, SchemaTableBuilder, SemanticModelError,
    SnapshotValueError, Value, ValueDraft, write_bytecode_with_artifact,
};
use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, DeserializeSeed, Error as _, IgnoredAny, SeqAccess, Visitor},
};

use super::{
    ApplicationRequirementTable, ArtifactBuildError, ArtifactSource, BindingDeclaration,
    ComputeRegionDeclaration, InitializerReference, InputDeclaration,
    IntegrityConstraintDeclaration, InteractiveSymbolBinding, NodeDeclaration, OperationReference,
    OutputDeclaration, ProducerReference, ProgramArtifact, ProgramArtifactDraft, SlotDeclaration,
    SlotRole, SourceNominalDeclaration,
};

const DEFAULT_MAX_ARTIFACT_SECTION_BYTES: usize = 16_777_216;
const DEFAULT_MAX_ARTIFACT_BYTES: usize = 67_108_864;
const DEFAULT_MAX_CONSTANT_CANONICALIZATION_WORK: u64 = 65_536;
const WIRE_GRAPH_REVISION: u32 = 14;
// An older decoder must refuse graphs whose migration requires unit evidence.
const UNIT_GRAPH_REVISION: u32 = 15;
// Older loaders must not reuse magnitude-only provider snapshots.
const OBSERVATION_UNIT_REVISION: u32 = 16;
const CALLBACK_REVISION: u32 = 17;
/// Reuse the non-state identity field for output slots. Earlier revisions
/// restrict that field to observation producers.
const OUTPUT_KIND_REVISION: u32 = 18;
// Older readers would expose the physical output. They must refuse it.
const OPAQUE_OUTPUT_REVISION: u32 = 19;
// A graph requiring evidence of a new attempt must fail on older loaders.
const LIVE_SAMPLE_REVISION: u32 = 20;
// A named provider activation is a non-erasable grouping obligation.
const OBSERVATION_ACTIVATION_REVISION: u32 = 21;
// A reader must execute the obligation in its selected lexical block.
const GUARDED_SAMPLE_REVISION: u32 = 22;
// The link must check the combined activation as well as its components.
const COMPOSED_SAMPLE_REVISION: u32 = 23;
const TRIGGER_REVISION: u32 = 24;
const SHARED_SCHEMA_REVISION: u32 = 25;
mod shared_schemas;

#[derive(Clone, Copy, Debug)]
pub struct ArtifactDecodeLimits {
    pub max_section_bytes: usize,
    pub max_total_bytes: usize,
    pub max_schemas: usize,
    pub max_constants: usize,
    pub max_inputs: usize,
    pub max_slots: usize,
    pub max_nodes: usize,
    pub max_requirements: usize,
    pub max_bindings: usize,
    pub max_outputs: usize,
    pub max_constraints: usize,
    pub max_operations: usize,
    pub max_contracts: usize,
    pub max_compute_regions: usize,
    pub max_control_arms: usize,
    pub max_control_blocks: usize,
    pub max_control_operations: usize,
    pub max_control_operands: usize,
    pub max_constant_canonicalization_work: u64,
}

impl Default for ArtifactDecodeLimits {
    fn default() -> Self {
        Self {
            max_section_bytes: DEFAULT_MAX_ARTIFACT_SECTION_BYTES,
            max_total_bytes: DEFAULT_MAX_ARTIFACT_BYTES,
            max_schemas: 100_000,
            max_constants: 1_000_000,
            max_inputs: 1_000_000,
            max_slots: 1_000_000,
            max_nodes: 1_000_000,
            max_requirements: 100_000,
            max_bindings: 1_000_000,
            max_outputs: 1_000_000,
            max_constraints: 1_000_000,
            max_operations: 1_000_000,
            max_contracts: 100_000,
            max_compute_regions: 100_000,
            max_control_arms: super::MAX_CONTROL_ARMS,
            max_control_blocks: super::MAX_CONTROL_BLOCKS,
            max_control_operations: super::MAX_CONTROL_OPERATIONS,
            max_control_operands: super::MAX_CONTROL_OPERANDS,
            max_constant_canonicalization_work: DEFAULT_MAX_CONSTANT_CANONICALIZATION_WORK,
        }
    }
}

#[derive(Debug)]
pub enum ArtifactBytecodeError {
    CoreBytecode(MechError),
    Json(serde_json::Error),
    Semantic(SemanticModelError),
    Snapshot(SnapshotValueError),
    Artifact(ArtifactBuildError),
    MissingArtifactSections,
    ParallelLegacyExecutionAuthority {
        sections: Vec<&'static str>,
    },
    SectionByteLimit {
        section: &'static str,
        limit: usize,
    },
    AggregateByteLimit {
        limit: usize,
    },
    SectionItemLimit {
        section: &'static str,
        limit: usize,
        actual: usize,
    },
    NonCanonicalSchemaId {
        expected: u32,
        found: u32,
    },
    NonCanonicalConstantId {
        expected: u32,
        found: u32,
    },
    UnknownOperation {
        operation: u32,
    },
    NonCanonicalOperationTable,
    RequirementTableMismatch,
    InvalidWireTag {
        section: &'static str,
        tag: u8,
    },
}

impl From<MechError> for ArtifactBytecodeError {
    fn from(error: MechError) -> Self {
        Self::CoreBytecode(error)
    }
}
impl From<serde_json::Error> for ArtifactBytecodeError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}
impl From<SemanticModelError> for ArtifactBytecodeError {
    fn from(error: SemanticModelError) -> Self {
        Self::Semantic(error)
    }
}
impl From<SnapshotValueError> for ArtifactBytecodeError {
    fn from(error: SnapshotValueError) -> Self {
        Self::Snapshot(error)
    }
}
impl From<ArtifactBuildError> for ArtifactBytecodeError {
    fn from(error: ArtifactBuildError) -> Self {
        Self::Artifact(error)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireInput {
    input: u32,
    name: String,
    slot: u32,
    schema: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireSlot {
    slot: u32,
    schema: u32,
    role: u8,
    initializer: Option<WireSource>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    state_unit: Option<[u8; 32]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opaque_state: Option<[u8; 32]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    observation_unit: Option<[u8; 32]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    callback: Option<super::CallbackSelector>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sample_producer: Option<(String, String)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sample_activation: Option<(String, String)>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sample_at_use: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    sample_compositions: Vec<(String, String)>,
}

fn wire_graph_revision(slots: &[WireSlot], opaque: bool) -> u32 {
    if slots.iter().any(|s| !s.sample_compositions.is_empty()) {
        COMPOSED_SAMPLE_REVISION
    } else if slots.iter().any(|s| s.sample_at_use) {
        GUARDED_SAMPLE_REVISION
    } else if slots.iter().any(|s| s.sample_activation.is_some()) {
        OBSERVATION_ACTIVATION_REVISION
    } else if slots.iter().any(|s| s.sample_producer.is_some()) {
        LIVE_SAMPLE_REVISION
    } else if opaque || slots.iter().any(|s| s.opaque_state.is_some()) {
        OPAQUE_OUTPUT_REVISION
    } else if slots
        .iter()
        .any(|s| s.role == 4 && s.observation_unit.is_some())
    {
        OUTPUT_KIND_REVISION
    } else if slots.iter().any(|s| s.callback.is_some()) {
        CALLBACK_REVISION
    } else if slots.iter().any(|s| s.observation_unit.is_some()) {
        OBSERVATION_UNIT_REVISION
    } else if slots.iter().any(|s| s.state_unit.is_some()) {
        UNIT_GRAPH_REVISION
    } else {
        WIRE_GRAPH_REVISION
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum WireProducer {
    Input(u32),
    NodeOutput { node: u32, output_ordinal: u16 },
    Output { output: u32, source: WireSource },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireNode {
    node: u32,
    body: WireNodeBody,
    input_start: u32,
    input_end: u32,
    output_start: u32,
    output_end: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum WireNodeBody {
    Operation {
        operation: u32,
        contract: u32,
        requirement: Option<u32>,
    },
    Comprehension(WireComprehensionDeclaration),
    Match(WireMatchDeclaration),
    Activation(WireMatchDeclaration),
    Trigger(Box<[super::TriggerOp]>),
    Fsm {
        machine: String,
        arguments: Box<[(Option<String>, u16)]>,
        stages: Box<[WireFsmStage]>,
    },
    Iteration(WireIterationDeclaration),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireIterationDeclaration {
    count: WireIterationCount,
    seed: u16,
    captures: Box<[(u16, u32, bool)]>,
    carrier: u32,
    body: WireControlBlock,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum WireIterationCount {
    Literal(u64),
    Elements(WireElementCounts),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireElementCounts {
    elements: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireMatchDeclaration {
    scrutinee: u16,
    partial: bool,
    captures: Box<[(u16, u32, bool)]>,
    arms: Box<[WireMatchArm]>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireFsmStage {
    kind: u8,
    value: WireFsmValue,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum WireFsmValue {
    Input(u16),
    Tuple(Box<[WireFsmValue]>),
    Array(Box<[WireFsmValue]>),
    AtomStruct {
        name: String,
        items: Box<[WireFsmValue]>,
    },
    TupleStruct {
        name: String,
        items: Box<[WireFsmValue]>,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum WireComprehensionValue {
    Constant(u32),
    Input(u16),
    Local(u32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum WireCollectionPattern {
    Wildcard,
    Bind {
        local: u32,
        schema: u32,
    },
    Equal(WireComprehensionValue),
    Enum {
        ordinal: u32,
        payload: Option<Box<WireCollectionPattern>>,
    },
    Tuple(Box<[WireCollectionPattern]>),
    Array {
        prefix: Box<[WireCollectionPattern]>,
        rest: Option<Box<WireCollectionPattern>>,
        suffix: Box<[WireCollectionPattern]>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum WireComprehensionStep {
    Generator {
        source: WireComprehensionValue,
        pattern: WireCollectionPattern,
    },
    Filter(WireComprehensionValue),
    Operation {
        local: u32,
        body: WireControlOperationBody,
        inputs: Box<[WireComprehensionValue]>,
        schema: u32,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireComprehensionDeclaration {
    id: u32,
    kind: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rows: Option<WireMatrixBlockRows>,
    steps: Box<[WireComprehensionStep]>,
    yield_value: WireComprehensionValue,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum WireMatrixBlockRows {
    InferOrZero,
    Fixed(u64),
    InputMatrixElements { input: u16 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireMatchArm {
    pattern: WirePattern,
    guard: Option<WireControlBlock>,
    body: WireControlBlock,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum WirePattern {
    Literal(u32),
    Wildcard,
    Bind,
    Structural(WireStructuralMatchPattern),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum WireMatchPatternValue {
    Literal(u32),
    Binding(u32),
    Input(u16),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum WireStructuralMatchPattern {
    Wildcard,
    Bind {
        local: u32,
        schema: u32,
    },
    Equal(WireMatchPatternValue),
    Enum {
        ordinal: u32,
        payload: Option<Box<WireStructuralMatchPattern>>,
    },
    Tuple(Box<[WireStructuralMatchPattern]>),
    Array {
        prefix: Box<[WireStructuralMatchPattern]>,
        rest: Option<Box<WireStructuralMatchPattern>>,
        suffix: Box<[WireStructuralMatchPattern]>,
    },
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum WireControlParameterSource {
    Scrutinee,
    PatternBinding(u32),
    Capture(u16),
    IterationCarrier,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireControlBlock {
    id: u32,
    parameters: Box<[(WireControlParameterSource, u32)]>,
    operations: Box<[WireControlOperation]>,
    yield_value: WireControlValue,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireControlOperation {
    node: u32,
    body: WireControlOperationBody,
    inputs: Box<[WireControlValue]>,
    schema: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum WireControlOperationBody {
    Operation {
        operation: u32,
        contract: u32,
    },
    Match(WireMatchDeclaration),
    Comprehension(WireComprehensionDeclaration),
    Recur(u8),
    Assert,
    /// A lexical check on a linked producer. The enclosing turn supplies
    /// the witness. No sampled payload is copied into the operation.
    RequireCurrent(Box<(String, String)>),

    Suspend,
    Publish,
    Iteration(WireIterationDeclaration),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum WireControlValue {
    Constant(u32),
    Parameter { block: u32, ordinal: u16 },
    Local { block: u32, node: u32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireGraph {
    revision: u32,
    // Bind the complete projection and state contract to the graph, even
    // when more than one slot or output is opaque.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opaque_revision: Option<[u8; 32]>,
    requirements: Box<[WireRequirement]>,
    nodes: Box<[WireNode]>,
    #[serde(
        default,
        skip_serializing_if = "<[WireSourceNominalDeclaration]>::is_empty"
    )]
    source_nominal_declarations: Box<[WireSourceNominalDeclaration]>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WireSourceNominalDeclaration {
    document_id: u64,
    relative_path: Box<[String]>,
    schema: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireRequirement {
    kind: u8,
    host_name: Option<String>,
    base_uri: Option<String>,
    path: Option<String>,
    context_name: Option<String>,
    operation: Option<String>,
    intent: Option<u8>,
    delivery: Option<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum WireSource {
    Constant(u32),
    Slot(u32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum WireBinding {
    Input {
        id: u32,
        node: u32,
        port_ordinal: u16,
        source: WireSource,
    },
    Output {
        id: u32,
        node: u32,
        port_ordinal: u16,
        target: u32,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireOutput {
    output: u32,
    name: String,
    source: u32,
    schema: u32,
    // Keep optional extensions at the end so ordinary JSON output declarations
    // retain their canonical field order; the default admits older artifacts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    interactive_binding: Option<WireInteractiveSymbolBinding>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    opaque_kind: Option<[u8; 32]>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireInteractiveSymbolBinding {
    lexical_name: String,
    artifact_source: WireSource,
    storage: u32,
    output: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireConstraint {
    constraint: u32,
    #[serde(default)]
    name: String,
    operation: u32,
    contract: u32,
    inputs: Box<[WireSource]>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
struct WireOperation {
    module_path: Box<[String]>,
    operation_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WireComputeRegion {
    name: String,
    placement: u8,
    nodes: Box<[u32]>,
}

pub fn encode_program_artifact_bytecode_v1(
    artifact: &ProgramArtifact,
) -> Result<Vec<u8>, ArtifactBytecodeError> {
    let sections = encode_program_artifact_sections(artifact)?;
    let program = BytecodeProgram {
        register_count: 0,
        constants: Vec::new(),
        symbols: BTreeMap::new(),
        mutable_symbols: BTreeSet::new(),
        instructions: Vec::new(),
        dictionary: BTreeMap::new(),
        requirements: artifact
            .requirements()
            .iter()
            .map(|(_, requirement)| requirement.clone())
            .collect(),
    };
    Ok(write_bytecode_with_artifact(&program, &sections)?)
}

pub fn encode_program_artifact_sections(
    artifact: &ProgramArtifact,
) -> Result<BytecodeArtifactSections, ArtifactBytecodeError> {
    let schemas = schema_drafts(artifact.schemas());
    let constants = constant_drafts(artifact.constants(), artifact.schemas())?;
    let (operations, operation_ids) = operation_table(artifact);
    let slots = artifact
        .slots()
        .iter()
        .map(|slot| WireSlot {
            slot: slot.slot.get(),
            schema: slot.schema.get(),
            role: match slot.role {
                SlotRole::Input => 1,
                SlotRole::State => 2,
                SlotRole::Derived => 3,
                SlotRole::Output => 4,
            },
            state_unit: match artifact.slot_units().get(&slot.slot) {
                Some(&super::SemanticIdentity::Public(key)) if slot.role == SlotRole::State => {
                    Some(key)
                }
                _ => None,
            },
            opaque_state: match artifact.slot_units().get(&slot.slot) {
                Some(&super::SemanticIdentity::Opaque(key)) => Some(key),
                _ => None,
            },
            callback: artifact.callback_selectors().get(&slot.slot).cloned(),
            sample_producer: artifact
                .sample_producers()
                .get(&slot.slot)
                .map(|r| r.producer.clone()),
            sample_at_use: artifact.sample_at_use(slot.slot),
            sample_compositions: artifact
                .sample_producers()
                .get(&slot.slot)
                .map(|r| r.compositions.iter().cloned().collect())
                .unwrap_or_default(),
            sample_activation: artifact
                .sample_producers()
                .get(&slot.slot)
                .and_then(|r| r.activation.clone()),
            observation_unit: artifact
                .slot_unit_key(slot.slot)
                .filter(|_| matches!(slot.role, SlotRole::Derived | SlotRole::Output)),
            initializer: slot.initializer.map(|initializer| match initializer {
                InitializerReference::Constant(constant) => WireSource::Constant(constant.get()),
                InitializerReference::Activation(slot) => WireSource::Slot(slot.get()),
            }),
        })
        .collect::<Vec<_>>();
    let revision = if artifact.nodes().iter().any(|node| matches!(&node.body,
        super::ExecutableNodeBody::Trigger(ops) if ops.iter().filter(|op| matches!(op, super::TriggerOp::Or)).nth(1).is_some()
    )) {
        SHARED_SCHEMA_REVISION
    } else if artifact
        .nodes()
        .iter()
        .any(|n| matches!(n.body, super::ExecutableNodeBody::Trigger(_)))
    {
        TRIGGER_REVISION
    } else {
        wire_graph_revision(&slots, !artifact.opaque_outputs().is_empty())
    };
    let producers = artifact
        .slots()
        .iter()
        .map(|slot| match slot.producer {
            ProducerReference::Input(input) => WireProducer::Input(input.get()),
            ProducerReference::NodeOutput {
                node,
                output_ordinal,
            } => WireProducer::NodeOutput {
                node: node.get(),
                output_ordinal,
            },
            ProducerReference::Output { output, source } => WireProducer::Output {
                output: output.get(),
                source: source_to_wire(source),
            },
        })
        .collect::<Vec<_>>();
    Ok(BytecodeArtifactSections {
        schemas: if revision == SHARED_SCHEMA_REVISION {
            shared_schemas::write(&schemas)?
        } else {
            encode(&schemas)?
        },
        constants: encode(&constants)?,
        inputs: encode(
            &artifact
                .inputs()
                .iter()
                .map(|input| WireInput {
                    input: input.input.get(),
                    name: input.name.clone(),
                    slot: input.slot.get(),
                    schema: input.schema.get(),
                })
                .collect::<Vec<_>>(),
        )?,
        slots: encode(&slots)?,
        producers: encode(&producers)?,
        nodes: encode(&WireGraph {
            revision,
            opaque_revision: (revision >= OPAQUE_OUTPUT_REVISION)
                .then(|| *artifact.revision().as_bytes()),
            requirements: artifact
                .requirements()
                .iter()
                .map(|(_, requirement)| wire_requirement(requirement))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            nodes: artifact
                .nodes()
                .iter()
                .map(|node| WireNode {
                    node: node.node.get(),
                    body: wire_node_body(&node.body, &operation_ids),
                    input_start: node.input_bindings.start,
                    input_end: node.input_bindings.end,
                    output_start: node.output_bindings.start,
                    output_end: node.output_bindings.end,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            source_nominal_declarations: artifact
                .source_nominal_declarations()
                .iter()
                .map(|declaration| WireSourceNominalDeclaration {
                    document_id: declaration.document_id,
                    relative_path: declaration.relative_path.clone(),
                    schema: declaration.schema.get(),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        })?,
        bindings: encode(
            &artifact
                .bindings()
                .iter()
                .map(wire_binding)
                .collect::<Vec<_>>(),
        )?,
        outputs: encode(
            &artifact
                .outputs()
                .iter()
                .map(|output| WireOutput {
                    output: output.output.get(),
                    name: output.name.clone(),
                    opaque_kind: artifact.opaque_output_key(output.output),
                    interactive_binding: output.interactive_binding.as_ref().map(|binding| {
                        WireInteractiveSymbolBinding {
                            lexical_name: binding.lexical_name.clone(),
                            artifact_source: wire_source(binding.artifact_source),
                            storage: binding.storage.get(),
                            output: binding.output.get(),
                        }
                    }),
                    source: output.source.get(),
                    schema: output.schema.get(),
                })
                .collect::<Vec<_>>(),
        )?,
        integrity_constraints: encode(
            &artifact
                .constraints()
                .iter()
                .map(|constraint| WireConstraint {
                    constraint: constraint.constraint.get(),
                    name: constraint.name.clone(),
                    operation: operation_ids[&constraint.operation],
                    contract: constraint.contract.get(),
                    inputs: constraint.inputs.iter().copied().map(wire_source).collect(),
                })
                .collect::<Vec<_>>(),
        )?,
        operations: encode(&operations)?,
        operation_contracts: artifact
            .contracts()
            .canonical_bytes()
            .map_err(ArtifactBuildError::from)?
            .into_vec(),
        compute_regions: if artifact.compute_regions().is_empty() {
            Vec::new()
        } else {
            encode(
                &artifact
                    .compute_regions()
                    .iter()
                    .map(|region| WireComputeRegion {
                        name: region.name.to_string(),
                        placement: match region.placement {
                            ComputePlacement::Compute => 1,
                            ComputePlacement::Cpu => 2,
                            ComputePlacement::Gpu => 3,
                        },
                        nodes: region.nodes.iter().map(|node| node.get()).collect(),
                    })
                    .collect::<Vec<_>>(),
            )?
        },
    })
}

pub fn decode_program_artifact_bytecode_v1(
    bytes: &[u8],
) -> Result<ProgramArtifact, ArtifactBytecodeError> {
    let parsed =
        mech_core::CanonicalArtifactBytecode::from_bytes(bytes).map_err(|error| match error {
            mech_core::CanonicalArtifactBytecodeError::CoreBytecode(error) => {
                ArtifactBytecodeError::CoreBytecode(error)
            }
            mech_core::CanonicalArtifactBytecodeError::MissingArtifactSections => {
                ArtifactBytecodeError::MissingArtifactSections
            }
            mech_core::CanonicalArtifactBytecodeError::ParallelLegacyExecutionAuthority {
                sections,
            } => ArtifactBytecodeError::ParallelLegacyExecutionAuthority { sections },
        })?;
    decode_program_artifact_sections_with_requirements(
        &parsed.artifact,
        Some(parsed.requirements),
        ArtifactDecodeLimits::default(),
    )
}

pub fn decode_program_artifact_sections(
    sections: &BytecodeArtifactSections,
) -> Result<ProgramArtifact, ArtifactBytecodeError> {
    decode_program_artifact_sections_with_limits(sections, ArtifactDecodeLimits::default())
}

pub fn decode_program_artifact_sections_with_limits(
    sections: &BytecodeArtifactSections,
    limits: ArtifactDecodeLimits,
) -> Result<ProgramArtifact, ArtifactBytecodeError> {
    decode_program_artifact_sections_with_requirements(sections, None, limits)
}

fn decode_program_artifact_sections_with_requirements(
    sections: &BytecodeArtifactSections,
    requirements: Option<Vec<ApplicationRequirement>>,
    limits: ArtifactDecodeLimits,
) -> Result<ProgramArtifact, ArtifactBytecodeError> {
    decode_program_artifact_sections_owned(sections, requirements, limits)
}

fn decode_program_artifact_sections_owned(
    sections: &BytecodeArtifactSections,
    requirements: Option<Vec<ApplicationRequirement>>,
    limits: ArtifactDecodeLimits,
) -> Result<ProgramArtifact, ArtifactBytecodeError> {
    if sections.is_empty() {
        return Err(ArtifactBytecodeError::MissingArtifactSections);
    }
    validate_section_bytes(sections, limits)?;
    let shared = sections
        .schemas
        .iter()
        .copied()
        .find(|b| !b.is_ascii_whitespace())
        == Some(b'{');
    let schema_drafts: Vec<SchemaDraft> = if shared {
        shared_schemas::read(&sections.schemas, limits)?
    } else {
        decode_vec("schemas", &sections.schemas, limits.max_schemas)?
    };
    let schemas = finalize_schemas(schema_drafts)?;
    let value_drafts: Vec<ValueDraft> =
        decode_vec("constants", &sections.constants, limits.max_constants)?;
    let constants = finalize_constants(
        value_drafts,
        &schemas,
        limits.max_constant_canonicalization_work,
    )?;
    let contract_count = sections
        .operation_contracts
        .get(..4)
        .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()) as usize)
        .ok_or(ArtifactBytecodeError::InvalidWireTag {
            section: "operation contracts",
            tag: 0,
        })?;
    if contract_count > limits.max_contracts {
        return Err(ArtifactBytecodeError::SectionItemLimit {
            section: "operation contracts",
            limit: limits.max_contracts,
            actual: contract_count,
        });
    }
    let contracts = OperationContractTable::from_canonical_bytes(&sections.operation_contracts)
        .map_err(ArtifactBuildError::from)?;
    let operations: Vec<WireOperation> =
        decode_vec("operations", &sections.operations, limits.max_operations)?;
    let inputs: Vec<WireInput> = decode_vec("inputs", &sections.inputs, limits.max_inputs)?;
    let slots: Vec<WireSlot> = decode_vec("slots", &sections.slots, limits.max_slots)?;
    let producers: Vec<WireProducer> =
        decode_vec("producers", &sections.producers, limits.max_slots)?;
    if slots.len() != producers.len() {
        return Err(ArtifactBytecodeError::InvalidWireTag {
            section: "producers",
            tag: 0,
        });
    }
    preflight_control_graph(&sections.nodes, &limits)?;
    // Only this already-preflighted control section uses its own finite wire
    // bound instead of serde_json's shallower generic container limit. The
    // first pass has admitted every count and the maximum lexical/wire depth.
    let mut decoder = serde_json::Deserializer::from_slice(&sections.nodes);
    decoder.disable_recursion_limit();
    let graph = WireGraph::deserialize(&mut decoder)?;
    decoder.end()?;
    let mut slot_units = BTreeMap::new();
    for slot in &slots {
        if (slot.state_unit.is_some() && slot.role != 2)
            || (slot.opaque_state.is_some() && (slot.role != 2 || slot.state_unit.is_some()))
            || (slot.observation_unit.is_some() && !matches!(slot.role, 3 | 4))
        {
            return Err(ArtifactBytecodeError::InvalidWireTag {
                section: "unit slot",
                tag: slot.role,
            });
        }
        if let Some(key) = slot.state_unit.or(slot.observation_unit) {
            slot_units.insert(CellSlotId(slot.slot), super::SemanticIdentity::Public(key));
        } else if let Some(key) = slot.opaque_state {
            slot_units.insert(CellSlotId(slot.slot), super::SemanticIdentity::Opaque(key));
        }
    }
    if slots.iter().any(|s| {
        ((s.sample_activation.is_some() || s.sample_at_use) && s.sample_producer.is_none())
            || (!s.sample_compositions.is_empty() && s.sample_activation.is_none())
            || !s.sample_compositions.windows(2).all(|w| w[0] < w[1])
    }) {
        return Err(ArtifactBytecodeError::InvalidWireTag {
            section: "observation activation without producer",
            tag: 0,
        });
    }
    let sample_producers = slots
        .iter()
        .filter_map(|s| {
            s.sample_producer.clone().map(|producer| {
                (
                    CellSlotId(s.slot),
                    super::SampleRequirement {
                        producer,
                        activation: s.sample_activation.clone(),
                        compositions: s.sample_compositions.iter().cloned().collect(),
                        at_use: s.sample_at_use,
                    },
                )
            })
        })
        .collect();
    let selectors = slots
        .iter()
        .filter_map(|s| s.callback.clone().map(|c| (CellSlotId(s.slot), c)))
        .collect::<BTreeMap<_, _>>();
    let outputs: Vec<WireOutput> = decode_vec("outputs", &sections.outputs, limits.max_outputs)?;
    let opaque_outputs = outputs
        .iter()
        .filter_map(|o| o.opaque_kind.map(|key| (OutputId(o.output), key)))
        .collect::<super::OpaqueOutputs>();
    let expected_revision = if shared {
        if !graph.nodes.iter().any(|n| {
            matches!(&n.body, WireNodeBody::Trigger(ops)
            if ops.iter().filter(|op| matches!(op, super::TriggerOp::Or)).nth(1).is_some())
        }) {
            return Err(ArtifactBytecodeError::InvalidWireTag {
                section: "shared schemas without nested trigger",
                tag: 0,
            });
        }
        SHARED_SCHEMA_REVISION
    } else if graph
        .nodes
        .iter()
        .any(|n| matches!(n.body, WireNodeBody::Trigger(_)))
    {
        TRIGGER_REVISION
    } else {
        wire_graph_revision(&slots, !opaque_outputs.is_empty())
    };
    if graph.revision != expected_revision {
        return Err(ArtifactBytecodeError::InvalidWireTag {
            section: "graph revision",
            tag: graph.revision.min(255) as u8,
        });
    }
    if graph.nodes.len() > limits.max_nodes {
        return Err(ArtifactBytecodeError::SectionItemLimit {
            section: "nodes",
            limit: limits.max_nodes,
            actual: graph.nodes.len(),
        });
    }
    if graph.requirements.len() > limits.max_requirements {
        return Err(ArtifactBytecodeError::SectionItemLimit {
            section: "application requirements",
            limit: limits.max_requirements,
            actual: graph.requirements.len(),
        });
    }
    let source_nominal_declarations = graph
        .source_nominal_declarations
        .into_vec()
        .into_iter()
        .map(|declaration| SourceNominalDeclaration {
            document_id: declaration.document_id,
            relative_path: declaration.relative_path,
            schema: SchemaId::new(declaration.schema),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    super::model::validate_source_nominal_declarations(&schemas, &source_nominal_declarations)?;
    let embedded_requirements = graph
        .requirements
        .into_vec()
        .into_iter()
        .map(requirement_from_wire)
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(requirements) = requirements {
        if requirements != embedded_requirements {
            return Err(ArtifactBytecodeError::RequirementTableMismatch);
        }
    }
    let requirements = embedded_requirements;
    let nodes = graph.nodes.into_vec();
    let bindings: Vec<WireBinding> =
        decode_vec("bindings", &sections.bindings, limits.max_bindings)?;
    let constraints: Vec<WireConstraint> = decode_vec(
        "integrity constraints",
        &sections.integrity_constraints,
        limits.max_constraints,
    )?;
    validate_operation_table(&operations, &nodes, &constraints)?;
    let operation = |id: u32| -> Result<OperationReference, ArtifactBytecodeError> {
        operations
            .get(id as usize)
            .map(|operation| OperationReference {
                module_path: operation.module_path.clone(),
                operation_name: operation.operation_name.clone(),
            })
            .ok_or(ArtifactBytecodeError::UnknownOperation { operation: id })
    };
    let mut draft = ProgramArtifactDraft {
        schemas,
        constants,
        contracts,
        requirements: ApplicationRequirementTable::from_canonical_entries(requirements)?,
        inputs: inputs
            .into_iter()
            .map(|input| InputDeclaration {
                input: InputId(input.input),
                name: input.name,
                slot: CellSlotId(input.slot),
                schema: SchemaId::new(input.schema),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        slots: slots
            .into_iter()
            .zip(producers)
            .map(|(slot, producer)| {
                Ok(SlotDeclaration {
                    slot: CellSlotId(slot.slot),
                    schema: SchemaId::new(slot.schema),
                    role: match slot.role {
                        1 => SlotRole::Input,
                        2 => SlotRole::State,
                        3 => SlotRole::Derived,
                        4 => SlotRole::Output,
                        tag => {
                            return Err(ArtifactBytecodeError::InvalidWireTag {
                                section: "slots",
                                tag,
                            });
                        }
                    },
                    producer: match producer {
                        WireProducer::Input(input) => ProducerReference::Input(InputId(input)),
                        WireProducer::NodeOutput {
                            node,
                            output_ordinal,
                        } => ProducerReference::NodeOutput {
                            node: NodeId(node),
                            output_ordinal,
                        },
                        WireProducer::Output { output, source } => ProducerReference::Output {
                            output: OutputId(output),
                            source: source_from_wire(source),
                        },
                    },
                    initializer: slot.initializer.map(|source| match source {
                        WireSource::Constant(constant) => {
                            InitializerReference::Constant(ConstantId::new(constant))
                        }
                        WireSource::Slot(slot) => {
                            InitializerReference::Activation(CellSlotId(slot))
                        }
                    }),
                })
            })
            .collect::<Result<Vec<_>, ArtifactBytecodeError>>()?
            .into_boxed_slice(),
        nodes: nodes
            .into_iter()
            .map(|node| {
                Ok(NodeDeclaration {
                    node: NodeId(node.node),
                    body: node_body_from_wire(node.body, &operation)?,
                    input_bindings: node.input_start..node.input_end,
                    output_bindings: node.output_start..node.output_end,
                })
            })
            .collect::<Result<Vec<_>, ArtifactBytecodeError>>()?
            .into_boxed_slice(),
        bindings: bindings
            .into_iter()
            .map(binding_from_wire)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        outputs: outputs
            .into_iter()
            .map(|output| OutputDeclaration {
                output: OutputId(output.output),
                name: output.name,
                interactive_binding: output.interactive_binding.map(|binding| {
                    InteractiveSymbolBinding {
                        lexical_name: binding.lexical_name,
                        artifact_source: source_from_wire(binding.artifact_source),
                        storage: CellSlotId(binding.storage),
                        output: OutputId(binding.output),
                    }
                }),
                source: CellSlotId(output.source),
                schema: SchemaId::new(output.schema),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        constraints: constraints
            .into_iter()
            .map(|constraint| {
                Ok(IntegrityConstraintDeclaration {
                    constraint: IntegrityConstraintId(constraint.constraint),
                    name: constraint.name,
                    operation: operation(constraint.operation)?,
                    contract: OperationContractId::new(constraint.contract),
                    inputs: constraint
                        .inputs
                        .into_vec()
                        .into_iter()
                        .map(source_from_wire)
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                })
            })
            .collect::<Result<Vec<_>, ArtifactBytecodeError>>()?
            .into_boxed_slice(),
        compute_regions: Box::new([]),
    };

    let wire_regions: Vec<WireComputeRegion> = if sections.compute_regions.is_empty() {
        Vec::new()
    } else {
        decode_vec(
            "compute regions",
            &sections.compute_regions,
            limits.max_compute_regions,
        )?
    };
    let mut names = BTreeSet::new();
    let mut assigned_nodes = BTreeSet::new();
    let mut compute_regions = Vec::with_capacity(wire_regions.len());
    for (region_index, region) in wire_regions.into_iter().enumerate() {
        if region.name.is_empty() || !names.insert(region.name.clone()) {
            return Err(ArtifactBytecodeError::InvalidWireTag {
                section: "compute regions",
                tag: 0,
            });
        }
        let placement = match region.placement {
            1 => ComputePlacement::Compute,
            2 => ComputePlacement::Cpu,
            3 => ComputePlacement::Gpu,
            tag => {
                return Err(ArtifactBytecodeError::InvalidWireTag {
                    section: "compute regions",
                    tag,
                });
            }
        };
        let mut previous = None;
        let nodes = region
            .nodes
            .into_vec()
            .into_iter()
            .map(|node| {
                if node as usize >= draft.nodes.len()
                    || previous.is_some_and(|previous| previous >= node)
                    || !assigned_nodes.insert(node)
                {
                    return Err(ArtifactBytecodeError::InvalidWireTag {
                        section: "compute regions",
                        tag: 0,
                    });
                }
                previous = Some(node);
                Ok(NodeId(node))
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice();
        compute_regions.push(ComputeRegionDeclaration {
            id: mech_core::ComputeRegionId::new(region_index as u32),
            name: region.name.into_boxed_str(),
            placement,
            nodes,
        });
    }
    draft.compute_regions = compute_regions.into_boxed_slice();
    let artifact = draft
        .finalize()?
        .with_source_nominal_declarations(source_nominal_declarations)?
        .with_semantic_identities(slot_units, opaque_outputs)?
        .with_sample_producers(sample_producers)?
        .with_callback_selectors(selectors)?;
    if graph.opaque_revision
        != (expected_revision >= OPAQUE_OUTPUT_REVISION).then(|| *artifact.revision().as_bytes())
    {
        return Err(ArtifactBytecodeError::InvalidWireTag {
            section: "opaque revision",
            tag: 0,
        });
    }
    Ok(artifact)
}

fn validate_operation_table(
    operations: &[WireOperation],
    nodes: &[WireNode],
    constraints: &[WireConstraint],
) -> Result<(), ArtifactBytecodeError> {
    let mut canonical = nodes
        .iter()
        .flat_map(|node| wire_operation_ids(&node.body))
        .chain(constraints.iter().map(|constraint| constraint.operation))
        .map(|id| {
            operations
                .get(id as usize)
                .map(|operation| OperationReference {
                    module_path: operation.module_path.clone(),
                    operation_name: operation.operation_name.clone(),
                })
                .ok_or(ArtifactBytecodeError::UnknownOperation { operation: id })
        })
        .collect::<Result<Vec<_>, _>>()?;
    canonical.sort();
    canonical.dedup();
    let encoded = operations
        .iter()
        .map(|operation| OperationReference {
            module_path: operation.module_path.clone(),
            operation_name: operation.operation_name.clone(),
        })
        .collect::<Vec<_>>();
    if encoded != canonical {
        return Err(ArtifactBytecodeError::NonCanonicalOperationTable);
    }
    Ok(())
}

fn artifact_section_bytes(sections: &BytecodeArtifactSections) -> [(&'static str, &[u8]); 12] {
    [
        ("schemas", &sections.schemas),
        ("constants", &sections.constants),
        ("inputs", &sections.inputs),
        ("slots", &sections.slots),
        ("producers", &sections.producers),
        ("nodes", &sections.nodes),
        ("bindings", &sections.bindings),
        ("outputs", &sections.outputs),
        ("integrity constraints", &sections.integrity_constraints),
        ("operations", &sections.operations),
        ("operation contracts", &sections.operation_contracts),
        ("compute regions", &sections.compute_regions),
    ]
}

fn validate_section_bytes(
    sections: &BytecodeArtifactSections,
    limits: ArtifactDecodeLimits,
) -> Result<(), ArtifactBytecodeError> {
    let mut total = 0usize;
    for (section, bytes) in artifact_section_bytes(sections) {
        if bytes.len() > limits.max_section_bytes {
            return Err(ArtifactBytecodeError::SectionByteLimit {
                section,
                limit: limits.max_section_bytes,
            });
        }
        total =
            total
                .checked_add(bytes.len())
                .ok_or(ArtifactBytecodeError::AggregateByteLimit {
                    limit: limits.max_total_bytes,
                })?;
        if total > limits.max_total_bytes {
            return Err(ArtifactBytecodeError::AggregateByteLimit {
                limit: limits.max_total_bytes,
            });
        }
    }
    Ok(())
}

fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, ArtifactBytecodeError> {
    Ok(serde_json::to_vec(value)?)
}

fn decode_vec<T: DeserializeOwned>(
    section: &'static str,
    bytes: &[u8],
    limit: usize,
) -> Result<Vec<T>, ArtifactBytecodeError> {
    // JSON has no trusted encoded-capacity prefix: allocations grow only with
    // bytes already admitted by the section and aggregate byte limits above.
    // Count with `IgnoredAny` before constructing the typed Vec so the item
    // limit is also enforced before any element allocation.
    let mut counter = serde_json::Deserializer::from_slice(bytes);
    if let Err(error) = (CountSequence { limit }).deserialize(&mut counter) {
        if error.to_string().contains(ITEM_LIMIT_SENTINEL) {
            return Err(ArtifactBytecodeError::SectionItemLimit {
                section,
                limit,
                actual: limit.saturating_add(1),
            });
        }
        return Err(error.into());
    }
    counter.end()?;
    let value: Vec<T> = serde_json::from_slice(bytes)?;
    debug_assert!(value.len() <= limit);
    Ok(value)
}

const ITEM_LIMIT_SENTINEL: &str = "artifact-section-item-limit";

struct CountSequence {
    limit: usize,
}

impl<'de> DeserializeSeed<'de> for CountSequence {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_seq(self)
    }
}

impl<'de> Visitor<'de> for CountSequence {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an artifact section array")
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut count = 0usize;
        while sequence.next_element::<IgnoredAny>()?.is_some() {
            if count >= self.limit {
                return Err(A::Error::custom(ITEM_LIMIT_SENTINEL));
            }
            count += 1;
        }
        Ok(())
    }
}

fn operation_table(
    artifact: &ProgramArtifact,
) -> (Vec<WireOperation>, BTreeMap<OperationReference, u32>) {
    let references = artifact.operation_references();
    let ids = references
        .iter()
        .enumerate()
        .map(|(id, operation)| {
            (
                operation.clone(),
                u32::try_from(id).expect("validated artifact operation count"),
            )
        })
        .collect();
    let operations = references
        .into_iter()
        .map(|operation| WireOperation {
            module_path: operation.module_path,
            operation_name: operation.operation_name,
        })
        .collect();
    (operations, ids)
}

fn wire_source(source: ArtifactSource) -> WireSource {
    match source {
        ArtifactSource::Constant(constant) => WireSource::Constant(constant.get()),
        ArtifactSource::Slot(slot) => WireSource::Slot(slot.get()),
    }
}

fn wire_requirement(requirement: &ApplicationRequirement) -> WireRequirement {
    match requirement {
        ApplicationRequirement::HostFunction(request) => WireRequirement {
            kind: 0,
            host_name: Some(request.name.clone()),
            base_uri: None,
            path: None,
            context_name: None,
            operation: None,
            intent: None,
            delivery: None,
        },
        ApplicationRequirement::Resource(request) => WireRequirement {
            kind: 1,
            host_name: None,
            base_uri: Some(request.base_uri.clone()),
            path: Some(request.path.clone()),
            context_name: Some(request.context_name.clone()),
            operation: Some(request.operation.clone()),
            intent: Some(request.intent as u8),
            delivery: Some(request.delivery as u8),
        },
    }
}

fn requirement_from_wire(
    requirement: WireRequirement,
) -> Result<ApplicationRequirement, ArtifactBytecodeError> {
    match requirement {
        WireRequirement {
            kind: 0,
            host_name: Some(name),
            base_uri: None,
            path: None,
            context_name: None,
            operation: None,
            intent: None,
            delivery: None,
        } => Ok(ApplicationRequirement::HostFunction(
            ExecutionHostFunctionRequest { name },
        )),
        WireRequirement {
            kind: 1,
            host_name: None,
            base_uri: Some(base_uri),
            path: Some(path),
            context_name: Some(context_name),
            operation: Some(operation),
            intent: Some(intent),
            delivery: Some(delivery),
        } => {
            let invalid_tag = |tag| ArtifactBytecodeError::InvalidWireTag {
                section: "application requirements",
                tag,
            };
            let intent = ResourceIntent::from_u8(intent).ok_or_else(|| invalid_tag(intent))?;
            let delivery =
                ResourceDelivery::from_u8(delivery).ok_or_else(|| invalid_tag(delivery))?;
            Ok(ApplicationRequirement::Resource(ExecutionResourceRequest {
                base_uri,
                path,
                context_name,
                operation,
                intent,
                delivery,
            }))
        }
        other => Err(ArtifactBytecodeError::InvalidWireTag {
            section: "application requirements",
            tag: other.kind,
        }),
    }
}

fn source_from_wire(source: WireSource) -> ArtifactSource {
    match source {
        WireSource::Constant(constant) => ArtifactSource::Constant(ConstantId::new(constant)),
        WireSource::Slot(slot) => ArtifactSource::Slot(CellSlotId(slot)),
    }
}

fn source_to_wire(source: ArtifactSource) -> WireSource {
    match source {
        ArtifactSource::Constant(constant) => WireSource::Constant(constant.get()),
        ArtifactSource::Slot(slot) => WireSource::Slot(slot.get()),
    }
}

fn wire_binding(binding: &BindingDeclaration) -> WireBinding {
    match binding {
        BindingDeclaration::Input {
            id,
            node,
            port_ordinal,
            source,
        } => WireBinding::Input {
            id: id.get(),
            node: node.get(),
            port_ordinal: *port_ordinal,
            source: wire_source(*source),
        },
        BindingDeclaration::Output {
            id,
            node,
            port_ordinal,
            target,
        } => WireBinding::Output {
            id: id.get(),
            node: node.get(),
            port_ordinal: *port_ordinal,
            target: target.get(),
        },
    }
}

fn binding_from_wire(binding: WireBinding) -> BindingDeclaration {
    match binding {
        WireBinding::Input {
            id,
            node,
            port_ordinal,
            source,
        } => BindingDeclaration::Input {
            id: BindingId(id),
            node: NodeId(node),
            port_ordinal,
            source: source_from_wire(source),
        },
        WireBinding::Output {
            id,
            node,
            port_ordinal,
            target,
        } => BindingDeclaration::Output {
            id: BindingId(id),
            node: NodeId(node),
            port_ordinal,
            target: CellSlotId(target),
        },
    }
}

fn schema_drafts(table: &SchemaTable) -> Vec<SchemaDraft> {
    (0..table.len())
        .map(|index| {
            let schema = table.get(SchemaId::new(index as u32)).unwrap();
            SchemaDraft {
                dimension_parameters: schema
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
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                body: schema.body().clone(),
            }
        })
        .collect()
}

fn finalize_schemas(drafts: Vec<SchemaDraft>) -> Result<SchemaTable, ArtifactBytecodeError> {
    let mut builder = SchemaTableBuilder::new();
    let mut handles = Vec::with_capacity(drafts.len());
    for draft in drafts {
        handles.push(builder.insert(draft.finalize()?)?);
    }
    let build = builder.finish()?;
    for (expected, handle) in handles.into_iter().enumerate() {
        let found = build.resolve(handle)?.get();
        if found != expected as u32 {
            return Err(ArtifactBytecodeError::NonCanonicalSchemaId {
                expected: expected as u32,
                found,
            });
        }
    }
    Ok(build.into_parts().0)
}

fn constant_drafts(
    constants: &ConstantStore,
    schemas: &SchemaTable,
) -> Result<Vec<ValueDraft>, ArtifactBytecodeError> {
    (0..constants.len())
        .map(|index| {
            let id = ConstantId::new(index as u32);
            value_draft(id, constants.get(id).unwrap(), schemas)
        })
        .collect()
}

fn finalize_constants(
    drafts: Vec<ValueDraft>,
    schemas: &SchemaTable,
    canonicalization_work_limit: u64,
) -> Result<ConstantStore, ArtifactBytecodeError> {
    // One shared allowance covers every recursively nested set/map constant
    // in the artifact. Untrusted bytecode cannot restart the normalization
    // budget for each constant or defer an insertion-shift failure until
    // after an unbounded amount of decode-time work.
    let budget = SnapshotCanonicalizationBudget::new(canonicalization_work_limit);
    let validation = SnapshotValidationContext::new(schemas).with_canonicalization_budget(&budget);
    let mut builder = ConstantStoreBuilder::new(schemas);
    let mut handles = Vec::with_capacity(drafts.len());
    for draft in drafts {
        handles.push(builder.insert(draft.finalize(&validation)?)?);
    }
    let build = builder.finish()?;
    for (expected, handle) in handles.into_iter().enumerate() {
        let found = build.resolve(handle)?.get();
        if found != expected as u32 {
            return Err(ArtifactBytecodeError::NonCanonicalConstantId {
                expected: expected as u32,
                found,
            });
        }
    }
    Ok(build.into_parts().0)
}

fn value_draft(
    _constant: ConstantId,
    value: &Value,
    schemas: &SchemaTable,
) -> Result<ValueDraft, ArtifactBytecodeError> {
    let schema = schemas
        .get(value.schema())
        .ok_or(ArtifactBytecodeError::Artifact(
            ArtifactBuildError::UnknownSchema {
                schema: value.schema(),
            },
        ))?;
    Ok(ValueDraft {
        schema: value.schema(),
        shape_values: value.shape().parameter_values().to_vec().into_boxed_slice(),
        data: mech_core::snapshot::canonical_snapshot_data_draft_in(
            schema.body(),
            value.data(),
            schemas,
        )?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::snapshot::{MapEntryDraft, ValueDataDraft};
    use mech_core::{CardinalitySpec, IntegerWidth, SchemaBody};

    fn schema_table(body: SchemaBody) -> (SchemaTable, SchemaId) {
        let mut builder = SchemaTableBuilder::new();
        let handle = builder
            .insert(
                SchemaDraft {
                    dimension_parameters: Box::new([]),
                    body,
                }
                .finalize()
                .unwrap(),
            )
            .unwrap();
        let build = builder.finish().unwrap();
        let schema = build.resolve(handle).unwrap();
        let (schemas, _) = build.into_parts();
        (schemas, schema)
    }

    fn draft(schema: SchemaId, data: ValueDataDraft) -> ValueDraft {
        ValueDraft {
            schema,
            shape_values: Box::new([]),
            data,
        }
    }

    fn assert_work_limit(error: ArtifactBytecodeError, limit: u64) {
        assert!(matches!(
            error,
            ArtifactBytecodeError::Snapshot(
                SnapshotValueError::CanonicalizationWorkLimitExceededV1 { limit: found }
            ) if found == limit
        ));
    }

    #[test]
    fn dynamic_constant_projection_rebinds_foreign_nominal_schema_ids() {
        use mech_core::snapshot::CompositeSnapshotConstructor;
        use std::sync::Arc;
        let atom = |name: &str| {
            SchemaBody::Atom(mech_core::NominalKey::from_path(
                mech_core::NominalKind::Atom,
                &mech_core::CanonicalNominalPath::new(vec![name.to_owned()]).unwrap(),
            ))
        };
        let tuple = SchemaBody::Tuple(vec![SchemaBody::Dynamic].into_boxed_slice());
        let arena = |bodies: Vec<SchemaBody>| {
            let mut builder = SchemaTableBuilder::new();
            for body in bodies {
                builder
                    .insert(
                        SchemaDraft {
                            body,
                            dimension_parameters: Box::new([]),
                        }
                        .finalize()
                        .unwrap(),
                    )
                    .unwrap();
            }
            Arc::new(builder.finish().unwrap().into_parts().0)
        };
        let target = arena(vec![
            atom("ready"),
            atom("other"),
            atom("third"),
            tuple.clone(),
        ]);
        let outer = |child: Value, schemas: &Arc<SchemaTable>| {
            let child_id = schemas.find_by_key(child.schema_key()).unwrap();
            let tuple_schema = SchemaDraft {
                body: tuple.clone(),
                dimension_parameters: Box::new([]),
            }
            .finalize()
            .unwrap();
            let id = schemas.find_by_key(tuple_schema.key()).unwrap();
            CompositeSnapshotConstructor::bind(
                id,
                schemas
                    .get(id)
                    .unwrap()
                    .instantiate_shape(Box::new([]))
                    .unwrap(),
                &[(child_id, child.shape().clone())],
                Arc::clone(schemas),
            )
            .unwrap()
            .construct(vec![child].into_boxed_slice(), None)
            .unwrap()
        };
        let mut shifted = 0;
        for name in ["ready", "other", "third"] {
            let (foreign, id) = schema_table(atom(name));
            let child = draft(id, ValueDataDraft::Atom)
                .finalize(&SnapshotValidationContext::new(&foreign))
                .unwrap();
            if target.find_by_key(child.schema_key()).unwrap() != child.schema() {
                shifted += 1;
            }
            let foreign = arena(vec![atom(name), tuple.clone()]);
            let foreign_id = foreign.find_by_key(child.schema_key()).unwrap();
            let nested_child = child.rebind(foreign_id, child.shape(), &foreign).unwrap();
            for original in [
                outer(child, &target),
                outer(outer(nested_child, &foreign), &target),
            ] {
                let expected = original.canonical_snapshot_bytes(&target).unwrap();
                let missing = arena(vec![tuple.clone()]);
                assert!(
                    mech_core::snapshot::canonical_snapshot_data_draft_in(
                        &tuple,
                        original.data(),
                        &missing,
                    )
                    .is_err(),
                    "missing dynamic schema keys must fail closed"
                );
                let mut builder = ConstantStoreBuilder::new(&target);
                builder.insert(original).unwrap();
                let constants = builder.finish().unwrap().into_parts().0;
                let bytes = encode(&constant_drafts(&constants, &target).unwrap()).unwrap();
                let drafts = decode_vec("constants", &bytes, 1).unwrap();
                let decoded =
                    finalize_constants(drafts, &target, DEFAULT_MAX_CONSTANT_CANONICALIZATION_WORK)
                        .unwrap();
                assert_eq!(
                    decoded
                        .get(ConstantId::new(0))
                        .unwrap()
                        .canonical_snapshot_bytes(&target)
                        .unwrap(),
                    expected
                );
            }
        }
        assert!(
            shifted >= 2,
            "exercise compatible nominal ordinals from different arenas"
        );
    }

    #[test]
    fn artifact_constant_finalization_has_one_fail_closed_budget() {
        let cardinality = CardinalitySpec::Dynamic { upper_bound: None };
        let (set_schemas, set_schema) = schema_table(SchemaBody::Set {
            element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
            cardinality: cardinality.clone(),
        });
        let descending_set = ValueDataDraft::Set(
            (0_u64..1_024)
                .rev()
                .map(ValueDataDraft::U64)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        );
        assert_work_limit(
            finalize_constants(
                vec![draft(set_schema, descending_set)],
                &set_schemas,
                DEFAULT_MAX_CONSTANT_CANONICALIZATION_WORK,
            )
            .unwrap_err(),
            DEFAULT_MAX_CONSTANT_CANONICALIZATION_WORK,
        );

        let (map_schemas, map_schema) = schema_table(SchemaBody::Map {
            key: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
            value: Box::new(SchemaBody::Bool),
            cardinality,
        });
        let descending_map = ValueDataDraft::Map(
            (0_u64..1_024)
                .rev()
                .map(|key| MapEntryDraft {
                    items: vec![ValueDataDraft::U64(key), ValueDataDraft::Bool(true)]
                        .into_boxed_slice(),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        );
        assert_work_limit(
            finalize_constants(
                vec![draft(map_schema, descending_map)],
                &map_schemas,
                DEFAULT_MAX_CONSTANT_CANONICALIZATION_WORK,
            )
            .unwrap_err(),
            DEFAULT_MAX_CONSTANT_CANONICALIZATION_WORK,
        );

        // The allowance belongs to the artifact, not to each constant. Four
        // ascending keys consume three comparisons; two constants cannot each
        // restart a five-unit decode allowance.
        let ascending = |start| {
            ValueDataDraft::Set(
                (start..start + 4)
                    .map(ValueDataDraft::U64)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            )
        };
        assert_work_limit(
            finalize_constants(
                vec![
                    draft(set_schema, ascending(0)),
                    draft(set_schema, ascending(4)),
                ],
                &set_schemas,
                5,
            )
            .unwrap_err(),
            5,
        );
    }
}

fn wire_control_value(value: super::ControlValue) -> WireControlValue {
    match value {
        super::ControlValue::Constant(id) => WireControlValue::Constant(id.get()),
        super::ControlValue::Parameter { block, ordinal } => WireControlValue::Parameter {
            block: block.0,
            ordinal,
        },
        super::ControlValue::Local { block, node } => WireControlValue::Local {
            block: block.0,
            node,
        },
    }
}

fn control_value_from_wire(value: WireControlValue) -> super::ControlValue {
    match value {
        WireControlValue::Constant(id) => super::ControlValue::Constant(ConstantId::new(id)),
        WireControlValue::Parameter { block, ordinal } => super::ControlValue::Parameter {
            block: super::ControlBlockId(block),
            ordinal,
        },
        WireControlValue::Local { block, node } => super::ControlValue::Local {
            block: super::ControlBlockId(block),
            node,
        },
    }
}

fn wire_control_block(
    block: &super::ControlBlock,
    operations: &BTreeMap<OperationReference, u32>,
) -> WireControlBlock {
    WireControlBlock {
        id: block.id.0,
        parameters: block
            .parameters
            .iter()
            .map(|parameter| {
                (
                    match parameter.source {
                        super::ControlParameterSource::Scrutinee => {
                            WireControlParameterSource::Scrutinee
                        }
                        super::ControlParameterSource::PatternBinding(local) => {
                            WireControlParameterSource::PatternBinding(local)
                        }
                        super::ControlParameterSource::Capture(index) => {
                            WireControlParameterSource::Capture(index)
                        }
                        super::ControlParameterSource::IterationCarrier => {
                            WireControlParameterSource::IterationCarrier
                        }
                    },
                    parameter.schema.get(),
                )
            })
            .collect(),
        operations: block
            .operations
            .iter()
            .map(|operation| WireControlOperation {
                node: operation.node,
                body: wire_control_operation_body(&operation.body, operations),
                schema: operation.schema.get(),
                inputs: operation
                    .inputs
                    .iter()
                    .copied()
                    .map(wire_control_value)
                    .collect(),
            })
            .collect(),
        yield_value: wire_control_value(block.yield_value),
    }
}

fn wire_control_operation_body(
    body: &super::ControlOperationBody,
    operations: &BTreeMap<OperationReference, u32>,
) -> WireControlOperationBody {
    match body {
        super::ControlOperationBody::Operation {
            operation,
            contract,
        } => WireControlOperationBody::Operation {
            operation: operations[operation],
            contract: contract.get(),
        },
        super::ControlOperationBody::Match(control) => {
            WireControlOperationBody::Match(wire_match(control, operations))
        }
        super::ControlOperationBody::Comprehension(control) => {
            WireControlOperationBody::Comprehension(wire_comprehension(control, operations))
        }
        super::ControlOperationBody::Recur(ancestor) => WireControlOperationBody::Recur(*ancestor),
        super::ControlOperationBody::Assert => WireControlOperationBody::Assert,
        super::ControlOperationBody::RequireCurrent(id) => {
            WireControlOperationBody::RequireCurrent(id.clone())
        }

        super::ControlOperationBody::Suspend => WireControlOperationBody::Suspend,
        super::ControlOperationBody::Publish => WireControlOperationBody::Publish,
        super::ControlOperationBody::Iteration(control) => {
            WireControlOperationBody::Iteration(wire_iteration(control, operations))
        }
    }
}

fn wire_iteration(
    control: &super::IterationDeclaration,
    operations: &BTreeMap<OperationReference, u32>,
) -> WireIterationDeclaration {
    WireIterationDeclaration {
        count: match control.count {
            super::IterationCount::Literal(count) => WireIterationCount::Literal(count),
            super::IterationCount::Elements { input } => {
                WireIterationCount::Elements(WireElementCounts { elements: input })
            }
        },
        seed: control.seed,
        captures: control
            .captures
            .iter()
            .map(|capture| {
                (
                    capture.input,
                    capture.schema.get(),
                    capture.freeze_on_suspend,
                )
            })
            .collect(),
        carrier: control.carrier.get(),
        body: wire_control_block(&control.body, operations),
    }
}

fn wire_comprehension(
    control: &super::ComprehensionDeclaration,
    operations: &BTreeMap<OperationReference, u32>,
) -> WireComprehensionDeclaration {
    WireComprehensionDeclaration {
        id: control.id.0,
        kind: match control.kind {
            super::ComprehensionKind::Matrix => 0,
            super::ComprehensionKind::Set => 1,
            super::ComprehensionKind::MatrixPreserveShape => 2,
            super::ComprehensionKind::MatrixHorizontalBlocks { .. } => 3,
        },
        rows: match control.kind {
            super::ComprehensionKind::MatrixHorizontalBlocks { rows } => Some(match rows {
                super::MatrixBlockRows::InferOrZero => WireMatrixBlockRows::InferOrZero,
                super::MatrixBlockRows::Fixed(rows) => WireMatrixBlockRows::Fixed(rows),
                super::MatrixBlockRows::InputMatrixElements { input } => {
                    WireMatrixBlockRows::InputMatrixElements { input }
                }
            }),
            _ => None,
        },
        steps: control
            .steps
            .iter()
            .map(|step| match step {
                super::ComprehensionStep::Generator { source, pattern } => {
                    WireComprehensionStep::Generator {
                        source: wire_comprehension_value(*source),
                        pattern: wire_collection_pattern(pattern),
                    }
                }
                super::ComprehensionStep::Filter(value) => {
                    WireComprehensionStep::Filter(wire_comprehension_value(*value))
                }
                super::ComprehensionStep::Operation(operation) => {
                    WireComprehensionStep::Operation {
                        local: operation.local,
                        body: wire_control_operation_body(&operation.body, operations),
                        inputs: operation
                            .inputs
                            .iter()
                            .copied()
                            .map(wire_comprehension_value)
                            .collect(),
                        schema: operation.schema.get(),
                    }
                }
            })
            .collect(),
        yield_value: wire_comprehension_value(control.yield_value),
    }
}

fn wire_comprehension_value(value: super::ComprehensionValue) -> WireComprehensionValue {
    match value {
        super::ComprehensionValue::Constant(id) => WireComprehensionValue::Constant(id.get()),
        super::ComprehensionValue::Input(ordinal) => WireComprehensionValue::Input(ordinal),
        super::ComprehensionValue::Local(local) => WireComprehensionValue::Local(local),
    }
}
fn comprehension_value_from_wire(value: WireComprehensionValue) -> super::ComprehensionValue {
    match value {
        WireComprehensionValue::Constant(id) => {
            super::ComprehensionValue::Constant(ConstantId::new(id))
        }
        WireComprehensionValue::Input(ordinal) => super::ComprehensionValue::Input(ordinal),
        WireComprehensionValue::Local(local) => super::ComprehensionValue::Local(local),
    }
}
fn wire_collection_pattern(pattern: &super::CollectionPattern) -> WireCollectionPattern {
    match pattern {
        super::CollectionPattern::Wildcard => WireCollectionPattern::Wildcard,
        super::CollectionPattern::Bind { local, schema } => WireCollectionPattern::Bind {
            local: *local,
            schema: schema.get(),
        },
        super::CollectionPattern::Equal(value) => {
            WireCollectionPattern::Equal(wire_comprehension_value(*value))
        }
        super::CollectionPattern::Enum { ordinal, payload } => WireCollectionPattern::Enum {
            ordinal: *ordinal,
            payload: payload
                .as_deref()
                .map(wire_collection_pattern)
                .map(Box::new),
        },
        super::CollectionPattern::Tuple(items) => {
            WireCollectionPattern::Tuple(items.iter().map(wire_collection_pattern).collect())
        }
        super::CollectionPattern::Array {
            prefix,
            rest,
            suffix,
        } => WireCollectionPattern::Array {
            prefix: prefix.iter().map(wire_collection_pattern).collect(),
            rest: rest
                .as_ref()
                .map(|rest| Box::new(wire_collection_pattern(rest))),
            suffix: suffix.iter().map(wire_collection_pattern).collect(),
        },
    }
}
fn collection_pattern_from_wire(pattern: WireCollectionPattern) -> super::CollectionPattern {
    match pattern {
        WireCollectionPattern::Wildcard => super::CollectionPattern::Wildcard,
        WireCollectionPattern::Bind { local, schema } => super::CollectionPattern::Bind {
            local,
            schema: SchemaId::new(schema),
        },
        WireCollectionPattern::Equal(value) => {
            super::CollectionPattern::Equal(comprehension_value_from_wire(value))
        }
        WireCollectionPattern::Enum { ordinal, payload } => super::CollectionPattern::Enum {
            ordinal,
            payload: payload.map(|payload| Box::new(collection_pattern_from_wire(*payload))),
        },
        WireCollectionPattern::Tuple(items) => super::CollectionPattern::Tuple(
            items
                .into_iter()
                .map(collection_pattern_from_wire)
                .collect(),
        ),
        WireCollectionPattern::Array {
            prefix,
            rest,
            suffix,
        } => super::CollectionPattern::Array {
            prefix: prefix
                .into_iter()
                .map(collection_pattern_from_wire)
                .collect(),
            rest: rest.map(|rest| Box::new(collection_pattern_from_wire(*rest))),
            suffix: suffix
                .into_iter()
                .map(collection_pattern_from_wire)
                .collect(),
        },
    }
}

fn wire_structural_match_pattern(
    pattern: &super::CollectionPattern<SchemaId, super::MatchPatternValue>,
) -> WireStructuralMatchPattern {
    match pattern {
        super::CollectionPattern::Wildcard => WireStructuralMatchPattern::Wildcard,
        super::CollectionPattern::Bind { local, schema } => WireStructuralMatchPattern::Bind {
            local: *local,
            schema: schema.get(),
        },
        super::CollectionPattern::Equal(super::MatchPatternValue::Literal(constant)) => {
            WireStructuralMatchPattern::Equal(WireMatchPatternValue::Literal(constant.get()))
        }
        super::CollectionPattern::Equal(super::MatchPatternValue::Binding(local)) => {
            WireStructuralMatchPattern::Equal(WireMatchPatternValue::Binding(*local))
        }
        super::CollectionPattern::Equal(super::MatchPatternValue::Input(input)) => {
            WireStructuralMatchPattern::Equal(WireMatchPatternValue::Input(*input))
        }
        super::CollectionPattern::Enum { ordinal, payload } => WireStructuralMatchPattern::Enum {
            ordinal: *ordinal,
            payload: payload
                .as_deref()
                .map(wire_structural_match_pattern)
                .map(Box::new),
        },
        super::CollectionPattern::Tuple(items) => WireStructuralMatchPattern::Tuple(
            items.iter().map(wire_structural_match_pattern).collect(),
        ),
        super::CollectionPattern::Array {
            prefix,
            rest,
            suffix,
        } => WireStructuralMatchPattern::Array {
            prefix: prefix.iter().map(wire_structural_match_pattern).collect(),
            rest: rest
                .as_deref()
                .map(wire_structural_match_pattern)
                .map(Box::new),
            suffix: suffix.iter().map(wire_structural_match_pattern).collect(),
        },
    }
}

fn structural_match_pattern_from_wire(
    pattern: WireStructuralMatchPattern,
) -> super::CollectionPattern<SchemaId, super::MatchPatternValue> {
    match pattern {
        WireStructuralMatchPattern::Wildcard => super::CollectionPattern::Wildcard,
        WireStructuralMatchPattern::Bind { local, schema } => super::CollectionPattern::Bind {
            local,
            schema: SchemaId::new(schema),
        },
        WireStructuralMatchPattern::Equal(WireMatchPatternValue::Literal(constant)) => {
            super::CollectionPattern::Equal(super::MatchPatternValue::Literal(ConstantId::new(
                constant,
            )))
        }
        WireStructuralMatchPattern::Equal(WireMatchPatternValue::Binding(local)) => {
            super::CollectionPattern::Equal(super::MatchPatternValue::Binding(local))
        }
        WireStructuralMatchPattern::Equal(WireMatchPatternValue::Input(input)) => {
            super::CollectionPattern::Equal(super::MatchPatternValue::Input(input))
        }
        WireStructuralMatchPattern::Enum { ordinal, payload } => super::CollectionPattern::Enum {
            ordinal,
            payload: payload.map(|payload| Box::new(structural_match_pattern_from_wire(*payload))),
        },
        WireStructuralMatchPattern::Tuple(items) => super::CollectionPattern::Tuple(
            items
                .into_iter()
                .map(structural_match_pattern_from_wire)
                .collect(),
        ),
        WireStructuralMatchPattern::Array {
            prefix,
            rest,
            suffix,
        } => super::CollectionPattern::Array {
            prefix: prefix
                .into_iter()
                .map(structural_match_pattern_from_wire)
                .collect(),
            rest: rest.map(|rest| Box::new(structural_match_pattern_from_wire(*rest))),
            suffix: suffix
                .into_iter()
                .map(structural_match_pattern_from_wire)
                .collect(),
        },
    }
}

fn wire_node_body(
    body: &super::ExecutableNodeBody,
    operations: &BTreeMap<OperationReference, u32>,
) -> WireNodeBody {
    match body {
        super::ExecutableNodeBody::Operation(operation) => WireNodeBody::Operation {
            operation: operations[&operation.operation],
            contract: operation.contract.get(),
            requirement: operation.requirement.map(ApplicationRequirementId::get),
        },
        super::ExecutableNodeBody::Comprehension(control) => {
            WireNodeBody::Comprehension(wire_comprehension(control, operations))
        }
        super::ExecutableNodeBody::Match(control) => {
            WireNodeBody::Match(wire_match(control, operations))
        }
        super::ExecutableNodeBody::Trigger(tree) => WireNodeBody::Trigger(tree.clone()),
        super::ExecutableNodeBody::Activation(control) => {
            WireNodeBody::Activation(wire_match(control, operations))
        }
        super::ExecutableNodeBody::Iteration(control) => {
            WireNodeBody::Iteration(wire_iteration(control, operations))
        }
        super::ExecutableNodeBody::Fsm(control) => WireNodeBody::Fsm {
            machine: control.machine.clone(),
            arguments: control
                .arguments
                .iter()
                .map(|argument| (argument.name.clone(), argument.input))
                .collect(),
            stages: control
                .stages
                .iter()
                .map(|stage| WireFsmStage {
                    kind: match stage.kind {
                        super::FsmStageKind::State => 0,
                        super::FsmStageKind::Async => 1,
                        super::FsmStageKind::Output => 2,
                    },
                    value: wire_fsm_value(&stage.value),
                })
                .collect(),
        },
    }
}

fn wire_match(
    control: &super::MatchDeclaration,
    operations: &BTreeMap<OperationReference, u32>,
) -> WireMatchDeclaration {
    WireMatchDeclaration {
        scrutinee: control.scrutinee,
        partial: control.partial,
        captures: control
            .captures
            .iter()
            .map(|capture| {
                (
                    capture.input,
                    capture.schema.get(),
                    capture.freeze_on_suspend,
                )
            })
            .collect(),
        arms: control
            .arms
            .iter()
            .map(|arm| WireMatchArm {
                pattern: match &arm.pattern {
                    super::MatchPattern::Literal(constant) => WirePattern::Literal(constant.get()),
                    super::MatchPattern::Wildcard => WirePattern::Wildcard,
                    super::MatchPattern::Bind => WirePattern::Bind,
                    super::MatchPattern::Structural(pattern) => {
                        WirePattern::Structural(wire_structural_match_pattern(pattern))
                    }
                },
                guard: arm
                    .guard
                    .as_ref()
                    .map(|block| wire_control_block(block, operations)),
                body: wire_control_block(&arm.body, operations),
            })
            .collect(),
    }
}

fn wire_fsm_value(value: &super::FsmValue) -> WireFsmValue {
    match value {
        super::FsmValue::Input(input) => WireFsmValue::Input(*input),
        super::FsmValue::Tuple(items) => {
            WireFsmValue::Tuple(items.iter().map(wire_fsm_value).collect())
        }
        super::FsmValue::Array(items) => {
            WireFsmValue::Array(items.iter().map(wire_fsm_value).collect())
        }
        super::FsmValue::AtomStruct { name, items } => WireFsmValue::AtomStruct {
            name: name.clone(),
            items: items.iter().map(wire_fsm_value).collect(),
        },
        super::FsmValue::TupleStruct { name, items } => WireFsmValue::TupleStruct {
            name: name.clone(),
            items: items.iter().map(wire_fsm_value).collect(),
        },
    }
}

fn fsm_value_from_wire(value: WireFsmValue) -> super::FsmValue {
    match value {
        WireFsmValue::Input(input) => super::FsmValue::Input(input),
        WireFsmValue::Tuple(items) => {
            super::FsmValue::Tuple(items.into_iter().map(fsm_value_from_wire).collect())
        }
        WireFsmValue::Array(items) => {
            super::FsmValue::Array(items.into_iter().map(fsm_value_from_wire).collect())
        }
        WireFsmValue::AtomStruct { name, items } => super::FsmValue::AtomStruct {
            name,
            items: items.into_iter().map(fsm_value_from_wire).collect(),
        },
        WireFsmValue::TupleStruct { name, items } => super::FsmValue::TupleStruct {
            name,
            items: items.into_iter().map(fsm_value_from_wire).collect(),
        },
    }
}

fn control_block_from_wire(
    block: WireControlBlock,
    operation: &impl Fn(u32) -> Result<OperationReference, ArtifactBytecodeError>,
) -> Result<super::ControlBlock, ArtifactBytecodeError> {
    Ok(super::ControlBlock {
        id: super::ControlBlockId(block.id),
        parameters: block
            .parameters
            .into_iter()
            .map(|(source, schema)| super::ControlParameter {
                source: match source {
                    WireControlParameterSource::Scrutinee => {
                        super::ControlParameterSource::Scrutinee
                    }
                    WireControlParameterSource::PatternBinding(local) => {
                        super::ControlParameterSource::PatternBinding(local)
                    }
                    WireControlParameterSource::Capture(index) => {
                        super::ControlParameterSource::Capture(index)
                    }
                    WireControlParameterSource::IterationCarrier => {
                        super::ControlParameterSource::IterationCarrier
                    }
                },
                schema: SchemaId::new(schema),
            })
            .collect(),
        operations: block
            .operations
            .into_iter()
            .map(|node| {
                Ok(super::ControlOperation {
                    node: node.node,
                    body: control_operation_body_from_wire(node.body, operation)?,
                    schema: SchemaId::new(node.schema),
                    inputs: node
                        .inputs
                        .into_iter()
                        .map(control_value_from_wire)
                        .collect(),
                })
            })
            .collect::<Result<Box<[_]>, ArtifactBytecodeError>>()?,
        yield_value: control_value_from_wire(block.yield_value),
    })
}

fn control_operation_body_from_wire(
    body: WireControlOperationBody,
    operation: &impl Fn(u32) -> Result<OperationReference, ArtifactBytecodeError>,
) -> Result<super::ControlOperationBody, ArtifactBytecodeError> {
    Ok(match body {
        WireControlOperationBody::Operation {
            operation: reference,
            contract,
        } => super::ControlOperationBody::Operation {
            operation: operation(reference)?,
            contract: OperationContractId::new(contract),
        },
        WireControlOperationBody::Match(control) => {
            super::ControlOperationBody::Match(match_from_wire(control, operation)?)
        }
        WireControlOperationBody::Comprehension(control) => {
            super::ControlOperationBody::Comprehension(comprehension_from_wire(control, operation)?)
        }
        WireControlOperationBody::Recur(ancestor) => super::ControlOperationBody::Recur(ancestor),
        WireControlOperationBody::Assert => super::ControlOperationBody::Assert,
        WireControlOperationBody::RequireCurrent(id) => {
            super::ControlOperationBody::RequireCurrent(id)
        }

        WireControlOperationBody::Suspend => super::ControlOperationBody::Suspend,
        WireControlOperationBody::Publish => super::ControlOperationBody::Publish,
        WireControlOperationBody::Iteration(control) => {
            super::ControlOperationBody::Iteration(iteration_from_wire(control, operation)?)
        }
    })
}

fn iteration_from_wire(
    control: WireIterationDeclaration,
    operation: &impl Fn(u32) -> Result<OperationReference, ArtifactBytecodeError>,
) -> Result<super::IterationDeclaration, ArtifactBytecodeError> {
    Ok(super::IterationDeclaration {
        count: match control.count {
            WireIterationCount::Literal(count) => super::IterationCount::Literal(count),
            WireIterationCount::Elements(count) => super::IterationCount::Elements {
                input: count.elements,
            },
        },
        seed: control.seed,
        captures: control
            .captures
            .into_iter()
            .map(|(input, schema, freeze_on_suspend)| super::ControlCapture {
                input,
                schema: SchemaId::new(schema),
                freeze_on_suspend,
            })
            .collect(),
        carrier: SchemaId::new(control.carrier),
        body: control_block_from_wire(control.body, operation)?,
    })
}

fn comprehension_from_wire(
    control: WireComprehensionDeclaration,
    operation: &impl Fn(u32) -> Result<OperationReference, ArtifactBytecodeError>,
) -> Result<super::ComprehensionDeclaration, ArtifactBytecodeError> {
    Ok(super::ComprehensionDeclaration {
        id: super::ControlBlockId(control.id),
        kind: match (control.kind, control.rows) {
            (0, None) => super::ComprehensionKind::Matrix,
            (1, None) => super::ComprehensionKind::Set,
            (2, None) => super::ComprehensionKind::MatrixPreserveShape,
            (3, Some(rows)) => super::ComprehensionKind::MatrixHorizontalBlocks {
                rows: match rows {
                    WireMatrixBlockRows::InferOrZero => super::MatrixBlockRows::InferOrZero,
                    WireMatrixBlockRows::Fixed(rows) => super::MatrixBlockRows::Fixed(rows),
                    WireMatrixBlockRows::InputMatrixElements { input } => {
                        super::MatrixBlockRows::InputMatrixElements { input }
                    }
                },
            },
            (tag, _) => {
                return Err(ArtifactBytecodeError::InvalidWireTag {
                    section: "comprehension kind",
                    tag,
                });
            }
        },
        steps: control
            .steps
            .into_iter()
            .map(|step| {
                Ok(match step {
                    WireComprehensionStep::Generator { source, pattern } => {
                        super::ComprehensionStep::Generator {
                            source: comprehension_value_from_wire(source),
                            pattern: collection_pattern_from_wire(pattern),
                        }
                    }
                    WireComprehensionStep::Filter(value) => {
                        super::ComprehensionStep::Filter(comprehension_value_from_wire(value))
                    }
                    WireComprehensionStep::Operation {
                        local,
                        body,
                        inputs,
                        schema,
                    } => super::ComprehensionStep::Operation(super::ComprehensionOperation {
                        local,
                        body: control_operation_body_from_wire(body, operation)?,
                        inputs: inputs
                            .into_iter()
                            .map(comprehension_value_from_wire)
                            .collect(),
                        schema: SchemaId::new(schema),
                    }),
                })
            })
            .collect::<Result<Box<[_]>, ArtifactBytecodeError>>()?,
        yield_value: comprehension_value_from_wire(control.yield_value),
    })
}

fn node_body_from_wire(
    body: WireNodeBody,
    operation: &impl Fn(u32) -> Result<OperationReference, ArtifactBytecodeError>,
) -> Result<super::ExecutableNodeBody, ArtifactBytecodeError> {
    Ok(match body {
        WireNodeBody::Operation {
            operation: id,
            contract,
            requirement,
        } => super::ExecutableNodeBody::Operation(super::OperationNodeBody {
            operation: operation(id)?,
            contract: OperationContractId::new(contract),
            requirement: requirement.map(ApplicationRequirementId::new),
        }),
        WireNodeBody::Comprehension(control) => {
            super::ExecutableNodeBody::Comprehension(comprehension_from_wire(control, operation)?)
        }
        WireNodeBody::Match(control) => {
            super::ExecutableNodeBody::Match(match_from_wire(control, operation)?)
        }
        WireNodeBody::Trigger(tree) => super::ExecutableNodeBody::Trigger(tree),
        WireNodeBody::Activation(control) => {
            super::ExecutableNodeBody::Activation(match_from_wire(control, operation)?)
        }
        WireNodeBody::Iteration(control) => {
            super::ExecutableNodeBody::Iteration(iteration_from_wire(control, operation)?)
        }
        WireNodeBody::Fsm {
            machine,
            arguments,
            stages,
        } => super::ExecutableNodeBody::Fsm(super::FsmDeclaration {
            machine,
            arguments: arguments
                .into_iter()
                .map(|(name, input)| super::FsmArgument { name, input })
                .collect(),
            stages: stages
                .into_iter()
                .map(|stage| {
                    Ok(super::FsmStage {
                        kind: match stage.kind {
                            0 => super::FsmStageKind::State,
                            1 => super::FsmStageKind::Async,
                            2 => super::FsmStageKind::Output,
                            tag => {
                                return Err(ArtifactBytecodeError::InvalidWireTag {
                                    section: "FSM stage kind",
                                    tag,
                                });
                            }
                        },
                        value: fsm_value_from_wire(stage.value),
                    })
                })
                .collect::<Result<Box<[_]>, ArtifactBytecodeError>>()?,
        }),
    })
}

fn match_from_wire(
    control: WireMatchDeclaration,
    operation: &impl Fn(u32) -> Result<OperationReference, ArtifactBytecodeError>,
) -> Result<super::MatchDeclaration, ArtifactBytecodeError> {
    let WireMatchDeclaration {
        scrutinee,
        partial,
        captures,
        arms,
    } = control;
    Ok(super::MatchDeclaration {
        scrutinee,
        partial,
        captures: captures
            .into_iter()
            .map(|(input, schema, freeze_on_suspend)| super::ControlCapture {
                input,
                schema: SchemaId::new(schema),
                freeze_on_suspend,
            })
            .collect(),
        arms: arms
            .into_iter()
            .map(|arm| {
                Ok(super::ControlMatchArm {
                    pattern: match arm.pattern {
                        WirePattern::Literal(constant) => {
                            super::MatchPattern::Literal(ConstantId::new(constant))
                        }
                        WirePattern::Wildcard => super::MatchPattern::Wildcard,
                        WirePattern::Bind => super::MatchPattern::Bind,
                        WirePattern::Structural(pattern) => super::MatchPattern::Structural(
                            structural_match_pattern_from_wire(pattern),
                        ),
                    },
                    guard: arm
                        .guard
                        .map(|block| control_block_from_wire(block, operation))
                        .transpose()?,
                    body: control_block_from_wire(arm.body, operation)?,
                })
            })
            .collect::<Result<Box<[_]>, ArtifactBytecodeError>>()?,
    })
}

fn wire_operation_ids(body: &WireNodeBody) -> Vec<u32> {
    match body {
        WireNodeBody::Operation { operation, .. } => vec![*operation],
        WireNodeBody::Comprehension(control) => wire_comprehension_operation_ids(control),
        WireNodeBody::Match(control) => wire_match_operation_ids(control),
        WireNodeBody::Activation(control) => wire_match_operation_ids(control),
        WireNodeBody::Fsm { .. } | WireNodeBody::Trigger(_) => Vec::new(),
        WireNodeBody::Iteration(control) => wire_iteration_operation_ids(control),
    }
}

fn wire_control_body_operation_ids(body: &WireControlOperationBody) -> Vec<u32> {
    match body {
        WireControlOperationBody::Operation { operation, .. } => vec![*operation],
        WireControlOperationBody::Match(control) => wire_match_operation_ids(control),
        WireControlOperationBody::Comprehension(control) => {
            wire_comprehension_operation_ids(control)
        }
        WireControlOperationBody::Iteration(control) => wire_iteration_operation_ids(control),
        WireControlOperationBody::Recur(_)
        | WireControlOperationBody::Suspend
        | WireControlOperationBody::Assert
        | WireControlOperationBody::RequireCurrent(_)
        | WireControlOperationBody::Publish => Vec::new(),
    }
}

fn wire_iteration_operation_ids(control: &WireIterationDeclaration) -> Vec<u32> {
    control
        .body
        .operations
        .iter()
        .flat_map(|operation| wire_control_body_operation_ids(&operation.body))
        .collect()
}

fn wire_comprehension_operation_ids(control: &WireComprehensionDeclaration) -> Vec<u32> {
    control
        .steps
        .iter()
        .flat_map(|step| match step {
            WireComprehensionStep::Operation { body, .. } => wire_control_body_operation_ids(body),
            _ => Vec::new(),
        })
        .collect()
}

fn wire_match_operation_ids(control: &WireMatchDeclaration) -> Vec<u32> {
    control
        .arms
        .iter()
        .flat_map(|arm| arm.guard.iter().chain(core::iter::once(&arm.body)))
        .flat_map(|block| {
            block
                .operations
                .iter()
                .flat_map(|operation| wire_control_body_operation_ids(&operation.body))
        })
        .collect()
}

// A control layer adds up to eight JSON containers (declaration, arms or
// steps, block and nested operation). A leaf may also contain a structured
// FSM value, with an enum object, struct object and items array per layer.
// This remains a finite independent wire bound, including unknown fields.
const MAX_CONTROL_GRAPH_WIRE_DEPTH: usize =
    super::MAX_CONTROL_DEPTH * 8 + super::fsm::MAX_FSM_VALUE_DEPTH * 3 + 16;

/// First pass visits tokens without constructing graph arrays. The typed decode
/// can allocate only after aggregate control counts and nesting are admitted.
fn preflight_control_graph(
    bytes: &[u8],
    limits: &ArtifactDecodeLimits,
) -> Result<(), ArtifactBytecodeError> {
    #[derive(Clone, Copy)]
    enum Field {
        Other,
        Nodes,
        Requirements,
        SourceNominalDeclarations,
        SourceNominalPathSegments,
        Arms,
        Blocks,
        Operations,
        Operands,
        Generator,
        Pattern,
        PatternChildren,
        SingleOperand,
    }
    struct Counts {
        nodes: usize,
        requirements: usize,
        source_nominal_declarations: usize,
        source_nominal_path_segments: usize,
        arms: usize,
        blocks: usize,
        operations: usize,
        operands: usize,
    }
    struct Scan<'a> {
        counts: &'a mut Counts,
        limits: &'a ArtifactDecodeLimits,
        field: Field,
        depth: usize,
        control_depth: usize,
    }
    impl Scan<'_> {
        fn charge<E: serde::de::Error>(&mut self) -> Result<(), E> {
            let (count, limit) = match self.field {
                Field::Other | Field::Generator | Field::PatternChildren => return Ok(()),
                Field::Nodes => (&mut self.counts.nodes, self.limits.max_nodes),
                Field::Requirements => {
                    (&mut self.counts.requirements, self.limits.max_requirements)
                }
                Field::SourceNominalDeclarations => (
                    &mut self.counts.source_nominal_declarations,
                    self.limits.max_schemas,
                ),
                Field::SourceNominalPathSegments => (
                    &mut self.counts.source_nominal_path_segments,
                    self.limits.max_control_operands,
                ),
                Field::Arms => (&mut self.counts.arms, self.limits.max_control_arms),
                Field::Blocks => (&mut self.counts.blocks, self.limits.max_control_blocks),
                Field::Operations => (
                    &mut self.counts.operations,
                    self.limits.max_control_operations,
                ),
                Field::Operands | Field::Pattern | Field::SingleOperand => {
                    (&mut self.counts.operands, self.limits.max_control_operands)
                }
            };
            *count = count
                .checked_add(1)
                .ok_or_else(|| E::custom("control count overflow"))?;
            if *count > limit {
                return Err(E::custom("control graph item limit"));
            }
            Ok(())
        }
    }
    impl<'de> DeserializeSeed<'de> for Scan<'_> {
        type Value = ();
        fn deserialize<D: serde::Deserializer<'de>>(
            mut self,
            deserializer: D,
        ) -> Result<(), D::Error> {
            // Admit complete declared control/FSM depth before constructing
            // typed graph arrays; excessive arbitrary JSON also fails here.
            if self.depth > MAX_CONTROL_GRAPH_WIRE_DEPTH
                || self.control_depth > super::MAX_CONTROL_DEPTH
            {
                return Err(D::Error::custom("control graph nesting limit"));
            }
            if matches!(self.field, Field::SingleOperand) {
                self.charge::<D::Error>()?;
            }
            deserializer.deserialize_any(self)
        }
    }
    impl<'de> Visitor<'de> for Scan<'_> {
        type Value = ();
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("bounded control graph")
        }
        fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<(), E> {
            Ok(())
        }
        fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<(), E> {
            Ok(())
        }
        fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<(), E> {
            Ok(())
        }
        fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<(), E> {
            Ok(())
        }
        fn visit_str<E: serde::de::Error>(mut self, _: &str) -> Result<(), E> {
            if matches!(self.field, Field::Pattern) {
                self.charge::<E>()?;
            }
            Ok(())
        }
        fn visit_unit<E: serde::de::Error>(self) -> Result<(), E> {
            Ok(())
        }
        fn visit_seq<A: SeqAccess<'de>>(mut self, mut seq: A) -> Result<(), A::Error> {
            while seq
                .next_element_seed(Scan {
                    counts: self.counts,
                    limits: self.limits,
                    field: if matches!(self.field, Field::PatternChildren) {
                        Field::Pattern
                    } else {
                        Field::Other
                    },
                    depth: self.depth + 1,
                    control_depth: self.control_depth,
                })?
                .is_some()
            {
                self.charge::<A::Error>()?;
            }
            Ok(())
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(mut self, mut map: A) -> Result<(), A::Error> {
            if matches!(self.field, Field::Pattern) {
                self.charge::<A::Error>()?;
            }
            while let Some(key) = map.next_key::<String>()? {
                if key == "id" {
                    Scan {
                        counts: self.counts,
                        limits: self.limits,
                        field: Field::Blocks,
                        depth: self.depth,
                        control_depth: self.control_depth,
                    }
                    .charge::<A::Error>()?;
                }
                let field = match key.as_str() {
                    "nodes" => Field::Nodes,
                    "requirements" => Field::Requirements,
                    "source_nominal_declarations" => Field::SourceNominalDeclarations,
                    "relative_path" => Field::SourceNominalPathSegments,
                    "arms" => Field::Arms,
                    "operations" | "steps" | "stages" => Field::Operations,
                    "inputs" | "parameters" | "captures" | "arguments" => Field::Operands,
                    "Generator" => Field::Generator,
                    "pattern" if matches!(self.field, Field::Generator) => Field::Pattern,
                    "Structural" => Field::Pattern,
                    "rest" => Field::Pattern,
                    "value" => Field::Pattern,
                    "Tuple" | "Array" | "items" | "prefix" | "suffix" => Field::PatternChildren,
                    "Filter" => Field::SingleOperand,
                    _ => Field::Other,
                };
                map.next_value_seed(Scan {
                    counts: self.counts,
                    limits: self.limits,
                    field,
                    depth: self.depth + 1,
                    control_depth: self.control_depth
                        + usize::from(matches!(
                            key.as_str(),
                            "Match" | "Comprehension" | "Iteration"
                        )),
                })?;
            }
            Ok(())
        }
    }
    let mut counts = Counts {
        nodes: 0,
        requirements: 0,
        source_nominal_declarations: 0,
        source_nominal_path_segments: 0,
        arms: 0,
        blocks: 0,
        operations: 0,
        operands: 0,
    };
    let mut decoder = serde_json::Deserializer::from_slice(bytes);
    decoder.disable_recursion_limit();
    Scan {
        counts: &mut counts,
        limits,
        field: Field::Other,
        depth: 0,
        control_depth: 0,
    }
    .deserialize(&mut decoder)?;
    decoder.end()?;
    Ok(())
}

#[cfg(test)]
mod execution_authority_tests {
    use super::*;
    use mech_core::{BytecodeInstruction, EncodedConstant, RuntimeType, write_bytecode};

    fn empty_envelope() -> BytecodeProgram {
        BytecodeProgram {
            register_count: 0,
            constants: Vec::new(),
            symbols: BTreeMap::new(),
            mutable_symbols: BTreeSet::new(),
            instructions: Vec::new(),
            dictionary: BTreeMap::new(),
            requirements: Vec::new(),
        }
    }

    fn empty_artifact() -> ProgramArtifact {
        let schemas = SchemaTableBuilder::new().finish().unwrap().into_parts().0;
        let constants = ConstantStoreBuilder::new(&schemas)
            .finish()
            .unwrap()
            .into_parts()
            .0;
        ProgramArtifactDraft {
            schemas,
            constants,
            contracts: OperationContractTable::empty(),
            requirements: ApplicationRequirementTable::empty(),
            inputs: Box::new([]),
            slots: Box::new([]),
            nodes: Box::new([]),
            bindings: Box::new([]),
            outputs: Box::new([]),
            constraints: Box::new([]),
            compute_regions: Box::new([]),
        }
        .finalize()
        .unwrap()
    }

    #[test]
    fn decoded_constants_require_finite_components_before_activation() {
        use mech_core::{
            FloatWidth, SchemaBody, ValueDataDraft as Data,
            snapshot::{F32Bits, F64Bits},
        };
        for (width, values) in [
            (
                FloatWidth::W32,
                [0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000]
                    .map(|bits| Data::F32(F32Bits::from_bits(bits))),
            ),
            (
                FloatWidth::W64,
                [
                    0x8000_0000_0000_0000,
                    0x7ff0_0000_0000_0000,
                    0xfff0_0000_0000_0000,
                    0x7ff8_0000_0000_0000,
                ]
                .map(|bits| Data::F64(F64Bits::from_bits(bits))),
            ),
        ] {
            // The second lane must receive the same validation as a
            // standalone constant, even after a valid first component.
            let scalar = SchemaBody::FloatingPoint(width);
            let row = SchemaBody::Matrix {
                element: Box::new(scalar.clone()),
                dimensions: Box::new([
                    mech_core::DimensionExpr::Constant(1),
                    mech_core::DimensionExpr::Constant(2),
                ]),
            };
            for (matrix, body) in [(false, scalar), (true, row)] {
                let mut sections = encode_program_artifact_sections(&empty_artifact()).unwrap();
                sections.schemas = encode(&[SchemaDraft {
                    body,
                    dimension_parameters: Box::new([]),
                }])
                .unwrap();
                for (index, lane) in values.iter().enumerate() {
                    let data = if matrix {
                        Data::Matrix(Box::new([values[0].clone(), lane.clone()]))
                    } else {
                        lane.clone()
                    };
                    sections.constants = encode(&[ValueDraft {
                        schema: SchemaId::new(0),
                        shape_values: Box::new([]),
                        data: data.clone(),
                    }])
                    .unwrap();
                    let bytes = write_bytecode_with_artifact(&empty_envelope(), &sections).unwrap();
                    let decoded = decode_program_artifact_bytecode_v1(&bytes);
                    if index == 0 {
                        let program = decoded.unwrap();
                        let stored = program.constants().get(ConstantId::new(0)).unwrap();
                        assert_eq!(stored.canonical_data_draft().unwrap(), data);
                    } else {
                        assert!(
                            matches!(decoded,Err(ArtifactBytecodeError::Artifact(ArtifactBuildError::NonFiniteConstant{constant})) if constant==ConstantId::new(0)),
                            "{:?}",
                            decoded.err()
                        );
                    }
                }
            }
        }
    }

    fn legacy_envelope() -> BytecodeProgram {
        BytecodeProgram {
            register_count: 1,
            constants: vec![EncodedConstant {
                runtime_type: RuntimeType::Empty,
                alignment: 1,
                bytes: Vec::new(),
            }],
            instructions: vec![
                BytecodeInstruction::ConstLoad {
                    dst: 0,
                    constant: 0,
                },
                BytecodeInstruction::Return { src: 0 },
            ],
            ..empty_envelope()
        }
    }

    #[test]
    fn full_decoder_rejects_legacy_only_bytecode() {
        let bytes = write_bytecode(&legacy_envelope()).unwrap();
        assert!(matches!(
            decode_program_artifact_bytecode_v1(&bytes),
            Err(ArtifactBytecodeError::MissingArtifactSections)
        ));
    }

    #[test]
    fn full_decoder_rejects_parallel_legacy_execution_authority() {
        let sections = encode_program_artifact_sections(&empty_artifact()).unwrap();
        let bytes = write_bytecode_with_artifact(&legacy_envelope(), &sections).unwrap();
        match decode_program_artifact_bytecode_v1(&bytes) {
            Err(ArtifactBytecodeError::ParallelLegacyExecutionAuthority { sections }) => {
                assert!(sections.contains(&"registers"));
                assert!(sections.contains(&"instructions"));
                assert!(sections.contains(&"constants"));
            }
            result => panic!("hybrid bytecode must fail admission: {result:?}"),
        }
    }

    #[test]
    fn full_decoder_rejects_outer_requirement_authority_absent_from_artifact() {
        let sections = encode_program_artifact_sections(&empty_artifact()).unwrap();
        let bytes = write_bytecode_with_artifact(
            &BytecodeProgram {
                requirements: vec![ApplicationRequirement::HostFunction(
                    ExecutionHostFunctionRequest {
                        name: "unreferenced/host".to_owned(),
                    },
                )],
                ..empty_envelope()
            },
            &sections,
        )
        .unwrap();
        assert!(matches!(
            decode_program_artifact_bytecode_v1(&bytes),
            Err(ArtifactBytecodeError::RequirementTableMismatch)
        ));
    }

    #[test]
    fn full_decoder_preserves_canonical_bytes_and_revision() {
        let artifact = empty_artifact();
        let bytes = encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = decode_program_artifact_bytecode_v1(&bytes).unwrap();
        assert_eq!(decoded.revision(), artifact.revision());
        assert_eq!(
            encode_program_artifact_bytecode_v1(&decoded).unwrap(),
            bytes
        );
    }

    #[test]
    fn full_decoder_rejects_previous_graph_revision() {
        let mut sections = encode_program_artifact_sections(&empty_artifact()).unwrap();
        let mut graph: serde_json::Value = serde_json::from_slice(&sections.nodes).unwrap();
        graph["revision"] = serde_json::json!(13);
        sections.nodes = serde_json::to_vec(&graph).unwrap();
        let bytes = write_bytecode_with_artifact(&empty_envelope(), &sections).unwrap();
        // The outer format remains valid; admission rejects the stale graph.
        assert!(mech_core::CanonicalArtifactBytecode::from_bytes(&bytes).is_ok());
        assert!(matches!(
            decode_program_artifact_bytecode_v1(&bytes),
            Err(ArtifactBytecodeError::InvalidWireTag {
                section: "graph revision",
                tag: 13
            })
        ));
    }

    #[test]
    fn full_decoder_keeps_semantic_section_validation_after_strict_envelope() {
        let mut sections = encode_program_artifact_sections(&empty_artifact()).unwrap();
        sections.schemas = b"null".to_vec();
        let bytes = write_bytecode_with_artifact(&empty_envelope(), &sections).unwrap();
        assert!(mech_core::CanonicalArtifactBytecode::from_bytes(&bytes).is_ok());
        assert!(matches!(
            decode_program_artifact_bytecode_v1(&bytes),
            Err(ArtifactBytecodeError::Json(_))
        ));
    }
}

#[cfg(test)]
mod source_nominal_declaration_tests {
    use super::*;
    use mech_core::{CanonicalNominalPath, EnumVariantSchema, NominalKey, NominalKind, SchemaBody};

    fn fixture() -> (ProgramArtifact, SchemaId, SchemaId, SchemaId) {
        let mut builder = SchemaTableBuilder::new();
        let mut add = |body| {
            builder
                .insert(
                    SchemaDraft {
                        dimension_parameters: Box::new([]),
                        body,
                    }
                    .finalize()
                    .unwrap(),
                )
                .unwrap()
        };
        let enum_body = |name: &str| SchemaBody::Enum {
            key: NominalKey::from_path(
                NominalKind::Enum,
                &CanonicalNominalPath::new(vec![name.to_owned()]).unwrap(),
            ),
            variants: vec![EnumVariantSchema {
                name: "Ready".to_owned(),
                payload: None,
            }]
            .into(),
        };
        let first = add(enum_body("First"));
        let second = add(enum_body("Second"));
        let boolean = add(SchemaBody::Bool);
        let build = builder.finish().unwrap();
        let first = build.resolve(first).unwrap();
        let second = build.resolve(second).unwrap();
        let boolean = build.resolve(boolean).unwrap();
        let schemas = build.into_parts().0;
        let constants = ConstantStoreBuilder::new(&schemas)
            .finish()
            .unwrap()
            .into_parts()
            .0;
        let artifact = ProgramArtifactDraft {
            schemas,
            constants,
            contracts: OperationContractTable::empty(),
            requirements: ApplicationRequirementTable::empty(),
            inputs: Box::new([]),
            slots: Box::new([]),
            nodes: Box::new([]),
            bindings: Box::new([]),
            outputs: Box::new([]),
            constraints: Box::new([]),
            compute_regions: Box::new([]),
        }
        .finalize()
        .unwrap();
        (artifact, first, second, boolean)
    }

    fn declaration(document_id: u64, path: &[&str], schema: SchemaId) -> SourceNominalDeclaration {
        SourceNominalDeclaration {
            document_id,
            relative_path: path.iter().map(|segment| (*segment).to_owned()).collect(),
            schema,
        }
    }

    #[test]
    fn empty_source_declaration_table_preserves_existing_wire_and_revision() {
        let (artifact, _, _, _) = fixture();
        let original_revision = artifact.revision();
        let original = encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let sections = encode_program_artifact_sections(&artifact).unwrap();
        assert_eq!(
            sections.nodes,
            br#"{"revision":14,"requirements":[],"nodes":[]}"#
        );
        let artifact = artifact
            .with_source_nominal_declarations(Box::new([]))
            .unwrap();
        assert_eq!(artifact.revision(), original_revision);
        assert_eq!(
            encode_program_artifact_bytecode_v1(&artifact).unwrap(),
            original
        );
        assert!(
            decode_program_artifact_bytecode_v1(&original)
                .unwrap()
                .source_nominal_declarations()
                .is_empty()
        );
    }

    #[test]
    fn source_declarations_round_trip_without_executable_references_and_commit_identity() {
        let (base, first, second, _) = fixture();
        let declarations = vec![
            declaration(9, &["nested", "Mode"], second),
            declaration(4, &["Mode"], first),
        ];
        let artifact = base
            .clone()
            .with_source_nominal_declarations(declarations.into_boxed_slice())
            .unwrap();
        assert!(artifact.nodes().is_empty());
        assert_ne!(artifact.revision(), base.revision());
        assert_eq!(artifact.source_nominal_declarations()[0].document_id, 4);
        let encoded = encode_program_artifact_bytecode_v1(&artifact).unwrap();
        let decoded = decode_program_artifact_bytecode_v1(&encoded).unwrap();
        assert_eq!(
            decoded.source_nominal_declarations(),
            artifact.source_nominal_declarations()
        );
        assert_eq!(decoded.revision(), artifact.revision());
        assert_eq!(
            encode_program_artifact_bytecode_v1(&decoded).unwrap(),
            encoded
        );
        for changed in [
            declaration(5, &["Mode"], first),
            declaration(4, &["Other"], first),
            declaration(4, &["Mode"], second),
        ] {
            let expected = base
                .clone()
                .with_source_nominal_declarations(
                    vec![declaration(4, &["Mode"], first)].into_boxed_slice(),
                )
                .unwrap();
            let changed = base
                .clone()
                .with_source_nominal_declarations(vec![changed].into_boxed_slice())
                .unwrap();
            assert_ne!(expected.revision(), changed.revision());
        }
        let cleared = artifact
            .clone()
            .with_source_nominal_declarations(Box::new([]))
            .unwrap();
        assert_eq!(cleared.revision(), base.revision());
        #[cfg(feature = "semantic-compiler")]
        {
            let rebuilt = artifact.clone().with_compute_regions(Box::new([])).unwrap();
            assert_eq!(
                rebuilt.source_nominal_declarations(),
                artifact.source_nominal_declarations()
            );
            assert_eq!(rebuilt.revision(), artifact.revision());
        }
    }

    #[test]
    fn source_declaration_builder_rejects_invalid_paths_schema_refs_and_duplicate_keys() {
        let (artifact, first, _, boolean) = fixture();
        for path in [
            &[][..],
            &[""][..],
            &["."][..],
            &[".."][..],
            &["bad\0path"][..],
        ] {
            assert!(
                artifact
                    .clone()
                    .with_source_nominal_declarations(
                        vec![declaration(4, path, first),].into_boxed_slice()
                    )
                    .is_err()
            );
        }
        // Source symbol spelling is kept as one path segment, using the same
        // canonical nominal path rules as source schema derivation.
        assert!(
            artifact
                .clone()
                .with_source_nominal_declarations(
                    vec![declaration(4, &["slash/name\\symbol"], first),].into_boxed_slice()
                )
                .is_ok()
        );
        assert!(matches!(
            artifact.clone().with_source_nominal_declarations(
                vec![declaration(4, &["Mode"], SchemaId::new(u32::MAX)),].into_boxed_slice()
            ),
            Err(ArtifactBuildError::UnknownSchema { .. })
        ));
        assert!(matches!(
            artifact.clone().with_source_nominal_declarations(
                vec![declaration(4, &["Mode"], boolean),].into_boxed_slice()
            ),
            Err(ArtifactBuildError::InvalidSourceNominalDeclaration { .. })
        ));
        assert!(matches!(
            artifact.with_source_nominal_declarations(
                vec![
                    declaration(4, &["Mode"], first),
                    declaration(4, &["Mode"], first),
                ]
                .into_boxed_slice()
            ),
            Err(ArtifactBuildError::NonCanonicalSourceNominalDeclarationTable)
        ));
    }

    #[test]
    fn wire_source_declarations_reject_noncanonical_and_invalid_evidence() {
        let (artifact, first, _, boolean) = fixture();
        let original = encode_program_artifact_sections(&artifact).unwrap();
        let mut graph: serde_json::Value = serde_json::from_slice(&original.nodes).unwrap();
        for entries in [
            serde_json::json!([
                {"document_id":9,"relative_path":["Mode"],"schema":first.get()},
                {"document_id":4,"relative_path":["Mode"],"schema":first.get()},
            ]),
            serde_json::json!([
                {"document_id":4,"relative_path":["Mode"],"schema":first.get()},
                {"document_id":4,"relative_path":["Mode"],"schema":first.get()},
            ]),
            serde_json::json!([{ "document_id":4,"relative_path":[],"schema":first.get() }]),
            serde_json::json!([{ "document_id":4,"relative_path":["Mode"],"schema":u32::MAX }]),
            serde_json::json!([{ "document_id":4,"relative_path":["Mode"],"schema":boolean.get() }]),
        ] {
            graph["source_nominal_declarations"] = entries;
            let mut sections = original.clone();
            sections.nodes = serde_json::to_vec(&graph).unwrap();
            assert!(decode_program_artifact_sections(&sections).is_err());
        }
    }

    #[test]
    fn source_declaration_counts_and_paths_are_bounded_before_typed_allocation() {
        let bytes = br#"{"source_nominal_declarations":[{"document_id":4,"relative_path":["nested","Mode"],"schema":0},{"document_id":9,"relative_path":["Mode"],"schema":1}]}"#;
        let table_limit = ArtifactDecodeLimits {
            max_schemas: 1,
            ..ArtifactDecodeLimits::default()
        };
        let path_limit = ArtifactDecodeLimits {
            max_control_operands: 2,
            ..ArtifactDecodeLimits::default()
        };
        assert!(preflight_control_graph(bytes, &table_limit).is_err());
        assert!(preflight_control_graph(bytes, &path_limit).is_err());
        assert!(preflight_control_graph(bytes, &ArtifactDecodeLimits::default()).is_ok());
    }
}

#[cfg(test)]
mod control_preflight_tests {
    use super::{ArtifactDecodeLimits, WireComprehensionStep, preflight_control_graph};

    #[test]
    fn wire_depth_remains_finite_when_generic_json_recursion_limit_is_replaced() {
        let nested = |depth| format!("{}0{}", "{\"unknown\":".repeat(depth), "}".repeat(depth));
        let limits = ArtifactDecodeLimits::default();
        assert!(
            preflight_control_graph(
                nested(super::MAX_CONTROL_GRAPH_WIRE_DEPTH).as_bytes(),
                &limits,
            )
            .is_ok()
        );
        assert!(
            preflight_control_graph(
                nested(super::MAX_CONTROL_GRAPH_WIRE_DEPTH + 1).as_bytes(),
                &limits,
            )
            .is_err()
        );
    }

    #[test]
    fn unknown_fields_cannot_hide_generator_patterns_from_admission() {
        // An ignored ID must not change the context of the following pattern.
        let bytes = br#"{"Generator":{"id":0,"source":{"Input":0},"pattern":{"Tuple":["Wildcard","Wildcard"]}}}"#;
        let limits = ArtifactDecodeLimits {
            max_control_operands: 2,
            ..ArtifactDecodeLimits::default()
        };
        assert!(preflight_control_graph(bytes, &limits).is_err());
        assert!(preflight_control_graph(bytes, &ArtifactDecodeLimits::default()).is_ok());
        assert!(serde_json::from_slice::<WireComprehensionStep>(bytes).is_err());
    }

    #[test]
    fn nested_comprehension_tags_are_bounded_before_typed_allocation() {
        let nested = |depth| {
            let mut value = "0".to_owned();
            for _ in 0..depth {
                value = format!(r#"{{"Comprehension":{value}}}"#);
            }
            value
        };
        assert!(
            preflight_control_graph(
                nested(super::super::MAX_CONTROL_DEPTH).as_bytes(),
                &ArtifactDecodeLimits::default(),
            )
            .is_ok()
        );
        assert!(
            preflight_control_graph(
                nested(super::super::MAX_CONTROL_DEPTH + 1).as_bytes(),
                &ArtifactDecodeLimits::default(),
            )
            .is_err()
        );
    }
}

#[cfg(test)]
mod matrix_block_wire_tests {
    use super::*;

    fn declaration(kind: u8, rows: Option<WireMatrixBlockRows>) -> WireComprehensionDeclaration {
        WireComprehensionDeclaration {
            id: 0,
            kind,
            rows,
            steps: Box::new([]),
            yield_value: WireComprehensionValue::Input(0),
        }
    }

    #[test]
    fn legacy_comprehension_wire_omits_the_additive_rows_field() {
        for kind in 0..=2 {
            let encoded = serde_json::to_value(declaration(kind, None)).unwrap();
            assert!(encoded.get("rows").is_none());
            let decoded: WireComprehensionDeclaration = serde_json::from_value(encoded).unwrap();
            let control = comprehension_from_wire(decoded, &|_| unreachable!()).unwrap();
            assert_eq!(
                match control.kind {
                    super::super::ComprehensionKind::Matrix => 0,
                    super::super::ComprehensionKind::Set => 1,
                    super::super::ComprehensionKind::MatrixPreserveShape => 2,
                    super::super::ComprehensionKind::MatrixHorizontalBlocks { .. } =>
                        unreachable!(),
                },
                kind
            );
        }
    }

    #[test]
    fn block_rows_wire_round_trips_and_rejects_ignored_policy_combinations() {
        use super::super::{ComprehensionKind, MatrixBlockRows};
        for (wire, rows) in [
            (
                WireMatrixBlockRows::InferOrZero,
                MatrixBlockRows::InferOrZero,
            ),
            (
                WireMatrixBlockRows::Fixed(u64::MAX),
                MatrixBlockRows::Fixed(u64::MAX),
            ),
            (
                WireMatrixBlockRows::InputMatrixElements { input: u16::MAX },
                MatrixBlockRows::InputMatrixElements { input: u16::MAX },
            ),
        ] {
            let encoded = serde_json::to_value(declaration(3, Some(wire))).unwrap();
            let decoded = serde_json::from_value(encoded).unwrap();
            assert_eq!(
                comprehension_from_wire(decoded, &|_| unreachable!())
                    .unwrap()
                    .kind,
                ComprehensionKind::MatrixHorizontalBlocks { rows }
            );
            for kind in 0..=2 {
                assert!(
                    comprehension_from_wire(declaration(kind, Some(wire)), &|_| unreachable!())
                        .is_err()
                );
            }
        }
        assert!(comprehension_from_wire(declaration(3, None), &|_| unreachable!()).is_err());
        assert!(comprehension_from_wire(declaration(4, None), &|_| unreachable!()).is_err());
        assert!(
            serde_json::from_value::<WireComprehensionDeclaration>(serde_json::json!({
                "id":0,"kind":3,"rows":{"InputMatrixElements":{"input":0,"ignored":1}},
                "steps":[],"yield_value":{"Input":0}
            }))
            .is_err()
        );
        assert!(
            serde_json::from_value::<WireComprehensionDeclaration>(serde_json::json!({
                "id":0,"kind":3,"rows":{"Fixed":-1},"steps":[],"yield_value":{"Input":0}
            }))
            .is_err()
        );
    }
}

#[cfg(test)]
mod iteration_wire_tests {
    use super::*;

    fn declaration(count: u64) -> serde_json::Value {
        serde_json::json!({
            "count": count,
            "seed": 0,
            "captures": [],
            "carrier": 0,
            "body": {
                "id": 0,
                "parameters": [["IterationCarrier", 0]],
                "operations": [],
                "yield_value": {"Parameter": {"block": 0, "ordinal": 0}}
            }
        })
    }

    #[test]
    fn iteration_wire_is_strict_and_count_is_one_scalar_field() {
        for count in [0, 19, u64::MAX] {
            let json = declaration(count);
            let wire: WireIterationDeclaration = serde_json::from_value(json.clone()).unwrap();
            assert!(matches!(wire.count, WireIterationCount::Literal(value) if value == count));
            assert!(wire.body.operations.is_empty());
            assert_eq!(serde_json::to_value(&wire).unwrap(), json);
            let mut unknown = json;
            unknown["ignored_body"] = serde_json::json!(true);
            assert!(serde_json::from_value::<WireIterationDeclaration>(unknown).is_err());
        }
        for count in [
            serde_json::json!(-1),
            serde_json::json!("18446744073709551616"),
            serde_json::json!(1.5),
        ] {
            let mut json = declaration(0);
            json["count"] = count;
            assert!(serde_json::from_value::<WireIterationDeclaration>(json).is_err());
        }
    }

    #[test]
    fn iteration_wire_element_counts_have_one_strict_input_role() {
        let mut json = declaration(0);
        json["count"] = serde_json::json!({"elements": 1});
        let wire: WireIterationDeclaration = serde_json::from_value(json.clone()).unwrap();
        assert!(matches!(&wire.count, WireIterationCount::Elements(count) if count.elements == 1));
        assert_eq!(serde_json::to_value(&wire).unwrap(), json);
        for count in [
            serde_json::json!({"elements": 1, "ignored": true}),
            serde_json::json!({"elements": -1}),
            serde_json::json!({"elements": 65536}),
            serde_json::json!({"elements": "1"}),
            serde_json::json!({"elements": 1.5}),
        ] {
            json["count"] = count;
            assert!(serde_json::from_value::<WireIterationDeclaration>(json.clone()).is_err());
        }
    }

    #[test]
    fn iteration_wire_preflight_counts_bodies_and_nested_depth_before_allocation() {
        let graph = serde_json::json!({"nodes": [{"body": {"Iteration": declaration(u64::MAX)}}]});
        let bytes = serde_json::to_vec(&graph).unwrap();
        let mut limits = ArtifactDecodeLimits::default();
        limits.max_control_blocks = 0;
        assert!(preflight_control_graph(&bytes, &limits).is_err());
        assert!(preflight_control_graph(&bytes, &ArtifactDecodeLimits::default()).is_ok());
        let mut nested = declaration(0);
        for depth in 1..=super::super::MAX_CONTROL_DEPTH {
            let mut parent = declaration(0);
            parent["body"]["operations"] = serde_json::json!([{
                "node": 0, "body": {"Iteration": nested}, "inputs": [], "schema": 0
            }]);
            nested = parent;
            if depth == super::super::MAX_CONTROL_DEPTH {
                let bytes = serde_json::to_vec(
                    &serde_json::json!({"nodes": [{"body": {"Iteration": nested}}]}),
                )
                .unwrap();
                assert!(preflight_control_graph(&bytes, &ArtifactDecodeLimits::default()).is_err());
                break;
            }
        }
    }
}
