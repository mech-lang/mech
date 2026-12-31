use mech_core::{
    ComputePlacement, ConstantId, ProgramRevision, SchemaId,
    canonical_application_requirement_bytes,
};
use sha2::{Digest, Sha256};

use super::{
    ArtifactBuildError, ArtifactSource, BindingDeclaration, InitializerReference,
    OperationReference, ProducerReference, ProgramArtifact, ProgramArtifactDraft, SlotRole,
    SourceNominalDeclaration,
};

// Revision identity consumes the canonical stream in order. The schema
// table already owns every encoded body, including shared projections.
struct CanonicalArtifactWriter {
    hash: Sha256,
}

impl CanonicalArtifactWriter {
    fn new() -> Self {
        Self {
            hash: Sha256::new_with_prefix(b"mech-program-v1\0"),
        }
    }

    fn u8(&mut self, value: u8) {
        self.hash.update([value]);
    }

    fn u16(&mut self, value: u16) {
        self.hash.update(value.to_le_bytes());
    }

    fn u32(&mut self, value: u32) {
        self.hash.update(value.to_le_bytes());
    }

    fn u64(&mut self, value: u64) {
        self.hash.update(value.to_le_bytes());
    }

    fn bytes(&mut self, value: &[u8]) {
        self.u64(value.len() as u64);
        self.hash.update(value);
    }

    fn string(&mut self, value: &str) {
        self.bytes(value.as_bytes());
    }

    fn operation(&mut self, operation: &OperationReference) {
        self.u32(operation.module_path.len() as u32);
        for segment in &operation.module_path {
            self.string(segment);
        }
        self.string(&operation.operation_name);
    }

    fn control_value(&mut self, value: super::ControlValue) {
        match value {
            super::ControlValue::Constant(id) => {
                self.u8(0);
                self.u32(id.get());
            }
            super::ControlValue::Parameter { block, ordinal } => {
                self.u8(1);
                self.u32(block.0);
                self.u16(ordinal);
            }
            super::ControlValue::Local { block, node } => {
                self.u8(2);
                self.u32(block.0);
                self.u32(node);
            }
        }
    }

    fn control_block(&mut self, block: &super::ControlBlock) {
        self.u32(block.id.0);
        self.u64(block.parameters.len() as u64);
        for parameter in &block.parameters {
            self.u32(parameter.schema.get());
            match parameter.source {
                super::ControlParameterSource::Scrutinee => self.u8(0),
                super::ControlParameterSource::PatternBinding(local) => {
                    self.u8(2);
                    self.u32(local);
                }
                super::ControlParameterSource::Capture(index) => {
                    self.u8(1);
                    self.u16(index);
                }
                super::ControlParameterSource::IterationCarrier => self.u8(3),
            }
        }
        self.u64(block.operations.len() as u64);
        for operation in &block.operations {
            self.u32(operation.node);
            self.control_operation_body(&operation.body);
            self.u32(operation.schema.get());
            self.u64(operation.inputs.len() as u64);
            for input in &operation.inputs {
                self.control_value(*input);
            }
        }
        self.control_value(block.yield_value);
    }

    fn control_operation_body(&mut self, body: &super::ControlOperationBody) {
        match body {
            super::ControlOperationBody::Operation {
                operation,
                contract,
            } => {
                self.u8(0);
                self.operation(operation);
                self.u32(contract.get());
            }
            super::ControlOperationBody::Match(control) => {
                self.u8(1);
                self.match_declaration(control);
            }
            super::ControlOperationBody::Comprehension(control) => {
                self.u8(2);
                self.comprehension(control);
            }
            super::ControlOperationBody::Recur(ancestor) => {
                self.u8(3);
                self.u8(*ancestor);
            }
            super::ControlOperationBody::Assert => self.u8(8),
            super::ControlOperationBody::RequireCurrent(id) => {
                self.u8(9);
                self.string(&id.0);
                self.string(&id.1);
            }

            super::ControlOperationBody::Suspend => self.u8(4),
            super::ControlOperationBody::Publish => self.u8(5),
            super::ControlOperationBody::Iteration(control) => {
                self.u8(
                    if matches!(control.count, super::IterationCount::Literal(_)) {
                        6
                    } else {
                        7
                    },
                );
                self.iteration(control);
            }
        }
    }

    fn iteration(&mut self, control: &super::IterationDeclaration) {
        match control.count {
            super::IterationCount::Literal(count) => self.u64(count),
            super::IterationCount::Elements { input } => self.u16(input),
        }
        self.u16(control.seed);
        self.u64(control.captures.len() as u64);
        for capture in &control.captures {
            self.u16(capture.input);
            self.u32(capture.schema.get());
            self.u8(u8::from(capture.freeze_on_suspend));
        }
        self.u32(control.carrier.get());
        self.control_block(&control.body);
    }

    fn match_declaration(&mut self, control: &super::MatchDeclaration) {
        self.u16(control.scrutinee);
        self.u8(u8::from(control.partial));
        self.u64(control.captures.len() as u64);
        for capture in &control.captures {
            self.u16(capture.input);
            self.u32(capture.schema.get());
            self.u8(u8::from(capture.freeze_on_suspend));
        }
        self.u64(control.arms.len() as u64);
        for arm in &control.arms {
            match &arm.pattern {
                super::MatchPattern::Literal(constant) => {
                    self.u8(0);
                    self.u32(constant.get());
                }
                super::MatchPattern::Wildcard => self.u8(1),
                super::MatchPattern::Bind => self.u8(2),
                super::MatchPattern::Structural(pattern) => {
                    self.u8(3);
                    self.match_structural_pattern(pattern);
                }
            };
            match &arm.guard {
                None => self.u8(0),
                Some(guard) => {
                    self.u8(1);
                    self.control_block(guard);
                }
            }
            self.control_block(&arm.body);
        }
    }

    fn match_structural_pattern(
        &mut self,
        pattern: &super::CollectionPattern<mech_core::SchemaId, super::MatchPatternValue>,
    ) {
        match pattern {
            super::CollectionPattern::Wildcard => self.u8(0),
            super::CollectionPattern::Bind { local, schema } => {
                self.u8(1);
                self.u32(*local);
                self.u32(schema.get());
            }
            super::CollectionPattern::Equal(super::MatchPatternValue::Literal(constant)) => {
                self.u8(2);
                self.u8(0);
                self.u32(constant.get());
            }
            super::CollectionPattern::Equal(super::MatchPatternValue::Binding(local)) => {
                self.u8(2);
                self.u8(1);
                self.u32(*local);
            }
            super::CollectionPattern::Equal(super::MatchPatternValue::Input(input)) => {
                self.u8(2);
                self.u8(2);
                self.u16(*input);
            }
            super::CollectionPattern::Enum { ordinal, payload } => {
                self.u8(5);
                self.u32(*ordinal);
                match payload {
                    None => self.u8(0),
                    Some(payload) => {
                        self.u8(1);
                        self.match_structural_pattern(payload);
                    }
                }
            }
            super::CollectionPattern::Tuple(items) => {
                self.u8(3);
                self.u64(items.len() as u64);
                for item in items {
                    self.match_structural_pattern(item);
                }
            }
            super::CollectionPattern::Array {
                prefix,
                rest,
                suffix,
            } => {
                self.u8(4);
                self.u64(prefix.len() as u64);
                for item in prefix {
                    self.match_structural_pattern(item);
                }
                match rest {
                    None => self.u8(0),
                    Some(rest) => {
                        self.u8(1);
                        self.match_structural_pattern(rest);
                    }
                }
                self.u64(suffix.len() as u64);
                for item in suffix {
                    self.match_structural_pattern(item);
                }
            }
        }
    }

    fn comprehension_value(&mut self, value: super::ComprehensionValue) {
        match value {
            super::ComprehensionValue::Constant(id) => {
                self.u8(0);
                self.u32(id.get());
            }
            super::ComprehensionValue::Input(ordinal) => {
                self.u8(1);
                self.u16(ordinal);
            }
            super::ComprehensionValue::Local(local) => {
                self.u8(2);
                self.u32(local);
            }
        }
    }

    fn collection_pattern(&mut self, pattern: &super::CollectionPattern) {
        match pattern {
            super::CollectionPattern::Wildcard => self.u8(0),
            super::CollectionPattern::Bind { local, schema } => {
                self.u8(1);
                self.u32(*local);
                self.u32(schema.get());
            }
            super::CollectionPattern::Equal(value) => {
                self.u8(2);
                self.comprehension_value(*value);
            }
            super::CollectionPattern::Enum { ordinal, payload } => {
                self.u8(5);
                self.u32(*ordinal);
                match payload {
                    None => self.u8(0),
                    Some(payload) => {
                        self.u8(1);
                        self.collection_pattern(payload);
                    }
                }
            }
            super::CollectionPattern::Tuple(items) => {
                self.u8(3);
                self.u64(items.len() as u64);
                for item in items {
                    self.collection_pattern(item);
                }
            }
            super::CollectionPattern::Array {
                prefix,
                rest,
                suffix,
            } => {
                self.u8(4);
                self.u64(prefix.len() as u64);
                for item in prefix {
                    self.collection_pattern(item);
                }
                match rest {
                    None => self.u8(0),
                    Some(rest) => {
                        self.u8(1);
                        self.collection_pattern(rest);
                    }
                }
                self.u64(suffix.len() as u64);
                for item in suffix {
                    self.collection_pattern(item);
                }
            }
        }
    }

    fn comprehension(&mut self, control: &super::ComprehensionDeclaration) {
        self.u32(control.id.0);
        self.u8(match control.kind {
            super::ComprehensionKind::Matrix => 0,
            super::ComprehensionKind::Set => 1,
            super::ComprehensionKind::MatrixPreserveShape => 2,
            super::ComprehensionKind::MatrixHorizontalBlocks { .. } => 3,
        });
        if let super::ComprehensionKind::MatrixHorizontalBlocks { rows } = control.kind {
            match rows {
                super::MatrixBlockRows::InferOrZero => self.u8(0),
                super::MatrixBlockRows::Fixed(rows) => {
                    self.u8(1);
                    self.u64(rows);
                }
                super::MatrixBlockRows::InputMatrixElements { input } => {
                    self.u8(2);
                    self.u16(input);
                }
            }
        }
        self.u64(control.steps.len() as u64);
        for step in &control.steps {
            match step {
                super::ComprehensionStep::Generator { source, pattern } => {
                    self.u8(0);
                    self.comprehension_value(*source);
                    self.collection_pattern(pattern);
                }
                super::ComprehensionStep::Filter(value) => {
                    self.u8(1);
                    self.comprehension_value(*value);
                }
                super::ComprehensionStep::Operation(operation) => {
                    self.u8(2);
                    self.u32(operation.local);
                    self.control_operation_body(&operation.body);
                    self.u32(operation.schema.get());
                    self.u64(operation.inputs.len() as u64);
                    for value in &operation.inputs {
                        self.comprehension_value(*value);
                    }
                }
            }
        }
        self.comprehension_value(control.yield_value);
    }

    fn fsm_value(&mut self, value: &super::FsmValue) {
        match value {
            super::FsmValue::Input(input) => {
                self.u8(0);
                self.u16(*input);
            }
            super::FsmValue::Tuple(items) => {
                self.u8(1);
                self.u64(items.len() as u64);
                for item in items {
                    self.fsm_value(item);
                }
            }
            super::FsmValue::Array(items) => {
                self.u8(2);
                self.u64(items.len() as u64);
                for item in items {
                    self.fsm_value(item);
                }
            }
            super::FsmValue::AtomStruct { name, items } => {
                self.u8(3);
                self.string(name);
                self.u64(items.len() as u64);
                for item in items {
                    self.fsm_value(item);
                }
            }
            super::FsmValue::TupleStruct { name, items } => {
                self.u8(4);
                self.string(name);
                self.u64(items.len() as u64);
                for item in items {
                    self.fsm_value(item);
                }
            }
        }
    }

    fn source(&mut self, source: ArtifactSource) {
        match source {
            ArtifactSource::Constant(constant) => {
                self.u8(0);
                self.u32(constant.get());
            }
            ArtifactSource::Slot(slot) => {
                self.u8(1);
                self.u32(slot.get());
            }
        }
    }
}

pub(super) fn program_revision(
    draft: &ProgramArtifactDraft,
) -> Result<ProgramRevision, ArtifactBuildError> {
    revision(RevisionData {
        schemas: &draft.schemas,
        constants: &draft.constants,
        contracts: &draft.contracts,
        requirements: &draft.requirements,
        inputs: &draft.inputs,
        slots: &draft.slots,
        nodes: &draft.nodes,
        bindings: &draft.bindings,
        outputs: &draft.outputs,
        constraints: &draft.constraints,
        compute_regions: &draft.compute_regions,
        source_nominal_declarations: &[],
        sample_producers: &Default::default(),
        slot_units: &Default::default(),
        opaque_outputs: &Default::default(),
        callback_selectors: &Default::default(),
    })
}

pub(super) fn program_artifact_revision(
    artifact: &ProgramArtifact,
    declarations: &[SourceNominalDeclaration],
) -> Result<ProgramRevision, ArtifactBuildError> {
    revision(RevisionData {
        schemas: artifact.schemas(),
        constants: artifact.constants(),
        contracts: artifact.contracts(),
        requirements: artifact.requirements(),
        inputs: artifact.inputs(),
        slots: artifact.slots(),
        nodes: artifact.nodes(),
        bindings: artifact.bindings(),
        outputs: artifact.outputs(),
        constraints: artifact.constraints(),
        compute_regions: artifact.compute_regions(),
        source_nominal_declarations: declarations,
        sample_producers: artifact.sample_producers(),
        slot_units: artifact.slot_units(),
        opaque_outputs: artifact.opaque_outputs(),
        callback_selectors: artifact.callback_selectors(),
    })
}

struct RevisionData<'a> {
    schemas: &'a mech_core::SchemaTable,
    constants: &'a mech_core::ConstantStore,
    contracts: &'a mech_core::OperationContractTable,
    requirements: &'a super::ApplicationRequirementTable,
    inputs: &'a [super::InputDeclaration],
    slots: &'a [super::SlotDeclaration],
    nodes: &'a [super::NodeDeclaration],
    bindings: &'a [BindingDeclaration],
    outputs: &'a [super::OutputDeclaration],
    constraints: &'a [super::IntegrityConstraintDeclaration],
    compute_regions: &'a [super::ComputeRegionDeclaration],
    source_nominal_declarations: &'a [SourceNominalDeclaration],
    sample_producers: &'a super::model::SampleProducers,
    slot_units: &'a super::model::SlotUnitKeys,
    opaque_outputs: &'a super::model::OpaqueOutputs,
    callback_selectors: &'a super::model::CallbackSelectors,
}

fn revision(draft: RevisionData<'_>) -> Result<ProgramRevision, ArtifactBuildError> {
    let mut writer = CanonicalArtifactWriter::new();
    writer.u32(draft.schemas.len() as u32);
    for raw in 0..draft.schemas.len() {
        let entry = draft
            .schemas
            .entry(SchemaId::new(raw as u32))
            .expect("dense SchemaTable");
        writer.bytes(entry.key().as_bytes());
        writer.bytes(entry.canonical_bytes());
    }

    writer.u32(draft.constants.len() as u32);
    for raw in 0..draft.constants.len() {
        let entry = draft
            .constants
            .entry(ConstantId::new(raw as u32))
            .expect("dense ConstantStore");
        let value = entry.value();
        writer.bytes(entry.hash().as_bytes());
        writer.bytes(value.schema_key().as_bytes());
        writer.bytes(&value.shape().canonical_bytes());
        writer.bytes(&value.canonical_payload_bytes(draft.schemas)?);
    }

    writer.bytes(&draft.contracts.canonical_bytes()?);

    writer.u32(draft.requirements.len() as u32);
    for (_, requirement) in draft.requirements.iter() {
        writer.bytes(&canonical_application_requirement_bytes(requirement)?);
    }

    writer.u32(draft.inputs.len() as u32);
    for input in draft.inputs {
        writer.u32(input.input.get());
        writer.string(&input.name);
        writer.u32(input.slot.get());
        writer.u32(input.schema.get());
    }

    writer.u32(draft.slots.len() as u32);
    for slot in draft.slots {
        writer.u32(slot.slot.get());
        writer.u32(slot.schema.get());
        writer.u8(match slot.role {
            SlotRole::Input => 0,
            SlotRole::State => 1,
            SlotRole::Derived => 2,
            SlotRole::Output => 3,
        });
        match slot.producer {
            ProducerReference::Input(input) => {
                writer.u8(0);
                writer.u32(input.get());
            }
            ProducerReference::NodeOutput {
                node,
                output_ordinal,
            } => {
                writer.u8(1);
                writer.u32(node.get());
                writer.u16(output_ordinal);
            }
            ProducerReference::Output { output, source } => {
                writer.u8(2);
                writer.u32(output.get());
                match source {
                    ArtifactSource::Constant(constant) => {
                        writer.u8(0);
                        writer.u32(constant.get());
                    }
                    ArtifactSource::Slot(slot) => {
                        writer.u8(1);
                        writer.u32(slot.get());
                    }
                }
            }
        }
        match slot.initializer {
            None => writer.u8(0),
            Some(InitializerReference::Constant(constant)) => {
                writer.u8(1);
                writer.u32(constant.get());
            }
            Some(InitializerReference::Activation(slot)) => {
                writer.u8(2);
                writer.u32(slot.get());
            }
        }
    }

    writer.u32(draft.nodes.len() as u32);
    for node in draft.nodes {
        writer.u32(node.node.get());
        match &node.body {
            super::ExecutableNodeBody::Operation(operation) => {
                writer.u8(0);
                writer.operation(&operation.operation);
                writer.u32(operation.contract.get());
                match operation.requirement {
                    None => writer.u8(0),
                    Some(requirement) => {
                        writer.u8(1);
                        writer.u32(requirement.get());
                    }
                }
            }
            super::ExecutableNodeBody::Comprehension(control) => {
                writer.u8(2);
                writer.comprehension(control);
            }
            super::ExecutableNodeBody::Match(control) => {
                writer.u8(1);
                writer.match_declaration(control);
            }
            super::ExecutableNodeBody::Trigger(tree) => {
                use super::TriggerOp::*;
                writer.u8(7);
                writer.u64(tree.len() as u64);
                for step in tree {
                    match step {
                        Input { label, producer } => {
                            writer.u8(0);
                            writer.string(label);
                            writer.string(&producer.0);
                            writer.string(&producer.1);
                        }
                        Tick => writer.u8(1),
                        And => writer.u8(2),
                        Or => writer.u8(3),
                        Rendezvous(n) => {
                            writer.u8(4);
                            writer.u16(*n);
                        }
                    }
                }
            }
            super::ExecutableNodeBody::Activation(control) => {
                writer.u8(4);
                writer.match_declaration(control);
            }
            super::ExecutableNodeBody::Iteration(control) => {
                writer.u8(
                    if matches!(control.count, super::IterationCount::Literal(_)) {
                        5
                    } else {
                        6
                    },
                );
                writer.iteration(control);
            }
            super::ExecutableNodeBody::Fsm(control) => {
                writer.u8(3);
                writer.string(&control.machine);
                writer.u64(control.arguments.len() as u64);
                for argument in &control.arguments {
                    match &argument.name {
                        None => writer.u8(0),
                        Some(name) => {
                            writer.u8(1);
                            writer.string(name);
                        }
                    }
                    writer.u16(argument.input);
                }
                writer.u64(control.stages.len() as u64);
                for stage in &control.stages {
                    writer.u8(match stage.kind {
                        super::FsmStageKind::State => 0,
                        super::FsmStageKind::Async => 1,
                        super::FsmStageKind::Output => 2,
                    });
                    writer.fsm_value(&stage.value);
                }
            }
        }
        writer.u32(node.input_bindings.start);
        writer.u32(node.input_bindings.end);
        writer.u32(node.output_bindings.start);
        writer.u32(node.output_bindings.end);
    }

    writer.u32(draft.bindings.len() as u32);
    for binding in draft.bindings {
        match binding {
            BindingDeclaration::Input {
                id,
                node,
                port_ordinal,
                source,
            } => {
                writer.u8(0);
                writer.u32(id.get());
                writer.u32(node.get());
                writer.u16(*port_ordinal);
                writer.source(*source);
            }
            BindingDeclaration::Output {
                id,
                node,
                port_ordinal,
                target,
            } => {
                writer.u8(1);
                writer.u32(id.get());
                writer.u32(node.get());
                writer.u16(*port_ordinal);
                writer.u32(target.get());
            }
        }
    }

    writer.u32(draft.outputs.len() as u32);
    for output in draft.outputs {
        writer.u32(output.output.get());
        writer.string(&output.name);
        writer.u32(output.source.get());
        writer.u32(output.schema.get());
    }

    writer.u32(draft.constraints.len() as u32);
    for constraint in draft.constraints {
        writer.u32(constraint.constraint.get());
        writer.string(&constraint.name);
        writer.operation(&constraint.operation);
        writer.u32(constraint.contract.get());
        writer.u32(constraint.inputs.len() as u32);
        for source in &constraint.inputs {
            writer.source(*source);
        }
    }

    // Preserve revision identity for ordinary bytecode-v1 artifacts while
    // making explicit interactive query identity part of artifacts that use
    // the optional extension.
    let interactive_output_count = draft
        .outputs
        .iter()
        .filter(|output| output.interactive_binding.is_some())
        .count();
    if interactive_output_count != 0 {
        writer.bytes(b"interactive-output-symbols-v1");
        writer.u32(interactive_output_count as u32);
        for output in draft.outputs {
            if let Some(binding) = &output.interactive_binding {
                writer.u32(output.output.get());
                writer.string(&binding.lexical_name);
                writer.source(binding.artifact_source);
                writer.u32(binding.storage.get());
                writer.u32(binding.output.get());
            }
        }
    }

    // Preserve revision identity for ordinary bytecode-v1 artifacts while
    // making the optional compute extension part of region-bearing identity.
    if !draft.compute_regions.is_empty() {
        writer.bytes(b"compute-regions-v1");
        writer.u32(draft.compute_regions.len() as u32);
        for region in draft.compute_regions {
            writer.u32(region.id.get());
            writer.string(&region.name);
            writer.u8(match region.placement {
                ComputePlacement::Compute => 1,
                ComputePlacement::Cpu => 2,
                ComputePlacement::Gpu => 3,
            });
            writer.u32(region.nodes.len() as u32);
            for node in &region.nodes {
                writer.u32(node.get());
            }
        }
    }

    // An absent source table preserves the canonical bytes and revision of
    // existing artifacts. Declaration-bearing identity commits the typed
    // schemas above together with their defining document and relative path.
    if !draft.source_nominal_declarations.is_empty() {
        writer.bytes(b"source-nominal-declarations-v1");
        writer.u64(draft.source_nominal_declarations.len() as u64);
        for declaration in draft.source_nominal_declarations {
            writer.u64(declaration.document_id);
            writer.u64(declaration.relative_path.len() as u64);
            for segment in &declaration.relative_path {
                writer.string(segment);
            }
            writer.u32(declaration.schema.get());
        }
    }

    if !draft.sample_producers.is_empty() {
        writer.bytes(b"observation-producers-v1");
        writer.u64(draft.sample_producers.len() as u64);
        for (slot, requirement) in draft.sample_producers {
            writer.u32(slot.get());
            writer.string(&requirement.producer.0);
            writer.string(&requirement.producer.1);
        }
        for (slot, requirement) in draft.sample_producers {
            if requirement.at_use {
                writer.bytes(b"observation-at-use-v1");
                writer.u32(slot.get());
            }
            if let Some((module, activation)) = &requirement.activation {
                writer.bytes(b"observation-activation-v1");
                writer.u32(slot.get());
                writer.string(module);
                writer.string(activation);
            }
            for (module, activation) in &requirement.compositions {
                writer.bytes(b"observation-composition-v1");
                writer.u32(slot.get());
                writer.string(module);
                writer.string(activation);
            }
        }
    }

    if !draft.callback_selectors.is_empty() {
        writer.bytes(b"callback-selectors-v1");
        writer.u64(draft.callback_selectors.len() as u64);
        for (slot, selector) in draft.callback_selectors {
            writer.u32(slot.get());
            writer.string(&selector.name);
            writer.bytes(&selector.contract);
            writer.u64(selector.targets.len() as u64);
            for target in &selector.targets {
                writer.u8(u8::from(target.is_some()));
                if let Some((module, name)) = target {
                    writer.string(module);
                    writer.string(name);
                }
            }
        }
    }

    if !draft.opaque_outputs.is_empty() {
        writer.bytes(b"opaque-outputs-v1");
        writer.u64(draft.opaque_outputs.len() as u64);
        for (output, key) in draft.opaque_outputs {
            writer.u32(output.get());
            writer.bytes(key);
        }
    }

    if !draft.slot_units.is_empty() {
        let opaque = draft
            .slot_units
            .values()
            .any(|v| matches!(v, super::SemanticIdentity::Opaque(_)));
        writer.bytes(if opaque {
            b"state-units-v2"
        } else {
            b"state-units-v1"
        });
        writer.u64(draft.slot_units.len() as u64);
        for (slot, key) in draft.slot_units {
            writer.u32(slot.get());
            if opaque {
                writer.u8(u8::from(matches!(key, super::SemanticIdentity::Opaque(_))));
            }
            writer.bytes(&key.key());
        }
    }

    Ok(ProgramRevision::from_bytes(writer.hash.finalize().into()))
}
