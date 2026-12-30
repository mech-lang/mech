#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) use document_lowering::{
    document_functions::{function_calls, recursive, references_variable},
    document_imports::CatalogScope,
};
#[path = "ordered_effects.rs"]
mod ordered_effects;
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
#[path = "typed_calls.rs"]
mod typed_calls;
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
use ordered_effects::Region;

#[path = "numeric_boundaries.rs"]
mod numeric_boundaries;
#[cfg(feature = "semantic-compiler")]
#[path = "numeric_emission.rs"]
mod numeric_emission;

#[path = "dimension_remap.rs"]
mod dimension_remap;
use dimension_remap::Remapping as DimensionRemapping;
#[path = "selector_ranges.rs"]
mod selector_ranges;
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) use selector_ranges::selector_width;
#[path = "selected_matrix_result.rs"]
mod selected_matrix_result;
use selected_matrix_result::selected_matrix_result_schema;
#[path = "function_argument_shape.rs"]
mod function_argument_shape;

#[path = "annotation_conversion_shape.rs"]
mod annotation_conversion_shape;

#[path = "annotation_shape_identity.rs"]
mod annotation_shape_identity;

#[cfg(all(
    test,
    feature = "matrix",
    feature = "set",
    feature = "u8",
    feature = "convert"
))]
#[path = "annotation_conversion_shape_tests.rs"]
mod annotation_conversion_shape_tests;

#[path = "application.rs"]
mod application;
use application::{PendingIteration, resolve_iteration};
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) use application::{ApplicationCount, application_arguments, application_count};

#[path = "constant_binding.rs"]
mod constant_binding;

#[path = "lexical_invariants.rs"]
mod lexical_invariants;

#[path = "comprehension.rs"]
mod comprehension;
use comprehension::{PendingComprehension, resolve_comprehension};

#[path = "comprehension_order.rs"]
mod comprehension_order;
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) use comprehension::array_pattern;
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) use comprehension_order::{QualifierOrder, qualifier_order};

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[path = "pending_schema.rs"]
mod pending_schema;
use pending_schema::{FinalizeSourceSchema, PendingSchema, SourceSchemaRef};

#[path = "declarations.rs"]
mod declarations;
pub(crate) use declarations::{Declarations, Role};

#[path = "document_lowering.rs"]
mod document_lowering;
use document_lowering::document_functions::{CallArgument, ResolvedDocumentCall};
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) use document_lowering::{PendingEnums, RetainedMember, document_fsms::DeclaredFsm};

#[path = "output_projection.rs"]
mod output_projection;

#[path = "underscore_addressing.rs"]
mod underscore_addressing;

#[path = "sequence_fold.rs"]
mod sequence_fold;

#[cfg(all(feature = "resident-artifact", feature = "pure_text"))]
#[path = "joined_text_consumers.rs"]
mod joined_text_consumers;

use mech_core::snapshot::{
    Complex32Bits, Complex64Bits, EnumDraft, F32Bits, F64Bits, OptionDraft, ReifiedKind,
    ReifiedTypeDraft, SnapshotValidationContext,
};
use mech_core::{
    BuiltinKindPredicate, BuiltinScalarKind, CanonicalNominalPath, CardinalitySpec,
    ComputePlacement, ConstantId, ConstantStore, ConstantStoreBuilder, DimensionEnvironmentBuilder,
    DimensionExpr, DimensionLifetime, DimensionParameterDeclaration, DimensionParameterId,
    DimensionParameterOrigin, FloatWidth, InputKindScheme, IntegerInterval, IntegerWidth, KindExpr,
    KindField, KindId, NamedKindPathResolver, NodeId, NominalKey, NominalKind,
    OperationContractDeclaration, ResolvedOutputSchemaRule, ResolvedType, Schema, SchemaBody,
    SchemaDraft, SchemaField, SchemaId, SchemaTable, SchemaTableBuilder, TypeConstraintOrigin,
    Value, ValueDataDraft, ValueDraft, execute_conversion_draft, plan_explicit_cast,
    plan_numeric_promotion,
};
use mech_syntax::document::{
    AnyCallArgumentSyntax, ArgumentListSyntax, AstNode, CanonicalOperator, ComprehensionQualifierValueSyntax,
    DocumentId, DocumentScopeId, DocumentSyntax, ExpressionBodySyntax, ExpressionSyntax,
    FactorSyntax, FactorValueSyntax, FormulaSyntax, FsmPipeSyntax, FsmStageSyntax,
    IntegerLiteralSyntax, KindAnnotationSyntax, KindSyntax, KindValueSyntax, LiteralSyntax,
    LiteralValueSyntax, MapEntrySyntax, MapSyntax, MatrixComprehensionSyntax, MatrixSyntax, MemberSuffixSyntax, NodeFlags,
    ReceiverMemberSyntax,
    OperatorSyntax, PatternSyntax, PatternValueSyntax, RangeExpressionSyntax, RecordSyntax,
    RecursiveSyntaxNode, Revision, SetComprehensionSyntax, SetSyntax, SliceStemSyntax, SliceSyntax,
    StructureSyntax, StructureValueSyntax, SubscriptItemSyntax, SubscriptValueSyntax, SyntaxKind,
    SyntaxNode, TableSyntax, TableValueSyntax, TextRange, TupleStructSyntax, TupleSyntax,
    VariableDefineSyntax, VariableStemSyntax, VariableSyntax,
};

use crate::structural_coverage::{
    StructuralCoveragePattern, StructuralCoverageSpace, StructuralPatternCoverage,
};
use crate::{
    ArtifactBuildContext, ArtifactBuildError, ComputeRegionDeclaration, OperationReference,
    ProgramArtifact, SourceInput, SourceNode, SourceNodeOutput, SourceOutput, SourceProgram,
    SourceState, SourceValue,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct SourceSemanticAnchor {
    pub document: DocumentId,
    pub revision: Revision,
    pub range: TextRange,
}

impl SourceSemanticAnchor {
    pub(crate) fn for_node(node: &SyntaxNode) -> Self {
        Self {
            document: node.source().document(),
            revision: node.source().revision(),
            range: node.range(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceSemanticNode {
    pub operation: String,
    pub role: &'static str,
    pub detail: Option<String>,
    pub anchor: SourceSemanticAnchor,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceSemanticPattern {
    pub source: String,
    pub bindings: Box<[String]>,
    pub anchor: SourceSemanticAnchor,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SourceSemanticMap {
    pub inputs: Box<[SourceSemanticAnchor]>,
    pub nodes: Box<[SourceSemanticNode]>,
    pub patterns: Box<[SourceSemanticPattern]>,
    pub outputs: Box<[SourceSemanticAnchor]>,
}

use crate::artifact::SemanticIdentity;

/// The complete engine-owned input to canonical artifact construction.
#[derive(Clone)]
pub struct CanonicalSourceProgram {
    document_owner: Option<DocumentScopeId>,
    program: SourceProgram,
    schemas: SchemaTable,
    constants: ConstantStore,
    contracts: Box<[Option<OperationContractDeclaration>]>,
    source_map: SourceSemanticMap,
    document_outputs: Box<[SourceDocumentOutput]>,
    document_exports: Box<[SourceDocumentExport]>,
    compute_region: Option<(String, ComputePlacement)>,
    source_nominal_declarations: Box<[crate::SourceNominalDeclaration]>,
    state_keys: BTreeMap<u32, SemanticIdentity>,
    output_keys: BTreeMap<u32, SemanticIdentity>,
    callback_selectors: BTreeMap<u32, crate::artifact::CallbackSelector>,
    observation_units: BTreeMap<String, [u8; 32]>,
}

/// The installed distribution is authoritative, including an empty one.
/// A standalone compilation has only maintained language contracts.
/// Selection and emission must agree on the declaration and result shape.
pub(crate) fn exported_type(
    catalog: Option<&mech_core::FunctionCatalog>,
    name: &str,
) -> Option<mech_core::FunctionTypeDeclaration> {
    match catalog {
        Some(catalog) => catalog.source_type_declaration(name).cloned(),
        None => mech_core::maintained_source_type_declaration(name).ok(),
    }
}

pub(crate) fn exported_contract(
    catalog: Option<&mech_core::FunctionCatalog>,
    name: &str,
    inputs: usize,
    matrix: bool,
) -> Option<OperationContractDeclaration> {
    match catalog {
        Some(catalog) => catalog
            .source_operation_contract(name, inputs, matrix)
            .cloned(),
        None => mech_core::maintained_operation_contract(name, inputs, matrix),
    }
}

fn closed_input_schema_drafts(
    schemas: BTreeMap<String, SchemaBody>,
) -> BTreeMap<String, SchemaDraft> {
    schemas
        .into_iter()
        .map(|(name, body)| {
            (
                name,
                SchemaDraft {
                    body,
                    dimension_parameters: Box::new([]),
                },
            )
        })
        .collect()
}

/// One retained root in an explicitly ordered compilation. Imported roots refer
/// to exported graph bindings, so their live dependencies remain in the artifact.
#[derive(Clone)]
pub struct CanonicalOrderedDocument<S = SchemaBody> {
    pub document: DocumentSyntax,
    pub nominal_origin: Option<CanonicalNominalPath>,
    pub nominal_package_id: Option<String>,
    pub identity: usize,
    /// Whether this document was named by the caller and therefore owns a
    /// published root result. Linked dependencies retain their live graph and
    /// exports without becoming additional program outputs.
    pub publish_result: bool,
    pub input_schemas: BTreeMap<String, S>,
    pub resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    pub imports: BTreeMap<String, CanonicalOrderedImport>,
    pub resolved_modules: BTreeSet<String>,
}

#[derive(Clone)]
pub enum CanonicalOrderedImport {
    Value(Value),
    RootExport { root: usize, name: String },
}

struct PendingSelection {
    operation: Option<&'static str>,
    inputs: Vec<PendingValue>,
    schema: SchemaDraft,
}

/// A store targets a specific version of the containing value. Keep its
/// resolved selector edges together through RHS evaluation and writeback.
struct AssignmentPlace {
    base: PendingValue,
    selectors: Vec<PendingValue>,
    operation: &'static str,
}

/// An addressed update retains all its selectors. Only a relative range
/// or a coordinate pair demands the actual edge of an intermediate view.
struct MatrixAssignment {
    place: AssignmentPlace,
    schema: PendingSchema,
    projected: PendingValue,
    pending: Vec<(PendingSelection, SyntaxNode)>,
}

impl CanonicalSourceFrontend {
    /// Lower retained roots into one graph in dependency order and publish
    /// their results in caller order. No root text is joined or reparsed.
    pub fn compile_ordered_documents_with_catalog(
        &self,
        documents: &[CanonicalOrderedDocument],
        catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        let documents = documents
            .iter()
            .map(|root| CanonicalOrderedDocument {
                document: root.document.clone(),
                nominal_origin: root.nominal_origin.clone(),
                nominal_package_id: root.nominal_package_id.clone(),
                identity: root.identity,
                publish_result: root.publish_result,
                input_schemas: closed_input_schema_drafts(root.input_schemas.clone()),
                resource_writes: root.resource_writes.clone(),
                imports: root.imports.clone(),
                resolved_modules: root.resolved_modules.clone(),
            })
            .collect::<Vec<_>>();
        self.compile_ordered_documents_with_catalog_schema_drafts(&documents, catalog)
    }

    /// Lower ordered roots without closing declared input dimensions.
    pub fn compile_ordered_documents_with_catalog_schema_drafts(
        &self,
        documents: &[CanonicalOrderedDocument<SchemaDraft>],
        catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        for root in documents {
            reject_recovered_syntax(&root.document)?;
        }
        document_lowering::compile_ordered_documents(documents, catalog, self)
    }
}

/// Canonical semantic partitions for one mixed coordinator/compute document.
/// Every partition is derived from the same retained syntax snapshot; no text
/// projection or second parser owns either executable graph.
pub struct CanonicalMixedSourcePrograms {
    pub region_name: String,
    pub placement: ComputePlacement,
    pub coordinator: CanonicalSourceProgram,
    pub compute: CanonicalSourceProgram,
    pub compute_initializers: CanonicalSourceProgram,
}

pub use document_lowering::CanonicalCoordinatorPlan;
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub use document_lowering::document_functions::context_inputs::CanonicalContextRequirement;

/// Compute programs plus retained coordinator lowering, ready for interface planning.
/// The runtime compiles the compute artifacts before completing `coordinator`.
pub struct CanonicalMixedSourcePreparation {
    pub region_name: String,
    pub placement: ComputePlacement,
    pub coordinator: CanonicalCoordinatorPlan,
    pub compute: CanonicalSourceProgram,
    pub compute_initializers: CanonicalSourceProgram,
}

/// A typed route from document presentation to an existing artifact output.
/// Source anchors are held once in `SourceSemanticMap::outputs[output]`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceDocumentOutput {
    pub output: u32,
    pub kind: SourceDocumentOutputKind,
    /// Whether this output owns a visible document presentation slot.
    /// The aggregate program result remains available to execution consumers
    /// even when its producing inline/fence already owns presentation or is
    /// explicitly hidden.
    pub visible: bool,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SourceDocumentOutputKind {
    Program,
    Inline,
    Fence,
}

/// A document export connected to the artifact output that carries its value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceDocumentExport {
    pub output: u32,
    pub name: String,
}

/// A predicate controls staging, never the provider's input schema or
/// protocol. This operation is only supported for a deferred write.
fn guarded_write_contract(
    provider: &OperationContractDeclaration,
) -> Option<OperationContractDeclaration> {
    if !matches!(
        provider.interaction,
        mech_core::ExternalInteraction::Effect(_)
    ) || !provider.outputs.is_empty()
    {
        return None;
    }
    let mut ports = provider.inputs.resolve(1).ok()?.into_vec();
    ports.push(mech_core::InputPortPolicy {
        access: mech_core::AccessMode::Read,
        delivery: mech_core::DeliveryMode::Signal,
    });
    Some(OperationContractDeclaration {
        inputs: mech_core::InputPortLayout::Fixed(ports.into_boxed_slice()),
        ..provider.clone()
    })
}

impl CanonicalSourceProgram {
    /// Original retained scope selected by document/Mika compilation.
    /// Expression-only programs do not claim a document presentation owner.
    pub const fn document_owner(&self) -> Option<DocumentScopeId> {
        self.document_owner
    }

    pub(crate) fn with_compute_region(
        mut self,
        name: String,
        placement: ComputePlacement,
    ) -> Result<Self, SourceSemanticError> {
        if name.trim().is_empty() {
            return Err(SourceSemanticError {
                code: "source-semantics/empty-compute-region-name",
                message: "canonical compute region name must not be empty".to_owned(),
                anchor: self
                    .source_map
                    .outputs
                    .first()
                    .copied()
                    .unwrap_or(SourceSemanticAnchor {
                        document: DocumentId(0),
                        revision: Revision(0),
                        range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
                    }),
            });
        }
        self.compute_region = Some((name, placement));
        Ok(self)
    }

    /// Choose the public identity of the implicit result when adapting a frozen program contract.
    #[cfg(all(feature = "resident-artifact", feature = "semantic-compiler"))]
    pub(crate) fn with_primary_output_name(mut self, name: &str) -> Self {
        self.program.outputs[0].name = name.to_owned();
        self
    }

    pub const fn program(&self) -> &SourceProgram {
        &self.program
    }

    /// Input names referenced by executable semantic bindings, excluding
    /// declarations retained solely while inferring a detached initializer.
    pub fn referenced_input_names(&self) -> BTreeSet<String> {
        let mut referenced = BTreeSet::new();
        let mut retain = |value: &SourceValue| {
            if let SourceValue::Input(ordinal) = value {
                referenced.insert(self.program.inputs[*ordinal as usize].name.clone());
            }
        };
        for state in &self.program.states {
            if let Some(value) = &state.initializer {
                retain(value);
            }
        }
        for node in &self.program.nodes {
            for value in &node.inputs {
                retain(value);
            }
        }
        for output in &self.program.outputs {
            retain(&output.source);
        }
        for constraint in &self.program.constraints {
            for value in &constraint.inputs {
                retain(value);
            }
        }
        referenced
    }

    pub const fn schemas(&self) -> &SchemaTable {
        &self.schemas
    }

    pub const fn constants(&self) -> &ConstantStore {
        &self.constants
    }

    pub const fn contracts(&self) -> &[Option<OperationContractDeclaration>] {
        &self.contracts
    }

    pub const fn source_map(&self) -> &SourceSemanticMap {
        &self.source_map
    }

    /// Artifact transport identity for the source input at the same ordinal.
    /// Source names and anchors remain available through `program` and `source_map`.
    pub fn artifact_input_name(&self, ordinal: usize) -> Option<String> {
        self.program
            .inputs
            .get(ordinal)
            .map(|input| crate::encode_source_input_name(&input.name))
    }

    pub const fn document_outputs(&self) -> &[SourceDocumentOutput] {
        &self.document_outputs
    }

    pub const fn document_exports(&self) -> &[SourceDocumentExport] {
        &self.document_exports
    }

    pub fn compile_artifact(&self) -> Result<ProgramArtifact, ArtifactBuildError> {
        let contracts = self
            .contracts
            .iter()
            .enumerate()
            .map(|(index, contract)| match &self.program.nodes[index].body {
                crate::SourceNodeBody::Operation { operation, .. } => contract
                    .as_ref()
                    .map(Some)
                    .ok_or_else(|| ArtifactBuildError::MissingOperationContract {
                        node: NodeId(index as u32),
                        operation: operation.clone(),
                    }),
                crate::SourceNodeBody::Match(_)
                | crate::SourceNodeBody::Activation(_)
                | crate::SourceNodeBody::Comprehension(_)
                | crate::SourceNodeBody::Iteration(_) => Ok(None),
                crate::SourceNodeBody::Fsm(_) => Ok(None),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut artifact_program = self.program.clone();
        for input in &mut artifact_program.inputs {
            input.name = crate::encode_source_input_name(&input.name);
        }
        let artifact = crate::compile_source_program_with_control_contracts(
            &artifact_program,
            &mut ArtifactBuildContext::new(&self.schemas, &self.constants),
            &contracts,
        )?;
        self.attach_compute_region(artifact)
            .and_then(|artifact| self.attach_nominal_declarations(artifact))
    }

    /// Compile an artifact after resolving every external node against the
    /// exact provider contract selected by the product boundary.
    #[cfg(feature = "semantic-compiler")]
    pub fn compile_artifact_with_external_contracts(
        &self,
        resolver: &dyn crate::ExternalRequirementContractResolver,
    ) -> mech_core::MResult<ProgramArtifact> {
        let contracts = self
            .contracts
            .iter()
            .enumerate()
            .map(|(index, contract)| match &self.program.nodes[index].body {
                crate::SourceNodeBody::Operation {
                    operation,
                    requirement,
                } => {
                    let resolved = requirement
                        .map(|requirement| {
                            self.program.requirements.get(requirement).ok_or_else(|| {
                                mech_core::MechError::new(
                                    mech_core::GenericError {
                                        msg: format!(
                                            "canonical external node {index} references an unknown requirement"
                                        ),
                                    },
                                    None,
                                )
                            })
                        })
                        .transpose()?
                        .map(|requirement| resolver.resolve_external_contract(requirement))
                        .transpose()?
                        .flatten();
                    if operation.is_guarded_write() {
                        let provider = resolved.ok_or_else(|| {
                            mech_core::MechError::new(mech_core::GenericError {
                                msg: format!("conditional write at node {index} has no provider contract"),
                            }, None)
                        })?;
                        let full = guarded_write_contract(provider);
                        return full.map(|d| Some(std::borrow::Cow::Owned(d))).ok_or_else(|| {
                            mech_core::MechError::new(mech_core::GenericError {
                                msg: format!("conditional write at node {index} requires a deferred provider contract with one input"),
                            }, None)
                        });
                    }
                    resolved.or(contract.as_ref()).map(|d| Some(std::borrow::Cow::Borrowed(d))).ok_or_else(|| {
                        mech_core::MechError::new(
                            mech_core::GenericError {
                                msg: format!(
                                    "canonical node {index} has no operation contract for {operation:?}"
                                ),
                            },
                            None,
                        )
                    })
                }
                crate::SourceNodeBody::Match(_)
                | crate::SourceNodeBody::Activation(_)
                | crate::SourceNodeBody::Comprehension(_)
                | crate::SourceNodeBody::Iteration(_)
                | crate::SourceNodeBody::Fsm(_) => Ok(None),
            })
            .collect::<mech_core::MResult<Vec<_>>>()?;
        let contracts = contracts.iter().map(Option::as_deref).collect::<Vec<_>>();
        let mut artifact_program = self.program.clone();
        for input in &mut artifact_program.inputs {
            input.name = crate::encode_source_input_name(&input.name);
        }
        let artifact = crate::compile_source_program_with_control_contracts(
            &artifact_program,
            &mut ArtifactBuildContext::new(&self.schemas, &self.constants),
            &contracts,
        )
        .map_err(|error| {
            mech_core::MechError::new(
                mech_core::GenericError {
                    msg: format!("unable to compile canonical source artifact: {error:?}"),
                },
                None,
            )
            .with_compiler_loc()
        })?;
        self.attach_compute_region(artifact)
            .and_then(|artifact| self.attach_nominal_declarations(artifact))
            .map_err(|error| {
                mech_core::MechError::new(
                    mech_core::GenericError {
                        msg: format!("unable to attach canonical artifact declarations: {error:?}"),
                    },
                    None,
                )
                .with_compiler_loc()
            })
    }

    fn attach_nominal_declarations(
        &self,
        artifact: ProgramArtifact,
    ) -> Result<ProgramArtifact, ArtifactBuildError> {
        let declarations = self
            .source_nominal_declarations
            .iter()
            .map(|declaration| {
                let key = self
                    .schemas
                    .entry(declaration.schema)
                    .ok_or(ArtifactBuildError::UnknownSchema {
                        schema: declaration.schema,
                    })?
                    .key();
                let schema = artifact.schemas().find_by_key(key).ok_or(
                    ArtifactBuildError::UnknownSchema {
                        schema: declaration.schema,
                    },
                )?;
                Ok(crate::SourceNominalDeclaration {
                    schema,
                    ..declaration.clone()
                })
            })
            .collect::<Result<Vec<_>, ArtifactBuildError>>()?;
        let mut units = BTreeMap::new();
        // State ordinals survive independently of publication. A static
        // projection may retain a cell without its interactive output.
        let states = artifact
            .slots()
            .iter()
            .filter(|slot| slot.role == crate::SlotRole::State)
            .map(|slot| slot.slot)
            .collect::<Vec<_>>();
        for (&state, &identity) in &self.state_keys {
            let slot = states.get(state as usize).ok_or(
                ArtifactBuildError::SourceGraphReferenceOutOfRange {
                    reference: "state",
                    index: state,
                },
            )?;
            units.insert(*slot, identity);
        }
        let mut opaque_outputs = BTreeMap::new();
        for (i, output) in artifact.outputs().iter().enumerate() {
            match self.output_keys.get(&(i as u32)) {
                Some(&SemanticIdentity::Public(key)) => {
                    // A public accessor may alias state with a private
                    // contract. Its view must never change state migration.
                    units
                        .entry(output.source)
                        .or_insert(SemanticIdentity::Public(key));
                }
                Some(&SemanticIdentity::Opaque(key)) => {
                    opaque_outputs.insert(output.output, key);
                }
                None => {}
            }
        }
        if !self.observation_units.is_empty() {
            let mut pending = self.observation_units.clone();
            for slot in artifact.slots() {
                if let Some(read) = artifact.observation_request(slot.slot) {
                    let name = format!("@{}/{}", read.context_name, read.path);
                    if let Some(key) = pending.remove(&name) {
                        units.insert(slot.slot, SemanticIdentity::Public(key));
                    }
                }
            }
            if let Some((name, _)) = pending.into_iter().next() {
                return Err(ArtifactBuildError::InvalidInteractiveBinding { name });
            }
        }
        let mut selectors = BTreeMap::new();
        for (&state, contract) in &self.callback_selectors {
            let slot = states.get(state as usize).ok_or_else(|| {
                ArtifactBuildError::InvalidInteractiveBinding {
                    name: contract.name.clone(),
                }
            })?;
            selectors.insert(*slot, contract.clone());
        }
        artifact
            .with_source_nominal_declarations(declarations.into_boxed_slice())?
            .with_semantic_identities(units, opaque_outputs)?
            .with_callback_selectors(selectors)
    }

    fn attach_compute_region(
        &self,
        artifact: ProgramArtifact,
    ) -> Result<ProgramArtifact, ArtifactBuildError> {
        let Some((name, placement)) = &self.compute_region else {
            return Ok(artifact);
        };
        let nodes = artifact
            .nodes()
            .iter()
            .map(|node| node.node)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        artifact.with_compute_regions(
            vec![ComputeRegionDeclaration {
                id: mech_core::ComputeRegionId::new(0),
                name: name.clone().into_boxed_str(),
                placement: *placement,
                nodes,
            }]
            .into_boxed_slice(),
        )
    }

    /// Replace one detached planning input with an explicit resource-read
    /// requirement. The returned semantic program has no competing input for
    /// that name; every reference is rewired to the observation node.
    pub fn bind_resource_input(
        mut self,
        input_name: &str,
        request: mech_core::ExecutionResourceRequest,
    ) -> Result<Self, SourceSemanticError> {
        let input_index =
            self.program
                .inputs
                .iter()
                .position(|input| input.name == input_name)
                .ok_or_else(|| SourceSemanticError {
                    code: "source-semantics/unknown-resource-input",
                    message: format!("canonical program has no input named {input_name}"),
                    anchor: self.source_map.inputs.first().copied().unwrap_or(
                        SourceSemanticAnchor {
                            document: DocumentId(0),
                            revision: Revision(0),
                            range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
                        },
                    ),
                })?;
        let input_index = u32::try_from(input_index).map_err(|_| SourceSemanticError {
            code: "source-semantics/input-identity-exhausted",
            message: "canonical resource input exceeds u32 identity space".to_owned(),
            anchor: self.source_map.inputs[0],
        })?;
        let input_anchor = self.source_map.inputs[input_index as usize];
        let mut inputs = self.program.inputs.into_vec();
        let input = inputs.remove(input_index as usize);
        self.program.inputs = inputs.into_boxed_slice();
        let mut input_anchors = self.source_map.inputs.into_vec();
        input_anchors.remove(input_index as usize);
        self.source_map.inputs = input_anchors.into_boxed_slice();

        let remap = |value: &mut SourceValue| match value {
            SourceValue::Input(index) if *index == input_index => {
                *value = SourceValue::NodeOutput {
                    node: 0,
                    output_ordinal: 0,
                };
            }
            SourceValue::Input(index) if *index > input_index => *index -= 1,
            SourceValue::NodeOutput { node, .. } => *node += 1,
            SourceValue::Constant(_) | SourceValue::Input(_) | SourceValue::State(_) => {}
        };
        for state in &mut self.program.states {
            state.producer_node += 1;
            if let Some(initializer) = &mut state.initializer {
                remap(initializer);
            }
        }
        for node in &mut self.program.nodes {
            for value in &mut node.inputs {
                remap(value);
            }
        }
        for output in &mut self.program.outputs {
            remap(&mut output.source);
        }
        for constraint in &mut self.program.constraints {
            for value in &mut constraint.inputs {
                remap(value);
            }
        }

        if let Some(key) = self.observation_units.remove(input_name) {
            let origin = format!("@{}/{}", request.context_name, request.path);
            if self
                .observation_units
                .insert(origin, key)
                .is_some_and(|old| old != key)
            {
                return Err(internal(
                    input_anchor,
                    "inconsistent observation identities".into(),
                ));
            }
        }
        let requirement = mech_core::ApplicationRequirement::Resource(request);
        let old_requirements = self
            .program
            .requirements
            .iter()
            .map(|(_, requirement)| requirement.clone())
            .collect::<Vec<_>>();
        let mut requirements = old_requirements.clone();
        requirements.push(requirement.clone());
        requirements.sort_by(mech_core::compare_application_requirements);
        requirements.dedup();
        let requirement_id = requirements
            .binary_search_by(|candidate| {
                mech_core::compare_application_requirements(candidate, &requirement)
            })
            .expect("inserted canonical requirement");
        for node in &mut self.program.nodes {
            let crate::SourceNodeBody::Operation {
                requirement: Some(id),
                ..
            } = &mut node.body
            else {
                continue;
            };
            let old = old_requirements
                .get(id.get() as usize)
                .expect("canonical requirement identity");
            *id = mech_core::ApplicationRequirementId::new(
                requirements
                    .binary_search_by(|candidate| {
                        mech_core::compare_application_requirements(candidate, old)
                    })
                    .expect("retained canonical requirement") as u32,
            );
        }
        self.program.requirements = crate::ApplicationRequirementTable::from_canonical_entries(
            requirements,
        )
        .map_err(|error| {
            internal(
                input_anchor,
                format!("invalid resource requirement: {error:?}"),
            )
        })?;

        let mut nodes = self.program.nodes.into_vec();
        nodes.insert(
            0,
            SourceNode {
                body: crate::SourceNodeBody::Operation {
                    operation: OperationReference {
                        module_path: vec!["resource".to_owned(), "read".to_owned()]
                            .into_boxed_slice(),
                        operation_name: "read".to_owned(),
                    },
                    requirement: Some(mech_core::ApplicationRequirementId::new(
                        requirement_id as u32,
                    )),
                },
                inputs: Box::new([]),
                outputs: vec![SourceNodeOutput::Derived {
                    schema: input.schema,
                }]
                .into_boxed_slice(),
            },
        );
        self.program.nodes = nodes.into_boxed_slice();
        let mut contracts = self.contracts.into_vec();
        contracts.insert(
            0,
            Some(crate::function::external::resource_observation_contract()),
        );
        self.contracts = contracts.into_boxed_slice();
        let mut semantic_nodes = self.source_map.nodes.into_vec();
        semantic_nodes.insert(
            0,
            SourceSemanticNode {
                operation: "resource/read".to_owned(),
                role: "resource",
                detail: Some(input_name.to_owned()),
                anchor: input_anchor,
            },
        );
        self.source_map.nodes = semantic_nodes.into_boxed_slice();
        Ok(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceSemanticError {
    pub code: &'static str,
    pub message: String,
    pub anchor: SourceSemanticAnchor,
}

impl SourceSemanticError {
    pub(crate) fn unsupported_kind(
        anchor: SourceSemanticAnchor,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code: "source-semantics/unsupported-kind-annotation",
            message: message.into(),
            anchor,
        }
    }
}

impl core::fmt::Display for SourceSemanticError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for SourceSemanticError {}

/// Context arguments stay relative to the enclosing function. The actual
/// resource is bound at each expansion, even for two calls of the same helper.
#[derive(Clone, Debug, Default)]
struct CheckedContextCall {
    order: crate::source_semantics::ArgumentOrder,
    names: BTreeMap<usize, String>,
}

#[derive(Clone, Debug)]
struct ContextRecords {
    root: SyntaxNode,
    // Resolved identities only. A read never acquires a write permission
    // by sharing a URI and path with a writable view.
    observations: BTreeMap<String, (String, String)>,
    calls: std::collections::HashMap<SourceSemanticAnchor, CheckedContextCall>,
    payloads: std::collections::HashMap<SourceSemanticAnchor, SchemaDraft>,
}

impl ContextRecords {
    fn new(document: &DocumentSyntax) -> Self {
        Self {
            root: document.syntax().clone(),
            observations: Default::default(),
            calls: Default::default(),
            payloads: Default::default(),
        }
    }

    fn belongs_to(&self, document: &DocumentSyntax) -> bool {
        Arc::ptr_eq(self.root.green(), document.syntax().green())
            && SourceSemanticAnchor::for_node(&self.root)
                == SourceSemanticAnchor::for_node(document.syntax())
    }

    fn for_document(
        document: &DocumentSyntax,
        supplied: Option<&Arc<Self>>,
        units: &[document_lowering::DocumentUnit],
    ) -> Result<Option<Arc<Self>>, SourceSemanticError> {
        if let Some(plan) = supplied
            && plan.belongs_to(document)
        {
            return Ok(Some(Arc::clone(plan)));
        }
        if !document_lowering::has_context_inputs(units) {
            return Ok(None);
        }
        #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
        {
            let mut frontend = CanonicalSourceFrontend;
            frontend.context_requirements(document)?;
            Ok(frontend.checked_contexts)
        }
        #[cfg(not(all(feature = "semantic-compiler", not(feature = "no_std"))))]
        Err(internal(
            SourceSemanticAnchor::for_node(document.syntax()),
            "context parameters require semantic compilation".into(),
        ))
    }
}

/// A configured export owns its operation set. Only an actual observation
/// contributes a path for schema planning.
#[derive(Clone, Debug)]
pub(crate) struct ImportedContext {
    pub base_uri: String,
    pub operations: Vec<String>,
    pub reads: BTreeSet<String>,
}

/// Engine entry point for canonical typed source.
#[derive(Clone, Debug)]
pub struct CanonicalSourceFrontend {
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    provider_bases: BTreeSet<String>,
    ieee_intermediates: bool,
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    interactive_bindings: bool,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
    checked_contexts: Option<Arc<ContextRecords>>,
    nominal_origin: Option<CanonicalNominalPath>,
    imported_enum_qualifiers: BTreeMap<NominalKey, String>,
    imported_contexts: BTreeMap<String, ImportedContext>,
}

#[expect(
    non_upper_case_globals,
    reason = "preserve unit-style frontend construction while adding explicit nominal provenance"
)]
pub const CanonicalSourceFrontend: CanonicalSourceFrontend = CanonicalSourceFrontend {
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    provider_bases: BTreeSet::new(),
    ieee_intermediates: false,
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    interactive_bindings: false,
    retained_result_boundary: None,
    checked_contexts: None,
    nominal_origin: None,
    imported_enum_qualifiers: BTreeMap::new(),
    imported_contexts: BTreeMap::new(),
};

impl Default for CanonicalSourceFrontend {
    fn default() -> Self {
        CanonicalSourceFrontend
    }
}

impl CanonicalSourceFrontend {
    /// Attach resolved provider addresses to this retained document.
    /// Bindings and grants still have to be checked at their own sites.
    pub fn resolve_observation_origins(
        &mut self,
        document: &DocumentSyntax,
        reads: &BTreeMap<String, mech_core::ExecutionResourceRequest>,
    ) -> Result<(), SourceSemanticError> {
        if self
            .checked_contexts
            .as_ref()
            .is_some_and(|ctx| !ctx.belongs_to(document))
        {
            self.checked_contexts = None;
        }
        #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
        if self.checked_contexts.is_none() {
            self.context_requirements(document)?;
        }
        let ctx = Arc::make_mut(
            self.checked_contexts
                .get_or_insert_with(|| Arc::new(ContextRecords::new(document))),
        );
        ctx.observations.clear();
        for (name, read) in reads {
            if read.intent != mech_core::ResourceIntent::Read {
                return Err(internal(
                    SourceSemanticAnchor::for_node(document.syntax()),
                    "expected an observation request".into(),
                ));
            }
            ctx.observations
                .insert(name.clone(), (read.base_uri.clone(), read.path.clone()));
        }
        Ok(())
    }

    /// Allow IEEE binary64 intermediates between eligible arithmetic operations.
    /// Checked results remain mandatory at publication and conversion boundaries.
    pub fn with_ieee_intermediates(mut self, enabled: bool) -> Self {
        self.ieee_intermediates = enabled;
        self
    }

    pub fn with_nominal_origin(&self, origin: CanonicalNominalPath) -> Self {
        Self {
            nominal_origin: Some(origin),
            ..self.clone()
        }
    }

    pub fn with_imported_enum_qualifiers(&self, qualifiers: BTreeMap<NominalKey, String>) -> Self {
        Self {
            imported_enum_qualifiers: qualifiers,
            ..self.clone()
        }
    }

    /// Preserve the spelling of an explicitly registered resource URI.
    /// This only identifies a host. It confers no operation or path grants.
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub fn with_provider_bases<'a>(mut self, bases: impl IntoIterator<Item = &'a str>) -> Self {
        self.provider_bases = bases.into_iter().map(str::to_owned).collect();
        self
    }

    /// A host export describes a provider and its available operations.
    /// Authorizing the resulting request still belongs to the active host.
    pub fn register_context_import(
        &mut self,
        selector: String,
        uri: String,
        operations: Vec<String>,
    ) {
        self.imported_contexts.insert(
            selector,
            ImportedContext {
                base_uri: uri,
                operations,
                reads: BTreeSet::new(),
            },
        );
    }

    /// A readable export needs the admitted lexical paths before checking.
    pub fn has_imported_reads(&self) -> bool {
        self.imported_contexts
            .values()
            .any(|export| export.operations.iter().any(|op| op == "read"))
    }

    /// Record the paths only. The checked resolver still supplies schemas
    /// and admission separately verifies every grant.
    pub fn resolve_imported_read_paths(
        &mut self,
        reads: &BTreeMap<String, mech_core::ExecutionResourceRequest>,
    ) {
        for export in self.imported_contexts.values_mut() {
            export.reads.clear();
            if export.operations.iter().any(|op| op == "read") {
                for read in reads.values() {
                    if read.intent == mech_core::ResourceIntent::Read
                        && read.base_uri == export.base_uri
                    {
                        export.reads.insert(read.path.clone());
                    }
                }
            }
        }
    }

    /// Preserve the value at an authored source boundary without inserting syntax.
    pub fn with_retained_result_boundary(
        mut self,
        boundary: mech_syntax::document::TextSize,
    ) -> Self {
        self.retained_result_boundary = Some(boundary);
        self
    }

    pub fn compile_expression(
        &self,
        expression: &ExpressionSyntax,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(expression)?;
        let anchor = SourceSemanticAnchor::for_node(expression.syntax());
        let mut builder = SemanticBuilder::new(anchor);
        builder.ieee_intermediates = self.ieee_intermediates;
        builder.declare_input_annotations(expression.syntax(), &BTreeSet::new())?;
        let output = builder.expression(expression)?;
        builder.publish("result", None, output.0, expression.syntax());
        builder.finish()
    }

    pub fn compile_definition(
        &self,
        definition: &VariableDefineSyntax,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(definition)?;
        let anchor = SourceSemanticAnchor::for_node(definition.syntax());
        let mut builder = SemanticBuilder::new(anchor);
        builder.ieee_intermediates = self.ieee_intermediates;
        builder.declare_definition_input_annotations(definition, &BTreeSet::new())?;
        let (value, syntax) = builder.definition(definition)?;
        builder.publish("result", None, value, &syntax);
        builder.finish()
    }

    /// Compile root program statements in source order and bind document
    /// presentation expressions to that program's completed root scope.
    pub fn compile_document(
        &self,
        document: &DocumentSyntax,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_document(document, self)
    }

    /// Compile nominal declarations using the defining package and module
    /// namespace. The first origin segment is the manifest package name; any
    /// remaining segments are the canonical defining module path.
    pub fn compile_document_with_nominal_origin(
        &self,
        document: &DocumentSyntax,
        origin: &CanonicalNominalPath,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_document(document, &self.with_nominal_origin(origin.clone()))
    }

    /// Executable root statements selected by the document compiler.
    /// Named, disabled, Mika and local function bodies retain their own scopes.
    pub fn root_statement_nodes(
        &self,
        document: &DocumentSyntax,
    ) -> Result<Vec<SyntaxNode>, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::root_statement_nodes(document)
    }

    /// Local value declarations before interface checking can ask the host
    /// for an observation schema. This does not confer export visibility.
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub fn declared_root_values(
        &self,
        document: &DocumentSyntax,
    ) -> Result<BTreeSet<String>, SourceSemanticError> {
        let mut names = BTreeSet::new();
        for node in self.root_statement_nodes(document)? {
            Declarations::visit_values(&node, |stem| {
                names.insert(node_text(stem)?);
                Ok(())
            })?;
        }
        Ok(names)
    }

    /// Whether a dependency needs the retained source linker for its callables.
    pub fn has_exported_source_functions(
        &self,
        document: &DocumentSyntax,
    ) -> Result<bool, SourceSemanticError> {
        document_lowering::has_linked_exports(document, false)
    }

    /// Functions and kind aliases are compile-time exports. Neither can be
    /// detached from its defining document as a runtime value snapshot.
    pub fn requires_source_linking(
        &self,
        document: &DocumentSyntax,
    ) -> Result<bool, SourceSemanticError> {
        document_lowering::has_linked_exports(document, true)
    }

    /// Names of executable enum declarations in this retained document.
    pub fn declared_enum_names(
        &self,
        document: &DocumentSyntax,
    ) -> Result<Vec<String>, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::declared_enum_names(document)
    }

    /// Whether executable enum or FSM declarations derive keys from the root origin.
    pub fn has_origin_dependent_declarations(
        &self,
        document: &DocumentSyntax,
    ) -> Result<bool, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::has_origin_dependent_declarations(document)
    }

    /// Durable keys of executable root enum and FSM declarations, using the
    /// same defining paths as semantic registration.
    pub fn declared_nominal_keys(
        &self,
        document: &DocumentSyntax,
        origin: &CanonicalNominalPath,
    ) -> Result<Vec<(Box<[String]>, NominalKey)>, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::declared_nominal_keys(document, origin)
    }

    /// Complete executable enum and FSM schemas derived by the same declaration
    /// registration used during compilation, without compiling statement bodies.
    pub fn declared_nominal_schemas(
        &self,
        document: &DocumentSyntax,
        origin: &CanonicalNominalPath,
    ) -> Result<Vec<(Box<[String]>, SchemaBody)>, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::declared_nominal_schemas(document, origin)
    }

    /// Return the names assigned by the root execution scope.
    pub fn root_state_mutation_names(
        &self,
        document: &DocumentSyntax,
    ) -> Result<BTreeSet<String>, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::root_state_mutation_names(document)
    }

    /// Compile through the exact function catalog that will activate the
    /// resulting artifact. This preserves module-only source declarations and
    /// their semantic contracts without building or interpreting a legacy AST.
    pub fn compile_document_with_catalog(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_document_with_catalog(document, self, catalog)
    }

    pub fn compile_interactive_document_with_catalog(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_interactive_document_with_catalog(document, self, catalog)
    }

    /// Compile with detached planning-value schemas supplied by the product
    /// boundary. These schemas specialize source inputs but do not make them
    /// live ports; callers must explicitly retain or bind each input afterward.
    pub fn compile_document_with_catalog_and_input_schemas(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_document_with_catalog_and_input_schemas_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_document_with_catalog_and_input_schemas_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_document_with_catalog_and_input_schemas(
            document,
            self,
            catalog,
            input_schemas,
        )
    }

    /// Compile a retained document after the product boundary has resolved
    /// external input schemas and context-addressed write destinations.
    pub fn compile_document_with_catalog_and_resources(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_reads: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_document_with_catalog_and_resources_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_reads,
            resource_writes,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_document_with_catalog_and_resources_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_reads: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_document_resource_projection(
            document,
            catalog,
            input_schemas,
            resource_reads,
            resource_writes,
            false,
        )
    }

    pub fn compile_interactive_document_with_catalog_and_resources(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_reads: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_interactive_document_with_catalog_and_resources_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_reads,
            resource_writes,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_interactive_document_with_catalog_and_resources_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_reads: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_document_resource_projection(
            document,
            catalog,
            input_schemas,
            resource_reads,
            resource_writes,
            true,
        )
    }

    fn compile_document_resource_projection(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_reads: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        interactive: bool,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        let mut resolved = self.clone();
        if !resource_reads.is_empty()
            && resource_writes
                .values()
                .any(|r| r.intent == mech_core::ResourceIntent::Assign)
        {
            resolved.resolve_observation_origins(document, &resource_reads)?;
        }
        let mut program = document_lowering::compile_document_with_catalog_and_resources(
            document,
            resolved.checked_contexts.as_ref(),
            self,
            catalog,
            input_schemas,
            resource_writes,
            interactive,
        )?;
        for (name, request) in resource_reads {
            // Local function bodies contribute inputs only when inlined.
            if program
                .program
                .inputs
                .iter()
                .any(|input| input.name == name)
            {
                program = program.bind_resource_input(&name, request)?;
            }
        }
        Ok(program)
    }

    /// Lower a retained document for the compiler's explicit input and output
    /// contract. Only selected definitions become live inputs; publication is
    /// restricted to requested names and the ordinary document outputs.
    pub fn compile_document_with_planning_contract(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_definitions: &BTreeSet<String>,
        published_bindings: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_document_with_planning_contract_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_writes,
            external_definitions,
            published_bindings,
            resolved_source_modules,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_document_with_planning_contract_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_definitions: &BTreeSet<String>,
        published_bindings: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_document_with_planning_projection(
            document,
            catalog,
            input_schemas,
            resource_writes,
            external_definitions,
            published_bindings,
            resolved_source_modules,
            false,
        )
    }

    /// Use the same retained planning bindings while exposing interactive symbols.
    pub fn compile_interactive_document_with_planning_contract(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_definitions: &BTreeSet<String>,
        published_bindings: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_interactive_document_with_planning_contract_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_writes,
            external_definitions,
            published_bindings,
            resolved_source_modules,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_interactive_document_with_planning_contract_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_definitions: &BTreeSet<String>,
        published_bindings: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_document_with_planning_projection(
            document,
            catalog,
            input_schemas,
            resource_writes,
            external_definitions,
            published_bindings,
            resolved_source_modules,
            true,
        )
    }

    /// Retain the original document result while compiling appended console
    /// source through the same semantic graph. The boundary belongs to an
    /// unchanged source prefix; it does not introduce executable syntax.
    pub fn compile_interactive_document_with_retained_result(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        resolved_source_modules: &BTreeSet<String>,
        boundary: mech_syntax::document::TextSize,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_interactive_document_with_retained_result_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_writes,
            resolved_source_modules,
            boundary,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_interactive_document_with_retained_result_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        resolved_source_modules: &BTreeSet<String>,
        boundary: mech_syntax::document::TextSize,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_document_with_capture_options(
            document,
            self.checked_contexts.as_ref(),
            self,
            Some(catalog),
            input_schemas,
            true,
            resource_writes,
            &BTreeSet::new(),
            &BTreeSet::new(),
            resolved_source_modules,
            Some(boundary),
        )
    }

    fn compile_document_with_planning_projection(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_definitions: &BTreeSet<String>,
        published_bindings: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
        interactive: bool,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_document_with_capture_options(
            document,
            self.checked_contexts.as_ref(),
            self,
            Some(catalog),
            input_schemas,
            interactive,
            resource_writes,
            external_definitions,
            &published_bindings
                .iter()
                .map(|name| crate::encode_interactive_symbol_output_name(name))
                .collect(),
            resolved_source_modules,
            if interactive {
                self.retained_result_boundary
            } else {
                None
            },
        )
    }

    /// Whether a retained document declares at least one executable compute
    /// section. This performs the same structured heading validation used by
    /// mixed compilation without compiling either program partition.
    pub fn has_mixed_document_region(
        &self,
        document: &DocumentSyntax,
    ) -> Result<bool, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::has_mixed_document_region(document)
    }

    /// Read placement declarations through the same semantic authority that
    /// partitions mixed documents. Hosts use this to choose the compilation route.
    pub fn document_compute_regions(
        &self,
        document: &DocumentSyntax,
    ) -> Result<Vec<(String, mech_core::ComputePlacement)>, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::document_compute_regions(document).map(|regions| {
            regions
                .into_iter()
                .map(|(_, name, placement)| (name, placement))
                .collect()
        })
    }

    /// Partition one retained mixed document into coordinator, compute, and
    /// initializer semantic programs. All three projections share the same
    /// canonical source owner and source coordinates.
    pub fn compile_mixed_document_with_catalog_and_resources(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_inputs: &BTreeSet<String>,
        retained_outputs: &BTreeSet<String>,
    ) -> Result<CanonicalMixedSourcePrograms, SourceSemanticError> {
        self.compile_mixed_document_with_catalog_and_resources_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_writes,
            external_inputs,
            retained_outputs,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_mixed_document_with_catalog_and_resources_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_inputs: &BTreeSet<String>,
        retained_outputs: &BTreeSet<String>,
    ) -> Result<CanonicalMixedSourcePrograms, SourceSemanticError> {
        self.compile_mixed_document_with_planning_contract_schema_drafts(
            document,
            catalog,
            input_schemas,
            resource_writes,
            external_inputs,
            retained_outputs,
            &BTreeSet::new(),
        )
    }

    /// Share resolved source namespaces across coordinator and compute projections.
    pub fn compile_mixed_document_with_planning_contract(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_inputs: &BTreeSet<String>,
        retained_outputs: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalMixedSourcePrograms, SourceSemanticError> {
        self.compile_mixed_document_with_planning_contract_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_writes,
            external_inputs,
            retained_outputs,
            resolved_source_modules,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn compile_mixed_document_with_planning_contract_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_inputs: &BTreeSet<String>,
        retained_outputs: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalMixedSourcePrograms, SourceSemanticError> {
        let prepared = self.prepare_mixed_document_with_planning_contract_schema_drafts(
            document,
            catalog,
            input_schemas,
            resource_writes,
            external_inputs,
            retained_outputs,
            resolved_source_modules,
        )?;
        Ok(CanonicalMixedSourcePrograms {
            region_name: prepared.region_name,
            placement: prepared.placement,
            coordinator: prepared.coordinator.compile(BTreeMap::new())?,
            compute: prepared.compute,
            compute_initializers: prepared.compute_initializers,
        })
    }

    /// Compile the compute partitions and retain coordinator units until the
    /// caller can provide schemas for sampled outputs and compute telemetry.
    pub fn prepare_mixed_document_with_planning_contract(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaBody>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_inputs: &BTreeSet<String>,
        retained_outputs: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalMixedSourcePreparation, SourceSemanticError> {
        self.prepare_mixed_document_with_planning_contract_schema_drafts(
            document,
            catalog,
            closed_input_schema_drafts(input_schemas),
            resource_writes,
            external_inputs,
            retained_outputs,
            resolved_source_modules,
        )
    }

    /// Preserves the supplied schema parameter identities, bounds and lifetimes.
    pub fn prepare_mixed_document_with_planning_contract_schema_drafts(
        &self,
        document: &DocumentSyntax,
        catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
        resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
        external_inputs: &BTreeSet<String>,
        retained_outputs: &BTreeSet<String>,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<CanonicalMixedSourcePreparation, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        // A document's ordinary program result is always named `result`.
        // Compute capabilities, however, name lexical bindings, which may also
        // be called `result`. Publish the encoded binding identities so output
        // projection cannot accidentally select the aggregate program result.
        let retained_output_bindings = retained_outputs
            .iter()
            .map(|name| crate::encode_interactive_symbol_output_name(name))
            .collect();
        document_lowering::prepare_mixed_document_with_catalog_and_resources(
            document,
            self,
            catalog,
            input_schemas,
            resource_writes,
            external_inputs,
            &retained_output_bindings,
            resolved_source_modules,
            self.retained_result_boundary,
            self.checked_contexts.as_ref(),
        )
    }

    /// Compile the ordered fences belonging to one named interpreter scope.
    /// Root statements and other named scopes do not enter its binding environment.
    /// The resulting artifact owns its own state and fence output bindings.
    pub fn compile_named_document_scope(
        &self,
        document: &DocumentSyntax,
        name: &str,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        document_lowering::compile_named_document_scope(document, name, self)
    }
    /// Compile one retained Mika-local body without importing its parent's or
    /// nested Mika children's bindings. The artifact owns this section's state.
    pub fn compile_mika_section(
        &self,
        section: &mech_syntax::document::MikaSectionSyntax,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(section)?;
        document_lowering::compile_mika_section(section, None, self)
    }

    /// Compile repeated named fences within one Mika-local owner.
    pub fn compile_named_mika_scope(
        &self,
        section: &mech_syntax::document::MikaSectionSyntax,
        name: &str,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(section)?;
        document_lowering::compile_mika_section(section, Some(name), self)
    }
}

fn collect_pattern_bindings(
    pattern: &PatternSyntax,
    output: &mut Vec<PatternBinding>,
) -> Result<(), SourceSemanticError> {
    let value = pattern
        .value()
        .ok_or_else(|| missing_kind_child(pattern.syntax(), "pattern body"))?;
    let children = match value {
        PatternValueSyntax::Expression(expression) => {
            let item = singleton_set_item(&expression);
            if let Some(variable) = standalone_pattern_variable(item.as_ref().unwrap_or(&expression))
                && let Some(VariableStemSyntax::Identifier(identifier)) = variable.stem()
            {
                output.push(PatternBinding {
                    name: node_text(identifier.syntax())?,
                });
            }
            Vec::new()
        }
        PatternValueSyntax::Array(array) => array
            .elements()
            .iter()
            .map(|element| element.pattern())
            .collect(),
        PatternValueSyntax::Tuple(tuple) => tuple.items().into_iter().map(Some).collect(),
        PatternValueSyntax::AtomStruct(tuple) => tuple.items().into_iter().map(Some).collect(),
        PatternValueSyntax::TupleStruct(tuple) => tuple.items().into_iter().map(Some).collect(),
        PatternValueSyntax::Wildcard(_) => Vec::new(),
    };
    for child in children.into_iter().flatten() {
        collect_pattern_bindings(&child, output)?;
    }
    Ok(())
}

fn context_value_error(node: &SyntaxNode) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/context-value",
        message: "a context may only be passed to a context parameter".to_owned(),
        anchor: SourceSemanticAnchor::for_node(node),
    }
}

pub(crate) fn standalone_pattern_variable(expression: &ExpressionSyntax) -> Option<VariableSyntax> {
    fn find(node: &SyntaxNode, range: TextRange) -> Option<VariableSyntax> {
        if node.kind() == SyntaxKind::Variable && node.range() == range {
            return VariableSyntax::cast(node.clone());
        }
        node.children().find_map(|child| find(&child, range))
    }

    find(expression.syntax(), expression.syntax().range())
}

fn singleton_set_item(expression: &ExpressionSyntax) -> Option<ExpressionSyntax> {
    fn find(node: &SyntaxNode, range: TextRange) -> Option<ExpressionSyntax> {
        if node.range() != range {
            return None;
        }
        if let Some(set) = SetSyntax::cast(node.clone()) {
            let [item] = set.items().try_into().ok()?;
            return Some(item);
        }
        node.children().find_map(|child| find(&child, range))
    }
    find(expression.syntax(), expression.syntax().range())
}

fn standalone_literal(expression: &ExpressionSyntax) -> Option<LiteralSyntax> {
    fn find(node: &SyntaxNode, range: TextRange) -> Option<LiteralSyntax> {
        if node.range() == range
            && let Some(literal) = LiteralSyntax::cast(node.clone())
        {
            return Some(literal);
        }
        node.children().find_map(|child| find(&child, range))
    }
    find(expression.syntax(), expression.syntax().range())
}

fn is_absence_pattern(expression: &ExpressionSyntax) -> bool {
    standalone_literal(expression)
        .is_some_and(|literal| matches!(literal.value(), Some(LiteralValueSyntax::Empty(_))))
}

fn contains_recovery_element(node: &mech_syntax::document::GreenNode) -> bool {
    use mech_syntax::document::{GreenElement, TokenFlags};
    node.children.iter().any(|child| match child {
        GreenElement::Node(child) => {
            matches!(child.kind, SyntaxKind::Error | SyntaxKind::Missing)
                || contains_recovery_element(child)
        }
        GreenElement::Token(token) => token.flags.contains(TokenFlags::MISSING),
    })
}

fn reject_recovered_syntax<N: RecursiveSyntaxNode>(node: &N) -> Result<(), SourceSemanticError> {
    if node.syntax().has_clean_parse() {
        return Ok(());
    }
    if node.syntax().flags().intersects(
        NodeFlags::ERROR
            | NodeFlags::MISSING
            | NodeFlags::CONTAINS_ERROR
            | NodeFlags::CONTAINS_MISSING,
    ) || contains_recovery_element(node.syntax().green()) {
        let range = node
            .error_nodes()
            .into_iter()
            .map(|node| node.syntax().range())
            .chain(
                node.missing_nodes()
                    .into_iter()
                    .map(|node| node.syntax().range()),
            )
            .chain(node.missing_tokens().into_iter().map(|token| token.range()))
            .min_by_key(|range| (range.start, range.end))
            .unwrap_or_else(|| node.syntax().range());
        return Err(SourceSemanticError {
            code: "source-semantics/recovered-syntax",
            message: "source semantics require a complete canonical syntax tree".to_owned(),
            anchor: SourceSemanticAnchor {
                document: node.syntax().source().document(),
                revision: node.syntax().source().revision(),
                range,
            },
        });
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum BuiltinSchema {
    Dynamic,
    Bool,
    String,
    Index,
    U8,
    U16,
    U32,
    U64,
    U128,
    I8,
    I16,
    I32,
    I64,
    I128,
    F32,
    F64,
    C32,
    C64,
    R64,
    OptionDynamic,
    OptionBool,
    OptionString,
    OptionIndex,
    OptionU8,
    OptionU16,
    OptionU32,
    OptionU64,
    OptionU128,
    OptionI8,
    OptionI16,
    OptionI32,
    OptionI64,
    OptionI128,
    OptionF32,
    OptionF64,
    OptionC32,
    OptionC64,
    OptionR64,
}

struct SourceSchemas {
    table: SchemaTable,
    input_ids: Vec<SchemaId>,
    node_ids: Vec<SchemaId>,
    constant_ids: Vec<SchemaId>,
    dynamic_payload_ids: BTreeMap<usize, SchemaId>,
    declarations: Box<[crate::SourceNominalDeclaration]>,
}

fn retain_schema_tree<S: FinalizeSourceSchema + ?Sized>(
    anchor: SourceSemanticAnchor,
    builder: &mut SchemaTableBuilder,
    draft: &S,
) -> Result<mech_core::SchemaHandle, SourceSemanticError> {
    let schema = draft
        .finalize_source_schema()
        .map_err(|error| internal(anchor, format!("invalid source schema: {error:?}")))?;
    retain_finalized_schema_tree(anchor, builder, schema)
}

fn retain_finalized_schema_tree(
    anchor: SourceSemanticAnchor,
    builder: &mut SchemaTableBuilder,
    schema: Schema,
) -> Result<mech_core::SchemaHandle, SourceSemanticError> {
    let handle = builder
        .insert(schema.clone())
        .map_err(|error| internal(anchor, format!("unable to retain source schema: {error:?}")))?;
    let mut retain = |body: &SchemaBody| {
        let component = schema.canonical_component_schema(body).map_err(|error| {
            internal(
                anchor,
                format!("unable to derive retained component schema: {error:?}"),
            )
        })?;
        retain_finalized_schema_tree(anchor, builder, component).map(drop)
    };
    match schema.body() {
        SchemaBody::Enum { variants, .. } => {
            for payload in variants
                .iter()
                .filter_map(|variant| variant.payload.as_ref())
            {
                retain(payload)?;
            }
        }
        SchemaBody::Option(element) => {
            // A match can test presence even if neither arm mentions a Boolean.
            retain(&SchemaBody::Bool)?;
            retain(element)?;
        }
        SchemaBody::Matrix { element, .. } | SchemaBody::Set { element, .. } => retain(element)?,
        SchemaBody::Tuple(elements) => {
            for element in elements {
                retain(element)?;
            }
        }
        SchemaBody::Record(fields)
        | SchemaBody::Table {
            columns: fields, ..
        } => {
            for field in fields {
                retain(&field.schema)?;
            }
        }
        SchemaBody::Map { key, value, .. } => {
            retain(key)?;
            retain(value)?;
        }
        _ => {}
    }
    Ok(handle)
}

impl SourceSchemas {
    fn build(
        anchor: SourceSemanticAnchor,
        inputs: &[PendingInput],
        nodes: &[PendingNode],
        constants: &[PendingConstant],
        declarations: &[PendingNominalDeclaration],
    ) -> Result<Self, SourceSemanticError> {
        let mut builder = SchemaTableBuilder::new();
        let mut insert =
            |schema: SourceSchemaRef<'_>| retain_schema_tree(anchor, &mut builder, &schema);
        let input_handles = inputs
            .iter()
            .map(|value| insert((&value.schema).into()))
            .collect::<Result<Vec<_>, _>>()?;
        let node_handles = nodes
            .iter()
            .map(|value| insert((&value.schema).into()))
            .collect::<Result<Vec<_>, _>>()?;
        for node in nodes {
            if let PendingNodeBody::Iteration(control) = &node.body {
                let mut failure = None;
                control.visit_schemas(constants, &mut |schema| {
                    if failure.is_none()
                        && let Err(error) = insert(schema)
                    {
                        failure = Some(error);
                    }
                });
                if let Some(error) = failure {
                    return Err(error);
                }
            }
            if let PendingNodeBody::Comprehension(control) = &node.body {
                let mut failure = None;
                control.visit_schemas(constants, &mut |schema| {
                    if failure.is_none()
                        && let Err(error) = insert(schema)
                    {
                        failure = Some(error);
                    }
                });
                if let Some(error) = failure {
                    return Err(error);
                }
            }
            if let PendingNodeBody::Match(control) | PendingNodeBody::Activation(control) =
                &node.body
            {
                let mut failure = None;
                control.visit_schemas(constants, &mut |schema| {
                    if failure.is_none()
                        && let Err(error) = insert(schema)
                    {
                        failure = Some(error);
                    }
                });
                if let Some(error) = failure {
                    return Err(error);
                }
            }
        }
        let constant_handles = constants
            .iter()
            .map(|value| insert((&value.schema).into()))
            .collect::<Result<Vec<_>, _>>()?;
        let declaration_handles = declarations
            .iter()
            .map(|declaration| insert((&declaration.schema).into()))
            .collect::<Result<Vec<_>, _>>()?;
        let payload_handles = constants
            .iter()
            .enumerate()
            .filter_map(|(index, value)| {
                value
                    .dynamic_payload
                    .as_ref()
                    .map(|(schema, _)| (index, schema))
            })
            .map(|(index, schema)| insert(schema.into()).map(|handle| (index, handle)))
            .collect::<Result<Vec<_>, _>>()?;
        let build = builder.finish().map_err(|error| {
            internal(
                anchor,
                format!("unable to finalize source schemas: {error:?}"),
            )
        })?;
        let resolve = |handle| {
            build.resolve(handle).map_err(|error| {
                internal(
                    anchor,
                    format!("unable to resolve source schema: {error:?}"),
                )
            })
        };
        let input_ids = input_handles
            .into_iter()
            .map(resolve)
            .collect::<Result<Vec<_>, _>>()?;
        let node_ids = node_handles
            .into_iter()
            .map(resolve)
            .collect::<Result<Vec<_>, _>>()?;
        let constant_ids = constant_handles
            .into_iter()
            .map(resolve)
            .collect::<Result<Vec<_>, _>>()?;
        let dynamic_payload_ids = payload_handles
            .into_iter()
            .map(|(index, handle)| resolve(handle).map(|id| (index, id)))
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        let declarations = declarations
            .iter()
            .zip(declaration_handles)
            .map(|(declaration, handle)| {
                Ok(crate::SourceNominalDeclaration {
                    document_id: declaration.document_id,
                    relative_path: declaration.relative_path.clone(),
                    schema: resolve(handle)?,
                })
            })
            .collect::<Result<Vec<_>, SourceSemanticError>>()?
            .into_boxed_slice();
        let (table, _) = build.into_parts();
        Ok(Self {
            table,
            input_ids,
            node_ids,
            constant_ids,
            dynamic_payload_ids,
            declarations,
        })
    }

    fn input_id(&self, index: usize) -> SchemaId {
        self.input_ids[index]
    }
    fn node_id(&self, index: usize) -> SchemaId {
        self.node_ids[index]
    }
    fn constant_id(&self, index: usize) -> SchemaId {
        self.constant_ids[index]
    }
    fn dynamic_payload_id(&self, index: usize) -> SchemaId {
        self.dynamic_payload_ids[&index]
    }
}

fn builtin_schema_draft(schema: BuiltinSchema) -> SchemaDraft {
    SchemaDraft {
        body: schema_body(schema),
        dimension_parameters: Box::new([]),
    }
}

fn schema_body(schema: BuiltinSchema) -> SchemaBody {
    match schema {
        BuiltinSchema::Dynamic => SchemaBody::Dynamic,
        BuiltinSchema::Bool => SchemaBody::Bool,
        BuiltinSchema::String => SchemaBody::String,
        BuiltinSchema::Index => SchemaBody::Index,
        BuiltinSchema::U8 => SchemaBody::UnsignedInteger(IntegerWidth::W8),
        BuiltinSchema::U16 => SchemaBody::UnsignedInteger(IntegerWidth::W16),
        BuiltinSchema::U32 => SchemaBody::UnsignedInteger(IntegerWidth::W32),
        BuiltinSchema::U64 => SchemaBody::UnsignedInteger(IntegerWidth::W64),
        BuiltinSchema::U128 => SchemaBody::UnsignedInteger(IntegerWidth::W128),
        BuiltinSchema::I8 => SchemaBody::SignedInteger(IntegerWidth::W8),
        BuiltinSchema::I16 => SchemaBody::SignedInteger(IntegerWidth::W16),
        BuiltinSchema::I32 => SchemaBody::SignedInteger(IntegerWidth::W32),
        BuiltinSchema::I64 => SchemaBody::SignedInteger(IntegerWidth::W64),
        BuiltinSchema::I128 => SchemaBody::SignedInteger(IntegerWidth::W128),
        BuiltinSchema::F32 => SchemaBody::FloatingPoint(FloatWidth::W32),
        BuiltinSchema::F64 => SchemaBody::FloatingPoint(FloatWidth::W64),
        BuiltinSchema::C32 => SchemaBody::Complex(FloatWidth::W32),
        BuiltinSchema::C64 => SchemaBody::Complex(FloatWidth::W64),
        BuiltinSchema::R64 => SchemaBody::Rational64,
        option => SchemaBody::Option(Box::new(schema_body(
            option_payload_schema(option).expect("closed optional builtin schema"),
        ))),
    }
}

fn dynamic_schema_draft() -> SchemaDraft {
    SchemaDraft {
        dimension_parameters: Box::new([]),
        body: SchemaBody::Dynamic,
    }
}

fn is_dynamic_schema_draft(schema: &SchemaDraft) -> bool {
    schema.dimension_parameters.is_empty() && matches!(schema.body, SchemaBody::Dynamic)
}

fn builtin_kind(schema: BuiltinSchema) -> Option<BuiltinScalarKind> {
    Some(match schema {
        BuiltinSchema::Bool => BuiltinScalarKind::Bool,
        BuiltinSchema::String => BuiltinScalarKind::String,
        BuiltinSchema::U8 => BuiltinScalarKind::U8,
        BuiltinSchema::U16 => BuiltinScalarKind::U16,
        BuiltinSchema::U32 => BuiltinScalarKind::U32,
        BuiltinSchema::U64 => BuiltinScalarKind::U64,
        BuiltinSchema::U128 => BuiltinScalarKind::U128,
        BuiltinSchema::I8 => BuiltinScalarKind::I8,
        BuiltinSchema::I16 => BuiltinScalarKind::I16,
        BuiltinSchema::I32 => BuiltinScalarKind::I32,
        BuiltinSchema::I64 => BuiltinScalarKind::I64,
        BuiltinSchema::I128 => BuiltinScalarKind::I128,
        BuiltinSchema::F32 => BuiltinScalarKind::F32,
        BuiltinSchema::F64 => BuiltinScalarKind::F64,
        BuiltinSchema::C32 => BuiltinScalarKind::C32,
        BuiltinSchema::C64 => BuiltinScalarKind::C64,
        BuiltinSchema::R64 => BuiltinScalarKind::R64,
        BuiltinSchema::Dynamic
        | BuiltinSchema::Index
        | BuiltinSchema::OptionDynamic
        | BuiltinSchema::OptionBool
        | BuiltinSchema::OptionString
        | BuiltinSchema::OptionIndex
        | BuiltinSchema::OptionU8
        | BuiltinSchema::OptionU16
        | BuiltinSchema::OptionU32
        | BuiltinSchema::OptionU64
        | BuiltinSchema::OptionU128
        | BuiltinSchema::OptionI8
        | BuiltinSchema::OptionI16
        | BuiltinSchema::OptionI32
        | BuiltinSchema::OptionI64
        | BuiltinSchema::OptionI128
        | BuiltinSchema::OptionF32
        | BuiltinSchema::OptionF64
        | BuiltinSchema::OptionC32
        | BuiltinSchema::OptionC64
        | BuiltinSchema::OptionR64 => return None,
    })
}

fn option_schema(payload: BuiltinSchema) -> Option<BuiltinSchema> {
    Some(match payload {
        BuiltinSchema::Dynamic => BuiltinSchema::OptionDynamic,
        BuiltinSchema::Bool => BuiltinSchema::OptionBool,
        BuiltinSchema::String => BuiltinSchema::OptionString,
        BuiltinSchema::Index => BuiltinSchema::OptionIndex,
        BuiltinSchema::U8 => BuiltinSchema::OptionU8,
        BuiltinSchema::U16 => BuiltinSchema::OptionU16,
        BuiltinSchema::U32 => BuiltinSchema::OptionU32,
        BuiltinSchema::U64 => BuiltinSchema::OptionU64,
        BuiltinSchema::U128 => BuiltinSchema::OptionU128,
        BuiltinSchema::I8 => BuiltinSchema::OptionI8,
        BuiltinSchema::I16 => BuiltinSchema::OptionI16,
        BuiltinSchema::I32 => BuiltinSchema::OptionI32,
        BuiltinSchema::I64 => BuiltinSchema::OptionI64,
        BuiltinSchema::I128 => BuiltinSchema::OptionI128,
        BuiltinSchema::F32 => BuiltinSchema::OptionF32,
        BuiltinSchema::F64 => BuiltinSchema::OptionF64,
        BuiltinSchema::C32 => BuiltinSchema::OptionC32,
        BuiltinSchema::C64 => BuiltinSchema::OptionC64,
        BuiltinSchema::R64 => BuiltinSchema::OptionR64,
        _ => return None,
    })
}

fn option_payload_schema(option: BuiltinSchema) -> Option<BuiltinSchema> {
    Some(match option {
        BuiltinSchema::OptionDynamic => BuiltinSchema::Dynamic,
        BuiltinSchema::OptionBool => BuiltinSchema::Bool,
        BuiltinSchema::OptionString => BuiltinSchema::String,
        BuiltinSchema::OptionIndex => BuiltinSchema::Index,
        BuiltinSchema::OptionU8 => BuiltinSchema::U8,
        BuiltinSchema::OptionU16 => BuiltinSchema::U16,
        BuiltinSchema::OptionU32 => BuiltinSchema::U32,
        BuiltinSchema::OptionU64 => BuiltinSchema::U64,
        BuiltinSchema::OptionU128 => BuiltinSchema::U128,
        BuiltinSchema::OptionI8 => BuiltinSchema::I8,
        BuiltinSchema::OptionI16 => BuiltinSchema::I16,
        BuiltinSchema::OptionI32 => BuiltinSchema::I32,
        BuiltinSchema::OptionI64 => BuiltinSchema::I64,
        BuiltinSchema::OptionI128 => BuiltinSchema::I128,
        BuiltinSchema::OptionF32 => BuiltinSchema::F32,
        BuiltinSchema::OptionF64 => BuiltinSchema::F64,
        BuiltinSchema::OptionC32 => BuiltinSchema::C32,
        BuiltinSchema::OptionC64 => BuiltinSchema::C64,
        BuiltinSchema::OptionR64 => BuiltinSchema::R64,
        _ => return None,
    })
}

fn builtin_schema(kind: BuiltinScalarKind) -> Option<BuiltinSchema> {
    Some(match kind {
        BuiltinScalarKind::Bool => BuiltinSchema::Bool,
        BuiltinScalarKind::String => BuiltinSchema::String,
        BuiltinScalarKind::U8 => BuiltinSchema::U8,
        BuiltinScalarKind::U16 => BuiltinSchema::U16,
        BuiltinScalarKind::U32 => BuiltinSchema::U32,
        BuiltinScalarKind::U64 => BuiltinSchema::U64,
        BuiltinScalarKind::U128 => BuiltinSchema::U128,
        BuiltinScalarKind::I8 => BuiltinSchema::I8,
        BuiltinScalarKind::I16 => BuiltinSchema::I16,
        BuiltinScalarKind::I32 => BuiltinSchema::I32,
        BuiltinScalarKind::I64 => BuiltinSchema::I64,
        BuiltinScalarKind::I128 => BuiltinSchema::I128,
        BuiltinScalarKind::F32 => BuiltinSchema::F32,
        BuiltinScalarKind::F64 => BuiltinSchema::F64,
        BuiltinScalarKind::C32 => BuiltinSchema::C32,
        BuiltinScalarKind::C64 => BuiltinSchema::C64,
        BuiltinScalarKind::R64 => BuiltinSchema::R64,
    })
}

fn builtin_kind_from_resolved(value: &ResolvedType) -> Option<BuiltinScalarKind> {
    let KindExpr::Named(kind) = value.kind() else {
        return None;
    };
    BuiltinScalarKind::from_kind_id(*kind)
}

fn resolved_builtin_type(
    kind: BuiltinScalarKind,
    syntax: &SyntaxNode,
) -> Result<ResolvedType, SourceSemanticError> {
    ResolvedType::new(kind.kind_expr(), Box::new([])).map_err(|error| {
        internal(
            SourceSemanticAnchor::for_node(syntax),
            format!("invalid builtin source type: {error}"),
        )
    })
}

fn resolved_schema_type(
    schema: BuiltinSchema,
    syntax: &SyntaxNode,
) -> Result<Option<ResolvedType>, SourceSemanticError> {
    let kind = match schema {
        BuiltinSchema::Index => KindExpr::Index,
        _ => {
            let Some(kind) = builtin_kind(schema) else {
                return Ok(None);
            };
            kind.kind_expr()
        }
    };
    ResolvedType::new(kind, Box::new([]))
        .map(Some)
        .map_err(|error| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                format!("invalid builtin source type: {error}"),
            )
        })
}

fn is_numeric(kind: BuiltinScalarKind) -> bool {
    !matches!(kind, BuiltinScalarKind::Bool | BuiltinScalarKind::String)
}

fn builtin_schema_for_body(body: &SchemaBody) -> Option<BuiltinSchema> {
    Some(match body {
        SchemaBody::Bool => BuiltinSchema::Bool,
        SchemaBody::String => BuiltinSchema::String,
        SchemaBody::Index => BuiltinSchema::Index,
        SchemaBody::UnsignedInteger(IntegerWidth::W8) => BuiltinSchema::U8,
        SchemaBody::UnsignedInteger(IntegerWidth::W16) => BuiltinSchema::U16,
        SchemaBody::UnsignedInteger(IntegerWidth::W32) => BuiltinSchema::U32,
        SchemaBody::UnsignedInteger(IntegerWidth::W64) => BuiltinSchema::U64,
        SchemaBody::UnsignedInteger(IntegerWidth::W128) => BuiltinSchema::U128,
        SchemaBody::SignedInteger(IntegerWidth::W8) => BuiltinSchema::I8,
        SchemaBody::SignedInteger(IntegerWidth::W16) => BuiltinSchema::I16,
        SchemaBody::SignedInteger(IntegerWidth::W32) => BuiltinSchema::I32,
        SchemaBody::SignedInteger(IntegerWidth::W64) => BuiltinSchema::I64,
        SchemaBody::SignedInteger(IntegerWidth::W128) => BuiltinSchema::I128,
        SchemaBody::FloatingPoint(FloatWidth::W32) => BuiltinSchema::F32,
        SchemaBody::FloatingPoint(FloatWidth::W64) => BuiltinSchema::F64,
        SchemaBody::Complex(FloatWidth::W32) => BuiltinSchema::C32,
        SchemaBody::Complex(FloatWidth::W64) => BuiltinSchema::C64,
        SchemaBody::Rational64 => BuiltinSchema::R64,
        _ => return None,
    })
}

/// Context carries one canonical schema. A matrix cell may be a scalar or a
/// concatenated matrix block, whose dimensions must be inferred independently.
#[derive(Clone, Copy)]
enum ExpectedSchema<'schema> {
    Value(&'schema SchemaDraft),
    MatrixElement(&'schema SchemaDraft),
    CallArgument(&'schema SchemaDraft),
}

impl<'schema> ExpectedSchema<'schema> {
    fn schema(self) -> &'schema SchemaDraft {
        match self {
            Self::Value(schema) | Self::MatrixElement(schema) | Self::CallArgument(schema) => {
                schema
            }
        }
    }
}

fn literal_numeric_context(expected: Option<ExpectedSchema<'_>>) -> Option<BuiltinSchema> {
    // This is guidance for decoding an open literal at its destination.
    // Keep the option itself intact for overload selection and wrapping.
    let body = match &expected?.schema().body {
        SchemaBody::Option(payload) => payload.as_ref(),
        body => body,
    };
    // Matrix literals receive a MatrixElement expectation per cell.
    if matches!(body, SchemaBody::Matrix { .. }) {
        return None;
    }
    numeric_boundaries::representation(body)
}

fn concrete_call_context_kind(kind: &KindExpr) -> bool {
    match kind {
        KindExpr::Wildcard | KindExpr::Never | KindExpr::Hole | KindExpr::Parameter(_) => false,
        KindExpr::Matrix { element, .. }
        | KindExpr::Option(element)
        | KindExpr::Set { element, .. }
        | KindExpr::Reference(element)
        | KindExpr::TypeOf(element) => concrete_call_context_kind(element),
        KindExpr::Tuple(items) => items.iter().all(concrete_call_context_kind),
        KindExpr::Record(fields)
        | KindExpr::Table {
            columns: fields, ..
        } => fields
            .iter()
            .all(|field| concrete_call_context_kind(&field.kind)),
        KindExpr::Map { key, value, .. } => {
            concrete_call_context_kind(key) && concrete_call_context_kind(value)
        }
        _ => true,
    }
}

/// Parameter contexts are indexed by formal position. The shared argument
/// order maps both named expressions and an already evaluated carrier.
struct CatalogCall {
    name: String,
    declaration: mech_core::FunctionTypeDeclaration,
    order: crate::source_semantics::ArgumentOrder,
    contexts: Vec<Option<SchemaDraft>>,
}

impl CatalogCall {
    fn resolve(
        name: String,
        declaration: mech_core::FunctionTypeDeclaration,
        names: &[String],
        syntax: &SyntaxNode,
    ) -> Result<Self, SourceSemanticError> {
        let anchor = SourceSemanticAnchor::for_node(syntax);
        let (order, _) =
            crate::source_semantics::ArgumentOrder::catalog(&name, &declaration, names).map_err(
                |(code, message)| SourceSemanticError {
                    code,
                    message,
                    anchor,
                },
            )?;
        let contexts = declared_call_argument_contexts(&declaration, names.len(), anchor);
        Ok(Self {
            name,
            declaration,
            order,
            contexts,
        })
    }
}

/// A literal can borrow a formal's representation only when every viable
/// overload agrees before solving. The caller supplies the bound ordinal.
pub(crate) fn declared_call_parameter(
    declaration: &mech_core::FunctionTypeDeclaration,
    arity: usize,
    ordinal: usize,
) -> Option<&KindExpr> {
    if declaration.template.is_some() {
        return None;
    }
    let mut common = None;
    for overload in declaration
        .overloads
        .iter()
        .filter(|overload| crate::function::value_overload_accepts_arity(overload, arity))
    {
        let kind = match overload.scheme.inputs() {
            InputKindScheme::Fixed(inputs) => inputs.get(ordinal)?,
            InputKindScheme::Variadic {
                prefix, repeated, ..
            } => prefix.get(ordinal).unwrap_or(repeated),
        };
        if !concrete_call_context_kind(kind) || common.is_some_and(|common| common != kind) {
            return None;
        }
        common = Some(kind);
    }
    common
}

fn declared_call_argument_contexts(
    declaration: &mech_core::FunctionTypeDeclaration,
    arity: usize,
    anchor: SourceSemanticAnchor,
) -> Vec<Option<SchemaDraft>> {
    let none = || vec![None; arity];
    if declaration.template.is_some()
        && !matches!(
            declaration.template,
            Some(
                mech_core::SourceSchemeTemplate::TableSortIndices
                    | mech_core::SourceSchemeTemplate::SequenceSortIndices
            )
        )
    {
        return none();
    }
    (0..arity)
        .map(|ordinal| {
            if declaration.template == Some(mech_core::SourceSchemeTemplate::SequenceSortIndices) {
                return (arity == 2 && ordinal == 1).then(|| SchemaDraft {
                    dimension_parameters: Box::new([]),
                    body: mech_core::sort_order_schema(),
                });
            }
            if declaration.template == Some(mech_core::SourceSchemeTemplate::TableSortIndices) {
                if arity == 2 && ordinal == 1 {
                    // Only the element is contextual; the actual key list determines its length.
                    return Some(SchemaDraft { dimension_parameters: Box::new([]), body: SchemaBody::Matrix {
                        element: Box::new(mech_core::sort_criterion_schema()),
                        dimensions: Box::new([DimensionExpr::Constant(1), DimensionExpr::Constant(0)]),
                    }});
                }
                return None;
            }
            let common = declared_call_parameter(declaration, arity, ordinal);
            let resolved = ResolvedType::new(common?.clone(), Box::new([])).ok()?;
            schema_draft_from_resolved(&resolved, anchor, &[] as &[SchemaDraft]).ok()
        })
        .collect()
}

fn require_keyable_map_key(
    body: &SchemaBody,
    parameters: &[DimensionParameterDeclaration],
    syntax: &SyntaxNode,
) -> Result<(), SourceSemanticError> {
    let resolved = ResolvedType::from_schema_body(body, parameters).map_err(|error| {
        internal(
            SourceSemanticAnchor::for_node(syntax),
            format!("invalid map key schema: {error}"),
        )
    })?;
    if !resolved.satisfies(BuiltinKindPredicate::Keyable) {
        return Err(SourceSemanticError {
            code: "source-semantics/non-keyable-map-key-kind",
            message: "map literal keys require a keyable kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        });
    }
    Ok(())
}

pub(crate) fn unresolved_empty_set(syntax: &SyntaxNode) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/unresolved-set-element-kind",
        message: "empty set literals require an explicit element kind".to_owned(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

fn empty_set_schema(
    element: SchemaDraft,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    require_keyable_set_element(&element.body, &element.dimension_parameters, syntax)?;
    Ok(SchemaDraft {
        dimension_parameters: element.dimension_parameters,
        body: SchemaBody::Set {
            element: Box::new(element.body),
            cardinality: CardinalitySpec::Exact(DimensionExpr::Constant(0)),
        },
    })
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) fn checked_empty_set_schema(
    element: &crate::draft16::Kind,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    if element.affine() || element.has_parameters() {
        return Err(unresolved_empty_set(syntax));
    }
    empty_set_schema(
        SemanticBuilder::checked_payload_schema(element, syntax)?,
        syntax,
    )
}

fn require_keyable_set_element(
    body: &SchemaBody,
    parameters: &[DimensionParameterDeclaration],
    syntax: &SyntaxNode,
) -> Result<(), SourceSemanticError> {
    let resolved = ResolvedType::from_schema_body(body, parameters).map_err(|error| {
        internal(
            SourceSemanticAnchor::for_node(syntax),
            format!("invalid set element schema: {error}"),
        )
    })?;
    if !resolved.satisfies(BuiltinKindPredicate::Keyable) {
        return Err(SourceSemanticError {
            code: "source-semantics/non-keyable-set-element-kind",
            message: "set literal elements require a keyable kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        });
    }
    Ok(())
}

/// A single row of vectors can supply whole scalar columns. The first
/// vector witnesses the result length. Other live lengths are checked by
/// the composite pack before publication.
fn table_column_extent(
    headers: &[(String, Option<SchemaDraft>)],
    drafts: &[SchemaDraft],
    syntax: &SyntaxNode,
) -> Result<Option<DimensionExpr>, SourceSemanticError> {
    if drafts.is_empty() || headers.len() != drafts.len() {
        return Ok(None);
    }
    let axes = headers
        .iter()
        .zip(drafts)
        .map(|((_, header), input)| {
            let SchemaBody::Matrix {
                element,
                dimensions,
            } = &input.body
            else {
                return None;
            };
            let header = header.as_ref()?;
            if !header.dimension_parameters.is_empty()
                || element.as_ref() != &header.body
                || !mech_core::is_table_vector_element(element)
            {
                return None;
            }
            mech_core::table_vector_axis(dimensions)
        })
        .collect::<Option<Vec<_>>>();
    if let Some(axes) = axes {
        let mut fixed = axes.iter().filter_map(|axis| match axis {
            DimensionExpr::Constant(size) => Some(*size),
            _ => None,
        });
        if let Some(first) = fixed.next()
            && fixed.any(|size| size != first)
        {
            return Err(SourceSemanticError {
                code: "source-semantics/table-column-length",
                message: "table column vectors have different lengths".into(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        return Ok(Some(axes[0].clone()));
    }
    Ok(None)
}

#[cfg(feature = "semantic-compiler")]
pub(crate) fn checked_table_extent(
    columns: &[(String, crate::draft16::Kind)],
    inputs: &[crate::draft16::Kind],
    syntax: &SyntaxNode,
) -> Result<crate::draft16::Size, SourceSemanticError> {
    use crate::draft16::{Kind, Size};
    let invalid = |message: String| SourceSemanticError {
        code: "source-semantics/invalid-table-column",
        message,
        anchor: SourceSemanticAnchor::for_node(syntax),
    };
    let mut headers = Vec::new();
    let mut drafts = Vec::new();
    if columns.len() != inputs.len() {
        return Err(invalid("inconsistent table column count".into()));
    }
    for ((name, cell), input) in columns.iter().zip(inputs) {
        let Kind::Matrix(element, axes) = input else {
            return Err(invalid("expected a vector for every table column".into()));
        };
        if element.as_ref() != cell || cell.affine() {
            return Err(invalid(format!(
                "incompatible element for table column {name}"
            )));
        }
        let header = SemanticBuilder::checked_payload_schema(cell, syntax)?;
        headers.push((name.clone(), Some(header)));
        let axes = axes
            .iter()
            .map(|axis| match axis {
                Size::Fixed(n) => Size::Fixed(*n),
                _ => Size::Any,
            })
            .collect();
        let shape = Kind::Matrix(element.clone(), axes);
        drafts.push(SemanticBuilder::checked_payload_schema(&shape, syntax)?);
    }
    match table_column_extent(&headers, &drafts, syntax)? {
        Some(DimensionExpr::Constant(n)) => Ok(Size::Fixed(n)),
        Some(_) => Ok(Size::Any),
        None => Err(invalid(
            "expected table column vectors matching scalar headers".into(),
        )),
    }
}

fn schema_component(schema: &SchemaDraft, body: &SchemaBody) -> SchemaDraft {
    SchemaDraft {
        body: body.clone(),
        dimension_parameters: schema.dimension_parameters.clone(),
    }
}

fn embed_schema_draft(
    draft: &SchemaDraft,
    output: &mut Vec<DimensionParameterDeclaration>,
    anchor: SourceSemanticAnchor,
) -> Result<SchemaBody, SourceSemanticError> {
    let start = u32::try_from(output.len()).map_err(|_| {
        internal(
            anchor,
            "table schema dimension identity space was exhausted".to_owned(),
        )
    })?;
    let mut replacements = DimensionRemapping::new();
    for (ordinal, declaration) in draft.dimension_parameters.iter().enumerate() {
        let ordinal = u32::try_from(ordinal).map_err(|_| {
            internal(
                anchor,
                "table schema dimension identity space was exhausted".to_owned(),
            )
        })?;
        let Some(id) = start.checked_add(ordinal).map(DimensionParameterId::new) else {
            return Err(internal(
                anchor,
                "table schema dimension identity space was exhausted".to_owned(),
            ));
        };
        replacements.insert(declaration.id, id);
    }
    for declaration in draft.dimension_parameters.iter() {
        output.push(DimensionParameterDeclaration {
            id: replacements.at(&declaration.id),
            origin: declaration.origin,
            lifetime: declaration.lifetime,
            lower_bound: remap_dimension_expr(&declaration.lower_bound, &replacements).map_err(
                |_| {
                    internal(
                        anchor,
                        "table schema references an undeclared dimension".to_owned(),
                    )
                },
            )?,
            upper_bound: declaration
                .upper_bound
                .as_ref()
                .map(|bound| remap_dimension_expr(bound, &replacements))
                .transpose()
                .map_err(|_| {
                    internal(
                        anchor,
                        "table schema references an undeclared dimension".to_owned(),
                    )
                })?,
        });
    }
    remap_schema_body(&draft.body, &replacements).map_err(|_| {
        internal(
            anchor,
            "table schema references an undeclared dimension".to_owned(),
        )
    })
}

fn remap_dimension_expr(
    expression: &DimensionExpr,
    replacements: &DimensionRemapping,
) -> Result<DimensionExpr, ()> {
    Ok(match expression {
        DimensionExpr::Hole => DimensionExpr::Hole,
        DimensionExpr::Constant(value) => DimensionExpr::Constant(*value),
        DimensionExpr::Parameter(id) => DimensionExpr::Parameter(replacements.get(id).ok_or(())?),
        DimensionExpr::Add(children) => DimensionExpr::Add(
            children
                .iter()
                .map(|child| remap_dimension_expr(child, replacements))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        DimensionExpr::Multiply(children) => DimensionExpr::Multiply(
            children
                .iter()
                .map(|child| remap_dimension_expr(child, replacements))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        DimensionExpr::Min(children) => DimensionExpr::Min(
            children
                .iter()
                .map(|child| remap_dimension_expr(child, replacements))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        DimensionExpr::Max(children) => DimensionExpr::Max(
            children
                .iter()
                .map(|child| remap_dimension_expr(child, replacements))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
    })
}

fn remap_cardinality(
    cardinality: &CardinalitySpec,
    replacements: &DimensionRemapping,
) -> Result<CardinalitySpec, ()> {
    Ok(match cardinality {
        CardinalitySpec::Exact(value) => {
            CardinalitySpec::Exact(remap_dimension_expr(value, replacements)?)
        }
        CardinalitySpec::Dynamic { upper_bound } => CardinalitySpec::Dynamic {
            upper_bound: upper_bound
                .as_ref()
                .map(|bound| remap_dimension_expr(bound, replacements))
                .transpose()?,
        },
    })
}

fn remap_schema_body(
    body: &SchemaBody,
    replacements: &DimensionRemapping,
) -> Result<SchemaBody, ()> {
    Ok(match body {
        SchemaBody::Option(payload) => {
            SchemaBody::Option(Box::new(remap_schema_body(payload, replacements)?))
        }
        SchemaBody::Tuple(items) => SchemaBody::Tuple(
            items
                .iter()
                .map(|item| remap_schema_body(item, replacements))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        SchemaBody::Record(fields) => SchemaBody::Record(
            fields
                .iter()
                .map(|field| {
                    Ok(SchemaField {
                        name: field.name.clone(),
                        schema: remap_schema_body(&field.schema, replacements)?,
                    })
                })
                .collect::<Result<Vec<_>, ()>>()?
                .into_boxed_slice(),
        ),
        SchemaBody::Matrix {
            element,
            dimensions,
        } => SchemaBody::Matrix {
            element: Box::new(remap_schema_body(element, replacements)?),
            dimensions: dimensions
                .iter()
                .map(|dimension| remap_dimension_expr(dimension, replacements))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        },
        SchemaBody::Table { columns, rows } => SchemaBody::Table {
            columns: columns
                .iter()
                .map(|field| {
                    Ok(SchemaField {
                        name: field.name.clone(),
                        schema: remap_schema_body(&field.schema, replacements)?,
                    })
                })
                .collect::<Result<Vec<_>, ()>>()?
                .into_boxed_slice(),
            rows: remap_cardinality(rows, replacements)?,
        },
        SchemaBody::Set {
            element,
            cardinality,
        } => SchemaBody::Set {
            element: Box::new(remap_schema_body(element, replacements)?),
            cardinality: remap_cardinality(cardinality, replacements)?,
        },
        SchemaBody::Map {
            key,
            value,
            cardinality,
        } => SchemaBody::Map {
            key: Box::new(remap_schema_body(key, replacements)?),
            value: Box::new(remap_schema_body(value, replacements)?),
            cardinality: remap_cardinality(cardinality, replacements)?,
        },
        SchemaBody::Enum { key, variants } => SchemaBody::Enum {
            key: *key,
            variants: variants
                .iter()
                .map(|variant| {
                    Ok(mech_core::EnumVariantSchema {
                        name: variant.name.clone(),
                        payload: variant
                            .payload
                            .as_ref()
                            .map(|payload| remap_schema_body(payload, replacements))
                            .transpose()?,
                    })
                })
                .collect::<Result<Vec<_>, ()>>()?
                .into_boxed_slice(),
        },
        scalar => scalar.clone(),
    })
}

fn schema_draft_from_resolved<K: std::borrow::Borrow<SchemaDraft>>(
    resolved: &ResolvedType,
    anchor: SourceSemanticAnchor,
    known: &[K],
) -> Result<SchemaDraft, SourceSemanticError> {
    fn enum_body(body: &SchemaBody, key: NominalKey) -> Option<SchemaBody> {
        match body {
            SchemaBody::Enum { key: candidate, .. } if *candidate == key => Some(body.clone()),
            SchemaBody::Enum { variants, .. } => variants
                .iter()
                .filter_map(|variant| variant.payload.as_ref())
                .find_map(|payload| enum_body(payload, key)),
            SchemaBody::Option(element)
            | SchemaBody::Matrix { element, .. }
            | SchemaBody::Set { element, .. } => enum_body(element, key),
            SchemaBody::Tuple(items) => items.iter().find_map(|item| enum_body(item, key)),
            SchemaBody::Record(fields) => fields
                .iter()
                .find_map(|field| enum_body(&field.schema, key)),
            SchemaBody::Table { columns, .. } => columns
                .iter()
                .find_map(|field| enum_body(&field.schema, key)),
            SchemaBody::Map {
                key: map_key,
                value,
                ..
            } => enum_body(map_key, key).or_else(|| enum_body(value, key)),
            _ => None,
        }
    }
    fn body<K: std::borrow::Borrow<SchemaDraft>>(
        kind: &KindExpr,
        anchor: SourceSemanticAnchor,
        known: &[K],
    ) -> Result<SchemaBody, SourceSemanticError> {
        Ok(match kind {
            KindExpr::Wildcard => SchemaBody::Dynamic,
            KindExpr::Named(id) => BuiltinScalarKind::from_kind_id(*id)
                .map(BuiltinScalarKind::schema_body)
                .ok_or_else(|| {
                    internal(
                        anchor,
                        format!("resolved named kind {id:?} has no source schema"),
                    )
                })?,
            KindExpr::Id => SchemaBody::Id,
            KindExpr::Index => SchemaBody::Index,
            KindExpr::IntegerInterval(interval) => SchemaBody::IntegerInterval(*interval),
            KindExpr::Atom(key) => SchemaBody::Atom(*key),
            KindExpr::Enum(key) => {
                let mut witnesses = known.iter().filter_map(|draft| {
                    enum_body(
                        &<K as std::borrow::Borrow<SchemaDraft>>::borrow(draft).body,
                        *key,
                    )
                });
                let first = witnesses.next().ok_or_else(|| {
                    internal(
                        anchor,
                        "resolved enum kind has no source schema witness".to_owned(),
                    )
                })?;
                if witnesses.any(|witness| witness != first) {
                    return Err(internal(
                        anchor,
                        "resolved enum kind has conflicting source schema witnesses".to_owned(),
                    ));
                }
                first
            }
            KindExpr::Matrix {
                element,
                dimensions,
            } => SchemaBody::Matrix {
                element: Box::new(body(element, anchor, known)?),
                dimensions: dimensions.clone(),
            },
            KindExpr::Option(payload) => {
                SchemaBody::Option(Box::new(body(payload, anchor, known)?))
            }
            KindExpr::Tuple(items) => SchemaBody::Tuple(
                items
                    .iter()
                    .map(|item| body(item, anchor, known))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ),
            KindExpr::Record(fields) => SchemaBody::Record(
                fields
                    .iter()
                    .map(|field| {
                        Ok(SchemaField {
                            name: field.name.clone(),
                            schema: body(&field.kind, anchor, known)?,
                        })
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?
                    .into_boxed_slice(),
            ),
            KindExpr::Table { columns, rows } => SchemaBody::Table {
                columns: columns
                    .iter()
                    .map(|field| {
                        Ok(SchemaField {
                            name: field.name.clone(),
                            schema: body(&field.kind, anchor, known)?,
                        })
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?
                    .into_boxed_slice(),
                rows: CardinalitySpec::Exact(rows.clone()),
            },
            KindExpr::Set {
                element,
                cardinality,
            } => SchemaBody::Set {
                element: Box::new(body(element, anchor, known)?),
                cardinality: CardinalitySpec::Exact(cardinality.clone()),
            },
            KindExpr::Map {
                key,
                value,
                cardinality,
            } => SchemaBody::Map {
                key: Box::new(body(key, anchor, known)?),
                value: Box::new(body(value, anchor, known)?),
                cardinality: CardinalitySpec::Exact(cardinality.clone()),
            },
            KindExpr::TypeOf(_) => SchemaBody::ReifiedType,
            KindExpr::Never | KindExpr::Hole | KindExpr::Parameter(_) | KindExpr::Reference(_) => {
                return Err(internal(
                    anchor,
                    format!("resolved output kind cannot become a source schema: {kind:?}"),
                ));
            }
        })
    }

    Ok(SchemaDraft {
        dimension_parameters: resolved.dimension_parameters().to_vec().into_boxed_slice(),
        body: body(resolved.kind(), anchor, known)?,
    })
}

fn materialize_source_output_draft<K: std::borrow::Borrow<SchemaDraft>>(
    resolved: &ResolvedType,
    rule: &ResolvedOutputSchemaRule,
    inputs: &[K],
    anchor: SourceSemanticAnchor,
) -> Result<SchemaDraft, SourceSemanticError> {
    match rule {
        ResolvedOutputSchemaRule::FromResolvedType => {
            schema_draft_from_resolved(resolved, anchor, inputs)
        }
        ResolvedOutputSchemaRule::DynamicMap => {
            let draft = schema_draft_from_resolved(resolved, anchor, inputs)?;
            let SchemaBody::Map {
                key,
                value,
                cardinality,
            } = &draft.body
            else {
                return Err(internal(
                    anchor,
                    "map output rule requires a map kind".to_owned(),
                ));
            };
            let removed = match cardinality {
                CardinalitySpec::Exact(DimensionExpr::Parameter(id)) => Some(*id),
                _ => None,
            };
            let replacements = draft
                .dimension_parameters
                .iter()
                .filter(|declaration| Some(declaration.id) != removed)
                .enumerate()
                .map(|(index, declaration)| {
                    (declaration.id, DimensionParameterId::new(index as u32))
                })
                .collect::<DimensionRemapping>();
            let error = || internal(anchor, "map output dimensions are not closed".to_owned());
            let parameters = draft
                .dimension_parameters
                .iter()
                .filter(|declaration| Some(declaration.id) != removed)
                .map(|declaration| {
                    Ok(DimensionParameterDeclaration {
                        id: replacements.at(&declaration.id),
                        origin: declaration.origin,
                        lifetime: declaration.lifetime,
                        lower_bound: remap_dimension_expr(&declaration.lower_bound, &replacements)
                            .map_err(|_| error())?,
                        upper_bound: declaration
                            .upper_bound
                            .as_ref()
                            .map(|bound| remap_dimension_expr(bound, &replacements))
                            .transpose()
                            .map_err(|_| error())?,
                    })
                })
                .collect::<Result<Vec<_>, SourceSemanticError>>()?;
            Ok(SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Map {
                    key: Box::new(remap_schema_body(key, &replacements).map_err(|_| error())?),
                    value: Box::new(remap_schema_body(value, &replacements).map_err(|_| error())?),
                    cardinality: CardinalitySpec::Dynamic { upper_bound: None },
                },
            })
        }
        ResolvedOutputSchemaRule::FromInput(index) => {
            let input = inputs.get(*index).ok_or_else(|| {
                internal(
                    anchor,
                    format!("output schema input {index} is unavailable"),
                )
            })?;
            let input = <K as std::borrow::Borrow<SchemaDraft>>::borrow(input);
            let draft = schema_draft_from_resolved(resolved, anchor, inputs)?;
            let (
                SchemaBody::Set {
                    element,
                    cardinality,
                },
                SchemaBody::Set {
                    cardinality: template_cardinality,
                    ..
                },
            ) = (&draft.body, &input.body)
            else {
                return Ok(draft);
            };
            let dynamic_parameter = match cardinality {
                CardinalitySpec::Exact(DimensionExpr::Parameter(id))
                    if matches!(template_cardinality, CardinalitySpec::Dynamic { .. })
                        || draft
                            .dimension_parameters
                            .iter()
                            .find(|declaration| declaration.id == *id)
                            .is_some_and(|declaration| {
                                declaration.lifetime == DimensionLifetime::Turn
                            }) =>
                {
                    Some(*id)
                }
                _ => None,
            };
            let Some(dynamic_parameter) = dynamic_parameter else {
                return Ok(draft);
            };
            let declaration = draft
                .dimension_parameters
                .iter()
                .find(|declaration| declaration.id == dynamic_parameter)
                .ok_or_else(|| {
                    internal(
                        anchor,
                        "set output references an unknown dimension".to_owned(),
                    )
                })?;
            // A row's own width is independent of the size of its enclosing set.
            // Keep the canonical key dimensions when combining open row sets.
            if let SchemaBody::Set {
                element: input_element,
                cardinality: CardinalitySpec::Dynamic { upper_bound: None },
            } = &input.body
                && crate::artifact::is_u64_row_key(input_element)
                && let (Ok(result), Ok(source)) = (
                    draft.finalize_body(element.as_ref().clone()),
                    input.finalize_body(input_element.as_ref().clone()),
                )
                && result == source
            {
                return Ok(input.clone());
            }
            let mut replacements = DimensionRemapping::new();
            for declaration in draft
                .dimension_parameters
                .iter()
                .filter(|declaration| declaration.id != dynamic_parameter)
            {
                replacements.insert(
                    declaration.id,
                    DimensionParameterId::new(replacements.len() as u32),
                );
            }
            let upper_bound = declaration
                .upper_bound
                .as_ref()
                .map(|bound| remap_dimension_expr(bound, &replacements))
                .transpose()
                .map_err(|_| internal(anchor, "set output bound is not closed".to_owned()))?;
            let dimension_parameters = draft
                .dimension_parameters
                .iter()
                .filter(|declaration| declaration.id != dynamic_parameter)
                .map(|declaration| {
                    Ok(DimensionParameterDeclaration {
                        id: replacements.at(&declaration.id),
                        origin: declaration.origin,
                        lifetime: declaration.lifetime,
                        lower_bound: remap_dimension_expr(&declaration.lower_bound, &replacements)
                            .map_err(|_| {
                                internal(anchor, "set output bound is not closed".to_owned())
                            })?,
                        upper_bound: declaration
                            .upper_bound
                            .as_ref()
                            .map(|bound| remap_dimension_expr(bound, &replacements))
                            .transpose()
                            .map_err(|_| {
                                internal(anchor, "set output bound is not closed".to_owned())
                            })?,
                    })
                })
                .collect::<Result<Vec<_>, SourceSemanticError>>()?;
            let element = remap_schema_body(element, &replacements)
                .map_err(|_| internal(anchor, "set output element is not closed".to_owned()))?;
            // The solver uses normalized integer bounds. FromInput preserves
            // the exact key schema when its domain and representation agree.
            #[cfg(feature = "semantic-compiler")]
            let element = if let SchemaBody::Set { element: key, .. } = &input.body
                && let SchemaBody::IntegerInterval(source) = key.as_ref()
                && let SchemaBody::IntegerInterval(result) = &element
                && source.base_body() == result.base_body()
                && mech_core::type_system::quantity::Bounds::from_interval(*source)
                    == mech_core::type_system::quantity::Bounds::from_interval(*result)
            {
                SchemaBody::IntegerInterval(*source)
            } else {
                element
            };
            Ok(SchemaDraft {
                dimension_parameters: dimension_parameters.into_boxed_slice(),
                body: SchemaBody::Set {
                    element: Box::new(element),
                    cardinality: CardinalitySpec::Dynamic { upper_bound },
                },
            })
        }
        ResolvedOutputSchemaRule::TransposeOfInput(index) => {
            let input = inputs.get(*index).ok_or_else(|| {
                internal(
                    anchor,
                    format!("transpose schema input {index} is unavailable"),
                )
            })?;
            let input = <K as std::borrow::Borrow<SchemaDraft>>::borrow(input);
            let SchemaBody::Matrix {
                element,
                dimensions,
            } = &input.body
            else {
                return Err(SourceSemanticError {
                    code: "source-semantics/non-matrix-transpose-kind",
                    message: "matrix transpose requires a matrix operand".to_owned(),
                    anchor,
                });
            };
            let [rows, columns] = dimensions.as_ref() else {
                return Err(SourceSemanticError {
                    code: "source-semantics/invalid-transpose-shape",
                    message: "matrix transpose requires exactly two dimensions".to_owned(),
                    anchor,
                });
            };
            Ok(SchemaDraft {
                dimension_parameters: input.dimension_parameters.clone(),
                body: SchemaBody::Matrix {
                    element: element.clone(),
                    dimensions: vec![columns.clone(), rows.clone()].into_boxed_slice(),
                },
            })
        }
        ResolvedOutputSchemaRule::Declared(body) => Ok(SchemaDraft {
            dimension_parameters: resolved.dimension_parameters().to_vec().into_boxed_slice(),
            body: body.clone(),
        }),
        ResolvedOutputSchemaRule::DynamicSetCartesianProduct => {
            let [left, right] = inputs else {
                return Err(internal(
                    anchor,
                    format!(
                        "set Cartesian product requires two inputs, received {}",
                        inputs.len()
                    ),
                ));
            };
            let left = <K as std::borrow::Borrow<SchemaDraft>>::borrow(left);
            let right = <K as std::borrow::Borrow<SchemaDraft>>::borrow(right);
            let set_element = |input: &SchemaDraft| {
                let SchemaBody::Set { element, .. } = &input.body else {
                    return Err(internal(
                        anchor,
                        "set operation input is not a set".to_owned(),
                    ));
                };
                Ok(SchemaDraft {
                    dimension_parameters: input.dimension_parameters.clone(),
                    body: element.as_ref().clone(),
                })
            };
            let mut parameters = Vec::new();
            let left = embed_schema_draft(&set_element(left)?, &mut parameters, anchor)?;
            let right = embed_schema_draft(&set_element(right)?, &mut parameters, anchor)?;
            Ok(SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Set {
                    element: Box::new(SchemaBody::Tuple(vec![left, right].into_boxed_slice())),
                    cardinality: CardinalitySpec::Dynamic { upper_bound: None },
                },
            })
        }
        ResolvedOutputSchemaRule::DynamicSetPowerset => {
            let input = inputs
                .first()
                .ok_or_else(|| internal(anchor, "set powerset requires one input".to_owned()))?;
            let input = <K as std::borrow::Borrow<SchemaDraft>>::borrow(input);
            let SchemaBody::Set {
                element,
                cardinality,
            } = &input.body
            else {
                return Err(internal(
                    anchor,
                    "set powerset input is not a set".to_owned(),
                ));
            };
            let upper_bound = match cardinality {
                CardinalitySpec::Exact(cardinality) => Some(cardinality.clone()),
                CardinalitySpec::Dynamic { upper_bound } => upper_bound.clone(),
            };
            Ok(SchemaDraft {
                dimension_parameters: input.dimension_parameters.clone(),
                body: SchemaBody::Set {
                    element: Box::new(SchemaBody::Set {
                        element: element.clone(),
                        cardinality: CardinalitySpec::Dynamic { upper_bound },
                    }),
                    cardinality: CardinalitySpec::Dynamic { upper_bound: None },
                },
            })
        }
    }
}

fn builtin_kind_named(name: &str) -> Option<BuiltinScalarKind> {
    Some(match name {
        "bool" => BuiltinScalarKind::Bool,
        "string" => BuiltinScalarKind::String,
        "u8" => BuiltinScalarKind::U8,
        "u16" => BuiltinScalarKind::U16,
        "u32" => BuiltinScalarKind::U32,
        "u64" => BuiltinScalarKind::U64,
        "u128" => BuiltinScalarKind::U128,
        "i8" => BuiltinScalarKind::I8,
        "i16" => BuiltinScalarKind::I16,
        "i32" => BuiltinScalarKind::I32,
        "i64" => BuiltinScalarKind::I64,
        "i128" => BuiltinScalarKind::I128,
        "f32" => BuiltinScalarKind::F32,
        "f64" => BuiltinScalarKind::F64,
        "c32" => BuiltinScalarKind::C32,
        "c64" => BuiltinScalarKind::C64,
        "r64" => BuiltinScalarKind::R64,
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingValue {
    UnresolvedEmpty(SourceSemanticAnchor),
    Constant(usize),
    Input(u32),
    LexicalInput(u32),
    State(u32),
    Node(u32),
}

impl PendingValue {
    fn resolved(self) -> Result<Self, SourceSemanticError> {
        match self {
            Self::UnresolvedEmpty(anchor) => Err(unresolved_empty(anchor)),
            value => Ok(value),
        }
    }
}

pub(crate) fn unresolved_empty(anchor: SourceSemanticAnchor) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/unresolved-empty-expression",
        message: "empty expressions require a resolved optional kind".to_owned(),
        anchor,
    }
}

#[derive(Clone, Copy)]
enum PendingBinding {
    Value(PendingValue),
    MutableLocal(PendingValue),
    MutableState(u32),
}

struct PendingConstant {
    schema: PendingSchema,
    data: ValueDataDraft,
    dynamic_payload: Option<(SchemaDraft, ValueDataDraft)>,
    embedded_constant: Option<(usize, bool)>,
}

#[derive(Clone)]
struct PendingInput {
    name: String,
    schema: PendingSchema,
    anchor: SourceSemanticAnchor,
}

enum PendingNodeBody {
    Operation {
        // A value proof belongs to this producer and follows it through
        // scheduling. It must never become a property of a mutable slot.
        facts: numeric_boundaries::ScalarFacts,
        operation: OperationReference,
        contract: Option<OperationContractDeclaration>,
        requirement: Option<mech_core::ApplicationRequirement>,
    },
    Match(PendingMatch),
    Activation(PendingMatch),
    Comprehension(PendingComprehension),
    Iteration(PendingIteration),
    Fsm(crate::FsmDeclaration),
    CollectionBinding,
    RecursiveCall(u8),
    LocalAssert,

    Suspend,
    Publish,
}

struct PendingMatch {
    partial: bool,
    captures: Vec<(u16, PendingSchema, bool)>,
    arms: Vec<PendingMatchArm>,
}

fn pattern_has_native_predicate<S, V>(
    pattern: &crate::CollectionPattern<S, V>,
    is_string_equal: &impl Fn(&V) -> bool,
) -> bool {
    match pattern {
        crate::CollectionPattern::Enum { .. } => true,
        crate::CollectionPattern::Tuple(items) => items
            .iter()
            .any(|item| pattern_has_native_predicate(item, is_string_equal)),
        crate::CollectionPattern::Array {
            prefix,
            rest,
            suffix,
        } => rest.is_none()
            || prefix
                .iter()
                .chain(rest.as_deref())
                .chain(suffix.iter())
                .any(|item| pattern_has_native_predicate(item, is_string_equal)),
        crate::CollectionPattern::Equal(value) => is_string_equal(value),
        crate::CollectionPattern::Wildcard | crate::CollectionPattern::Bind { .. } => false,
    }
}

impl PendingMatch {
    fn visit_schemas(
        &self,
        constants: &[PendingConstant],
        visit: &mut impl FnMut(SourceSchemaRef<'_>),
    ) {
        for arm in &self.arms {
            // Native enum, fixed-length array, and String literal tests can
            // need a Boolean schema even when the source declares no Boolean.
            let predicate = match &arm.pattern {
                crate::MatchPattern::Literal(index) => constants
                    .get(*index)
                    .is_some_and(|constant| constant.schema.body == SchemaBody::String),
                crate::MatchPattern::Structural(pattern) => {
                    pattern_has_native_predicate(pattern, &|value| match value {
                        crate::MatchPatternValue::Literal(index) => constants
                            .get(*index)
                            .is_some_and(|constant| constant.schema.body == SchemaBody::String),
                        crate::MatchPatternValue::Binding(local) => {
                            let mut string = false;
                            pattern.bindings(&mut |binding, schema| {
                                string |= binding == *local && schema.body == SchemaBody::String;
                            });
                            string
                        }
                        crate::MatchPatternValue::Input(_) => false,
                    })
                }
                crate::MatchPattern::Wildcard | crate::MatchPattern::Bind => false,
            };
            if predicate {
                visit(
                    (&SchemaDraft {
                        dimension_parameters: Box::new([]),
                        body: SchemaBody::Bool,
                    })
                        .into(),
                );
            }
            if let crate::MatchPattern::Structural(pattern) = &arm.pattern {
                pattern.bindings(&mut |_, schema| visit(schema.into()));
            }
            for block in arm.guard.iter().chain(core::iter::once(&arm.body)) {
                for (_, schema) in &block.parameters {
                    visit(schema.into());
                }
                for operation in &block.operations {
                    visit((&operation.schema).into());
                    match &operation.body {
                        PendingControlOperationBody::Match(nested) => {
                            nested.visit_schemas(constants, visit)
                        }
                        PendingControlOperationBody::Comprehension(nested) => {
                            nested.visit_schemas(constants, visit)
                        }
                        PendingControlOperationBody::Iteration(nested) => {
                            nested.visit_schemas(constants, visit)
                        }
                        PendingControlOperationBody::Operation { .. }
                        | PendingControlOperationBody::Recur(_)
                        | PendingControlOperationBody::Suspend
                        | PendingControlOperationBody::Assert
                        | PendingControlOperationBody::Publish => {}
                    }
                }
            }
        }
    }
}

struct PendingMatchArm {
    pattern: crate::MatchPattern<usize, SchemaDraft>,
    guard: Option<PendingControlBlock>,
    body: PendingControlBlock,
}

#[derive(Clone)]
struct SourceMatchArm {
    pattern: Option<PatternSyntax>,
    guard: Option<ExpressionSyntax>,
    body: SourceMatchBody,
    syntax: SyntaxNode,
}

fn structural_component_schema_draft(
    parent: &SchemaDraft,
    body: &SchemaBody,
) -> Option<SchemaDraft> {
    let component = parent.finalize_body(body.clone()).ok()?;
    Some(SchemaDraft {
        body: component.body().clone(),
        dimension_parameters: component
            .dimension_parameters()
            .iter()
            .enumerate()
            .map(|(id, parameter)| {
                Some(DimensionParameterDeclaration {
                    id: DimensionParameterId::new(u32::try_from(id).ok()?),
                    origin: DimensionParameterOrigin::Explicit,
                    lifetime: parameter.lifetime(),
                    lower_bound: parameter.lower_bound().clone(),
                    upper_bound: parameter.upper_bound().cloned(),
                })
            })
            .collect::<Option<Vec<_>>>()?
            .into_boxed_slice(),
    })
}

fn structural_array_rest_schema(
    element: &SchemaDraft,
    exact_extent: Option<usize>,
) -> Option<SchemaDraft> {
    let mut parameters = element.dimension_parameters.to_vec();
    let extent = match exact_extent {
        Some(extent) => DimensionExpr::Constant(u64::try_from(extent).ok()?),
        None => {
            let extent = DimensionParameterId::new(u32::try_from(parameters.len()).ok()?);
            parameters.push(DimensionParameterDeclaration {
                id: extent,
                origin: DimensionParameterOrigin::Inferred,
                lifetime: DimensionLifetime::Turn,
                lower_bound: DimensionExpr::Constant(0),
                upper_bound: None,
            });
            DimensionExpr::Parameter(extent)
        }
    };
    Some(SchemaDraft {
        dimension_parameters: parameters.into_boxed_slice(),
        body: SchemaBody::Matrix {
            element: Box::new(element.body.clone()),
            dimensions: vec![DimensionExpr::Constant(1), extent].into_boxed_slice(),
        },
    })
}

fn fixed_matrix_element_count(schema: &SchemaDraft) -> Option<usize> {
    let schema = schema.finalize_ref().ok()?;
    let shape = schema.instantiate_shape(Box::new([])).ok()?;
    let SchemaBody::Matrix { dimensions, .. } = schema.body() else {
        return None;
    };
    dimensions
        .iter()
        .try_fold(1_u64, |count, dimension| {
            count.checked_mul(shape.resolve_dimension(dimension).ok()?)
        })
        .and_then(|count| usize::try_from(count).ok())
}

fn structurally_irrefutable<V>(
    pattern: &crate::CollectionPattern<SchemaDraft, V>,
    expected: &SchemaDraft,
) -> bool {
    match pattern {
        crate::CollectionPattern::Wildcard => true,
        crate::CollectionPattern::Bind { schema, .. } => schema == expected,
        crate::CollectionPattern::Tuple(items) => {
            let SchemaBody::Tuple(fields) = &expected.body else {
                return false;
            };
            fields.len() == items.len()
                && items.iter().zip(fields).all(|(item, field)| {
                    structural_component_schema_draft(expected, field)
                        .is_some_and(|expected| structurally_irrefutable(item, &expected))
                })
        }
        crate::CollectionPattern::Array {
            prefix,
            rest: Some(rest),
            suffix,
        } => {
            let SchemaBody::Matrix { element, .. } = &expected.body else {
                return false;
            };
            let Some(fixed) = prefix.len().checked_add(suffix.len()) else {
                return false;
            };
            let residual =
                fixed_matrix_element_count(expected).and_then(|count| count.checked_sub(fixed));
            let length_is_irrefutable = fixed == 0 || residual.is_some();
            length_is_irrefutable
                && structural_component_schema_draft(expected, element).is_some_and(|element| {
                    prefix
                        .iter()
                        .chain(suffix)
                        .all(|item| structurally_irrefutable(item, &element))
                        && (structural_array_rest_schema(&element, residual)
                            .is_some_and(|expected| structurally_irrefutable(rest, &expected))
                            || matches!(
                                rest.as_ref(),
                                crate::CollectionPattern::Bind { schema, .. }
                                    if structural_array_rest_schema(&element, None).as_ref()
                                        == Some(schema)
                            ))
                })
        }
        crate::CollectionPattern::Array {
            prefix,
            rest: None,
            suffix,
        } => {
            let (element, length) = match &expected.body {
                SchemaBody::Matrix { element, .. } => (element, fixed_matrix_element_count(expected)),
                SchemaBody::Set { element, cardinality: CardinalitySpec::Exact(DimensionExpr::Constant(1)) } =>
                    (element, Some(1)),
                _ => return false,
            };
            prefix
                .len()
                .checked_add(suffix.len())
                .is_some_and(|count| length == Some(count))
                && structural_component_schema_draft(expected, element).is_some_and(|expected| {
                    prefix
                        .iter()
                        .chain(suffix)
                        .all(|item| structurally_irrefutable(item, &expected))
                })
        }
        crate::CollectionPattern::Enum { ordinal, payload } => {
            let SchemaBody::Enum { variants, .. } = &expected.body else {
                return false;
            };
            if variants.len() != 1 {
                return false;
            }
            let Some(variant) = variants.get(*ordinal as usize) else {
                return false;
            };
            match (&variant.payload, payload) {
                (None, None) => true,
                (Some(payload_schema), Some(pattern)) => {
                    structural_component_schema_draft(expected, payload_schema)
                        .is_some_and(|expected| structurally_irrefutable(pattern, &expected))
                }
                _ => false,
            }
        }
        crate::CollectionPattern::Equal(_) => false,
    }
}
pub(crate) fn structural_coverage_space(expected: &SchemaDraft) -> StructuralCoverageSpace {
    match &expected.body {
        SchemaBody::Option(_) => StructuralCoverageSpace::Bool,
        SchemaBody::Bool => StructuralCoverageSpace::Bool,
        SchemaBody::Enum { variants, .. } => StructuralCoverageSpace::Enum(
            variants
                .iter()
                .map(|variant| {
                    variant.payload.as_ref().map(|payload| {
                        structural_component_schema_draft(expected, payload)
                            .map_or(StructuralCoverageSpace::Opaque, |payload| {
                                structural_coverage_space(&payload)
                            })
                    })
                })
                .collect(),
        ),
        SchemaBody::Tuple(fields) => StructuralCoverageSpace::Tuple(
            fields
                .iter()
                .map(|field| {
                    structural_component_schema_draft(expected, field)
                        .map_or(StructuralCoverageSpace::Opaque, |field| {
                            structural_coverage_space(&field)
                        })
                })
                .collect(),
        ),
        SchemaBody::Matrix { element, .. } => fixed_matrix_element_count(expected)
            .and_then(|count| {
                structural_component_schema_draft(expected, element).map(|element| {
                    StructuralCoverageSpace::Repeated {
                        element: Box::new(structural_coverage_space(&element)),
                        count,
                    }
                })
            })
            .unwrap_or(StructuralCoverageSpace::Opaque),
        _ => StructuralCoverageSpace::Opaque,
    }
}

fn structural_coverage_pattern<V>(
    pattern: &crate::CollectionPattern<SchemaDraft, V>,
    expected: &SchemaDraft,
    literal_bool: &impl Fn(&V) -> Option<bool>,
) -> StructuralCoveragePattern {
    if structurally_irrefutable(pattern, expected) {
        return StructuralCoveragePattern::Wildcard;
    }
    match (pattern, &expected.body) {
        (crate::CollectionPattern::Bind { schema,.. },SchemaBody::Option(inner)) if schema.body == **inner => StructuralCoveragePattern::Bool(true),
        (crate::CollectionPattern::Equal(value), SchemaBody::Bool) => literal_bool(value).map_or(
            StructuralCoveragePattern::Never,
            StructuralCoveragePattern::Bool,
        ),
        (crate::CollectionPattern::Tuple(items), SchemaBody::Tuple(fields))
            if items.len() == fields.len() =>
        {
            let Some(items) = items
                .iter()
                .zip(fields)
                .map(|(item, field)| {
                    let expected = structural_component_schema_draft(expected, field)?;
                    Some(structural_coverage_pattern(item, &expected, literal_bool))
                })
                .collect::<Option<Vec<_>>>()
            else {
                return StructuralCoveragePattern::Never;
            };
            StructuralCoveragePattern::Tuple(items.into_boxed_slice())
        }
        (
            crate::CollectionPattern::Array {
                prefix,
                rest,
                suffix,
            },
            SchemaBody::Matrix { element, .. },
        ) => {
            let Some(count) = fixed_matrix_element_count(expected) else {
                return StructuralCoveragePattern::Never;
            };
            let Some(fixed) = prefix.len().checked_add(suffix.len()) else {
                return StructuralCoveragePattern::Never;
            };
            let Some(residual) = count.checked_sub(fixed) else {
                return StructuralCoveragePattern::Never;
            };
            if rest.is_none() && residual != 0 {
                return StructuralCoveragePattern::Never;
            }
            let Some(element) = structural_component_schema_draft(expected, element) else {
                return StructuralCoveragePattern::Never;
            };
            let mut normalized_prefix = Vec::with_capacity(prefix.len());
            normalized_prefix.extend(
                prefix
                    .iter()
                    .map(|item| structural_coverage_pattern(item, &element, literal_bool)),
            );
            let mut normalized_suffix = suffix
                .iter()
                .map(|item| structural_coverage_pattern(item, &element, literal_bool))
                .collect::<Vec<_>>();
            let mut wildcard_count = 0;
            if let Some(rest) = rest {
                let Some(exact_rest) = structural_array_rest_schema(&element, Some(residual))
                else {
                    return StructuralCoveragePattern::Never;
                };
                let rest = if matches!(
                    rest.as_ref(),
                    crate::CollectionPattern::Bind { schema, .. }
                        if structural_array_rest_schema(&element, None).as_ref() == Some(schema)
                ) {
                    StructuralCoveragePattern::Wildcard
                } else {
                    structural_coverage_pattern(rest, &exact_rest, literal_bool)
                };
                match rest {
                    StructuralCoveragePattern::Wildcard => wildcard_count = residual,
                    StructuralCoveragePattern::Sequence {
                        prefix,
                        wildcard_count: rest_wildcard_count,
                        suffix,
                    } if prefix
                        .len()
                        .checked_add(rest_wildcard_count)
                        .and_then(|length| length.checked_add(suffix.len()))
                        == Some(residual) =>
                    {
                        normalized_prefix.extend(prefix);
                        wildcard_count = rest_wildcard_count;
                        let mut combined_suffix = suffix.into_vec();
                        combined_suffix.append(&mut normalized_suffix);
                        normalized_suffix = combined_suffix;
                    }
                    _ => return StructuralCoveragePattern::Never,
                }
            }
            StructuralCoveragePattern::Sequence {
                prefix: normalized_prefix.into_boxed_slice(),
                wildcard_count,
                suffix: normalized_suffix.into_boxed_slice(),
            }
        }
        (
            crate::CollectionPattern::Enum { ordinal, payload },
            SchemaBody::Enum { variants, .. },
        ) => {
            let Some(variant) = variants.get(*ordinal as usize) else {
                return StructuralCoveragePattern::Never;
            };
            let payload = match (&variant.payload, payload.as_deref()) {
                (None, None) => None,
                (Some(payload_schema), Some(pattern)) => {
                    let Some(expected) =
                        structural_component_schema_draft(expected, payload_schema)
                    else {
                        return StructuralCoveragePattern::Never;
                    };
                    Some(Box::new(structural_coverage_pattern(
                        pattern,
                        &expected,
                        literal_bool,
                    )))
                }
                _ => return StructuralCoveragePattern::Never,
            };
            StructuralCoveragePattern::Enum {
                ordinal: *ordinal,
                payload,
            }
        }
        _ => StructuralCoveragePattern::Never,
    }
}

fn cover_structural_pattern<V>(
    coverage: &mut StructuralPatternCoverage,
    pattern: &crate::CollectionPattern<SchemaDraft, V>,
    expected: &SchemaDraft,
    literal_bool: &impl Fn(&V) -> Option<bool>,
) {
    coverage.cover(structural_coverage_pattern(pattern, expected, literal_bool));
}
impl SourceMatchArm {
    fn returns_binding(&self) -> bool {
        let Some(PatternValueSyntax::Expression(pattern)) =
            self.pattern.as_ref().and_then(PatternSyntax::value)
        else {
            return false;
        };
        let SourceMatchBody::Expression(result) = &self.body else {
            return false;
        };
        let name = |expression: &ExpressionSyntax| -> Option<String> {
            let variable = standalone_pattern_variable(expression)?;
            let VariableStemSyntax::Identifier(id) = variable.stem()? else {
                return None;
            };
            variable
                .annotation()
                .is_none()
                .then(|| node_text(id.syntax()).ok())
                .flatten()
        };
        name(&pattern).is_some_and(|bound| name(result).as_ref() == Some(&bound))
    }
}

#[derive(Clone)]
enum SourceMatchBody {
    Expression(ExpressionSyntax),
    Activation {
        items: Vec<SyntaxNode>,
        states: Vec<u32>,
        syntax: SyntaxNode,
    },
}

impl SourceMatchBody {
    fn syntax(&self) -> &SyntaxNode {
        match self {
            Self::Expression(expression) => expression.syntax(),
            Self::Activation { syntax, .. } => syntax,
        }
    }
}

#[derive(Clone, Copy)]
enum PendingControlValue {
    Constant(usize),
    Parameter(u16),
    Local(u32),
}

struct PendingControlOperation {
    body: PendingControlOperationBody,
    inputs: Vec<PendingControlValue>,
    schema: PendingSchema,
}

enum PendingControlOperationBody {
    Operation {
        operation: OperationReference,
        contract: OperationContractDeclaration,
    },
    Match(PendingMatch),
    Comprehension(PendingComprehension),
    Iteration(PendingIteration),
    Recur(u8),
    Assert,

    Suspend,
    Publish,
}

struct PendingControlBlock {
    id: crate::ControlBlockId,
    parameters: Vec<(crate::ControlParameterSource, PendingSchema)>,
    operations: Vec<PendingControlOperation>,
    yield_value: PendingControlValue,
}

impl PendingControlBlock {
    fn tail_recur_result(&self) -> bool {
        matches!(self.yield_value, PendingControlValue::Local(index)
            if index as usize + 1 == self.operations.len()
                && matches!(self.operations[index as usize].body, PendingControlOperationBody::Recur(_)))
    }

    fn specialize_tail_recur_result(&mut self, result: &SchemaDraft, syntax: &SyntaxNode) -> bool {
        if !self.tail_recur_result() {
            return false;
        }
        let operation = self.operations.last_mut().unwrap();
        // Recur transfers control and produces no intermediate value. Its
        // declared return dimensions are placeholders until a returning arm
        // supplies the function's actual result schema. Only specialize those
        // dimensions; concrete values and scalar kinds retain exact matching.
        let Ok(specialized) = specialize_annotation_dimensions(result, &operation.schema, syntax)
        else {
            return false;
        };
        // The solver can renumber independent free axes while resolving the
        // return annotation. Reuse the existing bijective identity check;
        // bounds, shared dimensions, and scalar kinds remain exact.
        if !annotation_shape_identity::equivalent(&specialized, result) {
            return false;
        }
        operation.schema = result.clone().into();
        true
    }
}

struct PendingNode {
    body: PendingNodeBody,
    inferable_projection: bool,
    inputs: Vec<PendingValue>,
    schema: PendingSchema,
    exposes_output: bool,
    state: Option<u32>,
    semantic: SourceSemanticNode,
}

struct PendingState {
    initializer: PendingValue,
    producer_node: u32,
}

struct PendingOutput {
    name: String,
    interactive_symbol: Option<String>,
    source: PendingValue,
    anchor: SourceSemanticAnchor,
}

struct PendingConstraint {
    name: String,
    value: PendingValue,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct PatternBinding {
    name: String,
}

struct KindPaths(BTreeMap<KindId, CanonicalNominalPath>);

/// A reified integer interval is a scalar predicate. Ordinary sets and
/// maps retain their own membership operations and key conversions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct IntervalMembership {
    interval: IntegerInterval,
    negated: bool,
}

impl IntervalMembership {
    pub(crate) fn select(op: CanonicalOperator, interval: IntegerInterval) -> Option<Self> {
        use CanonicalOperator::*;
        match op {
            ElementOf | NotElementOf => Some(Self {
                interval,
                negated: op == NotElementOf,
            }),
            _ => None,
        }
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn literal_context(
        &self,
        number: &crate::draft16::Number,
    ) -> Option<crate::draft16::NumericKind> {
        use crate::draft16::{NumericKind, Repr};
        if !number.is_open_integer_literal() {
            return None;
        }
        let repr = Repr::from_builtin(BuiltinScalarKind::from_schema_body(
            &self.interval.base_body(),
        )?)?;
        repr.domain()?
            .contains(number.as_integer()?)
            .then(|| NumericKind::scalar(repr))
    }

    fn known(&self, body: &SchemaBody, data: Option<&ValueDataDraft>) -> Option<bool> {
        let inside = if *body == SchemaBody::IntegerInterval(self.interval) {
            true
        } else if *body != self.interval.base_body() {
            false
        } else {
            integer_interval_contains_draft(self.interval, data?)
        };
        Some(inside != self.negated)
    }
}

impl KindPaths {
    fn build(anchor: SourceSemanticAnchor) -> Result<Self, SourceSemanticError> {
        BuiltinScalarKind::ALL
            .into_iter()
            .map(|kind| {
                kind.canonical_path()
                    .map(|path| (kind.kind_id(), path))
                    .map_err(|error| {
                        internal(anchor, format!("invalid builtin kind path: {error:?}"))
                    })
            })
            .collect::<Result<BTreeMap<_, _>, _>>()
            .map(Self)
    }
}

impl NamedKindPathResolver for KindPaths {
    fn canonical_path(&self, id: KindId) -> Option<&CanonicalNominalPath> {
        self.0.get(&id)
    }
}

/// Project a closed, already substituted type into the same semantic
/// representation as a kind literal in an ordinary document. Local KindIds
/// are only indices. The canonical encoder writes their resolved paths.
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
impl KindPaths {
    fn named(
        &mut self,
        segments: Vec<String>,
        anchor: SourceSemanticAnchor,
    ) -> Result<KindExpr, SourceSemanticError> {
        let path = CanonicalNominalPath::new(segments)
            .map_err(|error| internal(anchor, format!("invalid kind identity: {error:?}")))?;
        let id = KindId::new(
            self.0
                .last_key_value()
                .and_then(|(k, _)| k.get().checked_add(1))
                .ok_or_else(|| internal(anchor, "kind identity overflow".into()))?,
        );
        self.0.insert(id, path);
        Ok(KindExpr::Named(id))
    }

    fn checked(
        &mut self,
        kind: &crate::draft16::Kind,
        dimensions: &mut DimensionEnvironmentBuilder,
        anchor: SourceSemanticAnchor,
    ) -> Result<KindExpr, SourceSemanticError> {
        use crate::draft16::{Kind, Size};
        let invalid = || SourceSemanticError {
            code: "source-semantics/unsupported-kind-value",
            message: "the kind value requires a closed storage identity".into(),
            anchor,
        };
        let extent = |size: &Size, dims: &mut DimensionEnvironmentBuilder| match size {
            Size::Fixed(n) => Ok(DimensionExpr::Constant(*n)),
            Size::Any => inferred_kind_dimension(dims, anchor),
            _ => Err(invalid()),
        };
        Ok(match kind {
            Kind::Any => KindExpr::Wildcard,
            Kind::String => BuiltinScalarKind::String.kind_expr(),
            Kind::Bool => BuiltinScalarKind::Bool.kind_expr(),
            Kind::Index => KindExpr::Index,
            Kind::Numeric(k) if k.unit.is_scalar() && k.repr.builtin().is_some() => {
                let scalar = k.repr.builtin().ok_or_else(invalid)?;
                match &k.interval {
                    Some(range) => KindExpr::IntegerInterval(
                        range
                            .as_interval(&scalar.schema_body())
                            .ok_or_else(invalid)?,
                    ),
                    None => scalar.kind_expr(),
                }
            }
            Kind::Numeric(k) => {
                // The spelling used by an importer is not a dimension identity.
                // Use exact scale components and the ordered declaration keys.
                let mut path = vec![
                    "mech".into(),
                    "quantity".into(),
                    k.repr.name().into(),
                    k.unit.scale().numer().to_string(),
                    k.unit.scale().denom().to_string(),
                ];
                if let Some(range) = &k.interval {
                    path.extend([
                        "interval".into(),
                        range.lo.to_string(),
                        range.hi.to_string(),
                    ]);
                }
                path.push("dimensions".into());
                for (name, exponent) in k.unit.dimensions() {
                    path.extend([name.clone(), exponent.to_string()]);
                }
                self.named(path, anchor)?
            }
            Kind::Nominal {
                origin,
                args,
                sizes,
                ..
            } => {
                use sha2::{Digest, Sha256};
                // Never put a private representation into the public path.
                let mut path = vec!["mech".into(), "nominal".into(), origin.clone()];
                if !args.is_empty() || !sizes.is_empty() {
                    let bytes = serde_json::to_vec(&(args, sizes)).map_err(|_| invalid())?;
                    path.push(format!("{:x}", Sha256::digest(bytes)));
                }
                self.named(path, anchor)?
            }
            Kind::Atom(key) => KindExpr::Atom(*key),
            Kind::Enum { key, .. } => KindExpr::Enum(*key),
            Kind::Meta(k) => KindExpr::TypeOf(Box::new(self.checked(k, dimensions, anchor)?)),
            Kind::Option(k) => KindExpr::Option(Box::new(self.checked(k, dimensions, anchor)?)),
            Kind::Matrix(k, axes) => KindExpr::Matrix {
                element: Box::new(self.checked(k, dimensions, anchor)?),
                dimensions: if axes.is_empty() {
                    Box::new([
                        inferred_kind_dimension(dimensions, anchor)?,
                        inferred_kind_dimension(dimensions, anchor)?,
                    ])
                } else {
                    axes.iter()
                        .map(|axis| extent(axis, dimensions))
                        .collect::<Result<_, _>>()?
                },
            },
            Kind::Tuple(kinds) => KindExpr::Tuple(
                kinds
                    .iter()
                    .map(|k| self.checked(k, dimensions, anchor))
                    .collect::<Result<_, _>>()?,
            ),
            Kind::Record(fields) | Kind::Table(fields, _) => {
                let fields = fields
                    .iter()
                    .map(|(name, k)| {
                        Ok(KindField {
                            name: name.clone(),
                            kind: self.checked(k, dimensions, anchor)?,
                        })
                    })
                    .collect::<Result<_, SourceSemanticError>>()?;
                if let Kind::Table(_, rows) = kind {
                    KindExpr::Table {
                        columns: fields,
                        rows: extent(rows, dimensions)?,
                    }
                } else {
                    KindExpr::Record(fields)
                }
            }
            Kind::Set(k) => KindExpr::Set {
                element: Box::new(self.checked(k, dimensions, anchor)?),
                cardinality: inferred_kind_dimension(dimensions, anchor)?,
            },
            Kind::Map(k, v) => KindExpr::Map {
                key: Box::new(self.checked(k, dimensions, anchor)?),
                value: Box::new(self.checked(v, dimensions, anchor)?),
                cardinality: inferred_kind_dimension(dimensions, anchor)?,
            },
            _ => return Err(invalid()),
        })
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct DocumentTypes {
    kinds: BTreeMap<String, SchemaDraft>,
    variants: BTreeMap<String, Vec<DeclaredEnumVariant>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DeclaredEnumVariant {
    schema: SchemaDraft,
    ordinal: u32,
    payload: Option<SchemaBody>,
}

#[derive(Clone, Debug)]
pub(crate) struct PendingNominalDeclaration {
    document_id: u64,
    pub(crate) relative_path: Box<[String]>,
    schema: SchemaDraft,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ResolvedTag {
    Atom(NominalKey),
    Variant(DeclaredEnumVariant),
}

impl ResolvedTag {
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn kind(&self) -> mech_core::type_system::kind::Kind {
        use mech_core::type_system::kind::Kind;
        match self {
            Self::Atom(key) => Kind::Atom(*key),
            Self::Variant(v) => Kind::tag_kind(&v.schema.body).expect("resolved enum variant"),
        }
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn ordinal(&self) -> Option<u32> {
        match self {
            Self::Atom(_) => None,
            Self::Variant(variant) => Some(variant.ordinal),
        }
    }

    pub(crate) fn payload(&self) -> Option<&SchemaBody> {
        match self {
            Self::Atom(_) => None,
            Self::Variant(variant) => variant.payload.as_ref(),
        }
    }
}

/// Boolean and string literals share the same source annotation and
/// optional lift in document expressions, patterns and checked bodies.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum LiteralPayload {
    Bool(bool),
    Text(String),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ScalarLiteral {
    pub value: LiteralPayload,
    storage: BuiltinSchema,
}

impl ScalarLiteral {
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn schema(&self) -> SchemaBody {
        builtin_schema_draft(self.storage).body
    }
}

impl DocumentTypes {
    fn scalar_annotation_schema(
        &self,
        annotation: &KindAnnotationSyntax,
    ) -> Result<BuiltinSchema, SourceSemanticError> {
        let draft =
            annotation_schema_draft_with_declarations(annotation, &self.kinds, &BTreeSet::new())?;
        builtin_schema_for_annotation_body(&draft.body).ok_or_else(|| {
            SourceSemanticError::unsupported_kind(
                SourceSemanticAnchor::for_node(annotation.syntax()),
                "this value position requires a builtin scalar kind annotation",
            )
        })
    }

    pub(crate) fn scalar_literal(
        &self,
        literal: &LiteralSyntax,
    ) -> Result<Option<ScalarLiteral>, SourceSemanticError> {
        let (value, actual) = if literal.true_token().is_some() || literal.false_token().is_some() {
            (
                LiteralPayload::Bool(literal.true_token().is_some()),
                BuiltinSchema::Bool,
            )
        } else if let Some(LiteralValueSyntax::String(s)) = literal.value() {
            let text = s.decoded_text().ok_or_else(|| SourceSemanticError {
                code: "source-semantics/invalid-string-literal",
                message: "canonical string could not be decoded".to_owned(),
                anchor: SourceSemanticAnchor::for_node(s.syntax()),
            })?;
            (LiteralPayload::Text(text), BuiltinSchema::String)
        } else {
            return Ok(None);
        };
        let annotation = literal
            .annotation()
            .map(|a| self.scalar_annotation_schema(&a))
            .transpose()?;
        let storage = match annotation {
            Some(target)
                if actual == BuiltinSchema::String
                    && option_payload_schema(target).is_some_and(|payload| {
                        mech_core::TextNumberKind::from_schema(&builtin_schema_draft(payload).body)
                            .is_some()
                    }) =>
            {
                target
            }
            _ => {
                require_literal_schema(annotation, actual, literal.syntax())?;
                annotation
                    .filter(|t| option_payload_schema(*t).is_some())
                    .unwrap_or(actual)
            }
        };
        Ok(Some(ScalarLiteral { value, storage }))
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn literal_interval(
        &self,
        annotation: &KindAnnotationSyntax,
        optional: bool,
    ) -> Option<IntegerInterval> {
        let (kind, _) = annotation_kind_expr(annotation, &self.kinds).ok()?;
        match (kind, optional) {
            (KindExpr::IntegerInterval(i), false) => Some(i),
            (KindExpr::Option(inner), true) => match *inner {
                KindExpr::IntegerInterval(i) => Some(i),
                _ => None,
            },
            _ => None,
        }
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn bind_checked_kind(
        &mut self,
        name: &str,
        kind: &crate::draft16::Kind,
        syntax: &SyntaxNode,
    ) {
        // Only closed, storage-preserving declarations are visible at a
        // native schema boundary. Never erase a unit or a private owner.
        let schema = kind.tag_schema().or_else(|| {
            let ty = crate::draft16::declared_type(kind).ok()?;
            schema_draft_from_resolved::<SchemaDraft>(
                &ty,
                SourceSemanticAnchor::for_node(syntax),
                &[],
            )
            .ok()
        });
        if let Some(schema) = schema {
            self.kinds.insert(name.to_owned(), schema);
        }
    }

    pub(crate) fn resolve_tag(
        &self,
        imported: &BTreeMap<NominalKey, String>,
        name: &str,
        expected: Option<&SchemaDraft>,
        syntax: &SyntaxNode,
        has_payload: bool,
    ) -> Result<ResolvedTag, SourceSemanticError> {
        let anchor = SourceSemanticAnchor::for_node(syntax);
        if let Some(variant) = self.declared_enum_variant(imported, name, expected, syntax)? {
            match (has_payload, variant.payload.is_some()) {
                (false, true) => {
                    return Err(SourceSemanticError {
                        code: "source-semantics/missing-enum-payload",
                        message: format!("enum variant {name} requires a payload"),
                        anchor,
                    });
                }
                (true, false) => {
                    return Err(SourceSemanticError {
                        code: "source-semantics/unexpected-enum-payload",
                        message: format!("enum variant {name} does not accept a payload"),
                        anchor,
                    });
                }
                _ => return Ok(ResolvedTag::Variant(variant)),
            }
        }
        let path = CanonicalNominalPath::new(
            name.split('/')
                .filter(|segment| !segment.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>(),
        )
        .map_err(|error| internal(anchor, format!("invalid atom path: {error:?}")))?;
        Ok(ResolvedTag::Atom(NominalKey::from_path(
            NominalKind::Atom,
            &path,
        )))
    }

    fn declared_enum_variant(
        &self,
        imported_enum_qualifiers: &BTreeMap<NominalKey, String>,
        name: &str,
        expected: Option<&SchemaDraft>,
        syntax: &SyntaxNode,
    ) -> Result<Option<DeclaredEnumVariant>, SourceSemanticError> {
        let expected_enum = expected.and_then(|expected| match &expected.body {
            SchemaBody::Enum { .. } => Some(expected.clone()),
            SchemaBody::Option(payload) if matches!(payload.as_ref(), SchemaBody::Enum { .. }) => {
                Some(SchemaDraft {
                    body: payload.as_ref().clone(),
                    dimension_parameters: expected.dimension_parameters.clone(),
                })
            }
            _ => None,
        });
        let qualified_enum = name.contains('/');
        if qualified_enum && expected_enum.is_none() {
            // A qualified atom is an enum selector only when its surrounding
            // value position establishes an enum schema, or its qualifier
            // names a declared enum. Other full paths remain nominal data,
            // even when the first segment names a declared non-enum kind.
            let is_declared_enum = name
                .rsplit_once('/')
                .and_then(|(qualifier, _)| self.kinds.get(qualifier))
                .is_some_and(|schema| matches!(schema.body, SchemaBody::Enum { .. }));
            if !is_declared_enum {
                return Ok(None);
            }
        }
        let (name, qualified) = match name.rsplit_once('/') {
            Some((qualifier, variant)) => match self.kinds.get(qualifier) {
                Some(schema) if matches!(schema.body, SchemaBody::Enum { .. }) => {
                    (variant, Some(schema))
                }
                Some(_) => {
                    return Err(SourceSemanticError {
                        code: "source-semantics/unknown-enum-variant",
                        message: format!("{qualifier} is not an enum kind"),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
                // Imports retain the exact enum key. The compiler also
                // supplies its defining qualifier, so a typo cannot silently
                // select a same-named variant from that schema.
                None if expected_enum.as_ref().is_some_and(|schema| {
                    matches!(&schema.body, SchemaBody::Enum { key, .. }
                            if imported_enum_qualifiers.get(key).map(String::as_str)
                                == Some(qualifier))
                }) =>
                {
                    (variant, None)
                }
                None if expected_enum.is_some() => {
                    return Err(SourceSemanticError {
                        code: "source-semantics/unknown-enum-variant",
                        message: format!("unknown enum qualifier {qualifier}"),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
                // Outside an enum context, an undeclared qualifier belongs
                // to the nominal atom path handled by the caller.
                None => return Ok(None),
            },
            None => (name, None),
        };
        if let (Some(expected), Some(qualified)) = (expected_enum.as_ref(), qualified)
            && expected != qualified
        {
            return Err(SourceSemanticError {
                code: "source-semantics/unknown-enum-variant",
                message: format!("variant {name} does not belong to the expected enum"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let expected = qualified.or(expected_enum.as_ref());
        // An imported value retains its exact enum schema, even though the
        // defining root's declaration table is not visible in this root.
        if let Some(schema) = expected
            && let SchemaBody::Enum { variants, .. } = &schema.body
        {
            return variants
                .iter()
                .enumerate()
                .find(|(_, variant)| variant.name == name)
                .map(|(ordinal, variant)| {
                    Some(DeclaredEnumVariant {
                        schema: schema.clone(),
                        ordinal: ordinal as u32,
                        payload: variant.payload.clone(),
                    })
                })
                .ok_or_else(|| SourceSemanticError {
                    code: "source-semantics/unknown-enum-variant",
                    message: format!("variant {name} does not belong to the expected enum"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
        }
        let Some(variants) = self.variants.get(name) else {
            if qualified_enum {
                return Err(SourceSemanticError {
                    code: "source-semantics/unknown-enum-variant",
                    message: format!("variant {name} does not belong to the expected enum"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            return Ok(None);
        };
        let selected = variants
            .iter()
            .filter(|variant| expected.is_none_or(|expected| expected == &variant.schema))
            .cloned()
            .collect::<Vec<_>>();
        match selected.as_slice() {
            [] => Err(SourceSemanticError {
                code: "source-semantics/unknown-enum-variant",
                message: format!("variant {name} does not belong to the expected enum"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            }),
            [variant] => Ok(Some(variant.clone())),
            _ => Err(SourceSemanticError {
                code: "source-semantics/ambiguous-enum-variant",
                message: format!("variant {name} requires an enum kind annotation"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            }),
        }
    }
}

struct SemanticBuilder {
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    provider_bases: BTreeSet<String>,
    ieee_intermediates: bool,
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    collection_identities: bool,
    function_catalog: Option<Arc<mech_core::FunctionCatalog>>,
    function_environment: Option<crate::FunctionEnvironment>,
    input_schema_overrides: BTreeMap<String, SchemaDraft>,
    control_depth: usize,
    // When a selector is live, even a constant actual is a parameter of
    // each potential target. Keep this scope nested just like control blocks.
    conditional_inputs: Vec<PendingValue>,
    match_depth: usize,
    comprehension_depth: usize,
    local_mutation_depth: usize,
    next_control_block: u32,
    anchor: SourceSemanticAnchor,
    constants: Vec<PendingConstant>,
    inputs: Vec<PendingInput>,
    input_by_name: BTreeMap<String, u32>,
    input_declarations: BTreeMap<String, SchemaDraft>,
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    input_annotation_sites: Option<BTreeSet<mech_syntax::document::NodeId>>,
    types: DocumentTypes,
    declaration_schemas: Vec<PendingNominalDeclaration>,
    imported_enum_qualifiers: BTreeMap<NominalKey, String>,
    nodes: Vec<PendingNode>,
    states: Vec<PendingState>,
    outputs: Vec<PendingOutput>,
    constraints: Vec<PendingConstraint>,
    bindings: BTreeMap<String, PendingBinding>,
    document_bindings: BTreeMap<String, PendingBinding>,
    scope_definitions: BTreeSet<String>,
    external_definitions: BTreeSet<String>,
    input_defaults: Option<output_projection::InputDefaults>,
    local_functions: BTreeMap<String, document_lowering::document_functions::LocalFunction>,
    callable_bindings: BTreeMap<String, document_lowering::document_functions::SourceCallable>,
    // Resource parameters bind lexical names, never value slots or snapshots.
    context_bindings: BTreeMap<String, String>,
    checked_contexts: Option<Arc<ContextRecords>>,
    linked_source_functions: BTreeMap<String, document_lowering::linked_source_functions::LinkedSourceFunction>,
    linked_function_root: Option<usize>,
    enclosing_function_depth: usize,
    document_function_plans:
        BTreeMap<String, Arc<document_lowering::document_functions::DocumentFunctionPlan>>,
    local_fsms: BTreeMap<String, document_lowering::document_fsms::DeclaredFsm>,
    resolved_source_modules: BTreeSet<String>,
    active_functions: Vec<String>,
    active_fsms: Vec<String>,
    // A callable frame belongs to the comprehension where it was entered.
    // Its own recursion may stay in that body, but cannot jump out of a new
    // element invocation nested inside it.
    active_recursive_outputs: Vec<document_lowering::document_functions::CallFrame>,
    activation_owned_states: BTreeSet<u32>,
    activation_publications: BTreeMap<u32, usize>,
    ordinary_written_states: BTreeSet<u32>,
    activation_assignment_depth: usize,
    patterns: Vec<SourceSemanticPattern>,
    resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
    retained_result: Option<(PendingValue, SyntaxNode)>,
}

/// An occurrence cast explicitly requests the catalog conversion, including
/// truncation. A receiving kind can guide inference but requires a whole value.
#[derive(Clone, Copy)]
enum ConversionSite {
    Destination { annotated: bool },
    Cast,
}

/// Keep lexical selection across argument evaluation. Neither lowering
/// nor a later import can reinterpret a resolved name.
enum DeclaredSourceCall {
    Export(String, mech_core::FunctionTypeDeclaration),
    #[cfg(feature = "semantic-compiler")]
    Component(crate::numeric_storage::Component),
}

impl SemanticBuilder {
    fn annotation_schema_draft(
        &self,
        annotation: &KindAnnotationSyntax,
    ) -> Result<SchemaDraft, SourceSemanticError> {
        annotation_schema_draft_with_declarations(annotation, &self.types.kinds, &BTreeSet::new())
    }

    fn new(anchor: SourceSemanticAnchor) -> Self {
        Self {
            function_catalog: None,
            function_environment: None,
            input_schema_overrides: BTreeMap::new(),
            control_depth: 0,
            conditional_inputs: Vec::new(),
            match_depth: 0,
            comprehension_depth: 0,
            local_mutation_depth: 0,
            next_control_block: 0,
            anchor,
            constants: Vec::new(),
            inputs: Vec::new(),
            input_by_name: BTreeMap::new(),
            input_declarations: BTreeMap::new(),
            #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
            input_annotation_sites: None,
            types: DocumentTypes::default(),
            declaration_schemas: Vec::new(),
            imported_enum_qualifiers: BTreeMap::new(),
            #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
            provider_bases: BTreeSet::new(),
            ieee_intermediates: false,
            nodes: Vec::new(),
            states: Vec::new(),
            outputs: Vec::new(),
            #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
            collection_identities: false,
            constraints: Vec::new(),
            bindings: BTreeMap::new(),
            document_bindings: BTreeMap::new(),
            scope_definitions: BTreeSet::new(),
            external_definitions: BTreeSet::new(),
            input_defaults: None,
            local_functions: BTreeMap::new(),
            linked_source_functions: BTreeMap::new(),
            callable_bindings: BTreeMap::new(),
            context_bindings: BTreeMap::new(),
            checked_contexts: None,
            linked_function_root: None,
            enclosing_function_depth: 0,
            document_function_plans: BTreeMap::new(),
            local_fsms: BTreeMap::new(),
            resolved_source_modules: BTreeSet::new(),
            active_functions: Vec::new(),
            active_fsms: Vec::new(),
            active_recursive_outputs: Vec::new(),
            activation_owned_states: BTreeSet::new(),
            activation_publications: BTreeMap::new(),
            ordinary_written_states: BTreeSet::new(),
            activation_assignment_depth: 0,
            patterns: Vec::new(),
            resource_writes: BTreeMap::new(),
            retained_result_boundary: None,
            retained_result: None,
        }
    }

    fn with_function_catalog(
        anchor: SourceSemanticAnchor,
        function_catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<Self, SourceSemanticError> {
        let mut builder = Self::new(anchor);
        builder.function_environment = Some(
            crate::FunctionEnvironment::from_catalog_defaults(&function_catalog)
                .map_err(|error| internal(anchor, error.display_message()))?,
        );
        builder.function_catalog = Some(function_catalog);
        Ok(builder)
    }

    fn with_function_catalog_and_input_schemas(
        anchor: SourceSemanticAnchor,
        function_catalog: Arc<mech_core::FunctionCatalog>,
        input_schemas: BTreeMap<String, SchemaDraft>,
    ) -> Result<Self, SourceSemanticError> {
        let mut builder = Self::with_function_catalog(anchor, function_catalog)?;
        for schema in input_schemas.values() {
            schema.finalize_ref().map_err(|error| {
                internal(anchor, format!("invalid declared input schema: {error:?}"))
            })?;
        }
        builder.input_schema_overrides = input_schemas;
        Ok(builder)
    }

    fn named_call_declaration(
        &self,
        name: &str,
        syntax: &SyntaxNode,
    ) -> Result<(String, mech_core::FunctionTypeDeclaration), SourceSemanticError> {
        let canonical = if let Some(catalog) = self.function_catalog.as_ref() {
            let Some(crate::FunctionBinding::CatalogOperation(operation)) = self
                .function_environment
                .as_ref()
                .and_then(|environment| environment.resolve_name(name))
            else {
                return Err(Self::missing_export(name, syntax));
            };
            let entry = catalog
                .specializer(operation)
                .ok_or_else(|| Self::missing_export(name, syntax))?;
            entry.operation.canonical_name.to_string()
        } else {
            name.to_owned()
        };
        let declaration = self.export_declaration(&canonical, syntax)?;
        Ok((canonical, declaration))
    }

    fn missing_export(name: &str, syntax: &SyntaxNode) -> SourceSemanticError {
        SourceSemanticError {
            code: "source-semantics/unknown-function",
            message: format!("function {name} is not visible with declared source semantics"),
            anchor: SourceSemanticAnchor::for_node(syntax),
        }
    }

    /// Both direct and previously resolved imports must exist in the selected
    /// distribution. The language's operator inventory is not an export list.
    fn export_declaration(
        &self,
        canonical: &str,
        syntax: &SyntaxNode,
    ) -> Result<mech_core::FunctionTypeDeclaration, SourceSemanticError> {
        exported_type(self.function_catalog.as_deref(), canonical)
            .ok_or_else(|| Self::missing_export(canonical, syntax))
    }

    fn source_type_declaration(
        &self,
        name: &str,
    ) -> Result<mech_core::FunctionTypeDeclaration, mech_core::MechError> {
        if let Some(declaration) = self
            .function_catalog
            .as_ref()
            .and_then(|catalog| catalog.source_type_declaration(name))
        {
            return Ok(declaration.clone());
        }
        mech_core::maintained_source_type_declaration(name)
    }

    fn source_operation_contract(
        &self,
        name: &str,
        input_count: usize,
        output: &SchemaDraft,
    ) -> Option<OperationContractDeclaration> {
        self.function_catalog
            .as_ref()
            .and_then(|catalog| {
                catalog.source_operation_contract(
                    name,
                    input_count,
                    matches!(output.body, SchemaBody::Matrix { .. }),
                )
            })
            .cloned()
            .or_else(|| {
                mech_core::maintained_operation_contract(
                    name,
                    input_count,
                    matches!(output.body, SchemaBody::Matrix { .. }),
                )
            })
    }

    fn declare_input_annotations(
        &mut self,
        node: &SyntaxNode,
        bindings: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        if node.kind() == SyntaxKind::Variable {
            let variable = VariableSyntax::cast(node.clone()).expect("kind-checked variable cast");
            if variable.context_value().is_some() {
                return Ok(());
            }
            let stem = self.required(variable.stem(), variable.syntax(), "a variable stem")?;
            let name = node_text(stem.syntax())?;
            if !bindings.contains(&name)
                && let Some(annotation) = variable.annotation()
            {
                let mut schema = self.annotation_schema_draft(&annotation)?;
                if let Some(existing) = self.input_declarations.get(&name) {
                    if !is_dynamic_schema_draft(existing)
                        && !is_dynamic_schema_draft(&schema)
                        && *existing != schema
                    {
                        if !schema.dimension_parameters.is_empty() {
                            schema = specialize_annotation_dimensions(
                                existing,
                                &schema,
                                variable.syntax(),
                            )?;
                        }
                        let existing = if existing.dimension_parameters.is_empty() {
                            existing.clone()
                        } else {
                            specialize_annotation_dimensions(&schema, existing, variable.syntax())?
                        };
                        if existing != schema {
                            return Err(SourceSemanticError {
                                code: "source-semantics/conflicting-input-kind",
                                message: format!("input {name} has conflicting kind annotations"),
                                anchor: SourceSemanticAnchor::for_node(variable.syntax()),
                            });
                        }
                    }
                }
                #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
                if let Some(sites) = &mut self.input_annotation_sites {
                    sites.insert(node.id());
                }
                if !is_dynamic_schema_draft(&schema) || !self.input_declarations.contains_key(&name)
                {
                    self.input_declarations.insert(name, schema);
                }
            }
            return Ok(());
        }
        if node.kind() == SyntaxKind::Pattern {
            let pattern = PatternSyntax::cast(node.clone()).expect("kind-checked pattern cast");
            return self.declare_pattern_input_annotations(&pattern, bindings);
        }
        if node.kind() == SyntaxKind::VariableDefine {
            let definition = VariableDefineSyntax::cast(node.clone())
                .expect("kind-checked variable definition cast");
            return self.declare_definition_input_annotations(&definition, bindings);
        }
        if node.kind() == SyntaxKind::Expression {
            let expression =
                ExpressionSyntax::cast(node.clone()).expect("kind-checked expression cast");
            // Like a named function, an inline function owns a separate
            // lexical frame. Its parameters, local conversions and captures
            // are checked there. None can declare a document input.
            if expression.lambda().is_some() {
                return Ok(());
            }
            let body =
                self.required(expression.body(), expression.syntax(), "an expression body")?;
            self.declare_input_annotations(body.syntax(), bindings)?;
            for arm in expression.match_arms() {
                let pattern = self.required(arm.pattern(), arm.syntax(), "a match pattern")?;
                self.declare_pattern_input_annotations(&pattern, bindings)?;
                let mut arm_bindings = bindings.clone();
                let mut pattern_bindings = Vec::new();
                collect_pattern_bindings(&pattern, &mut pattern_bindings)?;
                arm_bindings.extend(pattern_bindings.into_iter().map(|binding| binding.name));
                if let Some(guard) = arm.guard() {
                    self.declare_input_annotations(guard.syntax(), &arm_bindings)?;
                }
                if let Some(value) = arm.value() {
                    self.declare_input_annotations(value.syntax(), &arm_bindings)?;
                }
            }
            return Ok(());
        }
        if node.kind() == SyntaxKind::FsmPipe {
            let pipe = FsmPipeSyntax::cast(node.clone()).expect("kind-checked FSM pipe cast");
            return self.declare_fsm_input_annotations(&pipe, bindings);
        }
        if node.kind() == SyntaxKind::SetComprehension {
            let value = SetComprehensionSyntax::cast(node.clone())
                .expect("kind-checked set comprehension cast");
            return self.declare_comprehension_input_annotations(
                value.syntax(),
                value.value(),
                value.qualifiers(),
                bindings,
            );
        }
        if node.kind() == SyntaxKind::MatrixComprehension {
            let value = MatrixComprehensionSyntax::cast(node.clone())
                .expect("kind-checked matrix comprehension cast");
            return self.declare_comprehension_input_annotations(
                value.syntax(),
                value.value(),
                value.qualifiers(),
                bindings,
            );
        }
        for child in node.children() {
            self.declare_input_annotations(&child, bindings)?;
        }
        Ok(())
    }

    fn declare_definition_input_annotations(
        &mut self,
        definition: &VariableDefineSyntax,
        bindings: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        let value = self.required(
            definition.value(),
            definition.syntax(),
            "a definition value",
        )?;
        self.declare_input_annotations(value.syntax(), bindings)
    }

    fn declare_unit_input_annotations(
        &mut self,
        unit: &SyntaxNode,
        bindings: &mut BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        // An initializer sees the preceding scope, including for a tuple.
        if let Some(tuple) = mech_syntax::document::TupleDestructureSyntax::cast(unit.clone()) {
            let value = self.required(tuple.value(), unit, "a destructuring value")?;
            self.declare_input_annotations(value.syntax(), bindings)?;
        } else {
            self.declare_input_annotations(unit, bindings)?;
        }
        Declarations::visit_values(unit, |stem| {
            bindings.insert(node_text(stem)?);
            Ok(())
        })
    }

    fn declare_comprehension_input_annotations(
        &mut self,
        syntax: &SyntaxNode,
        result: Option<ExpressionSyntax>,
        qualifiers: Vec<mech_syntax::document::ComprehensionQualifierSyntax>,
        bindings: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        let qualifiers = comprehension_order::schedule(qualifiers, |name| bindings.contains(name))?;
        let mut bindings = bindings.clone();
        for qualifier in qualifiers {
            let qualifier = self.required(
                qualifier.value(),
                qualifier.syntax(),
                "a comprehension qualifier",
            )?;
            match qualifier {
                ComprehensionQualifierValueSyntax::Generator(generator) => {
                    let source = self.required(
                        generator.source(),
                        generator.syntax(),
                        "a generator source",
                    )?;
                    self.declare_input_annotations(source.syntax(), &bindings)?;
                    let pattern = self.required(
                        generator.pattern(),
                        generator.syntax(),
                        "a generator pattern",
                    )?;
                    self.declare_pattern_input_annotations(&pattern, &bindings)?;
                    let mut pattern_bindings = Vec::new();
                    collect_pattern_bindings(&pattern, &mut pattern_bindings)?;
                    bindings.extend(pattern_bindings.into_iter().map(|binding| binding.name));
                }
                ComprehensionQualifierValueSyntax::Definition(definition) => {
                    self.declare_definition_input_annotations(&definition, &bindings)?;
                    let variable = self.required(
                        definition.variable(),
                        definition.syntax(),
                        "a defined variable",
                    )?;
                    let stem =
                        self.required(variable.stem(), variable.syntax(), "a variable stem")?;
                    bindings.insert(node_text(stem.syntax())?);
                }
                ComprehensionQualifierValueSyntax::Filter(filter) => {
                    self.declare_input_annotations(filter.syntax(), &bindings)?;
                }
            }
        }
        let result = self.required(result, syntax, "a comprehension result")?;
        self.declare_input_annotations(result.syntax(), &bindings)
    }

    fn declare_pattern_input_annotations(
        &mut self,
        pattern: &PatternSyntax,
        bindings: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        let value = self.required(pattern.value(), pattern.syntax(), "a pattern body")?;
        match value {
            PatternValueSyntax::Expression(expression) => {
                let item = singleton_set_item(&expression);
                if standalone_pattern_variable(item.as_ref().unwrap_or(&expression)).is_none() {
                    self.declare_input_annotations(expression.syntax(), bindings)?;
                }
            }
            PatternValueSyntax::Array(array) => {
                for element in array.elements() {
                    if let Some(pattern) = element.pattern() {
                        self.declare_pattern_input_annotations(&pattern, bindings)?;
                    }
                }
            }
            PatternValueSyntax::Tuple(tuple) => {
                for pattern in tuple.items() {
                    self.declare_pattern_input_annotations(&pattern, bindings)?;
                }
            }
            PatternValueSyntax::AtomStruct(tuple) => {
                for pattern in tuple.items() {
                    self.declare_pattern_input_annotations(&pattern, bindings)?;
                }
            }
            PatternValueSyntax::TupleStruct(tuple) => {
                for pattern in tuple.items() {
                    self.declare_pattern_input_annotations(&pattern, bindings)?;
                }
            }
            PatternValueSyntax::Wildcard(_) => {}
        }
        Ok(())
    }

    fn declare_fsm_input_annotations(
        &mut self,
        pipe: &FsmPipeSyntax,
        bindings: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        let instance = self.required(pipe.instance(), pipe.syntax(), "an FSM instance")?;
        if let Some(argument_list) = instance.arguments() {
            for argument in argument_list.arguments() {
                let value = match argument {
                    AnyCallArgumentSyntax::Positional(argument) => {
                        self.required(argument.value(), argument.syntax(), "an FSM argument value")?
                    }
                    AnyCallArgumentSyntax::Bound(argument) => {
                        self.required(argument.value(), argument.syntax(), "an FSM argument value")?
                    }
                };
                self.declare_input_annotations(value.syntax(), bindings)?;
            }
        }
        for stage in pipe.stages() {
            let value = match stage {
                FsmStageSyntax::State(value) => {
                    self.required(value.value(), value.syntax(), "an FSM transition value")?
                }
                FsmStageSyntax::Async(value) => {
                    self.required(value.value(), value.syntax(), "an FSM transition value")?
                }
                FsmStageSyntax::Output(value) => {
                    self.required(value.value(), value.syntax(), "an FSM output value")?
                }
            };
            let pattern = self.required(value.pattern(), value.syntax(), "an FSM value pattern")?;
            self.declare_fsm_value_input_annotations(&pattern, bindings)?;
        }
        Ok(())
    }

    fn declare_fsm_value_input_annotations(
        &mut self,
        pattern: &PatternSyntax,
        bindings: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        let value = self.required(pattern.value(), pattern.syntax(), "an FSM value")?;
        match value {
            PatternValueSyntax::Expression(expression) => {
                self.declare_input_annotations(expression.syntax(), bindings)?;
            }
            PatternValueSyntax::Array(array) => {
                for element in array.elements() {
                    let pattern =
                        self.required(element.pattern(), element.syntax(), "an FSM array value")?;
                    self.declare_fsm_value_input_annotations(&pattern, bindings)?;
                }
            }
            PatternValueSyntax::Tuple(tuple) => {
                for pattern in tuple.items() {
                    self.declare_fsm_value_input_annotations(&pattern, bindings)?;
                }
            }
            PatternValueSyntax::AtomStruct(tuple) => {
                for pattern in tuple.items() {
                    self.declare_fsm_value_input_annotations(&pattern, bindings)?;
                }
            }
            PatternValueSyntax::TupleStruct(tuple) => {
                for pattern in tuple.items() {
                    self.declare_fsm_value_input_annotations(&pattern, bindings)?;
                }
            }
            PatternValueSyntax::Wildcard(_) => {}
        }
        Ok(())
    }

    fn required<T>(
        &self,
        value: Option<T>,
        syntax: &SyntaxNode,
        expected: &'static str,
    ) -> Result<T, SourceSemanticError> {
        required_child(value, syntax, expected)
    }

    fn expression(
        &mut self,
        expression: &ExpressionSyntax,
    ) -> Result<(PendingValue, SyntaxNode), SourceSemanticError> {
        self.expression_with_expected(expression, None)
    }

    fn expression_with_expected(
        &mut self,
        expression: &ExpressionSyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<(PendingValue, SyntaxNode), SourceSemanticError> {
        let body = self.required(expression.body(), expression.syntax(), "an expression body")?;
        let arms = expression.match_arms();
        let mut value = self
            .expression_body_with_expected(&body, if arms.is_empty() { expected } else { None })?;
        if !arms.is_empty() {
            if self.control_depth >= crate::MAX_CONTROL_DEPTH {
                return Err(SourceSemanticError {
                    code: "source-semantics/control-depth-limit",
                    message: "executable control exceeds the nesting limit".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(expression.syntax()),
                });
            }
            let set_result = expected
                .map(ExpectedSchema::schema)
                .filter(|schema| matches!(schema.body, SchemaBody::Set { .. }));
            value = self.match_expression(value, &arms, expression.syntax(), set_result)?;
        }
        Ok((value, expression.syntax().clone()))
    }

    fn expression_body_with_expected(
        &mut self,
        body: &ExpressionBodySyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        match body {
            ExpressionBodySyntax::Application(value) => self.application(value),
            ExpressionBodySyntax::FsmPipe(pipe) => self.fsm_pipe(pipe),
            ExpressionBodySyntax::SetComprehension(value) => self.set_comprehension(value),
            ExpressionBodySyntax::MatrixComprehension(value) => {
                self.matrix_comprehension(value, expected)
            }
            ExpressionBodySyntax::Range(range) => self.range(range, false),
            ExpressionBodySyntax::Formula(formula) => self.formula_with_expected(formula, expected),
        }
    }

    fn formula(&mut self, formula: &FormulaSyntax) -> Result<PendingValue, SourceSemanticError> {
        self.formula_with_expected(formula, None)
    }

    fn formula_with_expected(
        &mut self,
        formula: &FormulaSyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        match formula {
            FormulaSyntax::Logic(value) => self.chain(
                value.syntax(),
                value.operands(),
                value.operators(),
                expected,
            ),
            FormulaSyntax::Comparison(value) => self.chain(
                value.syntax(),
                value.operands(),
                value.operators(),
                expected,
            ),
            FormulaSyntax::Additive(value) => self.chain(
                value.syntax(),
                value.operands(),
                value.operators(),
                expected,
            ),
            FormulaSyntax::Multiplicative(value) => self.chain(
                value.syntax(),
                value.operands(),
                value.operators(),
                expected,
            ),
            FormulaSyntax::Power(value) => self.chain(
                value.syntax(),
                value.operands(),
                value.operators(),
                expected,
            ),
            FormulaSyntax::Table(value) => self.chain(
                value.syntax(),
                value.operands(),
                value.operators(),
                expected,
            ),
            FormulaSyntax::Set(value) => self.chain(
                value.syntax(),
                value.operands(),
                value.operators(),
                expected,
            ),
            FormulaSyntax::Factor(value) => self.factor_with_expected(value, expected),
        }
    }

    fn chain<O: AstNode>(
        &mut self,
        syntax: &SyntaxNode,
        operands: Vec<FormulaSyntax>,
        operators: Vec<O>,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        if operands.len() != operators.len().saturating_add(1) {
            return Err(SourceSemanticError {
                code: "source-semantics/invalid-operator-chain",
                message: format!(
                    "operator chain has {} operands and {} operators",
                    operands.len(),
                    operators.len()
                ),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let mut operands = operands.into_iter();
        let first = self.required(operands.next(), syntax, "a left operand")?;
        if operators.is_empty() {
            return self.formula_with_expected(&first, expected);
        }
        // Chains are left associative. In (a / b) * c, the division
        // is an operand even when its parentheses were omitted.
        let expected = expected.filter(|_| operators.len() == 1);
        let mut accumulated = None;
        for (operator, rhs) in operators.into_iter().zip(operands) {
            use CanonicalOperator::*;
            let operator = self.operator(&operator)?;
            let numeric = matches!(
                operator,
                Add | Subtract
                    | Multiply
                    | Divide
                    | Power
                    | Modulus
                    | And
                    | Or
                    | Xor
                    | EqualTo
                    | NotEqual
                    | GreaterThan
                    | GreaterThanEqual
                    | LessThan
                    | LessThanEqual
            );
            let left_literal = accumulated.is_none().then(|| first.syntax());
            if numeric {
                let left = match accumulated {
                    Some(edge) => numeric_boundaries::Operand::derived(edge),
                    None => self.operand(&first)?,
                };
                let right = self.operand(&rhs)?;
                accumulated =
                    Some(self.infix_operands(operator, [left, right], expected, syntax)?);
                continue;
            }
            let value = match accumulated {
                Some(edge) => edge,
                None => self.formula(&first)?,
            };
            let right = self.formula(&rhs)?;
            accumulated = Some(
                if let Some(test) = self
                    .constant_integer_interval(right)
                    .and_then(|i| IntervalMembership::select(operator, i))
                {
                    self.emit_integer_interval_membership(value, left_literal, test, syntax)?
                } else {
                    self.emit_operator(operator, value, right, syntax)?
                },
            );
        }
        Ok(accumulated.expect("nonempty operator chain"))
    }

    fn operator<O: AstNode>(&self, operator: &O) -> Result<CanonicalOperator, SourceSemanticError> {
        OperatorSyntax::cast(operator.syntax().clone())
            .and_then(|operator| operator.semantic())
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/unknown-operator",
                message: "canonical operator has no semantic identity".to_owned(),
                anchor: SourceSemanticAnchor::for_node(operator.syntax()),
            })
    }

    /// A checked edge is part of the artifact. No executor override is
    /// needed to enforce the finite domain after loading the bytecode.
    fn require_finite(
        &mut self,
        edge: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema = self.schema_draft_of(edge)?;
        let element = match &schema.body {
            SchemaBody::Matrix { element, .. } => element.as_ref(),
            body => body,
        };
        if !matches!(
            element,
            SchemaBody::FloatingPoint(_) | SchemaBody::Complex(_)
        ) {
            return Ok(edge);
        }
        Ok(self.emit_with_schema_draft(
            "core/require-finite",
            vec![edge],
            schema,
            syntax,
            "checked-result",
            None,
        ))
    }

    fn emit_operator(
        &mut self,
        operator: CanonicalOperator,
        lhs: PendingValue,
        rhs: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.infix_operands(
            operator,
            [lhs, rhs].map(numeric_boundaries::Operand::derived),
            None,
            syntax,
        )
    }

    fn emit_string_concatenation(
        &mut self,
        left: PendingValue,
        right: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.verify_resolved_operator(STRING_CONCAT, syntax)?;
        for edge in [left, right] {
            if self.schema_of(edge)? != Some(BuiltinSchema::String) {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "inconsistent checked string concatenation".into(),
                ));
            }
        }
        self.emit_checked_operation(
            STRING_CONCAT,
            vec![left, right],
            builtin_schema_draft(BuiltinSchema::String),
            syntax,
            "operator",
            None,
        )
    }

    fn emit_catalog_operator(
        &mut self,
        operator: CanonicalOperator,
        mut lhs: PendingValue,
        mut rhs: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (mut name, _) = operator_name(operator);
        let map_membership = matches!(
            operator,
            CanonicalOperator::ElementOf | CanonicalOperator::NotElementOf
        ) && matches!(self.schema_draft_of(rhs)?.body, SchemaBody::Map { .. });
        if map_membership {
            name = "map/contains-key";
            core::mem::swap(&mut lhs, &mut rhs);
        }
        if operator == CanonicalOperator::Add
            && (self.schema_of(lhs)? == Some(BuiltinSchema::String)
                || self.schema_of(rhs)? == Some(BuiltinSchema::String))
        {
            // Only a free operand can take its peer's string schema. Once
            // both ports are known, concatenation has a single exact scheme.
            let string = builtin_schema_draft(BuiltinSchema::String);
            lhs = self.conform_dynamic_to_schema(lhs, &string, syntax)?;
            rhs = self.conform_dynamic_to_schema(rhs, &string, syntax)?;
            if self.schema_of(lhs)? == Some(BuiltinSchema::String)
                && self.schema_of(rhs)? == Some(BuiltinSchema::String)
            {
                return self.emit_string_concatenation(lhs, rhs, syntax);
            }
            // Preserve normal call diagnostics for incompatible operands.
            name = STRING_CONCAT;
        }
        if let Some(word_operator) = logic_operator(operator, true) {
            if self.schema_of(lhs)? == Some(BuiltinSchema::U64)
                && self.schema_of(rhs)? == Some(BuiltinSchema::U64)
            {
                name = word_operator;
            } else {
                lhs = self.conform_dynamic_operand(lhs, BuiltinSchema::Bool, syntax)?;
                rhs = self.conform_dynamic_operand(rhs, BuiltinSchema::Bool, syntax)?;
            }
        }

        let resolved = self
            .resolve_maintained_call(name, vec![lhs, rhs], syntax)
            .map_err(|mut error| {
                if error.code != "source-semantics/incompatible-call-kind" {
                    return error;
                }
                error.code = match operator {
                    CanonicalOperator::Or | CanonicalOperator::And | CanonicalOperator::Xor => {
                        "source-semantics/non-boolean-operator-kind"
                    }
                    CanonicalOperator::NotEqual
                    | CanonicalOperator::EqualTo
                    | CanonicalOperator::StrictNotEqual
                    | CanonicalOperator::StrictEqual
                    | CanonicalOperator::GreaterThan
                    | CanonicalOperator::LessThan
                    | CanonicalOperator::GreaterThanEqual
                    | CanonicalOperator::LessThanEqual => {
                        "source-semantics/incompatible-comparison-kinds"
                    }
                    CanonicalOperator::Modulus => "source-semantics/invalid-modulus-kind",
                    CanonicalOperator::Add
                    | CanonicalOperator::Subtract
                    | CanonicalOperator::Multiply
                    | CanonicalOperator::Divide
                    | CanonicalOperator::Power => "source-semantics/non-numeric-arithmetic-kind",
                    _ => error.code,
                };
                error
            })?;
        let Some((inputs, output)) = resolved else {
            return Err(SourceSemanticError {
                code: "source-semantics/unsupported-operator-type-authority",
                message: format!("operator {name} has no maintained type declaration"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        };
        let result = self.emit_checked_operation(name, inputs, output, syntax, "operator", None)?;
        if map_membership && operator == CanonicalOperator::NotElementOf {
            let Some((inputs, output)) =
                self.resolve_maintained_call("logic/not", vec![result], syntax)?
            else {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "map non-membership requires logic/not".to_owned(),
                ));
            };
            return Ok(self.emit_with_schema_draft(
                "logic/not",
                inputs,
                output,
                syntax,
                "operator",
                None,
            ));
        }
        Ok(result)
    }

    fn constant_integer_interval(&self, value: PendingValue) -> Option<IntegerInterval> {
        let PendingValue::Constant(index) = value else {
            return None;
        };
        match &self.constants[index].data {
            ValueDataDraft::Type(ReifiedTypeDraft::Kind {
                kind: KindExpr::IntegerInterval(interval),
                ..
            }) => Some(*interval),
            _ => None,
        }
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    fn checked_interval_membership(
        &mut self,
        inputs: &[PendingValue],
        input: &crate::draft16::Kind,
        test: IntervalMembership,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        use mech_core::type_system::quantity::Bounds;
        let invalid = || {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "inconsistent interval operand".to_owned(),
            )
        };
        let [value, domain] = inputs else {
            return Err(invalid());
        };
        // Retain the public endpoint even when arithmetic normalized an
        // exclusive end to its inclusive predecessor during checking.
        let interval = self
            .constant_integer_interval(*domain)
            .ok_or_else(invalid)?;
        if interval.base_body() != test.interval.base_body()
            || Bounds::from_interval(interval) != Bounds::from_interval(test.interval)
        {
            return Err(invalid());
        }
        if !matches!(input, crate::draft16::Kind::Numeric(n) if n.unit.is_scalar()) {
            return Ok(self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(test.negated)));
        }
        self.emit_integer_interval_membership(
            *value,
            None,
            IntervalMembership { interval, ..test },
            syntax,
        )
    }

    fn emit_integer_interval_membership(
        &mut self,
        value: PendingValue,
        literal: Option<&SyntaxNode>,
        test: IntervalMembership,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        use CanonicalOperator::*;

        let IntervalMembership { interval, negated } = test;
        let base_schema = builtin_schema_for_body(&interval.base_body())
            .expect("integer interval has a builtin base");
        let member = if let Some(literal) = literal.and_then(bare_decimal) {
            Some(
                scalar_data(base_schema, &literal)
                    .is_some_and(|data| integer_interval_contains_draft(interval, &data))
                    != negated,
            )
        } else {
            let data = match value {
                PendingValue::Constant(index) => Some(&self.constants[index].data),
                _ => None,
            };
            test.known(&self.schema_draft_of(value)?.body, data)
        };
        if let Some(member) = member {
            return Ok(self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(member)));
        }

        let (lower, upper, inclusive) = match interval {
            IntegerInterval::Unsigned {
                lower,
                upper,
                upper_inclusive,
                ..
            } => (
                (lower != 0).then(|| lower.to_string()),
                upper.to_string(),
                upper_inclusive,
            ),
            IntegerInterval::Signed {
                lower,
                upper,
                upper_inclusive,
                ..
            } => (Some(lower.to_string()), upper.to_string(), upper_inclusive),
        };
        let endpoint =
            |text: &str| scalar_data(base_schema, text).expect("validated integer endpoint");
        let upper = self.constant(base_schema, endpoint(&upper));
        let upper_comparison = match (inclusive, negated) {
            (true, false) => LessThanEqual,
            (true, true) => GreaterThan,
            (false, false) => LessThan,
            (false, true) => GreaterThanEqual,
        };
        // A live predicate reached this point only with an exact base
        // integer. Its primitive comparisons and Boolean join are fixed.
        let predicate = |builder: &mut Self, op, a, b| {
            let name = operator_name(op).0;
            builder.verify_resolved_operator(name, syntax)?;
            builder.emit_checked_operation(
                name,
                vec![a, b],
                builtin_schema_draft(BuiltinSchema::Bool),
                syntax,
                "operator",
                None,
            )
        };
        let upper = predicate(self, upper_comparison, value, upper)?;
        let Some(lower) = lower else {
            return Ok(upper);
        };
        let lower = self.constant(base_schema, endpoint(&lower));
        let lower_comparison = if negated { LessThan } else { GreaterThanEqual };
        let lower = predicate(self, lower_comparison, value, lower)?;
        predicate(self, if negated { Or } else { And }, lower, upper)
    }

    fn conform_dynamic_to_schema(
        &mut self,
        value: PendingValue,
        target: &SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if !self.is_genuinely_dynamic(value)? {
            return Ok(value);
        }
        if matches!(target.body, SchemaBody::Dynamic) {
            return Err(SourceSemanticError {
                code: "source-semantics/unresolved-operator-kind",
                message: "operator operands require at least one concrete kind".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        // An undeclared source name is an inference site. Dynamic is a real boxed
        // runtime kind, and Type System v1 never permits casting out of it.
        if let PendingValue::Input(index) = value {
            let input = &mut self.inputs[index as usize];
            if !self.input_declarations.contains_key(&input.name) {
                input.schema = target.clone().into();
                return Ok(value);
            }
        }
        if let PendingValue::Node(index) = value {
            let node = &mut self.nodes[index as usize];
            if node.inferable_projection {
                node.schema = target.clone().into();
                node.inferable_projection = false;
                return Ok(value);
            }
        }
        Err(SourceSemanticError {
            code: "source-semantics/unsupported-dynamic-conversion",
            message: "a Dynamic payload cannot satisfy a concrete operand kind; annotate the source input with its concrete kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })
    }

    fn require_boolean_operand(
        &mut self,
        operand: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        match self.schema_of(operand)? {
            Some(BuiltinSchema::Bool) => Ok(operand),
            Some(BuiltinSchema::Dynamic) => self.conform_dynamic_to_schema(
                operand,
                &SchemaDraft {
                    body: SchemaBody::Bool,
                    dimension_parameters: Box::new([]),
                },
                syntax,
            ),
            _ => Err(SourceSemanticError {
                code: "source-semantics/non-boolean-operator-kind",
                message: "logical binary operators require boolean operands".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            }),
        }
    }

    fn is_genuinely_dynamic(&self, value: PendingValue) -> Result<bool, SourceSemanticError> {
        Ok(matches!(
            self.schema_draft(value)?.body,
            SchemaBody::Dynamic
        ))
    }

    fn conform_dynamic_operand(
        &mut self,
        value: PendingValue,
        target: BuiltinSchema,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if self.is_genuinely_dynamic(value)? {
            self.conform_value(
                value,
                target,
                syntax,
                "source-semantics/incompatible-operator-kind",
                "operator operands require compatible concrete kinds",
            )
        } else {
            Ok(value)
        }
    }

    pub(super) fn emit_negation(
        &mut self,
        operand: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema = self.schema_draft_of(operand)?;
        let scalar = builtin_schema_for_body(&schema.body);
        let matrix_element = match &schema.body {
            SchemaBody::Matrix { element, .. } => builtin_schema_for_body(element),
            _ => None,
        };
        let negatable = scalar.or(matrix_element).is_some_and(|schema| {
            builtin_kind(schema).is_some_and(|kind| {
                resolved_builtin_type(kind, syntax)
                    .is_ok_and(|resolved| resolved.satisfies(BuiltinKindPredicate::Negatable))
            })
        });
        if !negatable {
            return Err(SourceSemanticError {
                code: if matches!(schema.body, SchemaBody::Dynamic) {
                    "source-semantics/unresolved-negation-kind"
                } else {
                    "source-semantics/non-negatable-kind"
                },
                message: "unary negation requires a concrete negatable kind".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let output = scalar
            .map(|kind| builtin_schema_draft(kind).into())
            .unwrap_or(schema);
        self.emit_checked_operation("math/neg", vec![operand], output, syntax, "unary", None)
    }

    fn factor(&mut self, factor: &FactorSyntax) -> Result<PendingValue, SourceSemanticError> {
        self.factor_with_expected(factor, None)
    }

    fn factor_with_expected(
        &mut self,
        factor: &FactorSyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        // A postfix operation's result kind does not constrain its receiver.
        let mut suffixes = factor.member_suffixes().peekable();
        let annotation = factor.annotation();
        let expected = if annotation.is_none()
            && factor.transpose().is_none()
            && suffixes.peek().is_none()
        {
            expected
        } else {
            None
        };
        let value = self.required(factor.value(), factor.syntax(), "a factor value")?;
        let mut result = self.factor_value_with_expected(value, expected)?;
        if let Some(annotation) = annotation {
            let target = self.annotation_schema_draft(&annotation)?;
            result = self.conform_schema_with_annotation(
                result, &target, annotation.syntax(),
                "source-semantics/incompatible-expression-kind",
                "expression does not satisfy the cast kind",
                ConversionSite::Cast,
            )?;
        }
        if factor.transpose().is_some() {
            result = self.transpose_value(result, factor.syntax())?;
        }
        for suffix in suffixes {
            match suffix {
                MemberSuffixSyntax::Member(member) => {
                    result = self.receiver_member(result, &member)?;
                }
                MemberSuffixSyntax::Selectors(selectors) => {
                    for item in selectors.items() {
                        result = self.select(result, &item)?;
                    }
                }
            }
        }
        Ok(result)
    }

    fn transpose_value(
        &mut self,
        value: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if self.is_genuinely_dynamic(value)? {
            return Ok(self.emit(
                TRANSPOSE_OPERATOR,
                vec![value],
                BuiltinSchema::Dynamic,
                syntax,
                "postfix",
                None,
            ));
        }
        let Some((inputs, schema)) =
            self.resolve_maintained_call(TRANSPOSE_OPERATOR, vec![value], syntax)?
        else {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "matrix transpose has no maintained type declaration".to_owned(),
            ));
        };
        Ok(
            self.emit_with_schema_draft(
                TRANSPOSE_OPERATOR,
                inputs,
                schema,
                syntax,
                "postfix",
                None,
            ),
        )
    }

    fn factor_value_with_expected(
        &mut self,
        value: FactorValueSyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        Ok(match value {
            FactorValueSyntax::Parenthetical(value) => {
                if let Some(expression) = value.complete_expression() {
                    self.expression_with_expected(&expression, expected)?.0
                } else {
                    let expression = self.required(
                        value.expression(),
                        value.syntax(),
                        "a parenthesized expression",
                    )?;
                    self.expression_body_with_expected(&expression, expected)?
                }
            }
            FactorValueSyntax::Negate(value) => {
                if let Some(literal) = self.negated_number_literal(&value, expected)? {
                    literal
                } else {
                    let operand =
                        self.required(value.operand(), value.syntax(), "a unary operand")?;
                    let operand = self.factor(&operand)?;
                    self.negate_operand(operand, value.syntax())?
                }
            }
            FactorValueSyntax::Not(value) => {
                let operand = self.required(value.operand(), value.syntax(), "a unary operand")?;
                let mut operand = self.factor(&operand)?;
                if self.is_genuinely_dynamic(operand)? {
                    operand =
                        self.conform_dynamic_operand(operand, BuiltinSchema::Bool, value.syntax())?;
                }
                let Some((inputs, output)) = self
                    .resolve_maintained_call("logic/not", vec![operand], value.syntax())
                    .map_err(|mut error| {
                        if error.code == "source-semantics/incompatible-call-kind" {
                            error.code = "source-semantics/non-boolean-negation-kind";
                        }
                        error
                    })?
                else {
                    return Err(internal(
                        SourceSemanticAnchor::for_node(value.syntax()),
                        "logical negation has no maintained type declaration".to_owned(),
                    ));
                };
                self.emit_with_schema_draft(
                    "logic/not",
                    inputs,
                    output,
                    value.syntax(),
                    "unary",
                    None,
                )
            }
            FactorValueSyntax::Structure(value) => self.structure(&value, expected)?,
            FactorValueSyntax::Literal(value) => self.literal(&value, expected)?,
            FactorValueSyntax::Call(value) => {
                let function =
                    self.required(value.function(), value.syntax(), "a function name")?;
                let function_name = node_text(function.syntax())?;
                // Resolve the callable before lowering arguments. A rejected name
                // must not allocate nested calls or constants in this builder.
                let document_callable = self.has_document_callable(&function_name);
                if !document_callable && self.resolved_source_modules.iter().any(|module| {
                    function_name
                        .strip_prefix(module)
                        .is_some_and(|suffix| suffix.starts_with('/'))
                }) {
                    return Err(SourceSemanticError {
                        code: "source-semantics/source-module-value-not-callable",
                        message: format!(
                            "{function_name} belongs to a resolved source module, not a catalog function"
                        ),
                        anchor: SourceSemanticAnchor::for_node(function.syntax()),
                    });
                }
                let arguments = self.required(
                    value.arguments(),
                    value.syntax(),
                    "a function argument list",
                )?;
                let declaration = if document_callable
                    || self.is_sequence_fold(&function_name)
                    || self.is_sequence_enumerate(&function_name)
                    || function_name == "map/replace"
                {
                    None
                } else {
                    match self.named_call_declaration(&function_name, function.syntax()) {
                        Ok((name, decl)) => Some(DeclaredSourceCall::Export(name, decl)),
                        #[cfg(feature = "semantic-compiler")]
                        Err(error)
                            if self
                                .function_environment
                                .as_ref()
                                .and_then(|env| env.resolve_name(&function_name))
                                .is_none() =>
                        {
                            let (_, op) =
                                crate::numeric_storage::Component::resolve(&function_name)
                                    .ok_or(error)?;
                            Some(DeclaredSourceCall::Component(op))
                        }
                        Err(error) => return Err(error),
                    }
                };
                self.invoke_source_call(
                    &function_name, declaration, None, Some(&arguments), value.syntax(), expected,
                )?
            }
            FactorValueSyntax::MatrixComprehension(value) => {
                self.matrix_comprehension(&value, expected)?
            }
            FactorValueSyntax::SetComprehension(value) => self.set_comprehension(&value)?,
            FactorValueSyntax::Slice(value) => self.slice(&value)?,
            FactorValueSyntax::Variable(value) => self.variable(&value)?,
        })
    }

    fn invoke_source_call(
        &mut self,
        function_name: &str,
        selected: Option<DeclaredSourceCall>,
        receiver: Option<PendingValue>,
        arguments: Option<&ArgumentListSyntax>,
        syntax: &SyntaxNode,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (names, values) = call_arguments(arguments, receiver.is_some())?;
        let actuals = receiver
            .into_iter()
            .map(CallArgument::Value)
            .chain(values.iter().map(CallArgument::Expression));
        let Some(selected) = selected else {
            if !self.has_document_callable(function_name) {
                if self.is_sequence_fold(function_name) {
                    return self.sequence_fold_call(receiver, &values, &names, syntax);
                }
                if self.is_sequence_enumerate(function_name) {
                    return self.sequence_enumerate_call(receiver, &values, &names, syntax);
                }
                if function_name == "map/replace" {
                    return self.map_replace_call(receiver, &values, &names, syntax);
                }
            }
            let call = self.resolve_document_call(function_name, &names, syntax)?;
            return self.emit_document_call(&call, actuals, syntax);
        };
        match selected {
            DeclaredSourceCall::Export(name, declaration) => {
                let call = CatalogCall::resolve(name, declaration, &names, syntax)?;
                self.emit_catalog_call(&call, actuals, syntax, expected, Some(&names))
            }
            #[cfg(feature = "semantic-compiler")]
            DeclaredSourceCall::Component(op) => {
                if names.iter().any(|name| !name.is_empty()) {
                    return Err(SourceSemanticError {
                        code: "source-semantics/component",
                        message: format!("{function_name} expects one positional argument"),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
                let inputs = actuals
                    .map(|arg| self.call_value(arg, None))
                    .collect::<Result<Vec<_>, _>>()?;
                self.emit_component(op, inputs, None, syntax)
            }
        }
    }

    fn call_value(
        &mut self,
        argument: CallArgument<'_>,
        context: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        match argument {
            CallArgument::Expression(expr) => self
                .expression_with_expected(expr, context.map(ExpectedSchema::CallArgument))
                .map(|value| value.0),
            CallArgument::Value(value) => Ok(value),
        }
    }

    fn emit_catalog_call<'a>(
        &mut self,
        call: &CatalogCall,
        arguments: impl IntoIterator<Item = CallArgument<'a>>,
        syntax: &SyntaxNode,
        expected: Option<ExpectedSchema<'_>>,
        direct: Option<&[String]>,
    ) -> Result<PendingValue, SourceSemanticError> {
        #[cfg(all(feature = "resident-artifact", feature = "pure_text"))]
        let argument_nodes = self.nodes.len();
        let inputs = call.order.evaluate(arguments, |ordinal, arg| {
            self.call_value(arg, call.contexts[ordinal].as_ref())
        })?;
        // Nullary constructors have no inputs from which to infer their result.
        let expected_output = if inputs.is_empty() {
            expected.map(|context| context.schema().clone())
        } else {
            None
        };
        let (inputs, output) = self.resolve_declared_call_context(
            &call.name,
            inputs,
            syntax,
            &call.declaration,
            None,
            expected_output,
        )?;
        #[cfg(all(feature = "resident-artifact", feature = "pure_text"))]
        let inputs = if call.name == "text/join" && output.body == SchemaBody::String {
            self.fuse_private_text_lines(argument_nodes, inputs)
        } else {
            inputs
        };
        let site = if direct.is_some() {
            "call"
        } else {
            "application"
        };
        let detail = direct.map(|names| format!("{}({})", call.name, names.join(",")));
        self.emit_checked_operation(&call.name, inputs, output, syntax, site, detail)
    }

    // Both declarations have been resolved by the ordinary call path. Only
    // remove a private producer just emitted for this argument list. A named
    // matrix or a matrix used by another argument retains its original value.
    #[cfg(all(feature = "resident-artifact", feature = "pure_text"))]
    fn fuse_private_text_lines(
        &mut self,
        argument_nodes: usize,
        mut inputs: Vec<PendingValue>,
    ) -> Vec<PendingValue> {
        use crate::resident::native_collection_semantics::{NativeCollectionPrimitive as P, primitive};

        let [PendingValue::Node(lines_node), separator] = inputs.as_slice() else {
            return inputs;
        };
        let index = *lines_node as usize;
        if index < argument_nodes
            || self.nodes.len() != index + 1
            || *separator == PendingValue::Node(*lines_node)
        {
            return inputs;
        }
        let lines = &self.nodes[index];
        let PendingNodeBody::Operation {
            operation,
            contract: Some(contract),
            requirement: None,
            ..
        } = &lines.body
        else {
            return inputs;
        };
        let [source] = lines.inputs.as_slice() else {
            return inputs;
        };
        let SchemaBody::Matrix { element, dimensions } = &lines.schema.body else {
            return inputs;
        };
        let ([DimensionExpr::Constant(1), DimensionExpr::Parameter(columns)], [axis]) =
            (dimensions.as_ref(), lines.schema.dimension_parameters.as_ref())
        else {
            return inputs;
        };
        if lines.state.is_some()
            || element.as_ref() != &SchemaBody::String
            || axis.id != *columns
            || axis.lifetime != mech_core::DimensionLifetime::Turn
            || axis.lower_bound != DimensionExpr::Constant(0)
            || axis.upper_bound.is_some()
        {
            return inputs;
        }
        let Some(catalog) = self.function_catalog.as_ref() else {
            return inputs;
        };
        if operation.module_path.as_ref() != ["text"]
            || operation.operation_name != "lines"
            || contract.interaction != mech_core::ExternalInteraction::Pure
            || self.schema_draft(*source).ok().is_none_or(|schema| schema.body != SchemaBody::String)
            || catalog.resident_factory(&operation.module_path, "lines").and_then(primitive) != Some(P::TextLines)
            || catalog.resident_factory(&operation.module_path, "join").and_then(primitive) != Some(P::TextJoin)
        {
            return inputs;
        }
        inputs[0] = *source;
        self.nodes.pop();
        inputs
    }

    fn resolve_maintained_call(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<Option<(Vec<PendingValue>, SchemaDraft)>, SourceSemanticError> {
        let Ok(declaration) = self.source_type_declaration(name) else {
            return Ok(None);
        };
        self.resolve_declared_call(name, inputs, syntax, declaration)
            .map(Some)
    }

    fn resolve_declared_call(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
        declaration: mech_core::FunctionTypeDeclaration,
    ) -> Result<(Vec<PendingValue>, SchemaDraft), SourceSemanticError> {
        self.resolve_declared_call_with_destination(name, inputs, syntax, declaration, None)
    }

    // Addressed arithmetic resolves the selected destination's type without
    // emitting a gather or converting a value that the RMW kernel reads itself.
    fn resolve_declared_call_with_destination(
        &mut self,
        name: &str,
        inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
        declaration: mech_core::FunctionTypeDeclaration,
        destination: Option<SchemaDraft>,
    ) -> Result<(Vec<PendingValue>, SchemaDraft), SourceSemanticError> {
        self.resolve_declared_call_context(name, inputs, syntax, &declaration, destination, None)
    }

    fn resolve_declared_call_context(
        &mut self,
        name: &str,
        mut inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
        declaration: &mech_core::FunctionTypeDeclaration,
        destination: Option<SchemaDraft>,
        expected_output: Option<SchemaDraft>,
    ) -> Result<(Vec<PendingValue>, SchemaDraft), SourceSemanticError> {
        // Both operator and call syntax enter this inference boundary. These
        // peer operations infer an undeclared input from the other operand;
        // the maintained schemes still validate exact kinds and conversions.
        let peer_inputs = infers_peer_input(name);
        // A row literal and a runtime-width row can be keys of the same set.
        // Reify the fixed width in the peer's schema before overload lookup.
        if peer_inputs
            && name.starts_with("set/")
            && inputs.len() == 2
            && let Some((fixed, open)) =
                row_set_peer([self.schema_draft(inputs[0])?, self.schema_draft(inputs[1])?])
        {
            let expected = self.schema_draft(inputs[open])?.clone();
            inputs[fixed] = self.conform_schema_draft(
                inputs[fixed],
                &expected,
                syntax,
                "source-semantics/incompatible-call-kind",
                "set keys do not share a row kind",
            )?;
        }
        if peer_inputs && inputs.len() == 2 {
            match (
                self.is_genuinely_dynamic(inputs[0])?,
                self.is_genuinely_dynamic(inputs[1])?,
            ) {
                (true, false) => {
                    inputs[0] = self.conform_dynamic_to_schema(
                        inputs[0],
                        self.schema_draft_of(inputs[1])?.as_ref(),
                        syntax,
                    )?;
                }
                (false, true) => {
                    let expected = match &destination {
                        Some(selected) => selected.clone(),
                        None => self.schema_draft_of(inputs[0])?.into(),
                    };
                    inputs[1] = self.conform_dynamic_to_schema(inputs[1], &expected, syntax)?;
                }
                _ => {}
            }
        }
        #[cfg(feature = "semantic-compiler")]
        let refinements = if destination.is_none() {
            self.arithmetic_inputs(name, &mut inputs, syntax)?
        } else {
            None
        };
        let input_types = inputs
            .iter()
            .enumerate()
            .map(|(index, input)| {
                let schema = match (index, destination.as_ref()) {
                    (0, Some(schema)) => schema,
                    _ => self.schema_draft(*input)?,
                };
                if matches!(schema.body, SchemaBody::Dynamic) {
                    return Err(SourceSemanticError {
                        code: "source-semantics/unresolved-call-kind",
                        message: format!(
                            "maintained function {name} requires concrete argument kinds"
                        ),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
                ResolvedType::from_schema_body(&schema.body, &schema.dimension_parameters).map_err(
                    |error| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            format!("invalid maintained call argument schema: {error}"),
                        )
                    },
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let expected_outputs = expected_output
            .as_ref()
            .map(|schema| {
                ResolvedType::from_schema_body(&schema.body, &schema.dimension_parameters)
                    .map(|output| vec![output])
                    .map_err(|error| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            format!("invalid maintained call result schema: {error}"),
                        )
                    })
            })
            .transpose()?;
        let (resolved, rule) = crate::function::resolve_value_call(
            name,
            declaration,
            &input_types,
            expected_outputs.as_deref(),
        )
        .map_err(|error| SourceSemanticError {
            code: error.code(),
            message: error.message(name),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })?;
        for (index, ((input, actual), conversion)) in inputs
            .iter_mut()
            .zip(&input_types)
            .zip(resolved.conversions.iter())
            .enumerate()
        {
            if (index == 0 && destination.is_some()) || actual == &conversion.target {
                continue;
            }
            *input =
                self.apply_resolved_conversion(*input, conversion, None, syntax)?;
        }
        let output =
            self.checked_call_schema(name, &inputs, &resolved, &rule, destination, syntax)?;
        #[cfg(feature = "semantic-compiler")]
        let output = if let Some(bounds) = refinements {
            bounds.result(output, syntax)?
        } else {
            output
        };
        Ok((inputs, output))
    }

    /// A unary projection and a linked call both arrive with the overload
    /// and argument conversions already selected. The emitting catalog must
    /// still supply that exact declaration and contract for the stored shape.
    fn emit_resolved_catalog_call(
        &mut self,
        name: &str,
        mut inputs: Vec<PendingValue>,
        declaration: &mech_core::FunctionTypeDeclaration,
        resolved: &mech_core::ResolvedOverload,
        rule: &ResolvedOutputSchemaRule,
        contract: &OperationContractDeclaration,
        syntax: &SyntaxNode,
        detail: Option<String>,
    ) -> Result<PendingValue, SourceSemanticError> {
        // A call consumes the version visible at its source site. Use
        // the document read for retained arguments before conversion or
        // dispatch, just as for an ordinary binding. Candidate values
        // and arguments already read by the caller pass through unchanged.
        for input in &mut inputs {
            *input = self.read_document_binding(PendingBinding::Value(*input), syntax)?;
        }
        #[cfg(feature = "semantic-compiler")]
        let refinements = self.arithmetic_inputs(name, &mut inputs, syntax)?;
        let catalog = self.function_catalog.as_deref();
        let output = self.checked_call_schema(name, &inputs, resolved, rule, None, syntax)?;
        #[cfg(feature = "semantic-compiler")]
        let output = if let Some(bounds) = refinements {
            bounds.result(output, syntax)?
        } else {
            output
        };
        if exported_type(catalog, name).as_ref() != Some(declaration)
            || exported_contract(
                catalog,
                name,
                inputs.len(),
                matches!(output.body, SchemaBody::Matrix { .. }),
            )
            .as_ref()
                != Some(contract)
        {
            return Err(SourceSemanticError {
                code: "source-semantics/unsupported-checked-call",
                message: format!("incompatible catalog declaration or contract for {name}"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        self.emit_checked_operation(name, inputs, output, syntax, "call", detail)
    }

    fn checked_call_schema(
        &self,
        name: &str,
        inputs: &[PendingValue],
        resolved: &mech_core::ResolvedOverload,
        rule: &ResolvedOutputSchemaRule,
        destination: Option<SchemaDraft>,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft, SourceSemanticError> {
        let [output] = resolved.outputs.as_ref() else {
            return Err(SourceSemanticError {
                code: "source-semantics/unsupported-call-output-layout",
                message: format!("maintained function {name} must have one value output"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        };
        let mut input_schemas = inputs
            .iter()
            .map(|input| self.schema_draft_of(*input))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(destination) = destination {
            input_schemas[0] = destination.into();
        }
        materialize_source_output_draft(
            output,
            rule,
            &input_schemas,
            SourceSemanticAnchor::for_node(syntax),
        )
    }

    fn range(
        &mut self,
        range: &RangeExpressionSyntax,
        infer_unsigned_literals: bool,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (values, terminal) = self.range_bounds(range, infer_unsigned_literals)?;
        self.ordinary_range(range, values, terminal)
    }

    fn range_bounds(
        &mut self,
        range: &RangeExpressionSyntax,
        infer_unsigned_literals: bool,
    ) -> Result<(Vec<PendingValue>, CanonicalOperator), SourceSemanticError> {
        let bounds = range.bounds();
        let operators = range.operators();
        if !matches!(bounds.len(), 2 | 3) || operators.len() + 1 != bounds.len() {
            return Err(SourceSemanticError {
                code: "source-semantics/invalid-range",
                message: "range requires two or three bounds with matching operators".to_owned(),
                anchor: SourceSemanticAnchor::for_node(range.syntax()),
            });
        }
        let mut values = bounds
            .iter()
            .map(|bound| {
                if infer_unsigned_literals
                    && let Some(integer) = bare_unsigned_decimal(bound.syntax())
                {
                    Ok(self.constant(BuiltinSchema::U64, ValueDataDraft::U64(integer)))
                } else {
                    self.formula(bound)
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        let kinds = values
            .iter()
            .map(|value| self.schema_of(*value))
            .collect::<Result<Vec<_>, _>>()?;
        if !infer_unsigned_literals && kinds.contains(&Some(BuiltinSchema::U64)) {
            for ((value, bound), kind) in values.iter_mut().zip(bounds).zip(kinds) {
                if kind == Some(BuiltinSchema::F64)
                    && let Some(integer) = bare_unsigned_decimal(bound.syntax())
                {
                    *value = self.constant(BuiltinSchema::U64, ValueDataDraft::U64(integer));
                }
            }
        }
        let terminal = self.operator(operators.last().expect("validated range operator"))?;
        Ok((values, terminal))
    }

    fn ordinary_range(
        &mut self,
        range: &RangeExpressionSyntax,
        values: Vec<PendingValue>,
        terminal: CanonicalOperator,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (values, element) = self.conform_range_bounds(range.syntax(), values)?;
        self.emit_resolved_range(range.syntax(), values, terminal, element)
    }

    /// Both callers supply converted endpoints. Check their physical ports
    /// without choosing a new peer or inserting a second conversion.
    fn emit_resolved_range(
        &mut self,
        syntax: &SyntaxNode,
        values: Vec<PendingValue>,
        terminal: CanonicalOperator,
        element_schema: BuiltinSchema,
    ) -> Result<PendingValue, SourceSemanticError> {
        let name = match (terminal, values.len()) {
            (CanonicalOperator::RangeInclusive, 2) => "range/inclusive",
            (CanonicalOperator::RangeExclusive, 2) => "range/exclusive",
            (CanonicalOperator::RangeInclusive, 3) => "range/inclusive-increment",
            (CanonicalOperator::RangeExclusive, 3) => "range/exclusive-increment",
            _ => {
                return Err(SourceSemanticError {
                    code: "source-semantics/invalid-range-operator",
                    message: "range contains a non-range operator".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        };
        for &value in &values {
            if self.schema_of(value)? != Some(element_schema) {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "inconsistent checked range endpoint".into(),
                ));
            }
        }
        let constant_extent = values
            .iter()
            .map(|value| self.constant_value(*value))
            .collect::<Option<Vec<_>>>()
            .map(|values| {
                let data = values
                    .iter()
                    .map(|value| value.data().clone())
                    .collect::<Vec<_>>();
                mech_core::canonical_value_range_size(
                    &data,
                    terminal == CanonicalOperator::RangeInclusive,
                    data.len() == 3,
                )
            })
            .transpose()
            .map_err(|error| SourceSemanticError {
                code: "source-semantics/invalid-range",
                message: format!("constant range cardinality is invalid: {error:?}"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;
        let extent = DimensionParameterId::new(0);
        let range_endpoint = resolved_schema_type(element_schema, syntax)?
            .is_some_and(|kind| kind.satisfies(BuiltinKindPredicate::RangeEndpoint));
        if !range_endpoint {
            return Err(SourceSemanticError {
                code: "source-semantics/invalid-range-endpoint-kind",
                message: "range endpoints require a range-endpoint kind".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        Ok(self.emit_with_schema_draft(
            name,
            values,
            SchemaDraft {
                dimension_parameters: if constant_extent.is_some() {
                    Box::new([])
                } else {
                    vec![DimensionParameterDeclaration {
                        id: extent,
                        origin: DimensionParameterOrigin::Inferred,
                        lifetime: DimensionLifetime::Turn,
                        lower_bound: DimensionExpr::Constant(0),
                        upper_bound: None,
                    }]
                    .into_boxed_slice()
                },
                body: SchemaBody::Matrix {
                    element: Box::new(schema_body(element_schema)),
                    dimensions: vec![
                        DimensionExpr::Constant(1),
                        constant_extent.map_or(DimensionExpr::Parameter(extent), |extent| {
                            DimensionExpr::Constant(extent as u64)
                        }),
                    ]
                    .into_boxed_slice(),
                },
            },
            syntax,
            "range",
            None,
        ))
    }

    fn conform_range_bounds(
        &mut self,
        syntax: &SyntaxNode,
        values: Vec<PendingValue>,
    ) -> Result<(Vec<PendingValue>, BuiltinSchema), SourceSemanticError> {
        let mut values = values;
        let mut concrete = Vec::new();
        for value in &values {
            if !self.is_genuinely_dynamic(*value)? {
                concrete.push(*value);
            }
        }
        for value in &concrete {
            let schema = self.schema_draft(*value)?;
            let kind = ResolvedType::from_schema_body(&schema.body, &schema.dimension_parameters)
                .map_err(|error| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    error.to_string(),
                )
            })?;
            if !kind.satisfies(BuiltinKindPredicate::RangeEndpoint) {
                return Err(SourceSemanticError {
                    code: "source-semantics/invalid-range-endpoint-kind",
                    message: "range endpoints require a range-endpoint kind".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        let mut peer = *concrete.first().ok_or_else(|| SourceSemanticError {
            code: "source-semantics/unresolved-range-kind",
            message: "range endpoints require a concrete peer kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })?;
        for other in concrete.iter().skip(1) {
            peer = self.promote_operands(peer, *other, syntax)?.0;
        }
        let element_schema = self.schema_of(peer)?.ok_or_else(|| SourceSemanticError {
            code: "source-semantics/invalid-range-endpoint-kind",
            message: "range endpoints require a scalar range-endpoint kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })?;
        for value in &mut values {
            *value = self.conform_value(
                *value,
                element_schema,
                syntax,
                "source-semantics/incompatible-range-kind",
                "range endpoints do not share a compatible kind",
            )?;
        }
        Ok((values, element_schema))
    }

    fn check_context_payload(
        &self,
        node: &SyntaxNode,
        value: PendingValue,
    ) -> Result<PendingValue, SourceSemanticError> {
        if let Some(expected) = self
            .checked_contexts
            .as_ref()
            .and_then(|records| records.payloads.get(&SourceSemanticAnchor::for_node(node)))
            && &*self.schema_draft_of(value)? != expected
        {
            return Err(SourceSemanticError {
                code: "source-semantics/context-payload",
                message: format!(
                    "provider payload differs from the declared view of {}",
                    node_text(node)?
                ),
                anchor: SourceSemanticAnchor::for_node(node),
            });
        }
        Ok(value)
    }

    /// A reference to a sampled path and a value previously bound from
    /// that sample are different occurrences. Only the former observes a
    /// preceding assignment. Keep the input and its admission requirement.
    fn read_context_payload(
        &mut self,
        node: &SyntaxNode,
        value: PendingValue,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.check_context_payload(node, value)?;
        let PendingValue::Input(index) = value else {
            return Ok(value);
        };
        let name = &self.inputs[index as usize].name;
        if !name.starts_with('@') || self.resource_writes.is_empty() {
            return Ok(value);
        }
        let address = self
            .checked_contexts
            .as_ref()
            .and_then(|ctx| ctx.observations.get(name))
            .cloned();
        if let Some((provider, path)) = address {
            return self.current_observation(&provider, &path, value, node);
        }
        // Some embedding APIs provide only writes and closed input schemas.
        if let Some(req) = self.resource_writes.get(&format!("={name}")).cloned() {
            return self.current_observation(&req.base_uri, &req.path, value, node);
        }
        Ok(value)
    }

    fn context_path(
        &self,
        path: &mech_syntax::document::PrefixedContextPathSyntax,
    ) -> Result<String, SourceSemanticError> {
        let context = self.required(path.context(), path.syntax(), "a resource context")?;
        let address = self.required(path.address(), path.syntax(), "a resource path")?;
        let name = node_text(context.syntax())?;
        let name = self.bound_context(&name, path.syntax())?;
        Ok(format!("@{name}/{}", node_text(address.syntax())?))
    }

    fn bound_context<'a>(
        &'a self,
        name: &'a str,
        syntax: &SyntaxNode,
    ) -> Result<&'a str, SourceSemanticError> {
        if self.active_functions.is_empty() {
            return Ok(name);
        }
        self.context_bindings
            .get(name)
            .map(String::as_str)
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/implicit-context-capture",
                message: format!("pass @{name} as an explicit context argument"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })
    }

    fn variable(&mut self, variable: &VariableSyntax) -> Result<PendingValue, SourceSemanticError> {
        if variable.context_value().is_some() {
            return Err(context_value_error(variable.syntax()));
        }
        let stem = self.required(variable.stem(), variable.syntax(), "a variable stem")?;
        let (name, syntax) = match stem {
            VariableStemSyntax::Identifier(value) => {
                (node_text(value.syntax())?, value.syntax().clone())
            }
            VariableStemSyntax::Context(value) => {
                (self.context_path(&value)?, value.syntax().clone())
            }
        };
        let annotation = variable
            .annotation()
            .map(|annotation| self.annotation_schema_draft(&annotation))
            .transpose()?;
        if let Some(value) = self.bindings.get(&name).copied() {
            let value = self.read_document_binding(value, variable.syntax())?;
            return annotation.map_or(Ok(value), |expected| {
                self.conform_schema_with_annotation(
                    value,
                    &expected,
                    variable.syntax(),
                    "source-semantics/incompatible-local-kind",
                    "local value does not satisfy its occurrence annotation",
                    ConversionSite::Cast,
                )
            });
        }
        if !matches!(variable.stem(), Some(VariableStemSyntax::Context(_))) {
            self.require_function_local_binding(&name, variable.syntax())?;
        }
        let schema = annotation.unwrap_or_else(dynamic_schema_draft);
        let declared = self
            .input_schema_overrides
            .get(&name)
            .or_else(|| self.input_declarations.get(&name))
            .cloned()
            .unwrap_or_else(|| schema.clone());
        let schema =
            if !schema.dimension_parameters.is_empty() && !is_dynamic_schema_draft(&declared) {
                specialize_annotation_dimensions(&declared, &schema, variable.syntax())?
            } else {
                schema
            };
        if !is_dynamic_schema_draft(&schema)
            && !is_dynamic_schema_draft(&declared)
            && schema != declared
        {
            return Err(SourceSemanticError {
                code: "source-semantics/conflicting-input-kind",
                message: format!("input {name} has conflicting kind annotations"),
                anchor: SourceSemanticAnchor::for_node(variable.syntax()),
            });
        }
        let linked_input = self.linked_function_root
            .filter(|_| name.starts_with('@'))
            .map(|root| format!("root:{root}/{name}"));
        let input = self.input_by_name.get(&name).copied().or_else(|| {
            let linked = linked_input.as_ref()?;
            self.inputs.iter().position(|input| &input.name == linked).map(|index| index as u32)
        });
        if let Some(index) = input {
            let existing = &self.inputs[index as usize].schema;
            if !is_dynamic_schema_draft(&schema)
                && !is_dynamic_schema_draft(existing)
                && schema != *existing
            {
                return Err(SourceSemanticError {
                    code: "source-semantics/conflicting-input-kind",
                    message: format!("input {name} has conflicting kind annotations"),
                    anchor: SourceSemanticAnchor::for_node(variable.syntax()),
                });
            }
            return self.read_context_payload(&syntax, PendingValue::Input(index));
        }
        let index = u32::try_from(self.inputs.len()).map_err(|_| SourceSemanticError {
            code: "source-semantics/input-identity-exhausted",
            message: "canonical input count exceeds SourceProgram identity space".to_owned(),
            anchor: SourceSemanticAnchor::for_node(&syntax),
        })?;
        self.input_by_name.insert(name.clone(), index);
        self.inputs.push(PendingInput {
            name: linked_input.unwrap_or(name),
            schema: declared.into(),
            anchor: SourceSemanticAnchor::for_node(&syntax),
        });
        self.read_context_payload(&syntax, PendingValue::Input(index))
    }

    fn contextual_expression(
        &mut self,
        expression: &ExpressionSyntax,
        expected: Option<&SchemaDraft>,
        code: &'static str,
        message: &str,
    ) -> Result<PendingValue, SourceSemanticError> {
        let value = self
            .expression_with_expected(expression, expected.map(ExpectedSchema::Value))?
            .0;
        match expected {
            Some(expected) => {
                self.conform_schema_draft(value, expected, expression.syntax(), code, message)
            }
            None => Ok(value),
        }
    }

    /// The initializer is a separate edge from the single state writer.
    /// Every declaration, including a mutable callback selector, uses this ABI.
    fn declare_state(
        &mut self,
        name: &str,
        value: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema_draft = self.schema_draft_of(value)?;
        let state = u32::try_from(self.states.len()).map_err(|_| SourceSemanticError {
            code: "source-semantics/state-identity-exhausted",
            message: "canonical state count exceeds SourceProgram identity space".to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })?;
        let node = self.nodes.len() as u32;
        self.states.push(PendingState {
            initializer: value,
            producer_node: node,
        });
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Operation {
                contract: mech_core::maintained_operation_contract("core/assign", 1, false),
                operation: operation_reference("core/assign"),
                requirement: None,
                facts: Default::default(),
            },
            inferable_projection: false,
            inputs: vec![PendingValue::State(state)],
            schema: schema_draft,
            exposes_output: true,
            state: Some(state),
            semantic: SourceSemanticNode {
                operation: "core/assign".to_owned(),
                role: "state-definition",
                detail: Some(name.to_owned()),
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        Ok(PendingValue::State(state))
    }

    fn publish_input_defaults(&mut self) -> Result<(), SourceSemanticError> {
        if let Some(defaults) = &mut self.input_defaults {
            let mut missing = self.external_definitions.iter().collect::<BTreeSet<_>>();
            for output in &defaults.outputs {
                missing.remove(&output.name);
            }
            for name in missing {
                // A referenced host input has no definition to lower. Keep its
                // input edge in both projections. Initialization binds the supplied
                // sample, while live turns still read the current value.
                let Some(&ordinal) = self
                    .input_by_name
                    .get(name)
                    .filter(|_| self.input_schema_overrides.contains_key(name))
                else {
                    return Err(SourceSemanticError {
                        code: "source-semantics/unknown-published-binding",
                        message: format!("no default for requested compute input {name}"),
                        anchor: self.anchor,
                    });
                };
                defaults.inputs.push(ordinal as usize);
                defaults.outputs.push(PendingOutput {
                    name: name.clone(),
                    interactive_symbol: None,
                    source: PendingValue::Input(ordinal),
                    anchor: self.inputs[ordinal as usize].anchor,
                });
            }
            self.outputs.append(&mut defaults.outputs);
        }
        Ok(())
    }

    fn external_definition(
        &mut self,
        name: &str,
        value: PendingValue,
        syntax: &SyntaxNode,
        variable: &SyntaxNode,
        initializer_nodes: usize,
        initializer_states: usize,
        initializer_constraints: usize,
        initializer_outputs: usize,
    ) -> Result<PendingValue, SourceSemanticError> {
        let schema = self.schema_draft_of(value)?;
        if let Some(defaults) = &mut self.input_defaults {
            defaults.nodes.extend(initializer_nodes..self.nodes.len());
            defaults
                .constraints
                .extend(initializer_constraints..self.constraints.len());
            defaults.inputs.push(self.inputs.len());
            defaults.outputs.push(PendingOutput {
                name: name.to_owned(),
                interactive_symbol: None,
                source: value,
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        } else {
            self.nodes.truncate(initializer_nodes);
            self.states.truncate(initializer_states);
            self.constraints.truncate(initializer_constraints);
        }
        self.outputs.truncate(initializer_outputs);
        let index = u32::try_from(self.inputs.len()).map_err(|_| SourceSemanticError {
            code: "source-semantics/input-identity-exhausted",
            message: "canonical input count exceeds SourceProgram identity space".to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })?;
        self.input_by_name.insert(name.to_owned(), index);
        self.inputs.push(PendingInput {
            name: name.to_owned(),
            schema,
            anchor: SourceSemanticAnchor::for_node(variable),
        });
        Ok(PendingValue::Input(index))
    }

    fn definition(
        &mut self,
        definition: &VariableDefineSyntax,
    ) -> Result<(PendingValue, SyntaxNode), SourceSemanticError> {
        self.definition_with_expected_bindings(definition, &BTreeMap::new())
    }

    /// A caller may contribute an expected kind for an exact binding in its
    /// lexical statement scope. A body annotation remains the closest source
    /// authority; the caller still performs its final result conformance.
    fn definition_with_expected_bindings(
        &mut self,
        definition: &VariableDefineSyntax,
        expected_bindings: &BTreeMap<String, SchemaDraft>,
    ) -> Result<(PendingValue, SyntaxNode), SourceSemanticError> {
        let variable = self.required(
            definition.variable(),
            definition.syntax(),
            "a defined variable",
        )?;
        let stem = self.required(variable.stem(), variable.syntax(), "a variable stem")?;
        let name = match stem {
            VariableStemSyntax::Identifier(identifier) => node_text(identifier.syntax())?,
            VariableStemSyntax::Context(path) => {
                return Err(SourceSemanticError {
                    code: "source-semantics/invalid-definition-target",
                    message: "a variable definition cannot target a context-addressed resource"
                        .to_owned(),
                    anchor: SourceSemanticAnchor::for_node(path.syntax()),
                });
            }
        };
        if self.scope_definitions.contains(&name) {
            return Err(SourceSemanticError {
                code: "source-semantics/variable-already-defined",
                message: format!("variable {name:?} is already defined in this scope"),
                anchor: SourceSemanticAnchor::for_node(variable.syntax()),
            });
        }
        let expression = self.required(
            definition.value(),
            definition.syntax(),
            "a definition value",
        )?;
        let annotation = variable.annotation();
        let has_annotation = annotation.is_some();
        let expected = annotation
            .as_ref()
            .map(|annotation| self.annotation_schema_draft(annotation))
            .transpose()?
            .or_else(|| expected_bindings.get(&name).cloned());
        let initializer_nodes = self.nodes.len();
        let initializer_states = self.states.len();
        let initializer_constraints = self.constraints.len();
        let initializer_outputs = self.outputs.len();
        let mut value = self
            .expression_with_expected(&expression, expected.as_ref().map(ExpectedSchema::Value))?
            .0;
        // A reified value has one physical schema for all kinds. Check
        // the actual represented kind before that schema can erase it.
        if let Some(annotation) = annotation
            && expected
                .as_ref()
                .is_some_and(|s| s.body == SchemaBody::ReifiedType)
            && let (KindExpr::TypeOf(inner), dimensions) =
                annotation_kind_expr(&annotation, &self.types.kinds)?
        {
            let required = Self::reified_data(*inner, dimensions, annotation.syntax())?;
            if !matches!(value, PendingValue::Constant(i) if self.constants[i].data == required) {
                return Err(SourceSemanticError {
                    code: "source-semantics/incompatible-definition-kind",
                    message: "the represented kind does not match its declaration".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(expression.syntax()),
                });
            }
        }
        if let Some(expected) = expected {
            #[cfg(all(feature = "resident-artifact", feature = "convert", feature = "pure_text"))]
            let unconverted = value;
            value = self.conform_schema_with_annotation(
                value,
                &expected,
                definition.syntax(),
                "source-semantics/incompatible-definition-kind",
                "definition value does not satisfy the declared kind",
                ConversionSite::Destination {
                    annotated: has_annotation,
                },
            )?;
            #[cfg(all(feature = "resident-artifact", feature = "convert", feature = "pure_text"))]
            {
                value = self.fuse_private_grapheme_set(initializer_nodes, unconverted, value);
            }
        }
        value.resolved()?;
        let local_mutable =
            definition.mutability_marker().is_some() && self.local_mutation_depth > 0;
        let bound = if definition.mutability_marker().is_some() && !local_mutable {
            if self.external_definitions.contains(&name) {
                return Err(SourceSemanticError {
                    code: "source-semantics/mutable-compute-input",
                    message: format!("compute input {name} must be an immutable definition"),
                    anchor: SourceSemanticAnchor::for_node(definition.syntax()),
                });
            }
            self.declare_state(&name, value, definition.syntax())?
        } else if self.external_definitions.contains(&name) && !local_mutable {
            self.external_definition(
                &name,
                value,
                definition.syntax(),
                variable.syntax(),
                initializer_nodes,
                initializer_states,
                initializer_constraints,
                initializer_outputs,
            )?
        } else {
            value
        };
        self.scope_definitions.insert(name.clone());
        let binding = if local_mutable {
            PendingBinding::MutableLocal(bound)
        } else if definition.mutability_marker().is_some() {
            let PendingValue::State(state) = bound else {
                unreachable!("mutable definitions allocate a state slot")
            };
            PendingBinding::MutableState(state)
        } else {
            PendingBinding::Value(bound)
        };
        self.bindings.insert(name, binding);
        Ok((bound, definition.syntax().clone()))
    }

    fn literal(
        &mut self,
        literal: &LiteralSyntax,
        contextual: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let numeric_context = literal_numeric_context(contextual);
        let contextual = contextual.map(ExpectedSchema::schema);
        // Source empty has no runtime schema. An explicit optional annotation
        // may resolve it here; otherwise its source anchor travels in compiler IR.
        if let Some(LiteralValueSyntax::Empty(value)) = literal.value() {
            let empty =
                PendingValue::UnresolvedEmpty(SourceSemanticAnchor::for_node(value.syntax()));
            return match literal.annotation() {
                Some(annotation) => {
                    let expected = self.annotation_schema_draft(&annotation)?;
                    if !matches!(expected.body, SchemaBody::Option(_)) {
                        return Err(SourceSemanticError {
                            code: "source-semantics/incompatible-literal-kind",
                            message: "empty literals require an optional kind annotation"
                                .to_owned(),
                            anchor: SourceSemanticAnchor::for_node(value.syntax()),
                        });
                    }
                    self.conform_schema_draft(
                        empty,
                        &expected,
                        value.syntax(),
                        "source-semantics/incompatible-literal-kind",
                        "empty literals require an optional kind annotation",
                    )
                }
                None => Ok(empty),
            };
        }
        if let Some(LiteralValueSyntax::Key(key)) = literal.value() {
            let name = self.required(key.identifier(), key.syntax(), "a field name")?;
            let selector = self.field_key(&node_text(name.syntax())?);
            return match literal.annotation() {
                Some(annotation) => {
                    let expected = self.annotation_schema_draft(&annotation)?;
                    self.conform_schema_draft(
                        selector,
                        &expected,
                        key.syntax(),
                        "source-semantics/incompatible-literal-kind",
                        "field key does not satisfy its kind annotation",
                    )
                }
                None => Ok(selector),
            };
        }
        if let Some(LiteralValueSyntax::Atom(value)) = literal.value() {
            let source = node_text(value.syntax())?;
            let annotation = literal
                .annotation()
                .map(|annotation| self.annotation_schema_draft(&annotation))
                .transpose()?;
            let variant_name = source.trim_start_matches(':');
            let tag = self.types.resolve_tag(
                &self.imported_enum_qualifiers,
                variant_name,
                annotation.as_ref().or(contextual),
                value.syntax(),
                false,
            )?;
            let (expected, message) = match &tag {
                ResolvedTag::Variant(_) => (
                    annotation.as_ref().or(contextual),
                    "enum variant does not satisfy its contextual kind",
                ),
                ResolvedTag::Atom(_) => (
                    annotation.as_ref(),
                    "atom literal does not satisfy its exact kind annotation",
                ),
            };
            let atom = self.pack_tag(&tag, None, value.syntax(), variant_name)?;
            return match expected {
                Some(kind) => self.conform_schema_draft(
                    atom,
                    kind,
                    value.syntax(),
                    "source-semantics/incompatible-literal-kind",
                    message,
                ),
                None => Ok(atom),
            };
        }
        if let (Some(annotation), Some(LiteralValueSyntax::Number(number))) =
            (literal.annotation(), literal.value())
        {
            let expected = self.annotation_schema_draft(&annotation)?;
            if let Some(value) = self.constrained_integer_literal(
                expected,
                &number,
                canonical_number_source(&number)?,
            )? {
                return Ok(value);
            }
        }
        if literal.annotation().is_none()
            && let (Some(contextual), Some(LiteralValueSyntax::Number(number))) =
                (contextual, literal.value())
            && let Some(value) = self.constrained_integer_literal(
                contextual.clone(),
                &number,
                canonical_number_source(&number)?,
            )?
        {
            return Ok(value);
        }
        if let Some(plan) = self.types.scalar_literal(literal)? {
            return self.emit_scalar_literal(&plan, literal.syntax());
        }
        let annotation = literal
            .annotation()
            .map(|annotation| self.types.scalar_annotation_schema(&annotation))
            .transpose()?;
        let value = self.required(literal.value(), literal.syntax(), "a literal value")?;
        match value {
            LiteralValueSyntax::String(_) => unreachable!("string handled above"),
            LiteralValueSyntax::Number(value) => {
                let source = canonical_number_source(&value)?;
                let annotation = if literal.annotation().is_none()
                    && selected_integer_suffix(&value)?.is_none()
                {
                    annotation.or(numeric_context)
                } else {
                    annotation
                };
                self.number_literal(&value, annotation, source)
            }
            LiteralValueSyntax::Empty(_) => {
                unreachable!("source empty handled before literal typing")
            }
            LiteralValueSyntax::Key(_) => unreachable!("field key handled above"),
            LiteralValueSyntax::Atom(_) => {
                unreachable!("atom handled before scalar literal typing")
            }
            LiteralValueSyntax::KindAnnotation(value) => self.kind_value(&value, annotation),
        }
    }

    fn number_literal(
        &mut self,
        value: &mech_syntax::document::NumberSyntax,
        annotation: Option<BuiltinSchema>,
        source: String,
    ) -> Result<PendingValue, SourceSemanticError> {
        let dynamic_option = annotation == Some(BuiltinSchema::OptionDynamic);
        let selected_suffix = selected_integer_suffix(&value)?;
        if selected_suffix.is_some()
            && annotation.is_some_and(|schema| schema != BuiltinSchema::Dynamic)
        {
            let (schema, data) =
                decode_number(&source, None, selected_suffix).ok_or_else(|| {
                    SourceSemanticError {
                        code: "source-semantics/invalid-number-literal",
                        message: format!("canonical number {source:?} could not be represented"),
                        anchor: SourceSemanticAnchor::for_node(value.syntax()),
                    }
                })?;
            if dynamic_option {
                return Ok(self.constant_dynamic_option(builtin_schema_draft(schema), data));
            }
            let literal = self.constant(schema, data);
            return self.conform_value(
                literal,
                annotation.expect("checked numeric annotation"),
                value.syntax(),
                "source-semantics/incompatible-literal-kind",
                "numeric literal does not satisfy its outer kind annotation",
            );
        }
        let (schema, data) = decode_number(
            &source,
            if dynamic_option { None } else { annotation },
            selected_suffix,
        )
        .ok_or_else(|| SourceSemanticError {
            code: "source-semantics/invalid-number-literal",
            message: format!("canonical number {source:?} could not be represented"),
            anchor: SourceSemanticAnchor::for_node(value.syntax()),
        })?;
        self.check_finite_literal(&data, value.syntax())?;
        Ok(if dynamic_option {
            self.constant_dynamic_option(builtin_schema_draft(schema), data)
        } else {
            self.constant(schema, data)
        })
    }

    fn constrained_integer_literal(
        &mut self,
        expected: SchemaDraft,
        number: &mech_syntax::document::NumberSyntax,
        source: String,
    ) -> Result<Option<PendingValue>, SourceSemanticError> {
        let interval = match &expected.body {
            SchemaBody::IntegerInterval(interval) => Some(*interval),
            SchemaBody::Option(payload) => match payload.as_ref() {
                SchemaBody::IntegerInterval(interval) => Some(*interval),
                _ => None,
            },
            _ => None,
        };
        let Some(interval) = interval else {
            return Ok(None);
        };
        let builtin = builtin_schema_for_body(&interval.base_body())
            .expect("integer interval has a builtin base");
        let suffix = selected_integer_suffix(number)?;
        let (decoded, data) = decode_number(
            &source,
            if suffix.is_some() {
                None
            } else {
                Some(builtin)
            },
            suffix,
        )
        .ok_or_else(|| SourceSemanticError {
            code: "source-semantics/invalid-interval-literal",
            message: "integer literal cannot be represented by the interval's base kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(number.syntax()),
        })?;
        if decoded != builtin {
            return Err(SourceSemanticError {
                code: "source-semantics/incompatible-literal-kind",
                message: "explicit integer suffix does not match the interval's base kind"
                    .to_owned(),
                anchor: SourceSemanticAnchor::for_node(number.syntax()),
            });
        }
        if !integer_interval_contains_draft(interval, &data) {
            return Err(SourceSemanticError {
                code: "source-semantics/integer-interval-violation",
                message: "integer literal is outside its annotated interval".to_owned(),
                anchor: SourceSemanticAnchor::for_node(number.syntax()),
            });
        }
        let data = if matches!(expected.body, SchemaBody::Option(_)) {
            ValueDataDraft::Option(OptionDraft {
                present: true,
                value: Some(Box::new(data)),
            })
        } else {
            data
        };
        Ok(Some(self.constant_draft(expected, data)))
    }

    fn negated_number_literal(
        &mut self,
        negate: &mech_syntax::document::NegateFactorSyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<Option<PendingValue>, SourceSemanticError> {
        fn find<N: AstNode>(node: &SyntaxNode, range: TextRange) -> Option<N> {
            if node.range() == range {
                if let Some(value) = N::cast(node.clone()) {
                    return Some(value);
                }
                if let Some(group) =
                    mech_syntax::document::ParentheticalExpressionSyntax::cast(node.clone())
                {
                    let expression = group.expression()?;
                    return find(expression.syntax(), expression.syntax().range());
                }
            }
            node.children().find_map(|child| find(&child, range))
        }
        let Some(operand) = negate.operand() else {
            return Ok(None);
        };
        let Some(literal) = find::<LiteralSyntax>(operand.syntax(), operand.syntax().range())
        else {
            return Ok(None);
        };
        let Some(LiteralValueSyntax::Number(number)) = literal.value() else {
            return Ok(None);
        };
        if let Some(annotation) = literal.annotation() {
            let expected = self.annotation_schema_draft(&annotation)?;
            let source = format!("-{}", canonical_number_source(&number)?);
            if let Some(value) = self.constrained_integer_literal(expected, &number, source)? {
                return Ok(Some(value));
            }
        } else if let Some(expected) = expected {
            let source = format!("-{}", canonical_number_source(&number)?);
            if let Some(value) =
                self.constrained_integer_literal(expected.schema().clone(), &number, source)?
            {
                return Ok(Some(value));
            }
        }
        if literal.annotation().is_none()
            && selected_integer_suffix(&number)?.is_none()
            && let Some(annotation) = literal_numeric_context(expected)
        {
            let source = canonical_number_source(&number)?;
            if !source.ends_with(['i', 'j']) {
                return self
                    .number_literal(&number, Some(annotation), format!("-{source}"))
                    .map(Some);
            }
        }
        let annotation = literal
            .annotation()
            .map(|annotation| self.types.scalar_annotation_schema(&annotation))
            .transpose()?;
        let suffix = selected_integer_suffix(&number)?;
        for schema in [annotation, suffix].into_iter().flatten() {
            if schema == BuiltinSchema::Dynamic {
                continue;
            }
            let negatable = builtin_kind(schema).is_some_and(|kind| {
                resolved_builtin_type(kind, negate.syntax())
                    .is_ok_and(|resolved| resolved.satisfies(BuiltinKindPredicate::Negatable))
            });
            if !negatable {
                return Ok(None);
            }
        }
        let source = canonical_number_source(&number)?;
        // A complex literal needs both components negated by its operation.
        if source.ends_with(['i', 'j']) {
            return Ok(None);
        }
        let source = format!("-{source}");
        self.number_literal(&number, annotation, source).map(Some)
    }

    fn emit_scalar_literal(
        &mut self,
        literal: &ScalarLiteral,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (actual, data) = match &literal.value {
            LiteralPayload::Text(s) => (BuiltinSchema::String, ValueDataDraft::String(s.clone())),
            LiteralPayload::Bool(b) => (BuiltinSchema::Bool, ValueDataDraft::Bool(*b)),
        };
        if literal.storage == actual {
            return Ok(self.constant(actual, data));
        }
        if option_payload_schema(literal.storage) == Some(actual) {
            return Ok(self.constant(
                literal.storage,
                ValueDataDraft::Option(OptionDraft {
                    present: true,
                    value: Some(Box::new(data)),
                }),
            ));
        }
        let value = self.constant(actual, data);
        self.conform_value(
            value,
            literal.storage,
            syntax,
            "source-semantics/incompatible-literal-kind",
            "numeric text requires a supported optional number target",
        )
    }

    fn exact_literal_constant(
        &mut self,
        annotation: Option<BuiltinSchema>,
        actual: SchemaBody,
        data: ValueDataDraft,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        require_literal_schema(annotation, BuiltinSchema::Dynamic, syntax)?;
        if annotation == Some(BuiltinSchema::OptionDynamic) {
            return Ok(self.constant_dynamic_option(
                SchemaDraft {
                    body: actual,
                    dimension_parameters: Box::new([]),
                },
                data,
            ));
        }
        Ok(self.constant_exact(actual, data))
    }

    fn kind_value(
        &mut self,
        kind: &KindAnnotationSyntax,
        annotation: Option<BuiltinSchema>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let (kind_expr, dimensions) = annotation_kind_expr(kind, &self.types.kinds)?;
        let data = Self::reified_data(kind_expr, dimensions, kind.syntax())?;
        self.exact_literal_constant(annotation, SchemaBody::ReifiedType, data, kind.syntax())
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    fn checked_kind_value(
        &mut self,
        kind: &crate::draft16::Kind,
        original_interval: Option<IntegerInterval>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let anchor = SourceSemanticAnchor::for_node(syntax);
        let mut paths = KindPaths::build(anchor)?;
        let mut dimensions = DimensionEnvironmentBuilder::new();
        let expr = match original_interval {
            Some(interval) => KindExpr::IntegerInterval(interval),
            None => paths.checked(kind, &mut dimensions, anchor)?,
        };
        let data = Self::encode_kind_value(expr, dimensions.into_declarations(), &paths, anchor)?;
        Ok(self.constant_exact(SchemaBody::ReifiedType, data))
    }

    fn reified_data(
        kind: KindExpr,
        dimensions: Box<[DimensionParameterDeclaration]>,
        syntax: &SyntaxNode,
    ) -> Result<ValueDataDraft, SourceSemanticError> {
        let anchor = SourceSemanticAnchor::for_node(syntax);
        Self::encode_kind_value(kind, dimensions, &KindPaths::build(anchor)?, anchor)
    }

    fn encode_kind_value(
        kind: KindExpr,
        dimensions: Box<[DimensionParameterDeclaration]>,
        paths: &KindPaths,
        anchor: SourceSemanticAnchor,
    ) -> Result<ValueDataDraft, SourceSemanticError> {
        if matches!(&kind, KindExpr::IntegerInterval(_)) {
            return Ok(ValueDataDraft::Type(ReifiedTypeDraft::Kind {
                kind,
                dimension_parameters: dimensions,
            }));
        }
        let reified =
            ReifiedKind::from_closed_kind(&kind, &dimensions, paths).map_err(|error| {
                internal(
                    anchor,
                    format!("unable to canonicalize kind value: {error:?}"),
                )
            })?;
        Ok(ValueDataDraft::Type(ReifiedTypeDraft::CanonicalKind(
            reified.canonical_bytes().to_vec().into_boxed_slice(),
        )))
    }

    fn structure(
        &mut self,
        structure: &StructureSyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let value = self.required(structure.value(), structure.syntax(), "a structure value")?;
        // A singleton tuple is grouping and retains the complete context,
        // including optionality and the matrix-cell/block distinction.
        if let StructureValueSyntax::Tuple(tuple) = &value {
            if let [item] = tuple.items().as_slice() {
                return self
                    .expression_with_expected(item, expected)
                    .map(|value| value.0);
            }
        }
        let comprehension_expected = expected;
        let matrix_element = expected.and_then(|context| match context {
            ExpectedSchema::MatrixElement(element) => Some(element.clone()),
            ExpectedSchema::Value(schema) | ExpectedSchema::CallArgument(schema) => {
                let body = match &schema.body {
                    SchemaBody::Option(payload) => payload.as_ref(),
                    body => body,
                };
                match body {
                    SchemaBody::Matrix { element, .. } => Some(schema_component(schema, element)),
                    _ => None,
                }
            }
        });
        let context = expected.map(|context| {
            let schema = context.schema();
            schema_component(
                schema,
                match &schema.body {
                    SchemaBody::Option(payload) => payload.as_ref(),
                    body => body,
                },
            )
        });
        let expected = context.as_ref();
        match value {
            StructureValueSyntax::Matrix(value) => self.matrix(&value, matrix_element.as_ref()),
            StructureValueSyntax::MatrixComprehension(value) => {
                self.matrix_comprehension(&value, comprehension_expected)
            }
            StructureValueSyntax::Table(value) => self.table(&value, expected),
            StructureValueSyntax::Map(value) => self.map(&value, expected),
            StructureValueSyntax::Record(value) => self.record(&value, expected),
            StructureValueSyntax::Set(value) => self.set(&value, expected),
            StructureValueSyntax::Tuple(value) => self.tuple(&value, expected),
            StructureValueSyntax::TupleStruct(value) => self.tuple_struct(&value, expected),
            StructureValueSyntax::EmptyMap(value) => {
                let Some(SchemaDraft {
                    dimension_parameters,
                    body:
                        SchemaBody::Map {
                            key,
                            value: element,
                            ..
                        },
                }) = expected
                else {
                    return Err(SourceSemanticError {
                        code: "source-semantics/unresolved-map-entry-kind",
                        message: "empty map literals require explicit key and value kinds"
                            .to_owned(),
                        anchor: SourceSemanticAnchor::for_node(value.syntax()),
                    });
                };
                require_keyable_map_key(key, dimension_parameters, value.syntax())?;
                Ok(self.emit_with_schema_draft(
                    "core/composite-pack",
                    Vec::new(),
                    SchemaDraft {
                        dimension_parameters: dimension_parameters.clone(),
                        body: SchemaBody::Map {
                            key: key.clone(),
                            value: element.clone(),
                            cardinality: CardinalitySpec::Exact(DimensionExpr::Constant(0)),
                        },
                    },
                    value.syntax(),
                    "map",
                    None,
                ))
            }
            StructureValueSyntax::EmptySet(value) => {
                let Some(
                    schema @ SchemaDraft {
                        body: SchemaBody::Set { element, .. },
                        ..
                    },
                ) = expected
                else {
                    return Err(unresolved_empty_set(value.syntax()));
                };
                let schema = empty_set_schema(schema_component(schema, element), value.syntax())?;
                Ok(self.empty_set(schema))
            }
        }
    }

    fn matrix(
        &mut self,
        matrix: &MatrixSyntax,
        element: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let rows = matrix.rows();
        if rows.is_empty()
            && let Some(element) = element
        {
            return Ok(self.constant_draft(
                SchemaDraft {
                    dimension_parameters: element.dimension_parameters.clone(),
                    body: SchemaBody::Matrix {
                        element: Box::new(element.body.clone()),
                        dimensions: Box::new([
                            DimensionExpr::Constant(1),
                            DimensionExpr::Constant(0),
                        ]),
                    },
                },
                ValueDataDraft::Matrix(Box::new([])),
            ));
        }
        let mut values = Vec::new();
        let mut has_matrix_blocks = false;
        for row in rows {
            let columns = row.columns();
            let mut row_values = Vec::with_capacity(columns.len());
            for column in columns {
                let value = self.required(column.value(), column.syntax(), "a matrix value")?;
                let mut lowered = self
                    .expression_with_expected(&value, element.map(ExpectedSchema::MatrixElement))?
                    .0;
                if let Some(element) = element {
                    lowered = self.conform_matrix_block(lowered, element, value.syntax(), false)?;
                }
                let value = lowered;
                if !matches!(value, PendingValue::UnresolvedEmpty(_)) {
                    has_matrix_blocks |=
                        matches!(&self.schema_draft(value)?.body, SchemaBody::Matrix { .. });
                }
                row_values
                    .push((!matches!(value, PendingValue::UnresolvedEmpty(_))).then_some(value));
            }
            values.push(row_values);
        }
        self.assemble_matrix(values, element, has_matrix_blocks, matrix.syntax())
    }

    fn assemble_matrix(
        &mut self,
        values: Vec<Vec<Option<PendingValue>>>,
        element: Option<&SchemaDraft>,
        has_matrix_blocks: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let Some(first) = values.first() else {
            return Err(SourceSemanticError {
                code: "source-semantics/empty-matrix-literal",
                message: "matrix literals require at least one row".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        };
        if first.is_empty() {
            return Err(SourceSemanticError {
                code: "source-semantics/matrix-row-width",
                message: "matrix literal rows require a nonempty source row".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        if values.iter().flatten().any(Option::is_none)
            || (element
                .as_ref()
                .is_some_and(|schema| matches!(schema.body, SchemaBody::Option(_)))
                && !has_matrix_blocks)
        {
            return self.optional_matrix(values, syntax, element);
        }

        // A rectangular matrix made entirely from already typed scalar
        // constants is itself one canonical constant. Folding it here avoids
        // manufacturing runtime concatenation nodes and preserves the same
        // initializer ownership used by state and native artifact consumers.
        if self.function_catalog.is_some()
            && !has_matrix_blocks
            && values.iter().all(|row| row.len() == first.len())
            && values
                .iter()
                .flatten()
                .all(|value| matches!(value, Some(PendingValue::Constant(_))))
        {
            let first_value = values[0][0].expect("constant matrix entry");
            let PendingValue::Constant(first_constant) = first_value else {
                unreachable!("constant matrix checked above")
            };
            let element_schema = self.constants[first_constant].schema.clone();
            if element_schema.dimension_parameters.is_empty()
                && !matches!(element_schema.body, SchemaBody::Matrix { .. })
                && values.iter().flatten().all(|value| {
                    let PendingValue::Constant(index) = value.expect("constant matrix entry")
                    else {
                        return false;
                    };
                    self.constants[index].schema == element_schema
                        && self.constants[index].dynamic_payload.is_none()
                        && self.constants[index].embedded_constant.is_none()
                })
            {
                let row_count = values.len() as u64;
                let column_count = first.len() as u64;
                let mut data = Vec::with_capacity(values.len() * first.len());
                for row in &values {
                    for value in row {
                        let PendingValue::Constant(index) = value.expect("constant matrix entry")
                        else {
                            unreachable!("constant matrix checked above")
                        };
                        data.push(self.constants[index].data.clone());
                    }
                }
                return Ok(self.constant_draft(
                    SchemaDraft {
                        body: SchemaBody::Matrix {
                            element: Box::new(element_schema.body.clone()),
                            dimensions: vec![
                                DimensionExpr::Constant(row_count),
                                DimensionExpr::Constant(column_count),
                            ]
                            .into_boxed_slice(),
                        },
                        dimension_parameters: Box::new([]),
                    },
                    ValueDataDraft::Matrix(data.into_boxed_slice()),
                ));
            }
        }

        let mut rows = Vec::with_capacity(values.len());
        for row in values {
            let row = row
                .into_iter()
                .map(|value| value.expect("absence handled above"))
                .collect::<Vec<_>>();
            let Some((inputs, output)) =
                self.resolve_maintained_call(HORIZONTAL_CONCAT, row, syntax)?
            else {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "horizontal matrix concatenation has no maintained type declaration".to_owned(),
                ));
            };
            rows.push(self.emit_with_schema_draft(
                HORIZONTAL_CONCAT,
                inputs,
                output,
                syntax,
                "matrix-row",
                None,
            ));
        }
        if rows.len() == 1 {
            return Ok(rows[0]);
        }
        let Some((inputs, output)) = self.resolve_maintained_call(VERTICAL_CONCAT, rows, syntax)?
        else {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "vertical matrix concatenation has no maintained type declaration".to_owned(),
            ));
        };
        Ok(self.emit_with_schema_draft(VERTICAL_CONCAT, inputs, output, syntax, "matrix", None))
    }

    fn optional_matrix(
        &mut self,
        values: Vec<Vec<Option<PendingValue>>>,
        syntax: &SyntaxNode,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let option = match expected {
            Some(expected) if matches!(expected.body, SchemaBody::Option(_)) => expected.clone(),
            _ => {
                let element = self
                    .first_concrete_schema(values.iter().flatten().filter_map(|value| *value))?
                    .ok_or_else(|| SourceSemanticError {
                        code: "source-semantics/unresolved-matrix-element-kind",
                        message:
                            "matrix literals require a present value with a concrete element kind"
                                .to_owned(),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    })?;
                let mut element = match &element.body {
                    SchemaBody::Matrix {
                        element: payload, ..
                    } => schema_component(&element, payload),
                    _ => element,
                };
                if !matches!(element.body, SchemaBody::Option(_)) {
                    element.body = SchemaBody::Option(Box::new(element.body));
                }
                element
            }
        };
        if values
            .iter()
            .flatten()
            .filter_map(|value| *value)
            .any(|value| {
                self.schema_draft(value)
                    .is_ok_and(|schema| matches!(schema.body, SchemaBody::Matrix { .. }))
            })
        {
            let mut rows = Vec::new();
            for row in values {
                let mut inputs = Vec::new();
                for value in row {
                    let value = match value {
                        None => self.constant_draft(
                            option.clone(),
                            ValueDataDraft::Option(OptionDraft {
                                present: false,
                                value: None,
                            }),
                        ),
                        Some(value) => {
                            let actual = self.schema_draft_of(value)?.into_owned();
                            let target = match actual.body {
                                SchemaBody::Matrix { dimensions, .. } => {
                                    let mut parameters = actual.dimension_parameters.into_vec();
                                    let element = embed_schema_draft(
                                        &option,
                                        &mut parameters,
                                        SourceSemanticAnchor::for_node(syntax),
                                    )?;
                                    SchemaDraft {
                                        dimension_parameters: parameters.into_boxed_slice(),
                                        body: SchemaBody::Matrix {
                                            element: Box::new(element),
                                            dimensions,
                                        },
                                    }
                                }
                                _ => option.clone(),
                            };
                            self.conform_schema_draft(
                                value,
                                &target,
                                syntax,
                                "source-semantics/incompatible-matrix-element-kind",
                                "optional matrix blocks require one exact element kind",
                            )?
                        }
                    };
                    inputs.push(value);
                }
                let (inputs, output) = self
                    .resolve_maintained_call("matrix/horzcat", inputs, syntax)?
                    .ok_or_else(|| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            "horizontal matrix concatenation has no maintained type declaration"
                                .to_owned(),
                        )
                    })?;
                rows.push(self.emit_with_schema_draft(
                    "matrix/horzcat",
                    inputs,
                    output,
                    syntax,
                    "matrix-row",
                    None,
                ));
            }
            if rows.len() == 1 {
                return Ok(rows[0]);
            }
            let (inputs, output) = self
                .resolve_maintained_call("matrix/vertcat", rows, syntax)?
                .ok_or_else(|| {
                    internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "vertical matrix concatenation has no maintained type declaration"
                            .to_owned(),
                    )
                })?;
            return Ok(self.emit_with_schema_draft(
                "matrix/vertcat",
                inputs,
                output,
                syntax,
                "matrix",
                None,
            ));
        }
        let mut inputs = Vec::new();
        let mut row_width = None;
        for row in &values {
            let width = row.len();
            row_width.get_or_insert(width);
            if width == 0 || row_width != Some(width) {
                return Err(SourceSemanticError {
                    code: "source-semantics/matrix-row-width",
                    message: "optional matrix rows require one common nonzero scalar width"
                        .to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            for value in row {
                inputs.push(match value {
                    Some(value) => self.conform_schema_draft(
                        *value,
                        &option,
                        syntax,
                        "source-semantics/incompatible-matrix-element-kind",
                        "optional matrix elements require one exact scalar kind",
                    )?,
                    None => self.constant_draft(
                        option.clone(),
                        ValueDataDraft::Option(OptionDraft {
                            present: false,
                            value: None,
                        }),
                    ),
                });
            }
        }
        let columns = row_width.expect("nonempty optional matrix has a row width");
        Ok(self.emit_with_schema_draft(
            "matrix/literal",
            inputs,
            SchemaDraft {
                dimension_parameters: option.dimension_parameters,
                body: SchemaBody::Matrix {
                    element: Box::new(option.body),
                    dimensions: vec![
                        DimensionExpr::Constant(values.len() as u64),
                        DimensionExpr::Constant(columns as u64),
                    ]
                    .into_boxed_slice(),
                },
            },
            syntax,
            "matrix",
            Some(format!("row-width={columns}")),
        ))
    }

    fn table(
        &mut self,
        table: &TableSyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let value = self.required(table.value(), table.syntax(), "a table presentation")?;
        let (mut headers, rows, syntax): (
            Vec<(String, Option<SchemaDraft>)>,
            Vec<Vec<ExpressionSyntax>>,
            SyntaxNode,
        ) = match value {
            TableValueSyntax::Fancy(value) => (
                value
                    .header()
                    .into_iter()
                    .flat_map(|header| header.fields())
                    .map(|field| {
                        let name =
                            self.required(field.name(), field.syntax(), "a table field name")?;
                        let schema = field
                            .annotation()
                            .map(|annotation| self.annotation_schema_draft(&annotation))
                            .transpose()?;
                        Ok((node_text(name.syntax())?, schema))
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?,
                value.rows().into_iter().map(|row| row.cells()).collect(),
                value.syntax().clone(),
            ),
            TableValueSyntax::Inline(value) => (
                value
                    .header()
                    .into_iter()
                    .flat_map(|header| header.fields())
                    .map(|field| {
                        let name =
                            self.required(field.name(), field.syntax(), "a table field name")?;
                        let annotation = self.required(
                            field.annotation(),
                            field.syntax(),
                            "a table field kind",
                        )?;
                        Ok((
                            node_text(name.syntax())?,
                            Some(self.annotation_schema_draft(&annotation)?),
                        ))
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?,
                value.rows().into_iter().map(|row| row.cells()).collect(),
                value.syntax().clone(),
            ),
            TableValueSyntax::Regular(value) => (
                value
                    .header()
                    .into_iter()
                    .flat_map(|header| header.fields())
                    .map(|field| {
                        let name =
                            self.required(field.name(), field.syntax(), "a table field name")?;
                        let annotation = self.required(
                            field.annotation(),
                            field.syntax(),
                            "a table field kind",
                        )?;
                        Ok((
                            node_text(name.syntax())?,
                            Some(self.annotation_schema_draft(&annotation)?),
                        ))
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?,
                value.rows().into_iter().map(|row| row.cells()).collect(),
                value.syntax().clone(),
            ),
        };
        if let Some(schema) = expected {
            if let SchemaBody::Table { columns, .. } = &schema.body {
                for (name, header) in &mut headers {
                    if header.is_none() {
                        *header = columns
                            .iter()
                            .find(|column| column.name == *name)
                            .map(|column| schema_component(schema, &column.schema));
                    }
                }
            }
        }
        let mut compiled_rows = Vec::new();
        let single_row = rows.len() == 1;
        for row in rows {
            compiled_rows.push(
                row.into_iter()
                    .enumerate()
                    .map(|(column, cell)| {
                        let expected = headers.get(column).and_then(|(_, schema)| schema.as_ref());
                        if single_row {
                            return self.expression_with_expected(&cell, expected.map(ExpectedSchema::Value))
                                .map(|(value, _)| (value, cell.syntax().clone()));
                        }
                        self.contextual_expression(
                            &cell,
                            expected,
                            "source-semantics/incompatible-table-field-kind",
                            "table field does not satisfy its kind annotation",
                        )
                        .map(|value| (value, cell.syntax().clone()))
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            );
        }
        self.assemble_table(headers, compiled_rows, syntax)
    }

    /// Both the document and the linked-module frontend supply cells in
    /// evaluation order. Packing and schema embedding use column order.
    fn assemble_table(
        &mut self,
        mut headers: Vec<(String, Option<SchemaDraft>)>,
        mut compiled_rows: Vec<Vec<(PendingValue, SyntaxNode)>>,
        syntax: SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let widths: Vec<_> = compiled_rows.iter().map(Vec::len).collect();
        if widths.iter().any(|&width| width != headers.len()) {
            return Err(SourceSemanticError {
                code: "source-semantics/table-row-width",
                message: "table row width does not match the declared header".to_owned(),
                anchor: SourceSemanticAnchor::for_node(&syntax),
            });
        }
        // A row of vectors under scalar headers constructs whole table columns. A
        // header declaring a matrix still denotes a single matrix-valued cell.
        if let [row] = compiled_rows.as_slice()
            && !row.is_empty()
            && row
                .iter()
                .all(|(v, _)| !matches!(v, PendingValue::UnresolvedEmpty(_)))
        {
            let drafts = row
                .iter()
                .map(|(v, _)| self.schema_draft_of(*v).map(|s| s.into_owned()))
                .collect::<Result<Vec<_>, _>>()?;
            if let Some(extent) = table_column_extent(&headers, &drafts, &syntax)? {
                let body = SchemaBody::Table {
                    columns: headers
                        .iter()
                        .map(|(name, kind)| SchemaField {
                            name: name.clone(),
                            schema: kind.as_ref().expect("validated table header").body.clone(),
                        })
                        .collect(),
                    rows: CardinalitySpec::Exact(extent),
                };
                return Ok(self.emit_with_schema_draft(
                    "core/composite-pack",
                    row.iter().map(|(v, _)| *v).collect(),
                    schema_component(&drafts[0], &body),
                    &syntax,
                    "table",
                    Some("column vectors".into()),
                ));
            }
        }
        for (index, (name, schema)) in headers.iter_mut().enumerate() {
            if schema.is_none() {
                *schema = Some(
                    self.first_concrete_schema(compiled_rows.iter().map(|row| row[index].0))?
                        .ok_or_else(|| SourceSemanticError {
                            code: "source-semantics/unresolved-table-column-kind",
                            message: format!(
                                "table field {name} has no value from which to infer its kind"
                            ),
                            anchor: SourceSemanticAnchor::for_node(&syntax),
                        })?,
                );
            }
            let expected = schema
                .as_ref()
                .expect("table column annotation or inference exists");
            for row in &mut compiled_rows {
                row[index].0 = self.conform_schema_draft(
                    row[index].0,
                    expected,
                    &row[index].1,
                    "source-semantics/incompatible-table-field-kind",
                    &format!("table field {name} does not satisfy its kind annotation"),
                )?;
            }
        }
        // Composite children follow declared column order, then row order.
        let inputs = (0..headers.len())
            .flat_map(|column| compiled_rows.iter().map(move |row| row[column].0))
            .collect::<Vec<_>>();
        let mut schema_parameters = Vec::new();
        let columns = headers
            .iter()
            .map(|(name, schema)| {
                let schema = embed_schema_draft(
                    schema.as_ref().expect("resolved table column"),
                    &mut schema_parameters,
                    SourceSemanticAnchor::for_node(&syntax),
                )?;
                Ok(SchemaField {
                    name: name.clone(),
                    schema,
                })
            })
            .collect::<Result<Vec<_>, SourceSemanticError>>()?;
        let schema_body = SchemaBody::Table {
            columns: columns.into_boxed_slice(),
            rows: CardinalitySpec::Exact(DimensionExpr::Constant(widths.len() as u64)),
        };
        let names = headers
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>();
        Ok(self.emit_with_schema_draft(
            "core/composite-pack",
            inputs,
            SchemaDraft {
                dimension_parameters: schema_parameters.into_boxed_slice(),
                body: schema_body,
            },
            &syntax,
            "table",
            Some(format!("headers={names:?};row-widths={widths:?}")),
        ))
    }

    fn map(
        &mut self,
        map: &MapSyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        if map.comprehension_bar().is_some() {
            return self.map_comprehension(map, expected);
        }
        let (key_context, value_context) = expected
            .and_then(|schema| match &schema.body {
                SchemaBody::Map { key, value, .. } => Some((
                    schema_component(schema, key),
                    schema_component(schema, value),
                )),
                _ => None,
            })
            .map_or((None, None), |(key, value)| (Some(key), Some(value)));
        let declarations = map.entries();
        let value_context = value_context.or_else(|| {
            count_map_literal(&declarations).then(|| builtin_schema_draft(BuiltinSchema::U64))
        });
        let mut entries = Vec::new();
        for entry in declarations {
            let key = self.required(entry.key(), entry.syntax(), "a map key")?;
            let value = self.required(entry.value(), entry.syntax(), "a map value")?;
            entries.push((
                self.contextual_expression(
                    &key,
                    key_context.as_ref(),
                    "source-semantics/incompatible-map-key-kind",
                    "map key does not satisfy its declared kind",
                )?,
                self.contextual_expression(
                    &value,
                    value_context.as_ref(),
                    "source-semantics/incompatible-map-value-kind",
                    "map value does not satisfy its declared kind",
                )?,
            ));
        }
        self.pack_map(entries, map.syntax())
    }

    fn pack_map(
        &mut self,
        mut entries: Vec<(PendingValue, PendingValue)>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let cardinality = entries.len() as u64;
        let key_schema = self
            .first_concrete_schema(entries.iter().map(|(key, _)| *key))?
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/unresolved-map-key-kind",
                message: "map literals require a concrete key kind".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;
        let value_schema = self
            .first_concrete_schema(entries.iter().map(|(_, value)| *value))?
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/unresolved-map-value-kind",
                message: "map literals require a concrete value kind".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;

        for (key, value) in &mut entries {
            *key = self.conform_dynamic_to_schema(*key, &key_schema, syntax)?;
            *value = self.conform_dynamic_to_schema(*value, &value_schema, syntax)?;
            if self.schema_draft_of(*key)? != key_schema {
                return Err(SourceSemanticError {
                    code: "source-semantics/incompatible-map-key-kind",
                    message: "map literal keys require one exact kind".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            if self.schema_draft_of(*value)? != value_schema {
                return Err(SourceSemanticError {
                    code: "source-semantics/incompatible-map-value-kind",
                    message: "map literal values require one exact kind".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        require_keyable_map_key(&key_schema.body, &key_schema.dimension_parameters, syntax)?;
        let mut parameters = Vec::new();
        let key = embed_schema_draft(
            &key_schema,
            &mut parameters,
            SourceSemanticAnchor::for_node(syntax),
        )?;
        let value = embed_schema_draft(
            &value_schema,
            &mut parameters,
            SourceSemanticAnchor::for_node(syntax),
        )?;
        let inputs = entries
            .into_iter()
            .flat_map(|(key, value)| [key, value])
            .collect();
        Ok(self.emit_with_schema_draft(
            "core/composite-pack",
            inputs,
            SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Map {
                    key: Box::new(key),
                    value: Box::new(value),
                    cardinality: CardinalitySpec::Exact(DimensionExpr::Constant(cardinality)),
                },
            },
            syntax,
            "map",
            None,
        ))
    }

    fn record(
        &mut self,
        record: &RecordSyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let mut members = Vec::new();
        for binding in record.bindings() {
            let name = self.required(binding.name(), binding.syntax(), "a record field name")?;
            let value = self.required(binding.value(), binding.syntax(), "a record field value")?;
            let name = node_text(name.syntax())?;
            let context = binding
                .annotation()
                .map(|annotation| self.annotation_schema_draft(&annotation))
                .transpose()?
                .or_else(|| {
                    expected.and_then(|schema| match &schema.body {
                        SchemaBody::Record(fields) => fields
                            .iter()
                            .find(|field| field.name == name)
                            .map(|field| schema_component(schema, &field.schema)),
                        _ => None,
                    })
                });
            let value = self.contextual_expression(
                &value,
                context.as_ref(),
                "source-semantics/incompatible-record-field-kind",
                &format!("record field {name} does not satisfy its kind annotation"),
            )?;
            members.push((name, value));
        }
        self.pack_record(members, record.syntax())
    }

    /// A record in a declaration and one assembled from graph edges embed
    /// each member's axes in the same field order and local dimension scope.
    fn record_schema(
        fields: impl IntoIterator<Item = Result<(String, PendingSchema), SourceSemanticError>>,
        syntax: &SyntaxNode,
    ) -> Result<SchemaDraft, SourceSemanticError> {
        let mut parameters = Vec::new();
        let mut members = Vec::new();
        for field in fields {
            let (name, value) = field?;
            members.push(SchemaField {
                name,
                schema: embed_schema_draft(
                    &value,
                    &mut parameters,
                    SourceSemanticAnchor::for_node(syntax),
                )?,
            });
        }
        Ok(annotation_shape_identity::fresh_record(SchemaDraft {
            dimension_parameters: parameters.into_boxed_slice(),
            body: SchemaBody::Record(members.into_boxed_slice()),
        }))
    }

    fn pack_record(
        &mut self,
        members: Vec<(String, PendingValue)>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let detail = members
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let mut inputs = Vec::with_capacity(members.len());
        let schema = Self::record_schema(
            members.into_iter().map(|(name, value)| {
                inputs.push(value);
                Ok((name, self.schema_draft_of(value)?))
            }),
            syntax,
        )?;
        Ok(self.emit_with_schema_draft(
            "core/composite-pack",
            inputs,
            schema,
            syntax,
            "record",
            Some(detail),
        ))
    }

    // Only closed keys can prove the literal's exact cardinality from their
    // values. Use the same key normalization as a live set/define, including
    // signed zero, before advertising that size to downstream operations.
    fn constant_set_keys(
        &self,
        inputs: &[PendingValue],
        element: &SchemaDraft,
    ) -> Option<Box<[ValueDataDraft]>> {
        let keys = inputs
            .iter()
            .map(|input| {
                let PendingValue::Constant(index) = *input else {
                    return None;
                };
                let value = &self.constants[index];
                (value.dynamic_payload.is_none() && value.embedded_constant.is_none())
                    .then(|| value.data.clone())
            })
            .collect::<Option<Vec<_>>>()?;
        let schema = element.finalize_ref().ok()?;
        let shape = schema.instantiate_shape(Box::new([])).ok()?;
        let mut builder = SchemaTableBuilder::new();
        builder.insert(schema).ok()?;
        let (schemas, _) = builder.finish().ok()?.into_parts();
        mech_core::snapshot::normalize_set_conversion_drafts_with_context(
            &element.body,
            keys.into_boxed_slice(),
            &shape,
            &SnapshotValidationContext::new(&schemas),
        )
        .ok()
    }

    fn empty_set(&mut self, schema: SchemaDraft) -> PendingValue {
        self.constant_draft(schema, ValueDataDraft::Set(Box::new([])))
    }

    fn set(
        &mut self,
        set: &SetSyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let context = expected.and_then(|schema| match &schema.body {
            SchemaBody::Set { element, .. } => Some(schema_component(schema, element)),
            _ => None,
        });
        let mut values = Vec::new();
        for item in set.items() {
            let value = self.contextual_expression(
                &item,
                context.as_ref(),
                "source-semantics/incompatible-set-element-kind",
                "set element does not satisfy its declared kind",
            )?;
            values.push((!matches!(value, PendingValue::UnresolvedEmpty(_))).then_some(value));
        }
        self.pack_set(values, set.syntax())
    }

    fn pack_set(
        &mut self,
        values: Vec<Option<PendingValue>>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let mut element = self
            .first_concrete_schema(values.iter().filter_map(|value| *value))?
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/unresolved-set-element-kind",
                message: "set literals require a concrete present element kind".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;
        let absent = values.iter().any(Option::is_none);
        if absent && !matches!(element.body, SchemaBody::Option(_)) {
            element.body = SchemaBody::Option(Box::new(element.body));
        }
        let mut inputs = Vec::new();
        for value in values {
            let input = match (value, absent) {
                (Some(value), true) => self.conform_schema_draft(
                    value,
                    &element,
                    syntax,
                    "source-semantics/incompatible-set-element-kind",
                    "optional set elements require one exact kind",
                )?,
                (None, true) => self.constant_draft(
                    element.clone(),
                    ValueDataDraft::Option(OptionDraft {
                        present: false,
                        value: None,
                    }),
                ),
                (Some(value), false) => self.conform_dynamic_to_schema(value, &element, syntax)?,
                (None, false) => unreachable!("absence selects an optional element"),
            };
            if self.schema_draft_of(input)? != element {
                return Err(SourceSemanticError {
                    code: "source-semantics/incompatible-set-element-kind",
                    message: "set literal elements require one exact kind".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            inputs.push(input);
        }
        require_keyable_set_element(&element.body, &element.dimension_parameters, syntax)?;
        let cardinality = if crate::artifact::is_u64_row_key(&element.body) {
            CardinalitySpec::Dynamic { upper_bound: None }
        } else if inputs.len() <= 1 {
            CardinalitySpec::Exact(DimensionExpr::Constant(inputs.len() as u64))
        } else if let Some(keys) = self.constant_set_keys(&inputs, &element) {
            if keys.len() != inputs.len() {
                inputs = keys
                    .into_vec()
                    .into_iter()
                    .map(|key| self.constant_draft(element.clone(), key))
                    .collect();
            }
            CardinalitySpec::Exact(DimensionExpr::Constant(inputs.len() as u64))
        } else {
            // Evaluate every live operand in source order. Equal keys can
            // collapse differently on each turn.
            CardinalitySpec::Dynamic {
                upper_bound: Some(DimensionExpr::Constant(inputs.len() as u64)),
            }
        };
        let mut parameters = Vec::new();
        let element = embed_schema_draft(
            &element,
            &mut parameters,
            SourceSemanticAnchor::for_node(syntax),
        )?;
        Ok(self.emit_with_schema_draft(
            "set/define",
            inputs,
            SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Set { element: Box::new(element), cardinality },
            },
            syntax,
            "set",
            None,
        ))
    }

    fn tuple(
        &mut self,
        tuple: &TupleSyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let source_items = tuple.items();
        let inputs = source_items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let context = if source_items.len() == 1 {
                    expected.cloned()
                } else {
                    expected.and_then(|schema| match &schema.body {
                        SchemaBody::Tuple(items) => {
                            items.get(index).map(|body| schema_component(schema, body))
                        }
                        _ => None,
                    })
                };
                self.contextual_expression(
                    item,
                    context.as_ref(),
                    "source-semantics/incompatible-tuple-item-kind",
                    "tuple item does not satisfy its declared kind",
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.pack_tuple(inputs, tuple.syntax())
    }

    fn pack_tuple(
        &mut self,
        inputs: Vec<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if let [value] = inputs.as_slice() {
            return Ok(*value);
        }
        let mut parameters = Vec::new();
        let items = inputs
            .iter()
            .map(|value| {
                embed_schema_draft(
                    self.schema_draft_of(*value)?.as_ref(),
                    &mut parameters,
                    SourceSemanticAnchor::for_node(syntax),
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(self.emit_with_schema_draft(
            "core/composite-pack",
            inputs,
            SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Tuple(items.into_boxed_slice()),
            },
            syntax,
            "tuple",
            None,
        ))
    }

    fn map_entry_yield(
        &mut self,
        entry: &MapEntrySyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let key = self.required(entry.key(), entry.syntax(), "a map key")?;
        let value = self.required(entry.value(), entry.syntax(), "a map value")?;
        let (key_kind, value_kind) = expected
            .and_then(|schema| match &schema.body {
                SchemaBody::Map { key, value, .. } => Some((
                    schema_component(schema, key),
                    schema_component(schema, value),
                )),
                _ => None,
            })
            .map_or((None, None), |(key, value)| (Some(key), Some(value)));
        let value_kind = value_kind.or_else(|| bare_unsigned_decimal(value.syntax())
            .is_some().then(|| builtin_schema_draft(BuiltinSchema::U64)));
        let key = self.contextual_expression(
            &key, key_kind.as_ref(), "source-semantics/incompatible-map-key-kind",
            "map key does not satisfy its declared kind",
        )?;
        let value = self.contextual_expression(
            &value, value_kind.as_ref(), "source-semantics/incompatible-map-value-kind",
            "map value does not satisfy its declared kind",
        )?;
        self.pack_tuple(vec![key, value], entry.syntax())
    }

    fn map_comprehension(
        &mut self,
        map: &MapSyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let syntax = map.syntax();
        let mut entries = map.entries().into_iter();
        let entry = self.required(entries.next(), syntax, "a map comprehension entry")?;
        let row = self.comprehension(
            syntax,
            comprehension::CollectionYield::MapEntry(entry),
            map.qualifiers(),
            "matrix/comprehension",
            expected.map(ExpectedSchema::Value),
        )?;
        let source = self.schema_draft_of(row)?;
        let SchemaBody::Matrix { element, .. } = &source.body else {
            return Err(SourceSemanticError {
                code: "source-semantics/unresolved-map-entry-kind",
                message: "map comprehension requires concrete entry kinds".into(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        };
        let pair = comprehension::canonical_component_schema_draft(&source, element, syntax)?;
        let SchemaBody::Tuple(fields) = pair.body else {
            return Err(internal(SourceSemanticAnchor::for_node(syntax), "map entry is not a pair".into()));
        };
        let [key, value] = fields.into_vec().try_into().map_err(|_|
            internal(SourceSemanticAnchor::for_node(syntax), "map entry is not a pair".into()))?;
        require_keyable_map_key(&key, &pair.dimension_parameters, syntax)?;
        let map_kind = SchemaDraft {
            body: SchemaBody::Map {
                key: Box::new(key),
                value: Box::new(value),
                cardinality: CardinalitySpec::Dynamic { upper_bound: None },
            },
            dimension_parameters: pair.dimension_parameters,
        };
        self.conform_schema_draft(
            row, &map_kind, syntax, "source-semantics/incompatible-map-entry-kind",
            "map entries do not satisfy their declared key and value kinds",
        )
    }

    /// Receive a resolved tag and an already converted payload. The same
    /// ordinal and schema apply to embedded constants and live graph edges.
    fn pack_tag(
        &mut self,
        tag: &ResolvedTag,
        payload: Option<PendingValue>,
        syntax: &SyntaxNode,
        name: &str,
    ) -> Result<PendingValue, SourceSemanticError> {
        let variant = match tag {
            ResolvedTag::Atom(key) => {
                let atom = self.constant_exact(SchemaBody::Atom(*key), ValueDataDraft::Atom);
                return match payload {
                    Some(value) => self.pack_tuple(vec![atom, value], syntax),
                    None => Ok(atom),
                };
            }
            ResolvedTag::Variant(variant) => variant,
        };
        let data = ValueDataDraft::Enum(EnumDraft {
            ordinal: variant.ordinal,
            payload: None,
        });
        let Some(value) = payload else {
            return Ok(self.constant_draft(variant.schema.clone(), data));
        };
        let value = match variant.payload.as_ref() {
            Some(body)
                if *body != SchemaBody::Dynamic && &self.schema_draft_of(value)?.body != body =>
            {
                self.conform_schema_draft(
                    value,
                    &SchemaDraft {
                        body: body.clone(),
                        dimension_parameters: Box::new([]),
                    },
                    syntax,
                    "source-semantics/incompatible-enum-payload",
                    "enum payload does not satisfy its declared kind",
                )?
            }
            _ => value,
        };
        if let PendingValue::Constant(index) = value {
            let embedded = self.constants.len();
            self.constants.push(PendingConstant {
                schema: variant.schema.clone().into(),
                data,
                dynamic_payload: None,
                embedded_constant: Some((
                    index,
                    matches!(variant.payload, Some(SchemaBody::Dynamic))
                        && !matches!(self.constants[index].schema.body, SchemaBody::Dynamic),
                )),
            });
            return Ok(PendingValue::Constant(embedded));
        }
        let ordinal = self.constant(
            BuiltinSchema::Index,
            ValueDataDraft::Index(u64::from(variant.ordinal) + 1),
        );
        Ok(self.emit_with_schema_draft(
            "core/enum-pack",
            vec![ordinal, value],
            variant.schema.clone(),
            syntax,
            "enum-constructor",
            Some(name.to_owned()),
        ))
    }

    fn tuple_struct(
        &mut self,
        tuple: &TupleStructSyntax,
        expected: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let name = self.required(tuple.name(), tuple.syntax(), "a tuple-structure name")?;
        let value = self.required(tuple.value(), tuple.syntax(), "a tuple-structure value")?;
        let variant_name = node_text(name.syntax())?;
        let tag = self.types.resolve_tag(
            &self.imported_enum_qualifiers,
            &variant_name,
            expected,
            tuple.syntax(),
            true,
        )?;
        if let Some(payload) = tag.payload() {
            let payload_schema = SchemaDraft {
                body: payload.clone(),
                dimension_parameters: Box::new([]),
            };
            let value = self.contextual_expression(
                &value,
                Some(&payload_schema),
                "source-semantics/incompatible-enum-payload",
                "enum payload does not satisfy its declared kind",
            )?;
            return self.pack_tag(&tag, Some(value), tuple.syntax(), &variant_name);
        }
        let context = expected.and_then(|schema| match &schema.body {
            SchemaBody::Tuple(items) if items.len() == 2 => {
                Some(schema_component(schema, &items[1]))
            }
            _ => None,
        });
        let value = self.contextual_expression(
            &value,
            context.as_ref(),
            "source-semantics/incompatible-tuple-struct-kind",
            "tuple-structure payload does not satisfy its declared kind",
        )?;
        self.pack_tag(&tag, Some(value), tuple.syntax(), &variant_name)
    }

    fn slice(&mut self, slice: &SliceSyntax) -> Result<PendingValue, SourceSemanticError> {
        let stem = self.required(slice.stem(), slice.syntax(), "a slice stem")?;
        let stem = match stem {
            SliceStemSyntax::Identifier(value) => self.value_for_name_node(value.syntax())?,
            SliceStemSyntax::Context(value) => {
                let input = self.input_for_name(self.context_path(&value)?, value.syntax())?;
                self.read_context_payload(value.syntax(), input)?
            }
            // The selected result's expectation does not describe its base.
            // Lower the base once through the ordinary factor/catalog path.
            SliceStemSyntax::Value(value) => self.factor_value_with_expected(value, None)?,
        };
        let subscripts = self.required(slice.subscripts(), slice.syntax(), "subscripts")?;
        let mut value = stem;
        for item in subscripts.items() {
            value = self.select(value, &item)?;
        }
        Ok(value)
    }

    fn select(
        &mut self,
        source: PendingValue,
        item: &SubscriptItemSyntax,
    ) -> Result<PendingValue, SourceSemanticError> {
        let selectors = match item {
            SubscriptItemSyntax::Bracket(value) => value.values(),
            SubscriptItemSyntax::Brace(value) => value.values(),
            SubscriptItemSyntax::Dot(value) => {
                let field =
                    self.required(value.identifier(), value.syntax(), "a selected field")?;
                let name = node_text(field.syntax())?;
                return self.select_field(source, &name, item.syntax());
            }
            SubscriptItemSyntax::DotInteger(value) => {
                let integer =
                    self.required(value.integer(), value.syntax(), "a selected ordinal")?;
                let text = canonical_numeric_text(integer.syntax())?;
                let suffix = integer_literal_suffix(&integer)?;
                let (schema, data) = decode_number(&text, None, suffix).ok_or_else(|| {
                    missing_kind_child(value.syntax(), "a valid selected ordinal")
                })?;
                let selector = self.constant(schema, data);
                return self.select_values(source, vec![Some(selector)], item.syntax());
            }
            SubscriptItemSyntax::Swizzle(value) => {
                let names = value
                    .identifiers()
                    .map(|name| node_text(name.syntax()))
                    .collect::<Result<Vec<_>, _>>()?;
                return self.select_fields(source, &names, item.syntax());
            }
        };
        let selectors = self.subscript_values(source, &selectors)?;
        self.select_values(source, selectors, item.syntax())
    }

    fn select_fields(
        &mut self,
        source: PendingValue,
        names: &[String],
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let inputs = names
            .iter()
            .map(|name| self.select_field(source, name, syntax))
            .collect::<Result<_, _>>()?;
        self.pack_tuple(inputs, syntax)
    }

    fn field_key(&mut self, name: &str) -> PendingValue {
        self.constant_exact(
            SchemaBody::Id,
            ValueDataDraft::Id(mech_core::hash_str(name)),
        )
    }

    fn select_field(
        &mut self,
        source: PendingValue,
        name: &str,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.project_field(source, name, syntax)
            .map(|(value, _)| value)
    }

    fn project_field(
        &mut self,
        source: PendingValue,
        name: &str,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, PendingValue), SourceSemanticError> {
        let mut schema = self.schema_draft_of(source)?.into_owned();
        let body = match &schema.body {
            SchemaBody::Record(fields) => fields
                .iter()
                .find(|field| field.name == name)
                .map(|field| field.schema.clone()),
            SchemaBody::Table { columns, rows } => {
                let element = columns
                    .iter()
                    .find(|column| column.name == name)
                    .map(|column| column.schema.clone());
                let rows = match rows {
                    CardinalitySpec::Exact(rows) => rows.clone(),
                    CardinalitySpec::Dynamic { upper_bound } => {
                        let id =
                            DimensionParameterId::new(schema.dimension_parameters.len() as u32);
                        let mut parameters = schema.dimension_parameters.into_vec();
                        parameters.push(DimensionParameterDeclaration {
                            id,
                            origin: DimensionParameterOrigin::Inferred,
                            lifetime: DimensionLifetime::Turn,
                            lower_bound: DimensionExpr::Constant(0),
                            upper_bound: upper_bound.clone(),
                        });
                        schema.dimension_parameters = parameters.into_boxed_slice();
                        DimensionExpr::Parameter(id)
                    }
                };
                element.map(|element| SchemaBody::Matrix {
                    element: Box::new(element),
                    dimensions: vec![rows, DimensionExpr::Constant(1)].into_boxed_slice(),
                })
            }
            SchemaBody::Dynamic => Some(SchemaBody::Dynamic),
            _ => None,
        }
        .ok_or_else(|| SourceSemanticError {
            code: "source-semantics/unknown-selected-field",
            message: format!("source has no field {name}"),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })?;
        let selector = self.field_key(name);
        let value = self.emit_with_schema_draft(
            "access/column",
            vec![source, selector],
            SchemaDraft {
                body,
                ..schema.into()
            },
            syntax,
            "slice",
            None,
        );
        Ok((value, selector))
    }

    /// Use the columns of this exact table version. Every projected cell in
    /// a row shares the same one-based selector, including a live ordinal.
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    fn table_columns<'a>(
        &mut self,
        table: PendingValue,
        names: impl Iterator<Item = &'a str>,
        syntax: &SyntaxNode,
    ) -> Result<Vec<PendingValue>, SourceSemanticError> {
        names
            .map(|name| self.select_field(table, name, syntax))
            .collect()
    }

    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    fn select_table_cells(
        &mut self,
        columns: &[PendingValue],
        row: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<Vec<PendingValue>, SourceSemanticError> {
        columns
            .iter()
            .map(|&column| self.select_values(column, vec![Some(row)], syntax))
            .collect()
    }

    fn select_values(
        &mut self,
        source: PendingValue,
        selectors: Vec<Option<PendingValue>>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let selection = self.prepare_selection(source, selectors, syntax)?;
        Ok(self.emit_selection(selection, syntax))
    }

    fn emit_selection(&mut self, selection: PendingSelection, syntax: &SyntaxNode) -> PendingValue {
        match selection.operation {
            Some(operation) => self.emit_with_schema_draft(
                operation,
                selection.inputs,
                selection.schema,
                syntax,
                "slice",
                None,
            ),
            None => selection.inputs[0],
        }
    }

    fn coordinate_pair_selector(
        &self,
        selectors: &[Option<PendingValue>],
    ) -> Result<Option<PendingValue>, SourceSemanticError> {
        let [Some(selector)] = selectors else {
            return Ok(None);
        };
        Ok(mech_core::selector::is_coordinate_pair_selector_schema(
            &self.schema_draft_of(*selector)?.body,
        )
        .then_some(*selector))
    }

    fn lower_coordinate_selector(
        &mut self,
        source: PendingValue,
        selectors: Vec<Option<PendingValue>>,
        syntax: &SyntaxNode,
    ) -> Result<Vec<Option<PendingValue>>, SourceSemanticError> {
        if !matches!(&self.schema_draft_of(source)?.body, SchemaBody::Matrix { dimensions, .. }
            if dimensions.len() == 2)
        {
            return Ok(selectors);
        }
        let Some(pairs) = self.coordinate_pair_selector(&selectors)? else {
            return Ok(selectors);
        };
        let mut schema = self.schema_draft_of(pairs)?.into_owned();
        let SchemaBody::Matrix { element, .. } = &mut schema.body else {
            unreachable!("coordinate selectors are matrices")
        };
        **element = SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64);
        let indices = self.emit_with_schema_draft(
            "access/coordinate-indices",
            vec![source, pairs],
            schema,
            syntax,
            "coordinate-selector",
            None,
        );
        Ok(vec![Some(indices)])
    }

    fn prepare_selection(
        &mut self,
        source: PendingValue,
        selectors: Vec<Option<PendingValue>>,
        syntax: &SyntaxNode,
    ) -> Result<PendingSelection, SourceSemanticError> {
        let selectors = self.lower_coordinate_selector(source, selectors, syntax)?;
        let (operation, selected, schema) =
            self.prepare_selection_schema(self.schema_draft_of(source)?, selectors, syntax)?;
        let mut inputs = vec![source];
        inputs.extend(selected);
        Ok(PendingSelection {
            operation,
            inputs,
            schema,
        })
    }

    fn prepare_selection_schema(
        &mut self,
        source: PendingSchema,
        selectors: Vec<Option<PendingValue>>,
        syntax: &SyntaxNode,
    ) -> Result<(Option<&'static str>, Vec<PendingValue>, SchemaDraft), SourceSemanticError> {
        if selectors.is_empty() || selectors.len() > 2 {
            return Err(SourceSemanticError {
                code: "source-semantics/invalid-selection-arity",
                message: "selection requires one or two selectors".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        if selectors.len() == 2 && selectors.iter().all(Option::is_none) {
            return Ok((None, Vec::new(), source.into_owned()));
        }
        let mut parameters = Vec::new();
        let body = embed_schema_draft(
            &source,
            &mut parameters,
            SourceSemanticAnchor::for_node(syntax),
        )?;
        if matches!(body, SchemaBody::String) && matches!(selectors.as_slice(), [None]) {
            return Ok((None, Vec::new(), source.into_owned()));
        }
        if let SchemaBody::Table { columns, rows } = &body {
            if selectors.iter().all(Option::is_none) {
                return Ok((None, Vec::new(), source.into_owned()));
            }
            if selectors.len() == 2 && selectors[1].is_some() {
                return Err(SourceSemanticError {
                    code: "source-semantics/incompatible-selection-kind",
                    message: "table row selection preserves all named columns".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            let selected = selectors[0].expect("nonempty table row selector");
            let selector = embed_schema_draft(
                self.schema_draft_of(selected)?.as_ref(),
                &mut parameters,
                SourceSemanticAnchor::for_node(syntax),
            )?;
            let cardinality = match selector {
                SchemaBody::Matrix { element, .. } if element.as_ref() == &SchemaBody::Bool => {
                    // The source's current turn parameter is not observable
                    // from a filtered population. Retain closed bounds only;
                    // the selector still checks the full actual row count.
                    let upper_bound = match rows {
                        CardinalitySpec::Exact(count @ DimensionExpr::Constant(_)) => {
                            Some(count.clone())
                        }
                        CardinalitySpec::Dynamic {
                            upper_bound: Some(count @ DimensionExpr::Constant(_)),
                        } => Some(count.clone()),
                        _ => None,
                    };
                    CardinalitySpec::Dynamic { upper_bound }
                }
                SchemaBody::Matrix {
                    element,
                    dimensions,
                } if mech_core::is_positional_selector_schema(&element) => {
                    CardinalitySpec::Exact(DimensionExpr::Multiply(dimensions))
                }
                scalar if mech_core::is_positional_selector_schema(&scalar) => {
                    CardinalitySpec::Exact(DimensionExpr::Constant(1))
                }
                _ => {
                    return Err(SourceSemanticError {
                        code: "source-semantics/incompatible-selection-kind",
                        message: "table rows require a positional selector or Boolean mask"
                            .to_owned(),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
            };
            return Ok((
                Some("access/rows"),
                vec![selected],
                SchemaDraft {
                    body: SchemaBody::Table {
                        columns: columns.clone(),
                        rows: cardinality,
                    },
                    dimension_parameters: parameters.into_boxed_slice(),
                },
            ));
        }
        let mut inputs = Vec::new();
        let mut counts = Vec::new();
        let mut scalar = Vec::new();
        for (selector_ordinal, selector) in selectors.iter().enumerate() {
            match selector {
                None => {
                    counts.push(None);
                    scalar.push(false);
                }
                Some(value) => {
                    let selector = embed_schema_draft(
                        self.schema_draft_of(*value)?.as_ref(),
                        &mut parameters,
                        SourceSemanticAnchor::for_node(syntax),
                    )?;
                    let positional = |schema: &SchemaBody| {
                        mech_core::is_positional_selector_schema(schema)
                            || matches!(schema, SchemaBody::Matrix { element, .. }
                                if mech_core::is_positional_selector_schema(element)
                                    || element.as_ref() == &SchemaBody::Bool)
                    };
                    let compatible = match &body {
                        SchemaBody::Matrix { .. } | SchemaBody::String => positional(&selector),
                        SchemaBody::Tuple(_) => mech_core::is_positional_selector_schema(&selector),
                        SchemaBody::Map { key, .. } => {
                            selectors.len() == 1 && key.as_ref() == &selector
                        }
                        SchemaBody::Dynamic => true,
                        _ => false,
                    };
                    if !compatible {
                        return Err(SourceSemanticError {
                            code: "source-semantics/incompatible-selection-kind",
                            message: "selector kind does not support this source selection"
                                .to_owned(),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        });
                    }
                    let map_key = matches!(&body, SchemaBody::Map { .. });
                    let logical = !map_key
                        && matches!(&selector, SchemaBody::Matrix { element, .. } if element.as_ref() == &SchemaBody::Bool);
                    let (count, is_scalar) = match selector {
                        _ if map_key => (DimensionExpr::Constant(1), true),
                        SchemaBody::Matrix { dimensions, .. } => {
                            (DimensionExpr::Multiply(dimensions), false)
                        }
                        _ => (DimensionExpr::Constant(1), !logical),
                    };
                    // The mask's length must still match the source axis.
                    // Only an immutable mask proves its result population.
                    let count = if logical && let Some(population) = self.mask_population(*value) {
                        DimensionExpr::Constant(population)
                    } else if logical {
                        let upper_bound = match &body {
                            SchemaBody::Matrix { dimensions, .. } if dimensions.len() == 2 => {
                                if selectors.len() == 1 {
                                    DimensionExpr::Multiply(dimensions.clone())
                                } else {
                                    dimensions[selector_ordinal].clone()
                                }
                            }
                            _ => count,
                        };
                        let id = DimensionParameterId::new(parameters.len() as u32);
                        parameters.push(DimensionParameterDeclaration {
                            id,
                            origin: DimensionParameterOrigin::Inferred,
                            lifetime: DimensionLifetime::Turn,
                            lower_bound: DimensionExpr::Constant(0),
                            upper_bound: mech_core::normalize_dimension(&upper_bound, 0).ok(),
                        });
                        DimensionExpr::Parameter(id)
                    } else {
                        count
                    };
                    counts.push(Some(count));
                    scalar.push(is_scalar);
                    inputs.push(*value);
                }
            }
        }
        let name = match selectors.as_slice() {
            [Some(_), None] => "access/rows",
            [None, Some(_)] => "access/columns",
            [Some(_), Some(_)] if !scalar.iter().all(|scalar| *scalar) => "access/rectangle",
            _ if scalar.iter().all(|scalar| *scalar) => "access/scalar",
            _ => "access/range",
        };
        let output = match body {
            SchemaBody::Matrix {
                element,
                dimensions,
            } if dimensions.len() == 2 => {
                if scalar.iter().all(|scalar| *scalar) {
                    *element
                } else {
                    let dimensions = if selectors.len() == 1 {
                        vec![
                            counts[0]
                                .clone()
                                .unwrap_or_else(|| DimensionExpr::Multiply(dimensions)),
                            DimensionExpr::Constant(1),
                        ]
                    } else {
                        counts
                            .into_iter()
                            .zip(dimensions.iter())
                            .map(|(count, source)| count.unwrap_or_else(|| source.clone()))
                            .collect()
                    };
                    SchemaBody::Matrix {
                        element,
                        dimensions: dimensions.into_boxed_slice(),
                    }
                }
            }
            SchemaBody::Dynamic => SchemaBody::Dynamic,
            SchemaBody::String => SchemaBody::String,
            SchemaBody::Map { value, .. } => *value,
            SchemaBody::Tuple(items) if selectors.len() == 1 && scalar[0] => {
                let selected = self
                    .constant_selection_ordinal(selectors[0].expect("nonempty scalar selector"))
                    .and_then(|ordinal| ordinal.checked_sub(1))
                    .and_then(|ordinal| usize::try_from(ordinal).ok())
                    .and_then(|ordinal| items.get(ordinal).cloned());
                selected.or_else(|| items.first().filter(|first| items.iter().all(|item| item == *first)).cloned())
                    .ok_or_else(|| SourceSemanticError {
                        code: "source-semantics/unresolved-tuple-selection-kind",
                        message: "a heterogeneous tuple requires a valid constant ordinal to determine its selected kind".to_owned(),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    })?
            }
            _ => {
                return Err(SourceSemanticError {
                    code: "source-semantics/invalid-selection-source",
                    message: "source kind does not support this selection".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        };
        Ok((
            Some(name),
            inputs,
            SchemaDraft {
                body: output,
                dimension_parameters: parameters.into_boxed_slice(),
            },
        ))
    }

    /// Only an immutable boolean producer proves the selected population.
    /// State initializers are not evidence for subsequent turns.
    fn mask_population(&self, mask: PendingValue) -> Option<u64> {
        let PendingValue::Constant(index) = mask else {
            return None;
        };
        let ValueDataDraft::Matrix(cells) = &self.constants[index].data else {
            return None;
        };
        cells.iter().try_fold(0_u64, |count, cell| match cell {
            ValueDataDraft::Bool(keep) => count.checked_add(u64::from(*keep)),
            _ => None,
        })
    }

    fn constant_selection_ordinal(&self, value: PendingValue) -> Option<u64> {
        mech_core::canonical_positional_ordinal(self.constant_value(value)?.data()).ok()
    }

    fn constant_value(&self, value: PendingValue) -> Option<Value> {
        let PendingValue::Constant(index) = value else {
            return None;
        };
        if self.constants[index].dynamic_payload.is_some()
            || self.constants[index].embedded_constant.is_some()
        {
            return None;
        }
        let mut schemas = SchemaTableBuilder::new();
        let pending = schemas
            .insert(self.schema_draft_of(value).ok()?.finalize().ok()?)
            .ok()?;
        let build = schemas.finish().ok()?;
        let schema = build.resolve(pending).ok()?;
        let (schemas, _) = build.into_parts();
        let value = ValueDraft {
            schema,
            shape_values: Box::new([]),
            data: self.constants[index].data.clone(),
        }
        .finalize(&SnapshotValidationContext::new(&schemas))
        .ok()?;
        Some(value)
    }

    fn set_comprehension(
        &mut self,
        value: &SetComprehensionSyntax,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.comprehension(
            value.syntax(),
            comprehension::CollectionYield::Expression(value.value()),
            value.qualifiers(),
            "set/comprehension",
            None,
        )
    }

    fn matrix_comprehension(
        &mut self,
        value: &MatrixComprehensionSyntax,
        expected: Option<ExpectedSchema<'_>>,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.comprehension(
            value.syntax(),
            comprehension::CollectionYield::Expression(value.value()),
            value.qualifiers(),
            "matrix/comprehension",
            expected,
        )
    }

    fn fsm_pipe(&mut self, pipe: &FsmPipeSyntax) -> Result<PendingValue, SourceSemanticError> {
        if let Some(value) = self.inline_document_fsm(pipe)? {
            return Ok(value);
        }
        let instance = self.required(pipe.instance(), pipe.syntax(), "an FSM instance")?;
        let name = self.required(instance.name(), instance.syntax(), "an FSM name")?;
        let mut inputs = Vec::new();
        let mut arguments = Vec::new();
        if let Some(argument_list) = instance.arguments() {
            for argument in argument_list.arguments() {
                let argument_anchor = SourceSemanticAnchor::for_node(argument.syntax());
                let (name, value) = match argument {
                    AnyCallArgumentSyntax::Positional(argument) => (
                        None,
                        self.required(
                            argument.value(),
                            argument.syntax(),
                            "an FSM argument value",
                        )?,
                    ),
                    AnyCallArgumentSyntax::Bound(argument) => {
                        let name = self.required(
                            argument.name(),
                            argument.syntax(),
                            "an FSM argument name",
                        )?;
                        (
                            Some(node_text(name.syntax())?),
                            self.required(
                                argument.value(),
                                argument.syntax(),
                                "an FSM argument value",
                            )?,
                        )
                    }
                };
                let input = u16::try_from(inputs.len()).map_err(|_| SourceSemanticError {
                    code: "source-semantics/fsm-input-count-exhausted",
                    message: "FSM inputs exceed artifact identity space".to_owned(),
                    anchor: argument_anchor,
                })?;
                inputs.push(self.expression(&value)?.0);
                arguments.push(crate::FsmArgument { name, input });
            }
        }
        let mut stages = Vec::new();
        for stage in pipe.stages() {
            let (value, kind) = match stage {
                FsmStageSyntax::State(value) => (
                    self.required(value.value(), value.syntax(), "an FSM transition value")?,
                    crate::FsmStageKind::State,
                ),
                FsmStageSyntax::Async(value) => (
                    self.required(value.value(), value.syntax(), "an FSM transition value")?,
                    crate::FsmStageKind::Async,
                ),
                FsmStageSyntax::Output(value) => (
                    self.required(value.value(), value.syntax(), "an FSM output value")?,
                    crate::FsmStageKind::Output,
                ),
            };
            let pattern = self.required(value.pattern(), value.syntax(), "an FSM value pattern")?;
            self.record_fsm_pattern(&pattern)?;
            let value = self.fsm_value(&pattern, &mut inputs)?;
            stages.push(crate::FsmStage { kind, value });
        }
        let machine = node_text(name.syntax())?;
        let detail = format!(
            "{}({})",
            machine,
            arguments
                .iter()
                .map(|argument| argument.name.as_deref().unwrap_or_default())
                .collect::<Vec<_>>()
                .join(",")
        );
        let index = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Fsm(crate::FsmDeclaration {
                machine: machine.clone(),
                arguments: arguments.into_boxed_slice(),
                stages: stages.into_boxed_slice(),
            }),
            inferable_projection: false,
            inputs,
            schema: builtin_schema_draft(BuiltinSchema::Dynamic).into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: "source/fsm".to_owned(),
                role: "fsm",
                detail: Some(detail),
                anchor: SourceSemanticAnchor::for_node(pipe.syntax()),
            },
        });
        Ok(PendingValue::Node(index))
    }

    fn record_fsm_pattern(&mut self, pattern: &PatternSyntax) -> Result<(), SourceSemanticError> {
        self.patterns.push(SourceSemanticPattern {
            source: node_text(pattern.syntax())?,
            // FSM stage syntax reuses the pattern shape, but its leaves are
            // value reads rather than declarations.
            bindings: Box::new([]),
            anchor: SourceSemanticAnchor::for_node(pattern.syntax()),
        });
        Ok(())
    }

    fn fsm_value(
        &mut self,
        pattern: &PatternSyntax,
        inputs: &mut Vec<PendingValue>,
    ) -> Result<crate::FsmValue, SourceSemanticError> {
        let value = self.required(pattern.value(), pattern.syntax(), "an FSM value")?;
        let leaf = |value: PendingValue,
                    inputs: &mut Vec<PendingValue>|
         -> Result<crate::FsmValue, SourceSemanticError> {
            let input = u16::try_from(inputs.len()).map_err(|_| SourceSemanticError {
                code: "source-semantics/fsm-input-count-exhausted",
                message: "FSM inputs exceed artifact identity space".to_owned(),
                anchor: SourceSemanticAnchor::for_node(pattern.syntax()),
            })?;
            inputs.push(value);
            Ok(crate::FsmValue::Input(input))
        };
        Ok(match value {
            PatternValueSyntax::Expression(expression) => {
                let value = self.expression(&expression)?.0;
                leaf(value, inputs)?
            }
            PatternValueSyntax::Tuple(tuple) => crate::FsmValue::Tuple(
                tuple
                    .items()
                    .iter()
                    .map(|item| self.fsm_value(item, inputs))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ),
            PatternValueSyntax::Array(array) => crate::FsmValue::Array(
                array
                    .elements()
                    .iter()
                    .map(|item| {
                        let pattern =
                            self.required(item.pattern(), item.syntax(), "an FSM array value")?;
                        self.fsm_value(&pattern, inputs)
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ),
            PatternValueSyntax::AtomStruct(value) => crate::FsmValue::AtomStruct {
                name: node_text(
                    self.required(value.name(), value.syntax(), "an FSM atom-structure name")?
                        .syntax(),
                )?,
                items: value
                    .items()
                    .iter()
                    .map(|item| self.fsm_value(item, inputs))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            },
            PatternValueSyntax::TupleStruct(value) => crate::FsmValue::TupleStruct {
                name: node_text(
                    self.required(value.name(), value.syntax(), "an FSM tuple-structure name")?
                        .syntax(),
                )?,
                items: value
                    .items()
                    .iter()
                    .map(|item| self.fsm_value(item, inputs))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            },
            PatternValueSyntax::Wildcard(value) => {
                return Err(SourceSemanticError {
                    code: "source-semantics/invalid-fsm-value",
                    message: "wildcards cannot construct FSM values".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(value.syntax()),
                });
            }
        })
    }

    fn input_for_node(&mut self, node: &SyntaxNode) -> Result<PendingValue, SourceSemanticError> {
        let name = node_text(node)?;
        if let Some(value) = self.bindings.get(&name).copied() {
            return self.read_document_binding(value, node);
        }
        self.require_function_local_binding(&name, node)?;
        self.input_for_name(name, node)
    }

    fn input_for_name(
        &mut self,
        name: String,
        node: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if let Some(index) = self.input_by_name.get(&name) {
            return Ok(PendingValue::Input(*index));
        }
        let index = u32::try_from(self.inputs.len()).map_err(|_| SourceSemanticError {
            code: "source-semantics/input-identity-exhausted",
            message: "canonical input count exceeds SourceProgram identity space".to_owned(),
            anchor: SourceSemanticAnchor::for_node(node),
        })?;
        let schema = self
            .input_schema_overrides
            .get(&name)
            .or_else(|| self.input_declarations.get(&name))
            .cloned()
            .unwrap_or_else(dynamic_schema_draft);
        self.input_by_name.insert(name.clone(), index);
        self.inputs.push(PendingInput {
            name,
            schema: schema.into(),
            anchor: SourceSemanticAnchor::for_node(node),
        });
        Ok(PendingValue::Input(index))
    }

    fn value_for_name_node(
        &mut self,
        node: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.input_for_node(node)
    }

    fn first_concrete_schema(
        &self,
        values: impl IntoIterator<Item = PendingValue>,
    ) -> Result<Option<SchemaDraft>, SourceSemanticError> {
        for value in values {
            let schema = self.schema_draft_of(value)?;
            if !matches!(schema.body, SchemaBody::Dynamic) {
                return Ok(Some(schema.into()));
            }
        }
        Ok(None)
    }

    fn schema_of(&self, value: PendingValue) -> Result<Option<BuiltinSchema>, SourceSemanticError> {
        Ok(builtin_schema_for_body(&self.schema_draft(value)?.body))
    }

    fn schema_draft(&self, value: PendingValue) -> Result<&SchemaDraft, SourceSemanticError> {
        Ok(match value.resolved()? {
            PendingValue::Constant(index) => &self.constants[index].schema,
            PendingValue::Input(index) | PendingValue::LexicalInput(index) => {
                &self.inputs[index as usize].schema
            }
            PendingValue::State(index) => {
                &self.nodes[self.states[index as usize].producer_node as usize].schema
            }
            PendingValue::Node(index) => &self.nodes[index as usize].schema,
            PendingValue::UnresolvedEmpty(_) => unreachable!("resolved above"),
        })
    }

    fn schema_draft_of(&self, value: PendingValue) -> Result<PendingSchema, SourceSemanticError> {
        Ok(match value.resolved()? {
            PendingValue::Constant(index) => &self.constants[index].schema,
            PendingValue::Input(index) | PendingValue::LexicalInput(index) => {
                &self.inputs[index as usize].schema
            }
            PendingValue::State(index) => {
                &self.nodes[self.states[index as usize].producer_node as usize].schema
            }
            PendingValue::Node(index) => &self.nodes[index as usize].schema,
            PendingValue::UnresolvedEmpty(_) => unreachable!("resolved above"),
        }
        .clone())
    }

    fn promote_operands(
        &mut self,
        lhs: PendingValue,
        rhs: PendingValue,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, PendingValue, Option<BuiltinSchema>), SourceSemanticError> {
        let lhs_schema = self.schema_of(lhs)?;
        let rhs_schema = self.schema_of(rhs)?;
        let (Some(lhs_kind), Some(rhs_kind)) = (
            lhs_schema.and_then(builtin_kind),
            rhs_schema.and_then(builtin_kind),
        ) else {
            return Ok((lhs, rhs, None));
        };
        let lhs_type = resolved_builtin_type(lhs_kind, syntax)?;
        let rhs_type = resolved_builtin_type(rhs_kind, syntax)?;
        let Some(plan) = plan_numeric_promotion(&lhs_type, &rhs_type)
            .map_err(|error| internal(SourceSemanticAnchor::for_node(syntax), error.to_string()))?
        else {
            if is_numeric(lhs_kind) && is_numeric(rhs_kind) && lhs_kind != rhs_kind {
                return Err(SourceSemanticError {
                    code: "source-semantics/numeric-promotion-failed",
                    message: format!(
                        "{} and {} have no lossless numeric promotion",
                        lhs_kind.canonical_name(),
                        rhs_kind.canonical_name()
                    ),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            return Ok((lhs, rhs, None));
        };
        let result_kind = builtin_kind_from_resolved(&plan.result).ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "numeric promotion returned a non-scalar result".to_owned(),
            )
        })?;
        let result_schema = builtin_schema(result_kind).ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "numeric promotion returned an unsupported scalar result".to_owned(),
            )
        })?;
        let lhs = self.apply_conversion(lhs, result_schema, &plan.left, syntax)?;
        let rhs = self.apply_conversion(rhs, result_schema, &plan.right, syntax)?;
        Ok((lhs, rhs, Some(result_schema)))
    }

    fn apply_conversion(
        &mut self,
        value: PendingValue,
        target: BuiltinSchema,
        plan: &mech_core::ConversionPlan,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if self.schema_of(value)? == Some(target) {
            return Ok(value);
        }
        if let PendingValue::Constant(index) = value
            && self.constants[index].dynamic_payload.is_none()
            && self.constants[index].embedded_constant.is_none()
        {
            let data = execute_conversion_draft(self.constants[index].data.clone(), &plan.step)
                .map_err(|error| SourceSemanticError {
                    code: "source-semantics/constant-conversion-failed",
                    message: error.to_string(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                })?;
            self.check_finite_literal(&data, syntax)?;
            return Ok(self.constant(target, data));
        }
        let result = self.emit(
            "convert/kind",
            vec![value],
            target,
            syntax,
            "implicit-conversion",
            Some(format!(
                "target={}",
                builtin_kind(target).unwrap().canonical_name()
            )),
        );
        if target == BuiltinSchema::F32 {
            return self.require_finite(result, syntax);
        }
        Ok(result)
    }

    fn apply_resolved_conversion(
        &mut self,
        value: PendingValue,
        plan: &mech_core::ConversionPlan,
        declared_target: Option<&SchemaDraft>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if let Some(target_schema) = builtin_kind_from_resolved(&plan.target).and_then(builtin_schema) {
            return self.apply_conversion(value, target_schema, plan, syntax);
        }
        let source = self.schema_draft_of(value)?;
        let target = match declared_target {
            Some(declared) => declared.clone(),
            None => schema_draft_from_resolved(
                &plan.target,
                SourceSemanticAnchor::for_node(syntax),
                &[source.clone()],
            )?,
        };
        if source == target {
            return Ok(value);
        }
        let operation = if plan.step.contains_matrix_to_map() {
            if plan.step.contains_checked_narrowing() {
                "convert/checked-map"
            } else {
                "convert/map"
            }
        } else if plan.step.contains_matrix_to_set() {
            "convert/set"
        } else {
            "convert/kind"
        };
        Ok(self.emit_with_schema_draft(
            operation,
            vec![value],
            target,
            syntax,
            "implicit-conversion",
            Some(format!("target={}", plan.target.semantic_name())),
        ))
    }

    fn conform_value(
        &mut self,
        value: PendingValue,
        expected: BuiltinSchema,
        syntax: &SyntaxNode,
        code: &'static str,
        message: &str,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.conform_schema_draft(
            value,
            &builtin_schema_draft(expected),
            syntax,
            code,
            message,
        )
    }

    /// Box a payload after its checked store. Presence introduces no
    /// additional numeric or shape inference.
    fn wrap_present(
        &mut self,
        value: PendingValue,
        expected: &SchemaDraft,
        syntax: &SyntaxNode,
    ) -> PendingValue {
        let SchemaBody::Option(payload) = &expected.body else {
            unreachable!()
        };
        if let PendingValue::Constant(index) = value {
            let wrap_dynamic = matches!(payload.as_ref(), SchemaBody::Dynamic)
                && !matches!(self.constants[index].schema.body, SchemaBody::Dynamic);
            let embedded = self.constants.len();
            self.constants.push(PendingConstant {
                schema: expected.clone().into(),
                data: ValueDataDraft::Option(OptionDraft {
                    present: true,
                    value: None,
                }),
                dynamic_payload: None,
                embedded_constant: Some((index, wrap_dynamic)),
            });
            return PendingValue::Constant(embedded);
        }
        self.emit_with_schema_draft(
            "option/some",
            vec![value],
            expected.clone(),
            syntax,
            "present-option",
            Some("presence=present".to_owned()),
        )
    }

    fn conform_schema_draft(
        &mut self,
        value: PendingValue,
        expected: &SchemaDraft,
        syntax: &SyntaxNode,
        code: &'static str,
        message: &str,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.conform_schema_with_annotation(
            value,
            expected,
            syntax,
            code,
            message,
            ConversionSite::Destination { annotated: false },
        )
    }

    fn conform_schema_with_annotation(
        &mut self,
        value: PendingValue,
        expected: &SchemaDraft,
        syntax: &SyntaxNode,
        code: &'static str,
        message: &str,
        site: ConversionSite,
    ) -> Result<PendingValue, SourceSemanticError> {
        let has_annotation = !matches!(site, ConversionSite::Destination { annotated: false });
        if let PendingValue::UnresolvedEmpty(anchor) = value {
            if matches!(expected.body, SchemaBody::Option(_)) {
                return Ok(self.constant_draft(
                    expected.clone(),
                    ValueDataDraft::Option(OptionDraft {
                        present: false,
                        value: None,
                    }),
                ));
            }
            return Err(unresolved_empty(anchor));
        }
        if has_annotation
            && matches!(expected.body, SchemaBody::Table { .. })
            && let Some(table) = self.table_from_tuple_rows(value, expected, syntax)?
        {
            return Ok(table);
        }
        let actual = self.schema_draft(value)?;
        if has_annotation
            && let SchemaBody::Tuple(fields) = &actual.body
            && let SchemaBody::Matrix { element, dimensions } = &expected.body
            && let [rows, columns] = dimensions.as_ref()
        {
            let element = builtin_schema_for_body(element)
                .map(builtin_schema_draft)
                .unwrap_or_else(|| schema_component(expected, element));
            let unit_axis = if *rows == DimensionExpr::Constant(1) {
                Some(0)
            } else if *columns == DimensionExpr::Constant(1) {
                Some(1)
            } else {
                None
            };
            let matrix = self.tuple_matrix(value, fields.len(), &element, unit_axis, syntax)?;
            return self
                .conform_schema_with_annotation(matrix, expected, syntax, code, message, site);
        }
        if matches!(actual.body, SchemaBody::Set { .. })
            && let SchemaBody::Matrix { dimensions, .. } = &expected.body
            && let [_, columns] = dimensions.as_ref()
        {
            let row = self.set_row(value, actual.clone(), columns, syntax)?;
            return self.conform_schema_with_annotation(row, expected, syntax, code, message, site);
        }
        if matches!(&actual.body, SchemaBody::Set { element, .. }
            if crate::artifact::is_u64_row_key(element))
            && actual.dimension_parameters.is_empty()
            && let (Ok(source), Ok(target)) = (actual.finalize_ref(), expected.finalize_ref())
            && crate::artifact::widens_row_set(&source, &target)
        {
            return Ok(self.emit_with_schema_draft(
                "convert/kind",
                vec![value],
                expected.clone(),
                syntax,
                "implicit-conversion",
                None,
            ));
        }
        // An identical draft already shares its dimension bindings with the
        // value. Re-solving it would import the same computed axis twice as
        // independent rigid expressions (for example, a concatenation's sum).
        if actual == expected {
            #[cfg(feature = "semantic-compiler")]
            if matches!(
                expected.body,
                SchemaBody::UnsignedInteger(_) | SchemaBody::SignedInteger(_)
            ) {
                return self.plain_integer_receiver(value, syntax);
            }
            return Ok(value);
        }
        let specialized;
        let expected = if !expected.dimension_parameters.is_empty()
            && !matches!(actual.body, SchemaBody::Dynamic)
        {
            specialized = specialize_annotation_dimensions(actual, expected, syntax)?;
            &specialized
        } else {
            expected
        };
        if is_dynamic_schema_draft(expected)
            || actual == expected
            || schema_annotation_accepts(&actual.body, &expected.body)
            // Projection drafts may retain unused axes or independently
            // number the same free axes. Neither requires a value conversion.
            || annotation_shape_identity::equivalent(actual, expected)
        {
            return Ok(value);
        }
        #[cfg(feature = "semantic-compiler")]
        if matches!(site, ConversionSite::Destination { .. })
            && matches!(actual.body, SchemaBody::Complex(_))
            && !matches!(expected.body, SchemaBody::Complex(_))
            && let Some(repr) = BuiltinScalarKind::from_schema_body(&expected.body)
                .and_then(mech_core::type_system::quantity::Repr::from_builtin)
        {
            use mech_core::type_system::quantity::{Destination, NumericKind};
            let result = self
                .numeric_evidence(value)
                .and_then(|v| crate::numeric_storage::number(v).ok())
                .ok_or_else(|| "missing proof of zero imaginary part".to_owned())
                .and_then(|n| n.convert(&NumericKind::scalar(repr), Destination::Assignment))
                .map_err(|message| SourceSemanticError {
                    code: "source-semantics/complex-conversion",
                    message,
                    anchor: SourceSemanticAnchor::for_node(syntax),
                })?;
            let data = crate::numeric_storage::data(&result).ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "unrepresentable real result".to_owned(),
                )
            })?;
            return Ok(self.constant_draft(expected.clone(), data));
        }
        #[cfg(feature = "semantic-compiler")]
        if Self::same_integer_storage(&actual.body, &expected.body) {
            return self.integer_view(value, expected, syntax);
        }
        #[cfg(not(feature = "semantic-compiler"))]
        if let SchemaBody::IntegerInterval(interval) = &expected.body {
            if actual.body == interval.base_body() {
                if let PendingValue::Constant(index) = value {
                    let data = self.constants[index].data.clone();
                    if integer_interval_contains_draft(*interval, &data) {
                        return Ok(self.constant_draft(expected.clone(), data));
                    }
                    return Err(SourceSemanticError {
                        code: "source-semantics/integer-interval-violation",
                        message: "integer constant is outside its annotated interval".to_owned(),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
                return Err(SourceSemanticError {
                    code: "source-semantics/unsupported-live-interval-conversion",
                    message: "a live integer value cannot be implicitly narrowed into an interval"
                        .to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        if let SchemaBody::Option(payload) = &expected.body {
            let parses_text = actual.body == SchemaBody::String
                && mech_core::TextNumberKind::from_schema(payload).is_some();
            if !matches!(actual.body, SchemaBody::Option(_)) && !parses_text {
                let payload_schema = SchemaDraft {
                    body: payload.as_ref().clone(),
                    dimension_parameters: expected.dimension_parameters.clone(),
                };
                let value = self.conform_schema_with_annotation(
                    value,
                    &payload_schema,
                    syntax,
                    code,
                    message,
                    site,
                )?;
                return Ok(self.wrap_present(value, expected, syntax));
            }
        }
        if matches!(actual.body, SchemaBody::Dynamic) {
            return self.conform_dynamic_to_schema(value, expected, syntax);
        }
        let actual_type =
            ResolvedType::from_schema_body(&actual.body, &actual.dimension_parameters).map_err(
                |error| internal(SourceSemanticAnchor::for_node(syntax), error.to_string()),
            )?;
        let expected_type =
            ResolvedType::from_schema_body(&expected.body, &expected.dimension_parameters)
                .map_err(|error| {
                    internal(SourceSemanticAnchor::for_node(syntax), error.to_string())
                })?;
        let planned = match site {
            ConversionSite::Destination { .. } => {
                mech_core::plan_checked_store(&actual_type, &expected_type)
            }
            _ => plan_explicit_cast(&actual_type, &expected_type),
        };
        let plan = match planned {
            Ok(plan) if has_annotation || !cast_requires_annotation(&plan.step) => plan,
            _ => {
                return Err(SourceSemanticError {
                    code,
                    message: message.to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        };
        // Once a cast plan exists, preserve a concrete conversion failure.
        // Collapsing an out-of-range constant back into the generic annotation
        // mismatch hides the checked-cast contract and its positioned cause.
        let value = if let ConversionSite::Destination { .. } = site {
            self.require_whole_store(value, &expected.body, syntax)?
        } else {
            value
        };
        // Map entries can have independent cardinalities. Rebuilding their
        // kinds from dimension parameters would impose a shared exact extent.
        let declared_target = plan.step.contains_matrix_to_map().then_some(expected);
        self.apply_resolved_conversion(value, &plan, declared_target, syntax)
    }

    fn conform_matrix_block(
        &mut self,
        value: PendingValue,
        element: &SchemaDraft,
        syntax: &SyntaxNode,
        has_annotation: bool,
    ) -> Result<PendingValue, SourceSemanticError> {
        // Preserve the block's dimensions while converting its elements.
        let actual = match value {
            PendingValue::UnresolvedEmpty(_) => None,
            value => Some(self.schema_draft_of(value)?.into_owned()),
        };
        let target = match actual {
            Some(SchemaDraft {
                body: SchemaBody::Matrix { dimensions, .. },
                dimension_parameters,
            }) => {
                let mut parameters = dimension_parameters.into_vec();
                // The contextual element draft can still carry the outer
                // matrix's axis declarations. Keep only axes referenced by
                // the element before embedding it into the existing block.
                let element =
                    comprehension::canonical_component_schema_draft(element, &element.body, syntax)?;
                let element = embed_schema_draft(
                    &element, &mut parameters, SourceSemanticAnchor::for_node(syntax),
                )?;
                SchemaDraft {
                    body: SchemaBody::Matrix { element: Box::new(element), dimensions },
                    dimension_parameters: parameters.into_boxed_slice(),
                }
            }
            _ => element.clone(),
        };
        self.conform_schema_with_annotation(
            value, &target, syntax, "source-semantics/incompatible-matrix-element-kind",
            "matrix element does not satisfy its declared kind",
            ConversionSite::Destination {
                annotated: has_annotation,
            },
        )
    }

    fn tuple_matrix(
        &mut self,
        value: PendingValue,
        field_count: usize,
        element: &SchemaDraft,
        unit_axis: Option<usize>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let horizontal = unit_axis != Some(1);
        let (shared, joined, operation) = if horizontal {
            (0, 1, "matrix/horzcat")
        } else {
            (1, 0, "matrix/vertcat")
        };
        if field_count == 0 {
            return Ok(self.constant_draft(
                SchemaDraft {
                    dimension_parameters: element.dimension_parameters.clone(),
                    body: SchemaBody::Matrix {
                        element: Box::new(element.body.clone()),
                        dimensions: Box::new([
                            DimensionExpr::Constant(u64::from(horizontal)),
                            DimensionExpr::Constant(u64::from(!horizontal)),
                        ]),
                    },
                },
                ValueDataDraft::Matrix(Box::new([])),
            ));
        }
        let unit = DimensionExpr::Constant(1);
        let mut fields = Vec::with_capacity(field_count);
        for ordinal in 1..=field_count {
            let selector = self.constant_exact(SchemaBody::Index, ValueDataDraft::Index(ordinal as u64));
            let mut field = self.select_values(value, vec![Some(selector)], syntax)?;
            if unit_axis.is_some()
                && let SchemaBody::Matrix { dimensions, .. } = &self.schema_draft(field)?.body
            {
                if dimensions.len() != 2 || (dimensions[shared] != unit && dimensions[joined] != unit) {
                    return Err(SourceSemanticError {
                        code: "source-semantics/non-vector-tuple-field",
                        message: "a tuple-to-vector cast requires vector or scalar fields".to_owned(),
                        anchor: SourceSemanticAnchor::for_node(syntax),
                    });
                }
                if dimensions[shared] != unit {
                    field = self.transpose_value(field, syntax)?;
                }
            }
            fields.push(self.conform_matrix_block(field, element, syntax, true)?);
        }
        let Some((inputs, output)) = self.resolve_maintained_call(operation, fields, syntax)? else {
            return Err(internal(
                SourceSemanticAnchor::for_node(syntax),
                "tuple-to-matrix cast requires matrix concatenation".to_owned(),
            ));
        };
        Ok(self.emit_with_schema_draft(operation, inputs, output, syntax, "tuple-to-matrix", None))
    }

    #[cfg(test)]
    fn conform_table_value(
        &mut self,
        value: PendingValue,
        expected: BuiltinSchema,
        field: &str,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.conform_value(
            value,
            expected,
            syntax,
            "source-semantics/incompatible-table-field-kind",
            &format!("table field {field} does not satisfy its kind annotation"),
        )
    }

    fn constant_draft(
        &mut self,
        schema: impl Into<PendingSchema>,
        data: ValueDataDraft,
    ) -> PendingValue {
        let schema = schema.into();
        let index = self.constants.len();
        self.constants.push(PendingConstant {
            schema,
            data,
            dynamic_payload: None,
            embedded_constant: None,
        });
        PendingValue::Constant(index)
    }

    fn constant(&mut self, schema: BuiltinSchema, data: ValueDataDraft) -> PendingValue {
        let index = self.constants.len();
        self.constants.push(PendingConstant {
            schema: builtin_schema_draft(schema).into(),
            data,
            dynamic_payload: None,
            embedded_constant: None,
        });
        PendingValue::Constant(index)
    }

    fn constant_exact(&mut self, schema_body: SchemaBody, data: ValueDataDraft) -> PendingValue {
        let index = self.constants.len();
        self.constants.push(PendingConstant {
            schema: SchemaDraft {
                body: schema_body,
                dimension_parameters: Box::new([]),
            }
            .into(),
            data,
            dynamic_payload: None,
            embedded_constant: None,
        });
        PendingValue::Constant(index)
    }

    fn constant_dynamic_option(
        &mut self,
        payload_schema: SchemaDraft,
        payload: ValueDataDraft,
    ) -> PendingValue {
        let index = self.constants.len();
        self.constants.push(PendingConstant {
            schema: builtin_schema_draft(BuiltinSchema::OptionDynamic).into(),
            data: ValueDataDraft::Option(OptionDraft {
                present: true,
                value: None,
            }),
            dynamic_payload: Some((payload_schema, payload)),
            embedded_constant: None,
        });
        PendingValue::Constant(index)
    }

    fn emit(
        &mut self,
        operation: &str,
        inputs: Vec<PendingValue>,
        schema: BuiltinSchema,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> PendingValue {
        self.emit_with_schema_draft(
            operation,
            inputs,
            builtin_schema_draft(schema),
            syntax,
            role,
            detail,
        )
    }

    fn emit_with_schema_draft(
        &mut self,
        operation: &str,
        inputs: Vec<PendingValue>,
        schema: impl Into<PendingSchema>,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> PendingValue {
        let schema = schema.into();
        let contract = self.source_operation_contract(operation, inputs.len(), &schema);
        self.emit_bound_operation(operation, inputs, schema, contract, syntax, role, detail)
    }

    // Keep the operation contract with the selected identity, converted
    // arguments and exact output schema. Artifact handoff only transports
    // this binding. It never reselects semantics from a name or feature set.
    fn emit_bound_operation(
        &mut self,
        operation: &str,
        inputs: Vec<PendingValue>,
        schema: PendingSchema,
        contract: Option<OperationContractDeclaration>,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> PendingValue {
        self.emit_bound_result(
            operation, inputs, schema, contract, None, syntax, role, detail,
        )
    }

    fn emit_bound_result(
        &mut self,
        operation: &str,
        inputs: Vec<PendingValue>,
        schema: PendingSchema,
        contract: Option<OperationContractDeclaration>,
        requirement: Option<mech_core::ApplicationRequirement>,
        syntax: &SyntaxNode,
        role: &'static str,
        detail: Option<String>,
    ) -> PendingValue {
        let index = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Operation {
                contract,
                operation: operation_reference(operation),
                requirement,
                facts: Default::default(),
            },
            inferable_projection: false,
            inputs,
            schema,
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: operation.to_owned(),
                role,
                detail,
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        PendingValue::Node(index)
    }

    fn emit_resource_send(
        &mut self,
        send: &mech_syntax::document::ContextSendSyntax,
    ) -> Result<PendingValue, SourceSemanticError> {
        let target = self.required(send.target(), send.syntax(), "a resource-send target")?;
        let path = match target.stem() {
            Some(VariableStemSyntax::Context(path)) => path,
            _ => {
                return Err(SourceSemanticError {
                    code: "source-semantics/invalid-resource-send-target",
                    message: "a resource send target must be context-addressed".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(target.syntax()),
                });
            }
        };
        let target_name = self.context_path(&path)?;
        let expression =
            self.required(send.expression(), send.syntax(), "a resource-send value")?;
        self.emit_resource_write(
            &target_name,
            mech_core::ResourceIntent::Send,
            path.syntax(),
            &expression,
            send.syntax(),
        )
    }

    fn emit_resource_write(
        &mut self,
        target_name: &str,
        intent: mech_core::ResourceIntent,
        path: &SyntaxNode,
        expression: &ExpressionSyntax,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let request = self
            .resource_writes
            .get(target_name)
            .filter(|request| request.intent == intent)
            .cloned()
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/unbound-resource-send",
                message: format!(
                    "canonical resource send {target_name} has no resolved context binding"
                ),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;
        let (value, _) = self.expression(expression)?;
        self.check_context_payload(path, value)?;
        self.emit_resource_effect(target_name, value, syntax, request, None)
    }

    fn emit_resource_effect(
        &mut self,
        target_name: &str,
        value: PendingValue,
        syntax: &SyntaxNode,
        request: mech_core::ExecutionResourceRequest,
        guard: Option<PendingValue>,
    ) -> Result<PendingValue, SourceSemanticError> {
        use mech_core::ResourceIntent;
        let operation = match (request.intent, guard.is_some()) {
            (ResourceIntent::Assign, false) => "resource/assign",
            (ResourceIntent::Assign, true) => "resource/assign-if",
            (ResourceIntent::Send, false) => "resource/send",
            (ResourceIntent::Send, true) => "resource/send-if",
            (ResourceIntent::Read | ResourceIntent::Consume, _) => {
                return Err(internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "input requirement used as a resource write".into(),
                ));
            }
        };
        value.resolved()?;
        let mut inputs = vec![value];
        let mut contract = crate::function::external::RESOURCE_EFFECT_CONTRACT.clone();
        if let Some(guard) = guard {
            guard.resolved()?;
            inputs.push(guard);
            contract = guarded_write_contract(&contract).expect("deferred resource write");
        }
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Operation {
                operation: operation_reference(operation),
                contract: Some(contract),
                requirement: Some(mech_core::ApplicationRequirement::Resource(request)),
                facts: Default::default(),
            },
            inferable_projection: false,
            inputs,
            schema: SchemaDraft {
                body: SchemaBody::Tuple(Box::new([])),
                dimension_parameters: Box::new([]),
            }
            .into(),
            exposes_output: false,
            state: None,
            semantic: SourceSemanticNode {
                operation: operation.to_owned(),
                role: "resource",
                detail: Some(target_name.to_owned()),
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        Ok(self.constant_exact(
            SchemaBody::Tuple(Box::new([])),
            ValueDataDraft::Tuple(Box::new([])),
        ))
    }

    fn publish(
        &mut self,
        name: &str,
        interactive_symbol: Option<String>,
        source: PendingValue,
        syntax: &SyntaxNode,
    ) {
        self.outputs.push(PendingOutput {
            name: name.to_owned(),
            interactive_symbol,
            source,
            anchor: SourceSemanticAnchor::for_node(syntax),
        });
    }

    /// A deferred inline can finish after a later statement. Retain the
    /// last complete source value before the boundary, in document order.
    /// The caller can then retain the same occurrence's checked kind.
    fn retain_document_result(&mut self, value: PendingValue, syntax: &SyntaxNode) -> bool {
        let Some(boundary) = self.retained_result_boundary else {
            return false;
        };
        if syntax.range().end > boundary
            || self
                .retained_result
                .as_ref()
                .is_some_and(|(_, prior)| prior.range().start > syntax.range().start)
        {
            return false;
        }
        self.retained_result = Some((value, syntax.clone()));
        true
    }

    /// A document result precedes auxiliary constraint queries and
    /// interactive bindings. Both load and subsequent lookup use its ID.
    fn publish_program_result(
        &mut self,
        value: PendingValue,
        syntax: &SyntaxNode,
        visible: bool,
        interactive: bool,
        retained_boundary: bool,
    ) -> Result<SourceDocumentOutput, SourceSemanticError> {
        let constraint_outputs = std::mem::take(&mut self.outputs);
        if let Some((captured, site)) = self.retained_result.take() {
            self.publish("document:captured-result", None, captured, &site);
        } else if retained_boundary {
            return Err(internal(
                self.anchor,
                "retained document boundary has no result".to_owned(),
            ));
        }
        let output = self.outputs.len() as u32;
        self.publish("result", None, value, syntax);
        if interactive {
            self.outputs.extend(constraint_outputs);
        }
        Ok(SourceDocumentOutput {
            output,
            kind: SourceDocumentOutputKind::Program,
            visible,
        })
    }

    fn publish_interactive_binding(
        &mut self,
        lexical_name: &str,
        source: PendingValue,
        syntax: &SyntaxNode,
    ) {
        if let Some(output) = self
            .outputs
            .iter_mut()
            .find(|output| output.interactive_symbol.as_deref() == Some(lexical_name))
        {
            output.source = source;
            output.anchor = SourceSemanticAnchor::for_node(syntax);
            return;
        }
        let base = crate::encode_interactive_symbol_output_name(lexical_name);
        let mut name = base.clone();
        let mut suffix = 2u32;
        while self.outputs.iter().any(|output| output.name == name) {
            name = format!("{base}-{suffix}");
            suffix += 1;
        }
        self.publish(&name, Some(lexical_name.to_owned()), source, syntax);
    }

    // Rewrite every external reference in the same index space. Replacement
    // values name original producers, including when earlier nodes disappear.
    fn replace_pending_nodes(&mut self, replacements: BTreeMap<u32, Option<PendingValue>>) {
        let mut next = 0;
        let mut remap = (0..self.nodes.len() as u32)
            .map(|index| {
                if replacements.contains_key(&index) {
                    None
                } else {
                    let retained = PendingValue::Node(next);
                    next += 1;
                    Some(retained)
                }
            })
            .collect::<Vec<_>>();
        for (&index, &replacement) in &replacements {
            remap[index as usize] = match replacement {
                Some(PendingValue::Node(old)) => {
                    Some(remap[old as usize].expect("replacement producer is retained"))
                }
                other => other,
            };
        }
        let remapped = |value: PendingValue| match value {
            PendingValue::Node(index) => remap[index as usize],
            value => Some(value),
        };
        if let Some(defaults) = &mut self.input_defaults {
            defaults.nodes = defaults
                .nodes
                .iter()
                .filter_map(|&index| {
                    if replacements.contains_key(&(index as u32)) {
                        return None;
                    }
                    match remap[index] {
                        Some(PendingValue::Node(retained)) => Some(retained as usize),
                        _ => None,
                    }
                })
                .collect();
        }
        let mut index = 0;
        self.nodes.retain_mut(|node| {
            let keep = !replacements.contains_key(&(index as u32));
            index += 1;
            if keep {
                for input in &mut node.inputs {
                    *input = remapped(*input).expect("remaining input keeps its producer");
                }
            }
            keep
        });
        for state in &mut self.states {
            state.initializer =
                remapped(state.initializer).expect("initializer keeps its producer");
            let Some(PendingValue::Node(writer)) =
                remapped(PendingValue::Node(state.producer_node))
            else {
                unreachable!("state writers cannot be removed")
            };
            state.producer_node = writer;
        }
        for output in &mut self.outputs {
            output.source = remapped(output.source).expect("published output keeps its producer");
        }
        for constraint in &mut self.constraints {
            constraint.value = remapped(constraint.value).expect("constraint keeps its producer");
        }
        for bindings in [&mut self.bindings, &mut self.document_bindings] {
            bindings.retain(|_, binding| {
                let value = match binding {
                    PendingBinding::Value(value) | PendingBinding::MutableLocal(value) => value,
                    PendingBinding::MutableState(_) => return true,
                };
                let Some(retained) = remapped(*value) else {
                    return false;
                };
                *value = retained;
                true
            });
        }
    }

    fn finish(self) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.finish_with_projection(None)
    }

    fn finish_with_projection(
        mut self,
        projection: Option<&mut output_projection::InputDefaults>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        #[cfg(all(feature = "resident-artifact", feature = "pure_text"))]
        self.fuse_joined_text_consumers();
        // Only resolved values cross the immutable program boundary, including
        // unused bindings and non-output dependencies retained by the builder.
        for value in self
            .outputs
            .iter()
            .map(|output| output.source)
            .chain(
                self.nodes
                    .iter()
                    .flat_map(|node| node.inputs.iter().copied()),
            )
            .chain(self.states.iter().map(|state| state.initializer))
            .chain(self.bindings.values().map(|binding| match *binding {
                PendingBinding::Value(value) | PendingBinding::MutableLocal(value) => value,
                PendingBinding::MutableState(state) => PendingValue::State(state),
            }))
        {
            value.resolved()?;
        }
        if self.ieee_intermediates {
            self.lower_ieee_intermediates();
        }
        #[cfg(feature = "semantic-compiler")]
        let output_keys = {
            let keys = self.numeric_output_keys()?;
            self.lower_integer_views();
            keys
        };
        #[cfg(not(feature = "semantic-compiler"))]
        let output_keys = BTreeMap::new();
        if let Some(projection) = projection {
            *projection = self
                .input_defaults
                .take()
                .expect("default projection requested");
        }
        let schemas = SourceSchemas::build(
            self.anchor,
            &self.inputs,
            &self.nodes,
            &self.constants,
            &self.declaration_schemas,
        )?;
        let constant_schema_ids = self
            .constants
            .iter()
            .enumerate()
            .map(|(index, _)| schemas.constant_id(index))
            .collect::<Vec<_>>();
        let mut constants = ConstantStoreBuilder::new(&schemas.table);
        let mut handles = Vec::with_capacity(self.constants.len());
        let mut materialized = Vec::<ValueDataDraft>::with_capacity(self.constants.len());
        for (index, constant) in self.constants.into_iter().enumerate() {
            let schema = constant_schema_ids[index];
            let mut data = match constant.dynamic_payload {
                Some((_, payload)) => {
                    let payload_schema = schemas.dynamic_payload_id(index);
                    let retained = schemas
                        .table
                        .get(payload_schema)
                        .expect("dynamic payload schema is retained");
                    let shape_values = if retained.dimension_parameters().is_empty() {
                        Box::new([]) as Box<[u64]>
                    } else {
                        mech_core::shape_for_value_data(retained, &payload, &[], None)
                            .map_err(|failure| SourceSemanticError {
                                code: "source-semantics/unresolved-constant-shape",
                                message: format!(
                                    "unable to resolve dynamic payload shape: {failure}"
                                ),
                                anchor: self.anchor,
                            })?
                            .parameter_values()
                            .to_vec()
                            .into_boxed_slice()
                    };
                    let wrapped = ValueDataDraft::Dynamic(Some(Box::new(ValueDraft {
                        schema: payload_schema,
                        shape_values,
                        data: payload,
                    })));
                    match constant.data {
                        ValueDataDraft::Option(mut option) => {
                            option.value = Some(Box::new(wrapped));
                            ValueDataDraft::Option(option)
                        }
                        ValueDataDraft::Enum(mut enumeration) => {
                            enumeration.payload = Some(Box::new(wrapped));
                            ValueDataDraft::Enum(enumeration)
                        }
                        _ => {
                            return Err(internal(
                                self.anchor,
                                "dynamic payload has no enclosing value".to_owned(),
                            ));
                        }
                    }
                }
                None => constant.data,
            };
            if let Some((source, wrap_dynamic)) = constant.embedded_constant {
                let source_data = materialized.get(source).ok_or_else(|| {
                    internal(
                        self.anchor,
                        "embedded constant must precede its wrapper".to_owned(),
                    )
                })?;
                let payload = if wrap_dynamic {
                    let payload_schema = constant_schema_ids[source];
                    let retained = schemas.table.get(payload_schema).ok_or_else(|| {
                        internal(
                            self.anchor,
                            "embedded constant schema is unavailable".to_owned(),
                        )
                    })?;
                    let shape_values = if retained.dimension_parameters().is_empty() {
                        Box::new([]) as Box<[u64]>
                    } else {
                        mech_core::shape_for_value_data(retained, source_data, &[], None)
                            .map_err(|failure| SourceSemanticError {
                                code: "source-semantics/unresolved-constant-shape",
                                message: format!(
                                    "unable to resolve embedded payload shape: {failure}"
                                ),
                                anchor: self.anchor,
                            })?
                            .parameter_values()
                            .to_vec()
                            .into_boxed_slice()
                    };
                    ValueDataDraft::Dynamic(Some(Box::new(ValueDraft {
                        schema: payload_schema,
                        shape_values,
                        data: source_data.clone(),
                    })))
                } else {
                    source_data.clone()
                };
                match &mut data {
                    ValueDataDraft::Option(option) => option.value = Some(Box::new(payload)),
                    ValueDataDraft::Enum(enumeration) => {
                        enumeration.payload = Some(Box::new(payload));
                    }
                    _ => {
                        return Err(internal(
                            self.anchor,
                            "embedded constant has no enclosing value".to_owned(),
                        ));
                    }
                }
            }
            materialized.push(data.clone());
            let constant_schema = schemas
                .table
                .get(schema)
                .expect("source constant schema is retained");
            let shape_values = if constant_schema.dimension_parameters().is_empty() {
                Box::new([]) as Box<[u64]>
            } else {
                // A row literal witnesses its live width, including zero.
                // Do not infer either axis from a flattened rectangle.
                let extents: &[u64] = match (constant_schema.body(), &data) {
                    (SchemaBody::Matrix { dimensions, .. }, ValueDataDraft::Matrix(cells))
                        if matches!(dimensions.as_ref(), [DimensionExpr::Constant(1), _]) =>
                    {
                        &[1, cells.len() as u64]
                    }
                    _ => &[],
                };
                mech_core::shape_for_value_data(constant_schema, &data, extents, None)
                    .map_err(|failure| SourceSemanticError {
                        code: "source-semantics/unresolved-constant-shape",
                        message: format!("unable to resolve constant shape: {failure}"),
                        anchor: self.anchor,
                    })?
                    .parameter_values()
                    .to_vec()
                    .into_boxed_slice()
            };
            let value = ValueDraft {
                schema,
                shape_values,
                data,
            }
            .finalize(&SnapshotValidationContext::new(&schemas.table))
            .map_err(|error| {
                internal(
                    self.anchor,
                    format!("unable to finalize source constant: {error:?}"),
                )
            })?;
            handles.push(constants.insert(value).map_err(|error| {
                internal(
                    self.anchor,
                    format!("unable to retain source constant: {error:?}"),
                )
            })?);
        }
        let constant_build = constants.finish().map_err(|error| {
            internal(
                self.anchor,
                format!("unable to finalize source constants: {error:?}"),
            )
        })?;
        let constant_ids = handles
            .into_iter()
            .map(|handle| {
                constant_build.resolve(handle).map_err(|error| {
                    internal(
                        self.anchor,
                        format!("unable to resolve source constant: {error:?}"),
                    )
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let inputs = self
            .inputs
            .iter()
            .enumerate()
            .map(|(index, input)| SourceInput {
                name: input.name.clone(),
                schema: schemas.input_id(index),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let mut requirement_entries = self
            .nodes
            .iter()
            .filter_map(|node| match &node.body {
                PendingNodeBody::Operation { requirement, .. } => requirement.clone(),
                _ => None,
            })
            .collect::<Vec<_>>();
        requirement_entries.sort_by(mech_core::compare_application_requirements);
        requirement_entries.dedup();
        let requirements =
            crate::ApplicationRequirementTable::from_canonical_entries(requirement_entries)
                .map_err(|error| {
                    internal(
                        self.anchor,
                        format!("invalid source requirement: {error:?}"),
                    )
                })?;
        let mut contracts = Vec::with_capacity(self.nodes.len());
        let nodes = self
            .nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let body = match &node.body {
                    PendingNodeBody::Operation {
                        operation,
                        contract,
                        requirement,
                        ..
                    } => {
                        contracts.push(contract.clone());
                        crate::SourceNodeBody::Operation {
                            operation: operation.clone(),
                            requirement: requirement.as_ref().and_then(|requirement| {
                                requirements.iter().find_map(|(id, candidate)| {
                                    (candidate == requirement).then_some(id)
                                })
                            }),
                        }
                    }
                    PendingNodeBody::Iteration(control) => {
                        contracts.push(None);
                        crate::SourceNodeBody::Iteration(resolve_iteration(
                            control,
                            &schemas.table,
                            &constant_ids,
                        ))
                    }
                    PendingNodeBody::Comprehension(control) => {
                        contracts.push(None);
                        crate::SourceNodeBody::Comprehension(resolve_comprehension(
                            control,
                            &schemas.table,
                            &constant_ids,
                        ))
                    }
                    PendingNodeBody::Fsm(control) => {
                        contracts.push(None);
                        crate::SourceNodeBody::Fsm(control.clone())
                    }
                    PendingNodeBody::CollectionBinding
                    | PendingNodeBody::RecursiveCall(_)
                    | PendingNodeBody::LocalAssert
                    | PendingNodeBody::Suspend
                    | PendingNodeBody::Publish => {
                        unreachable!("lexical bindings cannot escape collection lowering")
                    }
                    PendingNodeBody::Match(control) => {
                        contracts.push(None);
                        crate::SourceNodeBody::Match(resolve_pending_match(
                            control,
                            &schemas.table,
                            &constant_ids,
                        ))
                    }
                    PendingNodeBody::Activation(control) => {
                        contracts.push(None);
                        crate::SourceNodeBody::Activation(resolve_pending_match(
                            control,
                            &schemas.table,
                            &constant_ids,
                        ))
                    }
                };
                SourceNode {
                    body,
                    inputs: node
                        .inputs
                        .iter()
                        .map(|value| resolve_value(*value, &constant_ids))
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                    outputs: if node.exposes_output {
                        vec![match node.state {
                            Some(state) => SourceNodeOutput::State(state),
                            None => SourceNodeOutput::Derived {
                                schema: schemas.node_id(index),
                            },
                        }]
                        .into_boxed_slice()
                    } else {
                        Box::new([])
                    },
                }
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let outputs = self
            .outputs
            .iter()
            .map(|output| SourceOutput {
                name: output.name.clone(),
                interactive_symbol: output.interactive_symbol.clone(),
                source: resolve_value(output.source, &constant_ids),
                schema: pending_schema(
                    output.source,
                    &constant_schema_ids,
                    &self.inputs,
                    &self.nodes,
                    &schemas,
                ),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let constraints = self
            .constraints
            .iter()
            .map(|constraint| crate::SourceIntegrityConstraint {
                name: constraint.name.clone(),
                operation: operation_reference("integrity/assert"),
                inputs: vec![resolve_value(constraint.value, &constant_ids)].into_boxed_slice(),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let source_map = SourceSemanticMap {
            inputs: self
                .inputs
                .into_iter()
                .map(|input| input.anchor)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            nodes: self
                .nodes
                .into_iter()
                .map(|node| node.semantic)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            patterns: self.patterns.into_boxed_slice(),
            outputs: self
                .outputs
                .into_iter()
                .map(|output| output.anchor)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        };
        Ok(CanonicalSourceProgram {
            document_owner: None,
            program: SourceProgram {
                requirements,
                inputs,
                states: self
                    .states
                    .iter()
                    .map(|state| SourceState {
                        schema: schemas.node_id(state.producer_node as usize),
                        initializer: Some(resolve_value(state.initializer, &constant_ids)),
                        producer_node: state.producer_node,
                        producer_output_ordinal: 0,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                nodes,
                outputs,
                constraints,
            },
            schemas: schemas.table,
            constants: constant_build.store,
            contracts: contracts.into_boxed_slice(),
            source_map,
            document_outputs: Box::new([]),
            document_exports: Box::new([]),
            compute_region: None,
            source_nominal_declarations: schemas.declarations,
            state_keys: BTreeMap::new(),
            output_keys,
            callback_selectors: BTreeMap::new(),
            observation_units: BTreeMap::new(),
        })
    }
}

fn pending_schema(
    value: PendingValue,
    constants: &[SchemaId],
    _inputs: &[PendingInput],
    nodes: &[PendingNode],
    schemas: &SourceSchemas,
) -> SchemaId {
    match value {
        PendingValue::UnresolvedEmpty(_) => unreachable!("unresolved source cannot cross finish"),
        PendingValue::Constant(index) => constants[index],
        PendingValue::Input(index) | PendingValue::LexicalInput(index) => {
            schemas.input_id(index as usize)
        }
        PendingValue::State(index) => {
            let node = nodes
                .iter()
                .position(|node| node.state == Some(index))
                .expect("a source state has exactly one producer");
            schemas.node_id(node)
        }
        PendingValue::Node(node) => schemas.node_id(node as usize),
    }
}

fn resolve_value(value: PendingValue, constants: &[mech_core::ConstantId]) -> SourceValue {
    match value {
        PendingValue::UnresolvedEmpty(_) => unreachable!("unresolved source cannot cross finish"),
        PendingValue::Constant(index) => SourceValue::Constant(constants[index]),
        PendingValue::Input(index) | PendingValue::LexicalInput(index) => SourceValue::Input(index),
        PendingValue::State(index) => SourceValue::State(index),
        PendingValue::Node(node) => SourceValue::NodeOutput {
            node,
            output_ordinal: 0,
        },
    }
}

fn operation_reference(name: &str) -> OperationReference {
    let mut parts = name.split('/').map(str::to_owned).collect::<Vec<_>>();
    let operation_name = parts.pop().unwrap_or_else(|| "source".to_owned());
    OperationReference {
        module_path: parts.into_boxed_slice(),
        operation_name,
    }
}

pub(crate) const TRANSPOSE_OPERATOR: &str = "matrix/transpose";
pub(crate) const HORIZONTAL_CONCAT: &str = "matrix/horzcat";
pub(crate) const VERTICAL_CONCAT: &str = "matrix/vertcat";

/// The infix word operations require two scalar u64 operands. Every
/// other logical expression uses the Boolean catalog schemes, including
/// the matrix forms. The prefix negation never selects a word operation.
pub(crate) fn logic_operator(operator: CanonicalOperator, words: bool) -> Option<&'static str> {
    use CanonicalOperator::*;
    Some(match operator {
        And if words => "bits/and",
        Or if words => "bits/or",
        Xor if words => "bits/xor",
        And | Or | Xor | Not => operator_name(operator).0,
        _ => return None,
    })
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) fn checked_operator_name(operator: CanonicalOperator) -> &'static str {
    operator_name(operator).0
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) fn catalog_operator(operator: CanonicalOperator) -> Option<&'static str> {
    let name = checked_operator_name(operator);
    (name.starts_with("set/")
        || name.starts_with("matrix/")
        || matches!(
            operator,
            CanonicalOperator::StrictEqual | CanonicalOperator::StrictNotEqual
        ))
    .then_some(name)
    .or_else(|| logic_operator(operator, false))
}

/// The eligible peer operations have one shared key type. Only an open
/// row width may absorb a fixed width, in either argument order.
fn row_set_peer(schemas: [&SchemaDraft; 2]) -> Option<(usize, usize)> {
    let (fixed, open) = match schemas.map(|s| s.dimension_parameters.is_empty()) {
        [true, false] => (0, 1),
        [false, true] => (1, 0),
        _ => return None,
    };
    let source = schemas[fixed].finalize_ref().ok()?;
    let target = schemas[open].finalize_ref().ok()?;
    crate::artifact::widens_row_set(&source, &target).then_some((fixed, open))
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) fn checked_row_set_peer(
    name: &str,
    left: &crate::draft16::Kind,
    right: &crate::draft16::Kind,
    syntax: &SyntaxNode,
) -> Option<(usize, usize)> {
    use crate::draft16::Kind;
    if !name.starts_with("set/")
        || !infers_peer_input(name)
        || !matches!((left, right), (Kind::Set(_), Kind::Set(_)))
    {
        return None;
    }
    let a = SemanticBuilder::checked_payload_schema(left, syntax).ok()?;
    let b = SemanticBuilder::checked_payload_schema(right, syntax).ok()?;
    row_set_peer([&a, &b])
}

/// An undeclared input can inherit its schema only for an operation
/// whose declaration relates the two operand types.
fn infers_peer_input(name: &str) -> bool {
    mech_core::maintained_math_operation(name).is_some_and(|operation| operation.input_count() == 2)
        || matches!(
            name,
            STRING_CONCAT
                | "compare/neq"
                | "compare/eq"
                | "compare/sneq"
                | "compare/seq"
                | "compare/gt"
                | "compare/lt"
                | "compare/gte"
                | "compare/lte"
                | "compare/min"
                | "compare/max"
                | "logic/or"
                | "logic/and"
                | "logic/xor"
                | "set/union"
                | "set/intersection"
                | "set/difference"
                | "set/subset"
                | "set/superset"
                | "set/proper-subset"
                | "set/proper-superset"
                | "set/symmetric-difference"
                | "set/equals"
                | "set/not-equals"
                | "set/disjoint"
        )
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) fn infers_peer_operand(op: &str) -> bool {
    use super::CheckedOperation;
    CheckedOperation::arithmetic(op)
        .or_else(|| CheckedOperation::comparison(op))
        .is_some_and(|operator| infers_peer_input(operator_name(operator).0))
}

const STRING_CONCAT: &str = "string/concat";

fn operator_name(operator: CanonicalOperator) -> (&'static str, Option<BuiltinSchema>) {
    use CanonicalOperator::*;
    match operator {
        Add => ("math/add", None),
        Subtract => ("math/sub", None),
        Multiply => ("math/mul", None),
        Divide => ("math/div", None),
        Modulus => ("math/mod", None),
        Power => ("math/pow", None),
        MatrixMultiply => ("matrix/matmul", None),
        MatrixSolve => ("matrix/solve", None),
        DotProduct => ("matrix/dot", None),
        CrossProduct => ("matrix/cross", None),
        RangeInclusive => ("range/inclusive", None),
        RangeExclusive => ("range/exclusive", None),
        NotEqual => ("compare/neq", Some(BuiltinSchema::Bool)),
        EqualTo => ("compare/eq", Some(BuiltinSchema::Bool)),
        StrictNotEqual => ("compare/sneq", Some(BuiltinSchema::Bool)),
        StrictEqual => ("compare/seq", Some(BuiltinSchema::Bool)),
        GreaterThan => ("compare/gt", Some(BuiltinSchema::Bool)),
        LessThan => ("compare/lt", Some(BuiltinSchema::Bool)),
        GreaterThanEqual => ("compare/gte", Some(BuiltinSchema::Bool)),
        LessThanEqual => ("compare/lte", Some(BuiltinSchema::Bool)),
        Or => ("logic/or", Some(BuiltinSchema::Bool)),
        And => ("logic/and", Some(BuiltinSchema::Bool)),
        Not => ("logic/not", Some(BuiltinSchema::Bool)),
        Xor => ("logic/xor", Some(BuiltinSchema::Bool)),
        InnerJoin => ("table/join", None),
        LeftOuterJoin => ("table/left-outer-join", None),
        RightOuterJoin => ("table/right-outer-join", None),
        FullOuterJoin => ("table/full-outer-join", None),
        LeftSemiJoin => ("table/left-semi-join", None),
        LeftAntiJoin => ("table/left-anti-join", None),
        Union => ("set/union", None),
        Intersection => ("set/intersection", None),
        Difference => ("set/difference", None),
        Complement => ("set/complement", None),
        Subset => ("set/subset", Some(BuiltinSchema::Bool)),
        Superset => ("set/superset", Some(BuiltinSchema::Bool)),
        ProperSubset => ("set/proper-subset", Some(BuiltinSchema::Bool)),
        ProperSuperset => ("set/proper-superset", Some(BuiltinSchema::Bool)),
        ElementOf => ("set/element-of", Some(BuiltinSchema::Bool)),
        NotElementOf => ("set/not-element-of", Some(BuiltinSchema::Bool)),
        SymmetricDifference => ("set/symmetric-difference", None),
    }
}

fn annotation_kind_expr(
    annotation: &KindAnnotationSyntax,
    declarations: &BTreeMap<String, SchemaDraft>,
) -> Result<(KindExpr, Box<[DimensionParameterDeclaration]>), SourceSemanticError> {
    let mut dimensions = DimensionEnvironmentBuilder::new();
    let kind = annotation_kind_expr_with(annotation, &mut dimensions, declarations)?;
    Ok((kind, dimensions.into_declarations()))
}

fn annotation_kind_expr_with(
    annotation: &KindAnnotationSyntax,
    dimensions: &mut DimensionEnvironmentBuilder,
    declarations: &BTreeMap<String, SchemaDraft>,
) -> Result<KindExpr, SourceSemanticError> {
    let kind = annotation
        .kind()
        .ok_or_else(|| missing_kind_child(annotation.syntax(), "kind annotation"))?;
    kind_with_option_expr(&kind, dimensions, declarations)
}

fn kind_with_option_expr(
    kind: &mech_syntax::document::KindWithOptionSyntax,
    dimensions: &mut DimensionEnvironmentBuilder,
    declarations: &BTreeMap<String, SchemaDraft>,
) -> Result<KindExpr, SourceSemanticError> {
    let inner = kind
        .kind()
        .ok_or_else(|| missing_kind_child(kind.syntax(), "optional kind"))?;
    let inner = kind_expr(&inner, dimensions, declarations)?;
    Ok(if kind.question_mark().is_some() {
        KindExpr::Option(Box::new(inner))
    } else {
        inner
    })
}

fn function_kind_storage_error(syntax: &SyntaxNode) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/function-kind-storage",
        message: "function kinds currently describe statically resolved function parameters".to_owned(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

fn kind_expr(
    kind: &KindSyntax,
    dimensions: &mut DimensionEnvironmentBuilder,
    declarations: &BTreeMap<String, SchemaDraft>,
) -> Result<KindExpr, SourceSemanticError> {
    let value = kind
        .value()
        .ok_or_else(|| missing_kind_child(kind.syntax(), "kind"))?;
    let anchor = SourceSemanticAnchor::for_node(value.syntax());
    Ok(match value {
        KindValueSyntax::Function(_) => return Err(function_kind_storage_error(kind.syntax())),
        KindValueSyntax::Any(_) => KindExpr::Wildcard,
        KindValueSyntax::Empty(_) => KindExpr::Never,
        KindValueSyntax::Nested(nested) => KindExpr::TypeOf(Box::new(kind_with_option_expr(
            &nested
                .kind()
                .ok_or_else(|| missing_kind_child(nested.syntax(), "nested kind"))?,
            dimensions,
            declarations,
        )?)),
        KindValueSyntax::Atom(atom) => {
            let name = atom
                .name()
                .ok_or_else(|| missing_kind_child(atom.syntax(), "atom kind name"))?;
            let source = node_text(name.syntax())?;
            let path = CanonicalNominalPath::new(
                source
                    .trim_start_matches(':')
                    .split('/')
                    .filter(|segment| !segment.is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| internal(anchor, format!("invalid atom kind path: {error:?}")))?;
            KindExpr::Atom(NominalKey::from_path(NominalKind::Atom, &path))
        }
        KindValueSyntax::Scalar(scalar) => {
            let name = scalar
                .name()
                .ok_or_else(|| missing_kind_child(scalar.syntax(), "scalar kind name"))?;
            let name = node_text(name.syntax())?;
            if let Some(range) = scalar.constraint() {
                return Ok(KindExpr::IntegerInterval(integer_interval(&name, &range)?));
            }
            match name.as_str() {
                "table/sort-order" | "sequence/sort-order" => KindExpr::Enum(mech_core::sort_order_key()),
                "id" => KindExpr::Id,
                "ix" | "index" => KindExpr::Index,
                name => {
                    if let Some(schema) = declarations.get(name) {
                        let resolved = ResolvedType::from_schema_body(
                            &schema.body,
                            &schema.dimension_parameters,
                        )
                        .map_err(|error| internal(anchor, error.to_string()))?;
                        if !resolved.dimension_parameters().is_empty() {
                            return Err(SourceSemanticError {
                                code: "source-semantics/unsupported-kind-value",
                                message: format!("declared kind {name:?} is not closed"),
                                anchor,
                            });
                        }
                        resolved.kind().clone()
                    } else {
                        builtin_kind_named(name)
                            .map(BuiltinScalarKind::kind_expr)
                            .ok_or_else(|| SourceSemanticError {
                                code: "source-semantics/unsupported-kind-value",
                                message: format!("unknown scalar kind {name:?}"),
                                anchor,
                            })?
                    }
                }
            }
        }
        KindValueSyntax::Map(map) => KindExpr::Map {
            key: Box::new(kind_expr(
                &map.key()
                    .ok_or_else(|| missing_kind_child(map.syntax(), "map key kind"))?,
                dimensions,
                declarations,
            )?),
            value: Box::new(kind_expr(
                &map.value()
                    .ok_or_else(|| missing_kind_child(map.syntax(), "map value kind"))?,
                dimensions,
                declarations,
            )?),
            cardinality: inferred_kind_dimension(dimensions, anchor)?,
        },
        KindValueSyntax::Set(set) => KindExpr::Set {
            element: Box::new(kind_expr(
                &set.element()
                    .ok_or_else(|| missing_kind_child(set.syntax(), "set element kind"))?,
                dimensions,
                declarations,
            )?),
            cardinality: set
                .literal_constraint()
                .as_ref()
                .map(|literal| kind_dimension(literal, declarations, &BTreeSet::new()))
                .transpose()?
                .map_or_else(
                    || inferred_kind_dimension(dimensions, anchor),
                    |dimension| Ok(dimension),
                )?,
        },
        KindValueSyntax::Matrix(matrix) => {
            let element = matrix
                .element()
                .ok_or_else(|| missing_kind_child(matrix.syntax(), "matrix element kind"))?;
            let extents = matrix_kind_extents(
                &matrix.dimensions(),
                dimensions,
                DimensionLifetime::Activation,
                declarations,
                &BTreeSet::new(),
                anchor,
            )?;
            KindExpr::Matrix {
                element: Box::new(kind_with_option_expr(&element, dimensions, declarations)?),
                dimensions: extents,
            }
        }
        KindValueSyntax::Tuple(tuple) => KindExpr::Tuple(
            tuple
                .item_kinds()
                .iter()
                .map(|kind| kind_with_option_expr(kind, dimensions, declarations))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        KindValueSyntax::Record(record) => {
            let names = record.fields();
            let kinds = record.field_kinds();
            if names.len() != kinds.len() {
                return Err(missing_kind_child(record.syntax(), "record field kind"));
            }
            KindExpr::Record(
                names
                    .iter()
                    .zip(&kinds)
                    .map(|(name, kind)| {
                        Ok(KindField {
                            name: node_text(name.syntax())?,
                            kind: annotation_kind_expr_with(kind, dimensions, declarations)?,
                        })
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?
                    .into_boxed_slice(),
            )
        }
        KindValueSyntax::Table(table) => {
            let names = table.field_names();
            let kinds = table.field_kinds();
            if names.len() != kinds.len() {
                return Err(missing_kind_child(table.syntax(), "table field kind"));
            }
            KindExpr::Table {
                columns: names
                    .iter()
                    .zip(&kinds)
                    .map(|(name, kind)| {
                        Ok(KindField {
                            name: node_text(name.syntax())?,
                            kind: annotation_kind_expr_with(kind, dimensions, declarations)?,
                        })
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?
                    .into_boxed_slice(),
                rows: table
                    .constraint()
                    .as_ref()
                    .map(|literal| kind_dimension(literal, declarations, &BTreeSet::new()))
                    .transpose()?
                    .map_or_else(
                        || inferred_kind_dimension(dimensions, anchor),
                        |dimension| Ok(dimension),
                    )?,
            }
        }
    })
}

fn inferred_kind_dimension(
    dimensions: &mut DimensionEnvironmentBuilder,
    anchor: SourceSemanticAnchor,
) -> Result<DimensionExpr, SourceSemanticError> {
    declare_inferred_extent(dimensions, DimensionLifetime::Activation, anchor)
}

fn declare_inferred_extent(
    dimensions: &mut DimensionEnvironmentBuilder,
    lifetime: DimensionLifetime,
    anchor: SourceSemanticAnchor,
) -> Result<DimensionExpr, SourceSemanticError> {
    dimensions
        .declare(
            DimensionParameterOrigin::Inferred,
            lifetime,
            DimensionExpr::Constant(0),
            None,
        )
        .map(DimensionExpr::Parameter)
        .map_err(|error| internal(anchor, format!("unable to declare kind extent: {error:?}")))
}

fn matrix_kind_extents(
    literals: &[LiteralSyntax],
    dimensions: &mut DimensionEnvironmentBuilder,
    lifetime: DimensionLifetime,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
    anchor: SourceSemanticAnchor,
) -> Result<Box<[DimensionExpr]>, SourceSemanticError> {
    // An omitted shape opens both matrix axes. Each explicit hole opens
    // only its own axis, preserving the constraints on adjacent axes.
    if literals.is_empty() {
        return Ok(Box::new([
            declare_inferred_extent(dimensions, lifetime, anchor)?,
            declare_inferred_extent(dimensions, lifetime, anchor)?,
        ]));
    }
    literals
        .iter()
        .map(|literal| {
            if literal.annotation().is_none()
                && matches!(literal.value(), Some(LiteralValueSyntax::Empty(_)))
            {
                declare_inferred_extent(
                    dimensions,
                    lifetime,
                    SourceSemanticAnchor::for_node(literal.syntax()),
                )
            } else {
                kind_dimension(literal, declarations, pending)
            }
        })
        .collect()
}

fn annotation_schema_with_declarations(
    annotation: &KindAnnotationSyntax,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
) -> Result<BuiltinSchema, SourceSemanticError> {
    let draft = annotation_schema_draft_with_declarations(annotation, declarations, pending)?;
    builtin_schema_for_annotation_body(&draft.body).ok_or_else(|| {
        SourceSemanticError::unsupported_kind(
            SourceSemanticAnchor::for_node(annotation.syntax()),
            "this value position requires a builtin scalar kind annotation",
        )
    })
}

fn builtin_schema_for_annotation_body(body: &SchemaBody) -> Option<BuiltinSchema> {
    match body {
        SchemaBody::Dynamic => Some(BuiltinSchema::Dynamic),
        SchemaBody::Option(payload) => option_schema(builtin_schema_for_annotation_body(payload)?),
        _ => builtin_schema_for_body(body),
    }
}

fn integer_interval(
    name: &str,
    range: &RangeExpressionSyntax,
) -> Result<IntegerInterval, SourceSemanticError> {
    let anchor = SourceSemanticAnchor::for_node(range.syntax());
    let error = |code, message: &str| SourceSemanticError {
        code,
        message: message.to_owned(),
        anchor,
    };
    let base = builtin_kind_named(name).map(BuiltinScalarKind::schema_body);
    let (signed, width) = match base {
        Some(SchemaBody::UnsignedInteger(width)) => (false, width),
        Some(SchemaBody::SignedInteger(width)) => (true, width),
        _ => {
            return Err(error(
                "source-semantics/unsupported-interval-domain",
                "fixed integer intervals require a signed or unsigned integer scalar kind",
            ));
        }
    };
    let bounds = range.bounds();
    let operators = range.operators();
    if bounds.len() != 2 || operators.len() != 1 {
        return Err(error(
            "source-semantics/unsupported-interval-step",
            "fixed integer intervals require two endpoints and no step operand",
        ));
    }
    let operator = node_text(operators[0].syntax())?;
    let upper_inclusive = match operator.trim() {
        ".." => false,
        "..=" => true,
        _ => {
            return Err(error(
                "source-semantics/unsupported-interval-operator",
                "fixed integer intervals require .. or ..=",
            ));
        }
    };
    let parse = |bound: &FormulaSyntax| -> Result<String, SourceSemanticError> {
        let text = node_text(bound.syntax())?;
        let text = text.trim().replace('_', "");
        let digits = text.strip_prefix('-').unwrap_or(&text);
        if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
            return Err(SourceSemanticError {
                code: "source-semantics/unsupported-interval-endpoint",
                message: "interval endpoints must be closed decimal integer literals".to_owned(),
                anchor: SourceSemanticAnchor::for_node(bound.syntax()),
            });
        }
        Ok(text)
    };
    let lower = parse(&bounds[0])?;
    let upper = parse(&bounds[1])?;
    let interval = if signed {
        IntegerInterval::Signed {
            width,
            lower: lower.parse().map_err(|_| {
                error(
                    "source-semantics/invalid-interval-bound",
                    "lower endpoint is outside the supported signed integer domain",
                )
            })?,
            upper: upper.parse().map_err(|_| {
                error(
                    "source-semantics/invalid-interval-bound",
                    "upper endpoint is outside the supported signed integer domain",
                )
            })?,
            upper_inclusive,
        }
    } else {
        IntegerInterval::Unsigned {
            width,
            lower: lower.parse().map_err(|_| {
                error(
                    "source-semantics/invalid-interval-bound",
                    "lower endpoint is outside the supported unsigned integer domain",
                )
            })?,
            upper: upper.parse().map_err(|_| {
                error(
                    "source-semantics/invalid-interval-bound",
                    "upper endpoint is outside the supported unsigned integer domain",
                )
            })?,
            upper_inclusive,
        }
    };
    if !interval.is_valid() {
        return Err(error(
            "source-semantics/invalid-interval-bound",
            "integer interval is empty, descending, or outside its declared width",
        ));
    }
    Ok(interval)
}

fn integer_interval_contains_draft(interval: IntegerInterval, data: &ValueDataDraft) -> bool {
    match data {
        ValueDataDraft::U8(v) => interval.contains_unsigned(u128::from(*v)),
        ValueDataDraft::U16(v) => interval.contains_unsigned(u128::from(*v)),
        ValueDataDraft::U32(v) => interval.contains_unsigned(u128::from(*v)),
        ValueDataDraft::U64(v) => interval.contains_unsigned(u128::from(*v)),
        ValueDataDraft::U128(v) => interval.contains_unsigned(*v),
        ValueDataDraft::I8(v) => interval.contains_signed(i128::from(*v)),
        ValueDataDraft::I16(v) => interval.contains_signed(i128::from(*v)),
        ValueDataDraft::I32(v) => interval.contains_signed(i128::from(*v)),
        ValueDataDraft::I64(v) => interval.contains_signed(i128::from(*v)),
        ValueDataDraft::I128(v) => interval.contains_signed(*v),
        _ => false,
    }
}

fn annotation_schema_draft_with_declarations(
    annotation: &KindAnnotationSyntax,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
) -> Result<SchemaDraft, SourceSemanticError> {
    let mut dimensions = DimensionEnvironmentBuilder::new();
    let body = annotation_schema_body(annotation, &mut dimensions, declarations, pending)?;
    Ok(SchemaDraft {
        body,
        dimension_parameters: dimensions.into_declarations(),
    })
}

fn annotation_schema_body(
    annotation: &KindAnnotationSyntax,
    dimensions: &mut DimensionEnvironmentBuilder,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
) -> Result<SchemaBody, SourceSemanticError> {
    let kind = annotation
        .kind()
        .ok_or_else(|| missing_kind_child(annotation.syntax(), "kind annotation"))?;
    optional_schema_body(&kind, dimensions, declarations, pending)
}

fn optional_schema_body(
    kind: &mech_syntax::document::KindWithOptionSyntax,
    dimensions: &mut DimensionEnvironmentBuilder,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
) -> Result<SchemaBody, SourceSemanticError> {
    let inner = kind
        .kind()
        .ok_or_else(|| missing_kind_child(kind.syntax(), "optional kind"))?;
    let mut body = kind_schema_body(&inner, dimensions, declarations, pending)?;
    if kind.question_mark().is_some() {
        body = SchemaBody::Option(Box::new(body));
    }
    Ok(body)
}

fn kind_schema_body(
    kind: &KindSyntax,
    dimensions: &mut DimensionEnvironmentBuilder,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
) -> Result<SchemaBody, SourceSemanticError> {
    let value = kind
        .value()
        .ok_or_else(|| missing_kind_child(kind.syntax(), "kind"))?;
    let anchor = SourceSemanticAnchor::for_node(value.syntax());
    Ok(match value {
        KindValueSyntax::Function(_) => return Err(function_kind_storage_error(kind.syntax())),
        KindValueSyntax::Any(_) => SchemaBody::Dynamic,
        KindValueSyntax::Empty(empty) => {
            return Err(SourceSemanticError {
                code: "source-semantics/unsupported-empty-kind-schema",
                message: "the empty kind cannot describe a materialized source input".to_owned(),
                anchor: SourceSemanticAnchor::for_node(empty.syntax()),
            });
        }
        KindValueSyntax::Nested(_) => SchemaBody::ReifiedType,
        KindValueSyntax::Atom(atom) => {
            let name = atom
                .name()
                .ok_or_else(|| missing_kind_child(atom.syntax(), "atom kind name"))?;
            let source = node_text(name.syntax())?;
            let path = CanonicalNominalPath::new(
                source
                    .trim_start_matches(':')
                    .split('/')
                    .filter(|segment| !segment.is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| internal(anchor, format!("invalid atom kind path: {error:?}")))?;
            SchemaBody::Atom(NominalKey::from_path(NominalKind::Atom, &path))
        }
        KindValueSyntax::Scalar(scalar) => {
            let name = scalar
                .name()
                .ok_or_else(|| missing_kind_child(scalar.syntax(), "scalar kind name"))?;
            let name = node_text(name.syntax())?;
            if let Some(range) = scalar.constraint() {
                SchemaBody::IntegerInterval(integer_interval(&name, &range)?)
            } else {
                match name.as_str() {
                    "table/sort-order" | "sequence/sort-order" => mech_core::sort_order_schema(),
                    "ix" | "index" => SchemaBody::Index,
                    "id" => SchemaBody::Id,
                    _ => match builtin_kind_named(&name) {
                        Some(kind) => kind.schema_body(),
                        None => {
                            if let Some(declaration) = declarations.get(&name) {
                                mech_core::rebase_schema_draft_dimensions(declaration, dimensions)
                                    .map_err(|error| {
                                        internal(
                                            anchor,
                                            format!(
                                                "unable to instantiate declared kind {name:?}: {error:?}"
                                            ),
                                        )
                                    })?
                            } else if pending.contains(&name) {
                                return Err(SourceSemanticError {
                                    code: "source-semantics/pending-kind-declaration",
                                    message: format!("declared kind {name:?} is not resolved yet"),
                                    anchor,
                                });
                            } else {
                                return Err(SourceSemanticError::unsupported_kind(
                                    anchor,
                                    format!("unknown scalar or declared kind {name:?}"),
                                ));
                            }
                        }
                    },
                }
            }
        }
        KindValueSyntax::Map(map) => SchemaBody::Map {
            key: Box::new(kind_schema_body(
                &map.key()
                    .ok_or_else(|| missing_kind_child(map.syntax(), "map key kind"))?,
                dimensions,
                declarations,
                pending,
            )?),
            value: Box::new(kind_schema_body(
                &map.value()
                    .ok_or_else(|| missing_kind_child(map.syntax(), "map value kind"))?,
                dimensions,
                declarations,
                pending,
            )?),
            cardinality: CardinalitySpec::Dynamic { upper_bound: None },
        },
        KindValueSyntax::Set(set) => SchemaBody::Set {
            element: Box::new(kind_schema_body(
                &set.element()
                    .ok_or_else(|| missing_kind_child(set.syntax(), "set element kind"))?,
                dimensions,
                declarations,
                pending,
            )?),
            cardinality: kind_extent(set.literal_constraint().as_ref(), declarations, pending)?,
        },
        KindValueSyntax::Matrix(matrix) => {
            let element = matrix
                .element()
                .ok_or_else(|| missing_kind_child(matrix.syntax(), "matrix element kind"))?;
            let element = optional_schema_body(&element, dimensions, declarations, pending)?;
            SchemaBody::Matrix {
                element: Box::new(element),
                dimensions: matrix_kind_extents(
                    &matrix.dimensions(),
                    dimensions,
                    DimensionLifetime::Turn,
                    declarations,
                    pending,
                    anchor,
                )?,
            }
        }
        KindValueSyntax::Tuple(tuple) => SchemaBody::Tuple(
            tuple
                .item_kinds()
                .iter()
                .map(|kind| optional_schema_body(kind, dimensions, declarations, pending))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ),
        KindValueSyntax::Record(record) => {
            let names = record.fields();
            let kinds = record.field_kinds();
            if names.len() != kinds.len() {
                return Err(missing_kind_child(record.syntax(), "record field kind"));
            }
            SchemaBody::Record(
                names
                    .iter()
                    .zip(&kinds)
                    .map(|(name, kind)| {
                        Ok(SchemaField {
                            name: node_text(name.syntax())?,
                            schema: annotation_schema_body(
                                kind,
                                dimensions,
                                declarations,
                                pending,
                            )?,
                        })
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?
                    .into_boxed_slice(),
            )
        }
        KindValueSyntax::Table(table) => {
            let names = table.field_names();
            let kinds = table.field_kinds();
            if names.len() != kinds.len() {
                return Err(missing_kind_child(table.syntax(), "table field kind"));
            }
            SchemaBody::Table {
                columns: names
                    .iter()
                    .zip(&kinds)
                    .map(|(name, kind)| {
                        Ok(SchemaField {
                            name: node_text(name.syntax())?,
                            schema: annotation_schema_body(
                                kind,
                                dimensions,
                                declarations,
                                pending,
                            )?,
                        })
                    })
                    .collect::<Result<Vec<_>, SourceSemanticError>>()?
                    .into_boxed_slice(),
                rows: kind_extent(table.constraint().as_ref(), declarations, pending)?,
            }
        }
    })
}

fn kind_extent(
    literal: Option<&LiteralSyntax>,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
) -> Result<CardinalitySpec, SourceSemanticError> {
    literal.map_or(
        Ok(CardinalitySpec::Dynamic { upper_bound: None }),
        |literal| {
            Ok(CardinalitySpec::Exact(kind_dimension(
                literal,
                declarations,
                pending,
            )?))
        },
    )
}

fn kind_dimension(
    literal: &LiteralSyntax,
    declarations: &BTreeMap<String, SchemaDraft>,
    pending: &BTreeSet<String>,
) -> Result<DimensionExpr, SourceSemanticError> {
    let Some(LiteralValueSyntax::Number(number)) = literal.value() else {
        return Err(SourceSemanticError {
            code: "source-semantics/unsupported-kind-dimension",
            message: "kind extents require unsigned integer constants".to_owned(),
            anchor: SourceSemanticAnchor::for_node(literal.syntax()),
        });
    };
    let annotation = literal
        .annotation()
        .map(|annotation| annotation_schema_with_declarations(&annotation, declarations, pending))
        .transpose()?;
    let suffix = selected_integer_suffix(&number)?;
    if let Some(kind) = annotation.or(suffix)
        && !matches!(
            kind,
            BuiltinSchema::U8
                | BuiltinSchema::U16
                | BuiltinSchema::U32
                | BuiltinSchema::U64
                | BuiltinSchema::U128
                | BuiltinSchema::I8
                | BuiltinSchema::I16
                | BuiltinSchema::I32
                | BuiltinSchema::I64
                | BuiltinSchema::I128
        )
    {
        return Err(SourceSemanticError {
            code: "source-semantics/unsupported-kind-dimension",
            message: "kind extents require an integer literal kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(literal.syntax()),
        });
    }
    let source = canonical_number_source(&number)?.replace('_', "");
    if (suffix.is_some() && decode_number(&source, None, suffix).is_none())
        || (annotation.is_some() && decode_number(&source, annotation, suffix).is_none())
    {
        return Err(SourceSemanticError {
            code: "source-semantics/unsupported-kind-dimension",
            message: "kind extent is not representable in its selected literal kind".to_owned(),
            anchor: SourceSemanticAnchor::for_node(literal.syntax()),
        });
    }
    let (negative, magnitude) = integer_parts(&source).ok_or_else(|| SourceSemanticError {
        code: "source-semantics/unsupported-kind-dimension",
        message: "kind extents require unsigned integer constants".to_owned(),
        anchor: SourceSemanticAnchor::for_node(literal.syntax()),
    })?;
    if negative {
        return Err(SourceSemanticError {
            code: "source-semantics/unsupported-kind-dimension",
            message: "kind extents require unsigned integer constants".to_owned(),
            anchor: SourceSemanticAnchor::for_node(literal.syntax()),
        });
    }
    u64::try_from(magnitude)
        .map(DimensionExpr::Constant)
        .map_err(|_| SourceSemanticError {
            code: "source-semantics/unsupported-kind-dimension",
            message: "kind extent exceeds the canonical u64 dimension range".to_owned(),
            anchor: SourceSemanticAnchor::for_node(literal.syntax()),
        })
}

fn specialize_annotation_dimensions(
    actual: &SchemaDraft,
    expected: &SchemaDraft,
    syntax: &SyntaxNode,
) -> Result<SchemaDraft, SourceSemanticError> {
    // Reifying an open cardinality through a kind scheme would introduce
    // another exact axis, even for an identity row-set annotation.
    if let SchemaBody::Set { element, cardinality: CardinalitySpec::Dynamic { upper_bound: None } } = &expected.body
        && crate::artifact::is_u64_row_key(element)
        && let (Ok(source), Ok(target)) = (actual.finalize_ref(), expected.finalize_ref())
        && source == target
    {
        return Ok(actual.clone());
    }
    fn shape(kind: &KindExpr) -> KindExpr {
        match kind {
            KindExpr::Matrix {
                element,
                dimensions,
            } => KindExpr::Matrix {
                element: Box::new(shape(element)),
                dimensions: dimensions.clone(),
            },
            KindExpr::Option(inner) => KindExpr::Option(Box::new(shape(inner))),
            KindExpr::Tuple(items) => KindExpr::Tuple(items.iter().map(shape).collect()),
            KindExpr::Record(fields) => KindExpr::Record(
                fields
                    .iter()
                    .map(|field| KindField {
                        name: field.name.clone(),
                        kind: shape(&field.kind),
                    })
                    .collect(),
            ),
            KindExpr::Table { columns, rows } => KindExpr::Table {
                columns: columns
                    .iter()
                    .map(|field| KindField {
                        name: field.name.clone(),
                        kind: shape(&field.kind),
                    })
                    .collect(),
                rows: rows.clone(),
            },
            KindExpr::Map {
                key,
                value,
                cardinality,
            } => KindExpr::Map {
                key: Box::new(shape(key)),
                value: Box::new(shape(value)),
                cardinality: cardinality.clone(),
            },
            KindExpr::Set {
                element,
                cardinality,
            } => KindExpr::Set {
                element: Box::new(shape(element)),
                cardinality: cardinality.clone(),
            },
            _ => KindExpr::Wildcard,
        }
    }
    let anchor = SourceSemanticAnchor::for_node(syntax);
    let error = |message: String| SourceSemanticError {
        code: "source-semantics/incompatible-annotation-shape",
        message,
        anchor,
    };
    let wrapped;
    let actual = if matches!(expected.body, SchemaBody::Option(_))
        && !matches!(actual.body, SchemaBody::Option(_))
    {
        wrapped = SchemaDraft {
            body: SchemaBody::Option(Box::new(actual.body.clone())),
            dimension_parameters: actual.dimension_parameters.clone(),
        };
        &wrapped
    } else {
        actual
    };
    let known = [actual, expected];
    let actual = ResolvedType::from_schema_body(&actual.body, &actual.dimension_parameters)
        .map_err(|failure| error(failure.to_string()))?;
    let expected = ResolvedType::from_schema_body(&expected.body, &expected.dimension_parameters)
        .map_err(|failure| error(failure.to_string()))?;
    let mut parameters = expected.dimension_parameters().to_vec();
    let input_shape = annotation_conversion_shape::input_shape(
        actual.kind(),
        &shape(expected.kind()),
        &mut parameters,
    )
    .ok_or_else(|| {
        error("annotation dimension count exceeds the canonical index range".to_owned())
    })?;
    let scheme = mech_core::KindScheme::new(
        Box::new([]),
        parameters.into_boxed_slice(),
        InputKindScheme::Fixed(vec![input_shape].into_boxed_slice()),
        vec![expected.kind().clone()].into_boxed_slice(),
        Box::new([]),
    )
    .map_err(|failure| error(format!("{failure:?}")))?;
    let resolved = mech_core::TypeConstraintEnvironment::new(TypeConstraintOrigin::new(
        "source annotation shape".to_owned(),
        None,
    ))
    .solve_scheme(&scheme, &[actual], None)
    .map_err(|failure| error(failure.to_string()))?;
    schema_draft_from_resolved(&resolved.outputs[0], anchor, &known)
}

/// A Boolean becomes numeric only when the source spells out the target kind.
fn cast_requires_annotation(step: &mech_core::ConversionStep) -> bool {
    use mech_core::{BuiltinScalarKind as K, ConversionStep as Step, ScalarConversion};

    match step {
        Step::Scalar(ScalarConversion::Builtin {
            source: K::Bool,
            target: K::F64,
            ..
        }) => true,
        Step::MatrixElements(inner)
        | Step::MatrixToSet(inner)
        | Step::OptionPayload(inner)
        | Step::OptionPresent(inner) => cast_requires_annotation(&inner.step),
        Step::MatrixToMap { key, value } => {
            cast_requires_annotation(&key.step) || cast_requires_annotation(&value.step)
        }
        _ => false,
    }
}

fn can_widen_set_result(actual: &SchemaDraft, expected: &SchemaDraft) -> bool {
    // An open set kind keeps the elements while forgetting the exact size.
    // A bounded or exact target still requires its ordinary kind check.
    matches!(
        (&actual.body, &expected.body),
        (
            SchemaBody::Set { element: source, cardinality },
            SchemaBody::Set { element: target, cardinality: CardinalitySpec::Dynamic { upper_bound: None } },
        ) if source == target && !matches!(cardinality, CardinalitySpec::Dynamic { upper_bound: None })
            && actual.finalize_body(source.as_ref().clone()).ok()
                == expected.finalize_body(target.as_ref().clone()).ok()
    )
}

fn schema_annotation_accepts(actual: &SchemaBody, expected: &SchemaBody) -> bool {
    fn cardinality(actual: &CardinalitySpec, expected: &CardinalitySpec) -> bool {
        actual == expected || matches!(expected, CardinalitySpec::Dynamic { upper_bound: None })
    }
    if actual == expected || matches!(expected, SchemaBody::Dynamic) {
        return true;
    }
    match (actual, expected) {
        (SchemaBody::Option(a), SchemaBody::Option(b)) => schema_annotation_accepts(a, b),
        (SchemaBody::Tuple(a), SchemaBody::Tuple(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b)
                    .all(|(a, b)| schema_annotation_accepts(a, b))
        }
        (SchemaBody::Record(a), SchemaBody::Record(b)) => {
            a.len() == b.len()
                && b.iter().all(|b| {
                    a.iter()
                        .find(|a| a.name == b.name)
                        .is_some_and(|a| schema_annotation_accepts(&a.schema, &b.schema))
                })
        }
        (
            SchemaBody::Matrix {
                element: a,
                dimensions: ad,
            },
            SchemaBody::Matrix {
                element: b,
                dimensions: bd,
            },
        ) => ad == bd && schema_annotation_accepts(a, b),
        (
            SchemaBody::Set {
                element: a,
                cardinality: ac,
            },
            SchemaBody::Set {
                element: b,
                cardinality: bc,
            },
        ) => cardinality(ac, bc) && schema_annotation_accepts(a, b),
        (
            SchemaBody::Map {
                key: ak,
                value: av,
                cardinality: ac,
            },
            SchemaBody::Map {
                key: bk,
                value: bv,
                cardinality: bc,
            },
        ) => {
            cardinality(ac, bc)
                && schema_annotation_accepts(ak, bk)
                && schema_annotation_accepts(av, bv)
        }
        (
            SchemaBody::Table {
                columns: a,
                rows: ar,
            },
            SchemaBody::Table {
                columns: b,
                rows: br,
            },
        ) => {
            cardinality(ar, br)
                && a.len() == b.len()
                && a.iter().zip(b).all(|(a, b)| {
                    a.name == b.name && schema_annotation_accepts(&a.schema, &b.schema)
                })
        }
        _ => false,
    }
}

fn missing_kind_child(syntax: &SyntaxNode, child: &str) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/missing-typed-child",
        message: format!("canonical {child} is missing"),
        anchor: SourceSemanticAnchor::for_node(syntax),
    }
}

fn require_literal_schema(
    annotation: Option<BuiltinSchema>,
    actual: BuiltinSchema,
    syntax: &SyntaxNode,
) -> Result<(), SourceSemanticError> {
    if annotation.is_none_or(|schema| {
        schema == actual
            || schema == BuiltinSchema::Dynamic
            || option_payload_schema(schema) == Some(actual)
    }) {
        return Ok(());
    }
    Err(SourceSemanticError {
        code: "source-semantics/incompatible-literal-kind",
        message: "literal value does not satisfy its kind annotation".to_owned(),
        anchor: SourceSemanticAnchor::for_node(syntax),
    })
}

fn selected_integer_suffix(
    number: &mech_syntax::document::NumberSyntax,
) -> Result<Option<BuiltinSchema>, SourceSemanticError> {
    let Some(real) = number.real() else {
        return Ok(None);
    };
    let Some(value) = real.value() else {
        return Err(SourceSemanticError {
            code: "source-semantics/missing-typed-child",
            message: "number requires a selected real-number form".to_owned(),
            anchor: SourceSemanticAnchor::for_node(number.syntax()),
        });
    };
    let Some(integer) = IntegerLiteralSyntax::cast(value) else {
        return Ok(None);
    };
    integer_literal_suffix(&integer)
}

fn integer_literal_suffix(
    integer: &IntegerLiteralSyntax,
) -> Result<Option<BuiltinSchema>, SourceSemanticError> {
    let Some(typed) = integer.typed() else {
        return Ok(None);
    };
    if typed.has_exponent_suffix() {
        return Ok(None);
    }
    let suffix = typed.suffix().ok_or_else(|| SourceSemanticError {
        code: "source-semantics/missing-typed-child",
        message: "typed integer requires a suffix".to_owned(),
        anchor: SourceSemanticAnchor::for_node(typed.syntax()),
    })?;
    let suffix = node_text(suffix.syntax())?;
    let schema = builtin_kind_named(&suffix)
        .filter(|kind| is_numeric(*kind))
        .and_then(builtin_schema)
        .ok_or_else(|| SourceSemanticError {
            code: "source-semantics/unsupported-number-kind-suffix",
            message: format!("typed integer suffix {suffix:?} is not a builtin numeric kind"),
            anchor: SourceSemanticAnchor::for_node(typed.syntax()),
        })?;
    Ok(Some(schema))
}

pub(crate) fn count_map_literal(entries: &[mech_syntax::document::MapEntrySyntax]) -> bool {
    !entries.is_empty()
        && entries.iter().all(|entry| {
            entry
                .value()
                .is_some_and(|value| bare_unsigned_decimal(value.syntax()).is_some())
        })
}

/// Read the spelling of a bare decimal, before any floating-point rounding.
fn bare_unsigned_decimal(syntax: &SyntaxNode) -> Option<u64> {
    bare_decimal(syntax)?.parse().ok()
}

pub(crate) fn bare_decimal(syntax: &SyntaxNode) -> Option<String> {
    let source = syntax.text().ok()?;
    let source = source.trim();
    let digits = source.strip_prefix('-').unwrap_or(source);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit() || byte == b'_') {
        return None;
    }
    Some(source.replace('_', ""))
}

fn canonical_number_source(
    number: &mech_syntax::document::NumberSyntax,
) -> Result<String, SourceSemanticError> {
    canonical_numeric_text(number.syntax())
}

fn canonical_numeric_text(syntax: &SyntaxNode) -> Result<String, SourceSemanticError> {
    fn suffix_ranges(
        node: &SyntaxNode,
        ranges: &mut Vec<TextRange>,
    ) -> Result<(), SourceSemanticError> {
        if let Some(integer) = IntegerLiteralSyntax::cast(node.clone()) {
            integer_literal_suffix(&integer)?;
        }
        if let Some(typed) = mech_syntax::document::TypedIntegerSyntax::cast(node.clone()) {
            if !typed.has_exponent_suffix()
                && let Some(suffix) = typed.suffix()
            {
                ranges.push(suffix.syntax().range());
            }
            return Ok(());
        }
        for child in node.children() {
            suffix_ranges(&child, ranges)?;
        }
        Ok(())
    }
    // Only typed suffix nodes select a numeric kind. Hexadecimal digits and
    // scientific/rational component text never create an alternate suffix rule.
    let mut source = node_text(syntax)?;
    let start = syntax.range().start.0;
    let mut ranges = Vec::new();
    suffix_ranges(syntax, &mut ranges)?;
    for range in ranges.into_iter().rev() {
        source.replace_range(
            (range.start.0 - start) as usize..(range.end.0 - start) as usize,
            "",
        );
    }
    Ok(source)
}

fn integer_parts(source: &str) -> Option<(bool, u128)> {
    let (negative, magnitude) = source
        .strip_prefix('-')
        .map_or((false, source), |value| (true, value));
    let (radix, digits) = if let Some(value) = magnitude.strip_prefix("0x") {
        (16, value)
    } else if let Some(value) = magnitude.strip_prefix("0o") {
        (8, value)
    } else if let Some(value) = magnitude.strip_prefix("0b") {
        (2, value)
    } else if let Some(value) = magnitude.strip_prefix("0d") {
        (10, value)
    } else {
        (10, magnitude)
    };
    Some((negative, u128::from_str_radix(digits, radix).ok()?))
}

fn signed_integer_value(source: &str) -> Option<i128> {
    let (negative, magnitude) = integer_parts(source)?;
    if !negative {
        return i128::try_from(magnitude).ok();
    }
    if magnitude == i128::MAX as u128 + 1 {
        return Some(i128::MIN);
    }
    i128::try_from(magnitude).ok()?.checked_neg()
}

fn real_value(source: &str) -> Option<f64> {
    let source = source.strip_prefix('+').unwrap_or(source);
    integer_parts(source)
        .map(|(negative, magnitude)| {
            if negative {
                -(magnitude as f64)
            } else {
                magnitude as f64
            }
        })
        .or_else(|| source.parse::<f64>().ok())
}

/// Decode each component at its own precision. A binary64 intermediate
/// would move decimal inputs near binary32 ties across the midpoint.
fn binary32(source: &str) -> Option<F32Bits> {
    let source = source.strip_prefix('+').unwrap_or(source);
    let value = if let Some((negative, magnitude)) = integer_parts(source) {
        if negative {
            -(magnitude as f32)
        } else {
            magnitude as f32
        }
    } else {
        source.parse::<f32>().ok()?
    };
    value.is_finite().then(|| F32Bits::from_f32(value))
}

fn scalar_data(schema: BuiltinSchema, source: &str) -> Option<ValueDataDraft> {
    let signed = || signed_integer_value(source);
    let unsigned = || {
        let (negative, magnitude) = integer_parts(source)?;
        (!negative).then_some(magnitude)
    };
    let float = || real_value(source);
    Some(match schema {
        BuiltinSchema::U8 => ValueDataDraft::U8(u8::try_from(unsigned()?).ok()?),
        BuiltinSchema::U16 => ValueDataDraft::U16(u16::try_from(unsigned()?).ok()?),
        BuiltinSchema::U32 => ValueDataDraft::U32(u32::try_from(unsigned()?).ok()?),
        BuiltinSchema::U64 => ValueDataDraft::U64(u64::try_from(unsigned()?).ok()?),
        BuiltinSchema::Index => {
            let value = u64::try_from(unsigned()?).ok()?;
            if value == 0 {
                return None;
            }
            ValueDataDraft::Index(value)
        }
        BuiltinSchema::U128 => ValueDataDraft::U128(unsigned()?),
        BuiltinSchema::I8 => ValueDataDraft::I8(i8::try_from(signed()?).ok()?),
        BuiltinSchema::I16 => ValueDataDraft::I16(i16::try_from(signed()?).ok()?),
        BuiltinSchema::I32 => ValueDataDraft::I32(i32::try_from(signed()?).ok()?),
        BuiltinSchema::I64 => ValueDataDraft::I64(i64::try_from(signed()?).ok()?),
        BuiltinSchema::I128 => ValueDataDraft::I128(signed()?),
        BuiltinSchema::F32 => ValueDataDraft::F32(binary32(source)?),
        BuiltinSchema::F64 => ValueDataDraft::F64(F64Bits::from_f64(float()?)),
        BuiltinSchema::C32 => ValueDataDraft::Complex32(Complex32Bits::new(
            binary32(source)?,
            F32Bits::from_f32(0.0),
        )),
        BuiltinSchema::C64 => ValueDataDraft::Complex64(Complex64Bits::new(
            F64Bits::from_f64(float()?),
            F64Bits::from_f64(0.0),
        )),
        BuiltinSchema::R64 => ValueDataDraft::Rational64 {
            numerator: i64::try_from(signed()?).ok()?,
            denominator: 1,
        },
        _ => return None,
    })
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) fn index_literal(source: &str) -> Option<std::num::NonZeroU64> {
    let (_, ValueDataDraft::Index(value)) =
        decode_number(source, Some(BuiltinSchema::Index), None)?
    else {
        return None;
    };
    std::num::NonZeroU64::new(value)
}

fn decode_number(
    source: &str,
    annotation: Option<BuiltinSchema>,
    suffix: Option<BuiltinSchema>,
) -> Option<(BuiltinSchema, ValueDataDraft)> {
    let source = source.replace('_', "");
    let option = annotation.filter(|schema| option_payload_schema(*schema).is_some());
    let annotation = annotation.map(|schema| option_payload_schema(schema).unwrap_or(schema));
    if let Some((real, imaginary)) =
        mech_core::type_system::conversion::complex_literal_parts(&source)
    {
        let schema = annotation
            .filter(|schema| *schema != BuiltinSchema::Dynamic)
            .unwrap_or(BuiltinSchema::C64);
        let data = match schema {
            BuiltinSchema::C32 => {
                ValueDataDraft::Complex32(Complex32Bits::new(binary32(real)?, binary32(imaginary)?))
            }
            BuiltinSchema::C64 => ValueDataDraft::Complex64(Complex64Bits::new(
                F64Bits::from_f64(real_value(real)?),
                F64Bits::from_f64(real_value(imaginary)?),
            )),
            _ => return None,
        };
        return wrap_optional_number(option, schema, data);
    }
    // Fix the representation before rounding. In particular no integer,
    // rational or binary32 store passes through a default binary64 value.
    #[cfg(feature = "semantic-compiler")]
    if let Some(schema) = annotation.or(suffix)
        && let Some(repr) =
            builtin_kind(schema).and_then(mech_core::type_system::quantity::Repr::from_builtin)
        && !repr.is_complex()
    {
        use mech_core::type_system::quantity::{Number, NumericKind};
        let n = Number::literal(&source, None)
            .ok()?
            .resolve(Some(&NumericKind::scalar(repr)))
            .ok()?;
        return wrap_optional_number(option, schema, crate::numeric_storage::data(&n)?);
    }
    if let Some((numerator, denominator)) = source.split_once('/') {
        let schema = annotation
            .filter(|schema| *schema != BuiltinSchema::Dynamic)
            .unwrap_or(BuiltinSchema::R64);
        if schema != BuiltinSchema::R64 {
            return None;
        }
        let (negative_numerator, numerator) = integer_parts(numerator)?;
        let (negative_denominator, denominator) = integer_parts(denominator)?;
        if negative_denominator {
            return None;
        }
        let (numerator, denominator) = mech_core::type_system::conversion::ratio::rational64(
            negative_numerator,
            [numerator],
            [denominator],
            0,
        )?;
        return wrap_optional_number(
            option,
            schema,
            ValueDataDraft::Rational64 {
                numerator,
                denominator,
            },
        );
    }
    let number = source.as_str();
    let annotated = annotation.filter(|schema| *schema != BuiltinSchema::Dynamic);
    let magnitude = number.strip_prefix('-').unwrap_or(number);
    let explicitly_based = ["0d", "0x", "0o", "0b"]
        .into_iter()
        .any(|prefix| magnitude.starts_with(prefix));
    let schema = if !explicitly_based && number.contains(['e', 'E']) {
        annotated.unwrap_or(BuiltinSchema::F64)
    } else {
        annotated.or(suffix).unwrap_or(if explicitly_based {
            BuiltinSchema::I64
        } else {
            BuiltinSchema::F64
        })
    };
    wrap_optional_number(option, schema, scalar_data(schema, number)?)
}

fn wrap_optional_number(
    option: Option<BuiltinSchema>,
    schema: BuiltinSchema,
    data: ValueDataDraft,
) -> Option<(BuiltinSchema, ValueDataDraft)> {
    let Some(option) = option else {
        return Some((schema, data));
    };
    (option_payload_schema(option) == Some(schema)).then(|| {
        (
            option,
            ValueDataDraft::Option(OptionDraft {
                present: true,
                value: Some(Box::new(data)),
            }),
        )
    })
}

fn required_child<T>(
    value: Option<T>,
    syntax: &SyntaxNode,
    expected: &'static str,
) -> Result<T, SourceSemanticError> {
    value.ok_or_else(|| SourceSemanticError {
        code: "source-semantics/missing-typed-child",
        message: format!("{} requires {expected}", syntax_kind_name(syntax.kind())),
        anchor: SourceSemanticAnchor::for_node(syntax),
    })
}

/// Keep arguments in source order until the selected declaration binds them.
pub(crate) fn call_arguments(
    arguments: Option<&ArgumentListSyntax>,
    has_receiver: bool,
) -> Result<(Vec<String>, Vec<ExpressionSyntax>), SourceSemanticError> {
    ordered_arguments(
        arguments
            .into_iter()
            .flat_map(ArgumentListSyntax::arguments),
        has_receiver,
    )
}

pub(crate) fn ordered_arguments(
    arguments: impl IntoIterator<Item = AnyCallArgumentSyntax>,
    has_receiver: bool,
) -> Result<(Vec<String>, Vec<ExpressionSyntax>), SourceSemanticError> {
    let mut values = Vec::new();
    let mut names = Vec::new();
    if has_receiver {
        names.push(String::new());
    }
    for argument in arguments {
        match argument {
            AnyCallArgumentSyntax::Positional(argument) => {
                let value =
                    required_child(argument.value(), argument.syntax(), "an argument value")?;
                values.push(value);
                names.push(String::new());
            }
            AnyCallArgumentSyntax::Bound(argument) => {
                let name =
                    required_child(argument.name(), argument.syntax(), "a bound argument name")?;
                let value = required_child(
                    argument.value(),
                    argument.syntax(),
                    "a bound argument value",
                )?;
                names.push(node_text(name.syntax())?);
                values.push(value);
            }
        }
    }
    Ok((names, values))
}

fn node_text(node: &SyntaxNode) -> Result<String, SourceSemanticError> {
    node.text().map_err(|error| SourceSemanticError {
        code: "source-semantics/source-range",
        message: format!("unable to read canonical source range: {error:?}"),
        anchor: SourceSemanticAnchor::for_node(node),
    })
}

fn internal(anchor: SourceSemanticAnchor, message: String) -> SourceSemanticError {
    SourceSemanticError {
        code: "source-semantics/internal",
        message,
        anchor,
    }
}

fn syntax_kind_name(kind: SyntaxKind) -> String {
    format!("{kind:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_record_preserves_independent_axis_identity() {
        fn find_expression(node: SyntaxNode) -> Option<ExpressionSyntax> {
            ExpressionSyntax::cast(node.clone())
                .or_else(|| node.children().find_map(find_expression))
        }
        let parsed = mech_syntax::document::parse_canonical_document(
            mech_syntax::document::TextSnapshot::new(
                DocumentId(86), Revision(1), "(flag<bool>? | true => {nodes: rebuilt.nodes, costs: rebuilt.costs} | false => {nodes: retained.nodes, costs: retained.costs})",
            ).unwrap(),
            mech_syntax::document::ParseConfig::default(),
        );
        assert!(parsed.is_strictly_clean());
        let expression = find_expression(parsed.syntax()).unwrap();
        let anchor = SourceSemanticAnchor::for_node(expression.syntax());
        let mut builder = SemanticBuilder::new(anchor);
        let record = |origin| SchemaDraft {
            dimension_parameters: (0..2)
                .map(|id| DimensionParameterDeclaration {
                    id: DimensionParameterId::new(id),
                    origin,
                    lifetime: DimensionLifetime::Turn,
                    lower_bound: DimensionExpr::Constant(0),
                    upper_bound: None,
                })
                .collect(),
            body: SchemaBody::Record(Box::new([
                SchemaField {
                    name: "nodes".into(),
                    schema: SchemaBody::Matrix {
                        element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W64)),
                        dimensions: Box::new([
                            DimensionExpr::Constant(1),
                            DimensionExpr::Parameter(DimensionParameterId::new(1)),
                        ]),
                    },
                },
                SchemaField {
                    name: "costs".into(),
                    schema: SchemaBody::Matrix {
                        element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W32)),
                        dimensions: Box::new([
                            DimensionExpr::Constant(1),
                            DimensionExpr::Parameter(DimensionParameterId::new(0)),
                        ]),
                    },
                },
            ])),
        };
        let rebuilt = record(DimensionParameterOrigin::Inferred);
        let mut retained = record(DimensionParameterOrigin::Explicit);
        retained.dimension_parameters[1].origin = DimensionParameterOrigin::Inferred;
        assert_ne!(
            rebuilt.finalize_ref().unwrap(),
            retained.finalize_ref().unwrap()
        );
        assert!(annotation_shape_identity::equivalent(&rebuilt, &retained));
        for (name, schema) in [("rebuilt", rebuilt), ("retained", retained)] {
            let index = builder.inputs.len() as u32;
            builder.inputs.push(PendingInput {
                name: name.into(),
                schema: schema.into(),
                anchor,
            });
            builder.bindings.insert(
                name.into(),
                PendingBinding::Value(PendingValue::Input(index)),
            );
        }
        builder.expression(&expression).unwrap();
    }

    #[test]
    fn recursive_result_specialization_preserves_independent_axis_identity() {
        let parsed = mech_syntax::document::parse_canonical_document(
            mech_syntax::document::TextSnapshot::new(DocumentId(85), Revision(1), "true").unwrap(),
            mech_syntax::document::ParseConfig::default(),
        );
        let parameter = |id, origin| DimensionParameterDeclaration {
            id: DimensionParameterId::new(id),
            origin,
            lifetime: DimensionLifetime::Turn,
            lower_bound: DimensionExpr::Constant(0),
            upper_bound: None,
        };
        let matrix = |dimensions: Vec<DimensionExpr>| SchemaBody::Matrix {
            element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W32)),
            dimensions: dimensions.into_boxed_slice(),
        };
        let record = |a, b| {
            SchemaBody::Record(Box::new([
                SchemaField {
                    name: "first".into(),
                    schema: a,
                },
                SchemaField {
                    name: "second".into(),
                    schema: b,
                },
            ]))
        };
        let actual = SchemaDraft {
            body: record(
                matrix(vec![
                    DimensionExpr::Constant(1),
                    DimensionExpr::Parameter(DimensionParameterId::new(0)),
                ]),
                matrix(vec![
                    DimensionExpr::Constant(1),
                    DimensionExpr::Parameter(DimensionParameterId::new(1)),
                ]),
            ),
            dimension_parameters: Box::new([
                parameter(0, DimensionParameterOrigin::Inferred),
                parameter(1, DimensionParameterOrigin::Explicit),
            ]),
        };
        let expected = SchemaDraft {
            body: record(
                matrix(vec![
                    DimensionExpr::Parameter(DimensionParameterId::new(0)),
                    DimensionExpr::Parameter(DimensionParameterId::new(1)),
                ]),
                matrix(vec![
                    DimensionExpr::Parameter(DimensionParameterId::new(2)),
                    DimensionExpr::Parameter(DimensionParameterId::new(3)),
                ]),
            ),
            dimension_parameters: (0..4)
                .map(|id| parameter(id, DimensionParameterOrigin::Inferred))
                .collect(),
        };
        let mut block = PendingControlBlock {
            id: crate::ControlBlockId(0),
            parameters: Vec::new(),
            operations: vec![PendingControlOperation {
                body: PendingControlOperationBody::Recur(0),
                inputs: Vec::new(),
                schema: expected.into(),
            }],
            yield_value: PendingControlValue::Local(0),
        };
        assert!(block.specialize_tail_recur_result(&actual, &parsed.syntax()));
        assert_eq!(block.operations[0].schema, actual);
    }

    #[test]
    fn control_diagnostics_report_limit_and_result_separately() {
        let parsed = mech_syntax::document::parse_canonical_document(
            mech_syntax::document::TextSnapshot::new(DocumentId(83), Revision(1), "true").unwrap(),
            mech_syntax::document::ParseConfig::default(),
        );
        let syntax = parsed.syntax();
        let anchor = SourceSemanticAnchor::for_node(&syntax);
        for (limit, body, expected) in [
            (
                crate::MAX_CONTROL_BLOCKS as u32,
                SchemaBody::Bool,
                "source-semantics/control-block-limit",
            ),
            (
                0,
                SchemaBody::Dynamic,
                "source-semantics/unsupported-control-result",
            ),
        ] {
            let mut builder = SemanticBuilder::new(anchor);
            builder.next_control_block = limit;
            builder.inputs.push(PendingInput {
                name: "value".to_owned(),
                schema: SchemaDraft {
                    body,
                    dimension_parameters: Box::new([]),
                }
                .into(),
                anchor,
            });
            let result = builder.control_block_with(
                &syntax,
                &crate::MatchPattern::Bind,
                &BTreeMap::new(),
                PendingValue::Input(0),
                &mut Vec::new(),
                &mut Vec::new(),
                |_| Ok(PendingValue::Input(0)),
            );
            let error = result.err().expect("must reject unsupported block");
            assert_eq!(error.code, expected);
            assert_eq!(error.anchor, anchor);
            if limit != 0 {
                assert!(
                    error
                        .message
                        .contains(&crate::MAX_CONTROL_BLOCKS.to_string())
                );
            } else {
                assert!(error.message.contains("Dynamic"));
            }
        }
    }

    #[cfg(all(feature = "matrix", feature = "u8"))]
    #[test]
    fn control_record_buffer_capture_reaches_canonical_artifact() {
        let source = "choose(flag<bool>, bytes<[u8]>) => (out<[u8]>) :=\n  record := {bytes: bytes}\n  out := (flag? | true => record.bytes | false => bytes).\nchoose(flag<bool>, bytes<[u8]>)\n";
        let parsed = mech_syntax::document::parse_canonical_document(
            mech_syntax::document::TextSnapshot::new(DocumentId(84), Revision(1), source).unwrap(),
            mech_syntax::document::ParseConfig::default(),
        );
        assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
        let mut catalog = mech_core::FunctionCatalogBuilder::new();
        crate::install_intrinsic_resident(&mut catalog).unwrap();
        CanonicalSourceFrontend
            .compile_document_with_catalog(
                &DocumentSyntax::cast(parsed.syntax()).unwrap(),
                Arc::new(catalog.build().unwrap()),
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
    }

    #[test]
    fn mixed_control_schema_walk_visits_each_nested_declaration_once() {
        let schema = |body| SchemaDraft {
            body,
            dimension_parameters: Box::new([]),
        };
        let nested = PendingMatch {
            partial: false,
            captures: Vec::new(),
            arms: vec![PendingMatchArm {
                pattern: crate::MatchPattern::Structural(crate::CollectionPattern::Bind {
                    local: 0,
                    schema: schema(SchemaBody::Bool),
                }),
                guard: None,
                body: PendingControlBlock {
                    id: crate::ControlBlockId(2),
                    parameters: vec![(
                        crate::ControlParameterSource::PatternBinding(0),
                        schema(SchemaBody::Index).into(),
                    )],
                    operations: Vec::new(),
                    yield_value: PendingControlValue::Parameter(0),
                },
            }],
        };
        let comprehension = PendingComprehension {
            id: crate::ControlBlockId(1),
            kind: crate::ComprehensionKind::Matrix,
            steps: vec![comprehension::PendingComprehensionStep::Operation(
                comprehension::PendingComprehensionOperation {
                    local: 0,
                    body: PendingControlOperationBody::Match(nested),
                    inputs: Box::new([]),
                    schema: schema(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)),
                },
            )]
            .into_boxed_slice(),
            yield_value: comprehension::PendingCollectionValue::Local(0),
        };
        let root = PendingMatch {
            partial: false,
            captures: Vec::new(),
            arms: vec![PendingMatchArm {
                pattern: crate::MatchPattern::Wildcard,
                guard: None,
                body: PendingControlBlock {
                    id: crate::ControlBlockId(0),
                    parameters: Vec::new(),
                    operations: vec![PendingControlOperation {
                        body: PendingControlOperationBody::Comprehension(comprehension),
                        inputs: Vec::new(),
                        schema: schema(SchemaBody::String).into(),
                    }],
                    yield_value: PendingControlValue::Local(0),
                },
            }],
        };
        let mut visited = Vec::new();
        root.visit_schemas(&[], &mut |schema| visited.push(schema.body.clone()));
        assert_eq!(visited.len(), 4);
        for body in [
            SchemaBody::Bool,
            SchemaBody::Index,
            SchemaBody::FloatingPoint(mech_core::FloatWidth::W64),
            SchemaBody::String,
        ] {
            assert_eq!(
                visited.iter().filter(|visited| **visited == body).count(),
                1
            );
        }
    }

    #[test]
    fn retained_components_follow_the_finalized_parent_parameter_order() {
        let anchor = SourceSemanticAnchor {
            document: DocumentId(0x549),
            revision: Revision(1),
            range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
        };
        let first = DimensionParameterId::new(0);
        let second = DimensionParameterId::new(1);
        let parameter = |id| DimensionParameterDeclaration {
            id,
            origin: DimensionParameterOrigin::Inferred,
            lifetime: DimensionLifetime::Turn,
            lower_bound: DimensionExpr::Constant(0),
            upper_bound: None,
        };
        let matrix = |rows, columns| SchemaBody::Matrix {
            element: Box::new(SchemaBody::Bool),
            dimensions: vec![
                DimensionExpr::Parameter(rows),
                DimensionExpr::Parameter(columns),
            ]
            .into_boxed_slice(),
        };
        let draft = SchemaDraft {
            dimension_parameters: vec![parameter(first), parameter(second)].into_boxed_slice(),
            body: SchemaBody::Tuple(
                vec![matrix(second, first), matrix(first, second)].into_boxed_slice(),
            ),
        };
        let mut builder = SchemaTableBuilder::new();
        let handle = retain_schema_tree(anchor, &mut builder, &draft).unwrap();
        let build = builder.finish().unwrap();
        let root = build.table.get(build.resolve(handle).unwrap()).unwrap();
        let SchemaBody::Tuple(children) = root.body() else {
            panic!("root schema remains a tuple")
        };
        assert_eq!(children.len(), 2);
        assert_ne!(children[0], children[1]);
        for child in children {
            let expected = root.canonical_component_schema(child).unwrap();
            assert!(
                build.table.find_by_key(expected.key()).is_some(),
                "every child retained by the source frontend uses its finalized parent numbering",
            );
        }
    }

    #[test]
    fn unresolved_source_never_allocates_placeholder_nodes_or_constants() {
        fn find_expression(node: SyntaxNode) -> Option<ExpressionSyntax> {
            ExpressionSyntax::cast(node.clone())
                .or_else(|| node.children().find_map(find_expression))
        }
        for source in ["_", "unknown(math/add(1,2))"] {
            let parsed = mech_syntax::document::parse_canonical_document(
                mech_syntax::document::TextSnapshot::new(DocumentId(0x548), Revision(1), source)
                    .unwrap(),
                mech_syntax::document::ParseConfig::default(),
            );
            assert!(parsed.is_strictly_clean());
            let expression = find_expression(parsed.syntax()).unwrap();
            let mut builder =
                SemanticBuilder::new(SourceSemanticAnchor::for_node(expression.syntax()));
            match builder.expression(&expression) {
                Ok((value, syntax)) => {
                    assert!(matches!(value, PendingValue::UnresolvedEmpty(_)));
                    assert!(builder.nodes.is_empty());
                    assert!(builder.constants.is_empty());
                    builder.publish("result", None, value, &syntax);
                    assert_eq!(
                        builder.finish().err().unwrap().code,
                        "source-semantics/unresolved-empty-expression"
                    );
                }
                Err(error) => {
                    assert_eq!(error.code, "source-semantics/unknown-function");
                    assert!(builder.nodes.is_empty());
                    assert!(builder.constants.is_empty());
                    assert!(builder.outputs.is_empty());
                }
            }
        }
    }

    #[test]
    fn table_conformance_allocates_a_distinct_constant() {
        let anchor = SourceSemanticAnchor {
            document: DocumentId(1),
            revision: Revision(1),
            range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
        };
        let mut builder = SemanticBuilder::new(anchor);
        let original = builder.constant(
            BuiltinSchema::F64,
            ValueDataDraft::F64(F64Bits::from_f64(1.0)),
        );
        let converted = builder
            .conform_table_value(
                original,
                BuiltinSchema::U8,
                "small",
                &SyntaxNode::new_root(
                    std::sync::Arc::new(mech_syntax::document::GreenNode {
                        id: mech_syntax::document::NodeId(1),
                        kind: SyntaxKind::Literal,
                        text_len: mech_syntax::document::TextSize::ZERO,
                        children: Default::default(),
                        flags: NodeFlags::NONE,
                        structural_hash: 0,
                    }),
                    mech_syntax::document::TextSnapshot::new(DocumentId(1), Revision(1), "")
                        .unwrap(),
                ),
            )
            .unwrap();
        assert!(matches!(original, PendingValue::Constant(0)));
        assert!(matches!(converted, PendingValue::Constant(1)));
        assert_eq!(
            builder.constants[0].schema,
            builtin_schema_draft(BuiltinSchema::F64)
        );
        assert!(matches!(builder.constants[0].data, ValueDataDraft::F64(_)));
        assert_eq!(
            builder.constants[1].schema,
            builtin_schema_draft(BuiltinSchema::U8)
        );
        assert!(matches!(builder.constants[1].data, ValueDataDraft::U8(1)));
    }
}

#[cfg(test)]
#[path = "review_tests.rs"]
mod review_tests;

#[cfg(test)]
#[path = "mask_review_tests.rs"]
mod mask_review_tests;

impl SemanticBuilder {
    fn retain_activation_pattern_nodes(
        &mut self,
        start: usize,
        constraint_start: usize,
        inputs: &mut [PendingValue],
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let generated = self.nodes.split_off(start);
        let mut remap = BTreeMap::new();
        let mut next = start as u32;
        for (offset, node) in generated.iter().enumerate() {
            if !matches!(node.body, PendingNodeBody::CollectionBinding) {
                remap.insert(start as u32 + offset as u32, next);
                next += 1;
            }
        }
        let remap_value = |value: &mut PendingValue| -> Result<(), SourceSemanticError> {
            let PendingValue::Node(index) = value else {
                return Ok(());
            };
            if (*index as usize) < start {
                return Ok(());
            }
            *index = *remap.get(index).ok_or_else(|| SourceSemanticError {
                code: "source-semantics/activation-computed-pattern-binding",
                message:
                    "a computed activation pattern cannot depend on a binding from the same pattern"
                        .to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;
            Ok(())
        };
        for mut node in generated {
            if matches!(node.body, PendingNodeBody::CollectionBinding) {
                continue;
            }
            for input in &mut node.inputs {
                remap_value(input)?;
            }
            self.nodes.push(node);
        }
        for input in inputs {
            remap_value(input)?;
        }
        for constraint in &mut self.constraints[constraint_start..] {
            remap_value(&mut constraint.value)?;
        }
        Ok(())
    }

    fn resolve_structural_match_pattern(
        &self,
        pattern: &comprehension::SourcePattern,
        binding_start: usize,
        activation: bool,
        inputs: &mut Vec<PendingValue>,
        captures: &mut Vec<(u16, PendingSchema, bool)>,
    ) -> Result<
        crate::CollectionPattern<SchemaDraft, crate::MatchPatternValue<usize>>,
        SourceSemanticError,
    > {
        let invalid = || SourceSemanticError {
            code: "source-semantics/unsupported-match",
            message: "structural match patterns require constants and lexical bindings".to_owned(),
            anchor: self.anchor,
        };
        Ok(match pattern {
            crate::CollectionPattern::Wildcard => crate::CollectionPattern::Wildcard,
            crate::CollectionPattern::Bind { local, schema } => crate::CollectionPattern::Bind {
                local: *local,
                schema: self.schema_draft_of(*schema)?.into(),
            },
            crate::CollectionPattern::Equal(value) => {
                let value = match value {
                    PendingValue::Constant(index) => crate::MatchPatternValue::Literal(*index),
                    PendingValue::Node(index)
                        if (*index as usize) >= binding_start
                            && matches!(
                                self.nodes[*index as usize].body,
                                PendingNodeBody::CollectionBinding
                            ) =>
                    {
                        crate::MatchPatternValue::Binding(*index - binding_start as u32)
                    }
                    value if activation => {
                        let schema = self.schema_draft_of(*value)?;
                        let input = match inputs.iter().position(|existing| existing == value) {
                            Some(input) => input,
                            None => {
                                inputs.push(*value);
                                inputs.len() - 1
                            }
                        };
                        let input = u16::try_from(input).map_err(|_| invalid())?;
                        if !captures.iter().any(|(existing, _, _)| *existing == input) {
                            captures.push((
                                input,
                                schema.into(),
                                !matches!(value, PendingValue::Input(_)),
                            ));
                        }
                        crate::MatchPatternValue::Input(input)
                    }
                    _ => return Err(invalid()),
                };
                crate::CollectionPattern::Equal(value)
            }
            crate::CollectionPattern::Enum { ordinal, payload } => crate::CollectionPattern::Enum {
                ordinal: *ordinal,
                payload: payload
                    .as_deref()
                    .map(|payload| {
                        self.resolve_structural_match_pattern(
                            payload,
                            binding_start,
                            activation,
                            inputs,
                            captures,
                        )
                        .map(Box::new)
                    })
                    .transpose()?,
            },
            crate::CollectionPattern::Tuple(items) => crate::CollectionPattern::Tuple(
                items
                    .iter()
                    .map(|item| {
                        self.resolve_structural_match_pattern(
                            item,
                            binding_start,
                            activation,
                            inputs,
                            captures,
                        )
                    })
                    .collect::<Result<_, _>>()?,
            ),
            crate::CollectionPattern::Array {
                prefix,
                rest,
                suffix,
            } => crate::CollectionPattern::Array {
                prefix: prefix
                    .iter()
                    .map(|item| {
                        self.resolve_structural_match_pattern(
                            item,
                            binding_start,
                            activation,
                            inputs,
                            captures,
                        )
                    })
                    .collect::<Result<_, _>>()?,
                rest: rest
                    .as_deref()
                    .map(|item| {
                        self.resolve_structural_match_pattern(
                            item,
                            binding_start,
                            activation,
                            inputs,
                            captures,
                        )
                        .map(Box::new)
                    })
                    .transpose()?,
                suffix: suffix
                    .iter()
                    .map(|item| {
                        self.resolve_structural_match_pattern(
                            item,
                            binding_start,
                            activation,
                            inputs,
                            captures,
                        )
                    })
                    .collect::<Result<_, _>>()?,
            },
        })
    }

    fn match_expression(
        &mut self,
        scrutinee: PendingValue,
        arms: &[mech_syntax::document::MatchArmSyntax],
        syntax: &SyntaxNode,
        expected_result: Option<&SchemaDraft>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let arms = arms
            .iter()
            .map(|arm| {
                Ok(SourceMatchArm {
                    pattern: Some(self.required(arm.pattern(), arm.syntax(), "match pattern")?),
                    guard: arm.guard(),
                    body: SourceMatchBody::Expression(self.required(
                        arm.value(),
                        arm.syntax(),
                        "match result",
                    )?),
                    syntax: arm.syntax().clone(),
                })
            })
            .collect::<Result<Vec<_>, SourceSemanticError>>()?;
        let source = self.schema_draft_of(scrutinee)?;
        if let SchemaBody::Matrix {element,..} = &source.body
            && matches!(element.as_ref(), SchemaBody::Option(_))
            && arms.iter().any(|arm| arm.pattern.as_ref().is_some_and(|p| {
                matches!(p.value(), Some(PatternValueSyntax::Expression(ref e)) if is_absence_pattern(e))
            })) {
            return self.lift_matrix(scrutinee, "match", syntax, |builder, item| {
                builder.lower_match_expression(item, &arms, syntax, false, None, false)
            });
        }
        self.lower_match_expression(scrutinee, &arms, syntax, false, expected_result, false)
    }

    /// Artifact block IDs start at zero per root and follow preorder within
    /// that root. A nested expression continues its enclosing block sequence.
    fn begin_control_tree(&mut self) -> u32 {
        let previous = self.next_control_block;
        if self.control_depth == 0 {
            self.next_control_block = 0;
        }
        previous
    }

    fn lower_match_expression(
        &mut self,
        scrutinee: PendingValue,
        arms: &[SourceMatchArm],
        syntax: &SyntaxNode,
        partial: bool,
        expected_result: Option<&SchemaDraft>,
        activation: bool,
    ) -> Result<PendingValue, SourceSemanticError> {
        self.match_depth += 1;
        let saved_next = self.begin_control_tree();
        let result = self.lower_match_expression_inner(
            scrutinee,
            arms,
            syntax,
            partial,
            expected_result,
            activation,
        );
        if self.control_depth == 0 {
            self.next_control_block = saved_next;
        }
        self.match_depth -= 1;
        result
    }

    fn lower_match_expression_inner(
        &mut self,
        scrutinee: PendingValue,
        arms: &[SourceMatchArm],
        syntax: &SyntaxNode,
        partial: bool,
        expected_result: Option<&SchemaDraft>,
        activation: bool,
    ) -> Result<PendingValue, SourceSemanticError> {
        let error = |message: &str, syntax: &SyntaxNode| SourceSemanticError {
            code: "source-semantics/unsupported-match",
            message: message.to_owned(),
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        let scrutinee_schema = self.schema_draft_of(scrutinee)?;
        // A selected scalar can carry unused source-axis declarations in its
        // draft. Literal compatibility follows the same finalized schema
        // identity later used by the artifact, not those unused declarations.
        let literal_scrutinee_schema = scrutinee_schema.finalize_ref().map_err(|error| {
            internal(SourceSemanticAnchor::for_node(syntax), format!("{error:?}"))
        })?;
        let mut inputs = vec![scrutinee];
        let mut captures = Vec::new();
        let mut lowered = Vec::<PendingMatchArm>::new();
        let mut coverage =
            StructuralPatternCoverage::new(structural_coverage_space(&scrutinee_schema));
        // An arm returning its own unwrapped binding establishes a concrete
        // result kind for unsuffixed numeric literals in the absence arm.
        let identity_payload = match &scrutinee_schema.body {
            SchemaBody::Option(inner) if arms.iter().any(SourceMatchArm::returns_binding) => {
                Some(schema_component(&scrutinee_schema, inner))
            }
            _ => None,
        };
        let mut result_schema = None::<(SchemaDraft, mech_core::Schema)>;
        let mut open_results = Vec::<String>::new();
        for arm in arms {
            if activation && coverage.is_complete() {
                return Err(SourceSemanticError {
                    code: "source-semantics/unreachable-activation-arm",
                    message: "an unguarded irrefutable activation arm must be last".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(&arm.syntax),
                });
            }
            let saved = self.bindings.clone();
            let saved_definitions = self.scope_definitions.clone();
            let binding_start = self.nodes.len();
            let constraint_start = self.constraints.len();
            let lowered_arm = (|| -> Result<PendingMatchArm, SourceSemanticError> {
                let mut pattern_bindings = BTreeMap::new();
                let pattern = match arm.pattern.as_ref() {
                    None => crate::MatchPattern::Wildcard,
                    Some(pattern_syntax) => match self.required(
                        pattern_syntax.value(),
                        pattern_syntax.syntax(),
                        "pattern value",
                    )? {
                        PatternValueSyntax::Wildcard(_) => crate::MatchPattern::Wildcard,
                        PatternValueSyntax::Expression(expression)
                            if !matches!(scrutinee_schema.body, SchemaBody::Set { .. })
                                || singleton_set_item(&expression).is_none() =>
                        {
                            if is_absence_pattern(&expression) && matches!(scrutinee_schema.body, SchemaBody::Option(_)) {
                                let PendingValue::Constant(index) = self.constant_draft(scrutinee_schema.clone(), ValueDataDraft::Option(OptionDraft{present:false,value:None})) else { unreachable!() };
                                crate::MatchPattern::Structural(crate::CollectionPattern::Equal(crate::MatchPatternValue::Literal(index)))
                            } else if let Some(variable) = standalone_pattern_variable(&expression) {
                                let Some(VariableStemSyntax::Identifier(identifier)) =
                                    variable.stem()
                                else {
                                    return Err(error(
                                        "match binding requires a lexical identifier",
                                        variable.syntax(),
                                    ));
                                };
                                let mut binding_schema: PendingSchema = match &scrutinee_schema.body
                                {
                                    SchemaBody::Option(payload) if !activation => {
                                        schema_component(&scrutinee_schema, payload).into()
                                    }
                                    _ => scrutinee_schema.clone(),
                                };
                                if let Some(annotation) = variable.annotation() {
                                    let mut schema = self.annotation_schema_draft(&annotation)?;
                                    if !schema.dimension_parameters.is_empty() {
                                        schema = specialize_annotation_dimensions(
                                            &binding_schema,
                                            &schema,
                                            variable.syntax(),
                                        )
                                        .or_else(|_| {
                                            specialize_annotation_dimensions(
                                                &scrutinee_schema,
                                                &schema,
                                                variable.syntax(),
                                            )
                                        })?;
                                    }
                                    if schema != binding_schema && schema != scrutinee_schema {
                                        return Err(error(
                                            "match binding requires the scrutinee or its optional payload schema",
                                            variable.syntax(),
                                        ));
                                    }
                                    binding_schema = schema.into();
                                }
                                // Give a lexical binding its own call-local region. Besides
                                // making ordinary matches explicit, this lets a recursive
                                // invocation bind the new scrutinee without aliasing the
                                // caller's frame.
                                let node = self.collection_binding(
                                    binding_schema.clone(),
                                    variable.annotation().is_none(),
                                    "match-binding",
                                    variable.syntax(),
                                )?;
                                let value = PendingValue::Node(node);
                                self.bindings.insert(
                                    node_text(identifier.syntax())?,
                                    PendingBinding::Value(value),
                                );
                                pattern_bindings.insert(node, 0);
                                crate::MatchPattern::Structural(crate::CollectionPattern::Bind {
                                    local: 0,
                                    schema: binding_schema.into_owned(),
                                })
                            } else {
                                let start = self.nodes.len();
                                let literal = self
                                    .expression_with_expected(
                                        &expression,
                                        Some(ExpectedSchema::Value(&scrutinee_schema)),
                                    )?
                                    .0;
                                let PendingValue::Constant(index) = literal else {
                                    return Err(error(
                                        "match literal patterns must be constant",
                                        expression.syntax(),
                                    ));
                                };
                                if self.constants[index].schema != scrutinee_schema
                                    && self.constants[index].schema.finalize_ref().ok().as_ref()
                                        != Some(&literal_scrutinee_schema)
                                {
                                    return Err(SourceSemanticError {
                                        code: "source-semantics/incompatible-match-pattern",
                                        message:
                                            "match literal pattern must have the scrutinee schema"
                                                .to_owned(),
                                        anchor: SourceSemanticAnchor::for_node(expression.syntax()),
                                    });
                                }
                                if self.nodes.len() != start {
                                    return Err(error(
                                        "match literal pattern cannot execute operations",
                                        expression.syntax(),
                                    ));
                                }
                                match &self.constants[index].data {
                                    ValueDataDraft::Enum(EnumDraft {
                                        ordinal,
                                        payload: None,
                                    }) if matches!(
                                        scrutinee_schema.body,
                                        SchemaBody::Enum { .. }
                                    ) =>
                                    {
                                        crate::MatchPattern::Structural(
                                            crate::CollectionPattern::Enum {
                                                ordinal: *ordinal,
                                                payload: None,
                                            },
                                        )
                                    }
                                    _ => crate::MatchPattern::Literal(index),
                                }
                            }
                        }
                        _ => {
                            let mut names = BTreeMap::new();
                            let source = self.collection_pattern(
                                &pattern_syntax,
                                &scrutinee_schema,
                                binding_start,
                                &mut names,
                            )?;
                            if !activation
                                && self.nodes[binding_start..].iter().any(|node| {
                                    !matches!(node.body, PendingNodeBody::CollectionBinding)
                                })
                            {
                                return Err(error(
                                    "computed structural patterns belong to the computed-pattern owner",
                                    pattern_syntax.syntax(),
                                ));
                            }
                            source.bindings(&mut |local, schema| {
                                let PendingValue::Node(index) = schema else {
                                    unreachable!("source pattern binding is a lexical node")
                                };
                                pattern_bindings.insert(*index, local);
                            });
                            crate::MatchPattern::Structural(self.resolve_structural_match_pattern(
                                &source,
                                binding_start,
                                activation,
                                &mut inputs,
                                &mut captures,
                            )?)
                        }
                    },
                };
                if matches!(pattern, crate::MatchPattern::Literal(_))
                    && !crate::is_control_literal_schema(&literal_scrutinee_schema)
                {
                    return Err(error(
                        "literal patterns require a concrete scalar scrutinee",
                        syntax,
                    ));
                }
                if (matches!(pattern, crate::MatchPattern::Bind)
                    || matches!(pattern, crate::MatchPattern::Structural(_)))
                    && !scrutinee_schema
                        .finalize_ref()
                        .is_ok_and(|schema| crate::is_control_pattern_schema(&schema))
                {
                    return Err(error(
                        "match bindings require a supported value schema",
                        syntax,
                    ));
                }
                let guard = if let Some(guard) = arm.guard.clone() {
                    let (block, schema) = self.control_block(
                        &guard,
                        &pattern,
                        &pattern_bindings,
                        scrutinee,
                        &mut inputs,
                        &mut captures,
                        None,
                    )?;
                    if schema.body != SchemaBody::Bool {
                        return Err(SourceSemanticError {
                            code: "source-semantics/non-boolean-operator-kind",
                            message: "match guard requires Boolean schema".to_owned(),
                            anchor: SourceSemanticAnchor::for_node(guard.syntax()),
                        });
                    }
                    Some(block)
                } else {
                    None
                };
                let absent_literal_hint = identity_payload.as_ref().filter(|_| {
                    matches!(&arm.body, SourceMatchBody::Expression(result) if numeric_boundaries::open_number(result.syntax()))
                        && arm.pattern.as_ref().is_some_and(|p| matches!(p.value(), Some(PatternValueSyntax::Expression(e)) if is_absence_pattern(&e)))
                });
                let open_result = match &arm.body {
                    SourceMatchBody::Expression(result) if expected_result.is_none() => {
                        // In an undeclared match only a bare integer spelling
                        // defers defaulting until another arm supplies a kind.
                        // A declared output instead guides every arm above.
                        bare_decimal(result.syntax())
                    }
                    _ => None,
                };
                let peer_hint = open_result
                    .as_ref()
                    .filter(|_| lowered.len() > open_results.len())
                    .and(result_schema.as_ref().map(|(draft, _)| draft))
                    .filter(|schema| {
                        builtin_schema_for_body(&schema.body)
                            .and_then(builtin_kind)
                            .is_some_and(is_numeric)
                    });
                let (mut body, mut schema) = match &arm.body {
                    SourceMatchBody::Expression(result) => self.control_block(
                        result,
                        &pattern,
                        &pattern_bindings,
                        scrutinee,
                        &mut inputs,
                        &mut captures,
                        expected_result.or(absent_literal_hint).or(peer_hint),
                    )?,
                    SourceMatchBody::Activation {
                        items,
                        states,
                        syntax,
                    } => {
                        let saved_writer_inputs = states
                            .iter()
                            .map(|state| {
                                let writer = self.states[*state as usize].producer_node as usize;
                                (*state, self.nodes[writer].inputs[0])
                            })
                            .collect::<Vec<_>>();
                        let result = self.control_block_with(
                            syntax,
                            &pattern,
                            &pattern_bindings,
                            scrutinee,
                            &mut inputs,
                            &mut captures,
                            |builder| {
                                for item in items {
                                    match item.kind() {
                                        SyntaxKind::VariableDefine => {
                                            builder.definition(
                                                &VariableDefineSyntax::cast(item.clone()).unwrap(),
                                            )?;
                                        }
                                        SyntaxKind::TupleDestructure => {
                                            builder.document_tuple_destructure(item)?;
                                        }
                                        SyntaxKind::VariableAssign | SyntaxKind::OpAssign => {
                                            builder.document_assignment(item)?;
                                        }
                                        SyntaxKind::Expression => {
                                            builder.expression(
                                                &ExpressionSyntax::cast(item.clone()).unwrap(),
                                            )?;
                                        }
                                        _ => unreachable!("activation body was preflighted"),
                                    }
                                }
                                let values = states
                                    .iter()
                                    .map(|state| builder.current_state_value(*state))
                                    .collect();
                                builder.pack_activation_values(values, syntax)
                            },
                        );
                        for (state, value) in saved_writer_inputs {
                            let writer = self.states[state as usize].producer_node as usize;
                            self.nodes[writer].inputs[0] = value;
                        }
                        result?
                    }
                };
                if let Some(expected) = expected_result
                    && can_widen_set_result(&schema, expected)
                {
                    if !body.specialize_tail_recur_result(expected, &arm.syntax) {
                        self.reify_selected_result(&mut body, expected, &arm.syntax)?;
                    }
                    schema = expected.clone();
                }
                // When a typed arm follows open literals, resolve those
                // literals from their original spelling, never rounded bits.
                if open_result.is_none()
                    && !open_results.is_empty()
                    && open_results.len() == lowered.len()
                    && let Some(base) = builtin_schema_for_body(&schema.body)
                    && builtin_kind(base).is_some_and(is_numeric)
                {
                    for (prior, source) in lowered.iter_mut().zip(open_results.drain(..)) {
                        let (_, data) =
                            decode_number(&source, Some(base), None).ok_or_else(|| {
                                SourceSemanticError {
                                    code: "source-semantics/invalid-number-literal",
                                    message: format!("match result {source} does not fit {base:?}"),
                                    anchor: SourceSemanticAnchor::for_node(&arm.syntax),
                                }
                            })?;
                        let PendingValue::Constant(index) = self.constant(base, data) else {
                            unreachable!("numeric literal must be a constant");
                        };
                        prior.body.yield_value = PendingControlValue::Constant(index);
                    }
                    result_schema = None;
                } else if let Some(source) = open_result
                    && open_results.len() == lowered.len()
                    && matches!(body.yield_value, PendingControlValue::Constant(_))
                {
                    open_results.push(source);
                }
                self.join_arm_result(
                    &mut result_schema,
                    &mut lowered,
                    &mut body,
                    schema,
                    expected_result,
                    activation,
                    &arm.syntax,
                )?;
                Ok(PendingMatchArm {
                    pattern,
                    guard,
                    body,
                })
            })();
            self.bindings = saved;
            self.scope_definitions = saved_definitions;
            let lowered_arm = match lowered_arm {
                Ok(lowered_arm) => {
                    if activation {
                        self.retain_activation_pattern_nodes(
                            binding_start,
                            constraint_start,
                            &mut inputs,
                            &arm.syntax,
                        )?;
                    } else {
                        self.nodes.truncate(binding_start);
                    }
                    lowered_arm
                }
                Err(error) => {
                    self.nodes.truncate(binding_start);
                    self.constraints.truncate(constraint_start);
                    return Err(error);
                }
            };
            if lowered_arm.guard.is_none() {
                match &lowered_arm.pattern {
                    crate::MatchPattern::Literal(index) => {
                        if let ValueDataDraft::Bool(value) = self.constants[*index].data {
                            coverage.cover_bool(value);
                        }
                    }
                    crate::MatchPattern::Wildcard | crate::MatchPattern::Bind => {
                        coverage.cover_all();
                    }
                    crate::MatchPattern::Structural(crate::CollectionPattern::Equal(crate::MatchPatternValue::Literal(i)))
                        if matches!(self.constants[*i].data,ValueDataDraft::Option(OptionDraft{present:false,..})) => coverage.cover_bool(false),
                    crate::MatchPattern::Structural(pattern) => {
                        cover_structural_pattern(
                            &mut coverage,
                            pattern,
                            &scrutinee_schema,
                            &|value| match value {
                                crate::MatchPatternValue::Literal(index) => {
                                    match self.constants[*index].data {
                                        ValueDataDraft::Bool(value) => Some(value),
                                        _ => None,
                                    }
                                }
                                crate::MatchPatternValue::Binding(_)
                                | crate::MatchPatternValue::Input(_) => None,
                            },
                        );
                    }
                }
            }
            lowered.push(lowered_arm);
        }
        if !partial && !coverage.is_complete() {
            return Err(SourceSemanticError {
                code: "source-semantics/non-exhaustive-match",
                message: "match needs an unguarded wildcard/binding or complete finite structural coverage".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let index = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: if activation {
                PendingNodeBody::Activation(PendingMatch {
                    partial,
                    captures,
                    arms: lowered,
                })
            } else {
                PendingNodeBody::Match(PendingMatch {
                    partial,
                    captures,
                    arms: lowered,
                })
            },
            inferable_projection: false,
            inputs,
            schema: result_schema.expect("exhaustive match has arms").0.into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: "match".to_owned(),
                role: "match",
                detail: None,
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        Ok(PendingValue::Node(index))
    }

    /// All selected blocks publish a single physical schema. A declared
    /// open dimension admits distinct sizes, but each arm must still yield
    /// a value of that same schema after selection.
    fn join_arm_result(
        &mut self,
        output: &mut Option<(SchemaDraft, mech_core::Schema)>,
        prior: &mut [PendingMatchArm],
        body: &mut PendingControlBlock,
        schema: SchemaDraft,
        declared: Option<&SchemaDraft>,
        activation: bool,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let finalize = |schema: &SchemaDraft| {
            schema.finalize_ref().map_err(|error| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    format!("unable to finalize match result schema: {error:?}"),
                )
            })
        };
        let candidate = finalize(&schema)?;
        let Some((expected, identity)) = output else {
            *output = Some((schema, candidate));
            return Ok(());
        };
        if *identity == candidate || body.specialize_tail_recur_result(expected, syntax) {
            return Ok(());
        }
        if prior.iter().all(|arm| arm.body.tail_recur_result())
            && prior
                .iter_mut()
                .all(|arm| arm.body.specialize_tail_recur_result(&schema, syntax))
        {
            *output = Some((schema, candidate));
            return Ok(());
        }
        if !activation
            && !body.tail_recur_result()
            && prior.iter().all(|arm| !arm.body.tail_recur_result())
        {
            let common =
                selected_matrix_result_schema(expected).unwrap_or_else(|| expected.clone());
            let next = selected_matrix_result_schema(&schema).unwrap_or_else(|| schema.clone());
            let selected = if finalize(&common)? == finalize(&next)? {
                Some(&common)
            } else {
                declared.filter(|target| {
                    selected_matrix_result::admits(expected, target)
                        && selected_matrix_result::admits(&schema, target)
                })
            };
            if let Some(selected) = selected {
                let selected_id = finalize(selected)?;
                if *identity != selected_id {
                    for arm in prior {
                        self.reify_selected_result(&mut arm.body, selected, syntax)?;
                    }
                }
                if candidate != selected_id {
                    self.reify_selected_result(body, selected, syntax)?;
                }
                *output = Some((selected.clone(), selected_id));
                return Ok(());
            }
        }
        Err(SourceSemanticError {
            code: "source-semantics/incompatible-match-result-kind",
            message: format!(
                "match arms require one exact result schema. Expected {:?}, found {:?}",
                identity.body(),
                candidate.body(),
            ),
            anchor: SourceSemanticAnchor::for_node(syntax),
        })
    }

    fn reify_selected_result(
        &mut self,
        body: &mut PendingControlBlock,
        selected: &SchemaDraft,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        let mut inputs = vec![body.yield_value];
        let operation = if matches!(selected.body, SchemaBody::Set { .. }) {
            if let PendingControlValue::Local(index) = body.yield_value
                && index as usize + 1 == body.operations.len()
                && let Some(tail) = body.operations.last_mut()
                && matches!(&tail.body, PendingControlOperationBody::Operation { operation, .. }
                    if operation.module_path.as_ref() == ["set"]
                        && matches!(operation.operation_name.as_str(),
                            "define" | "union" | "intersection" | "difference" | "symmetric-difference"))
            {
                // These producers can write the open kind themselves. The
                // final value has no reader inside this arm.
                tail.schema = selected.clone().into();
                return Ok(());
            }
            // The open empty set contributes no elements and lets the existing
            // set merge publish the chosen arm at the declared cardinality.
            let PendingValue::Constant(empty) = self.empty_set(selected.clone()) else {
                unreachable!("an empty set is a constant");
            };
            inputs.push(PendingControlValue::Constant(empty));
            "set/union"
        } else {
            "convert/kind"
        };
        let contract = self
            .source_operation_contract(operation, inputs.len(), selected)
            .ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    "missing selected result conversion contract".to_owned(),
                )
            })?;
        let index = u32::try_from(body.operations.len()).map_err(|_| {
            internal(
                SourceSemanticAnchor::for_node(syntax),
                "selected block operation count overflow".to_owned(),
            )
        })?;
        body.operations.push(PendingControlOperation {
            body: PendingControlOperationBody::Operation {
                operation: operation_reference(operation),
                contract,
            },
            inputs,
            schema: selected.clone().into(),
        });
        body.yield_value = PendingControlValue::Local(index);
        Ok(())
    }

    fn control_block(
        &mut self,
        expression: &ExpressionSyntax,
        pattern: &crate::MatchPattern<usize, SchemaDraft>,
        pattern_bindings: &BTreeMap<u32, u32>,
        scrutinee: PendingValue,
        inputs: &mut Vec<PendingValue>,
        captures: &mut Vec<(u16, PendingSchema, bool)>,
        expected: Option<&SchemaDraft>,
    ) -> Result<(PendingControlBlock, SchemaDraft), SourceSemanticError> {
        self.control_block_with(
            expression.syntax(),
            pattern,
            pattern_bindings,
            scrutinee,
            inputs,
            captures,
            |builder| {
                let (value, _) = builder.expression_with_expected(expression, expected.map(ExpectedSchema::CallArgument))?;
                expected.map_or(Ok(value), |expected| {
                    builder.conform_schema_draft(
                        value,
                        expected,
                        expression.syntax(),
                        "source-semantics/incompatible-function-output",
                        "function arm does not satisfy its declared output kind",
                    )
                })
            },
        )
    }

    fn control_block_with(
        &mut self,
        syntax: &SyntaxNode,
        pattern: &crate::MatchPattern<usize, SchemaDraft>,
        pattern_bindings: &BTreeMap<u32, u32>,
        scrutinee: PendingValue,
        inputs: &mut Vec<PendingValue>,
        captures: &mut Vec<(u16, PendingSchema, bool)>,
        build: impl FnOnce(&mut Self) -> Result<PendingValue, SourceSemanticError>,
    ) -> Result<(PendingControlBlock, SchemaDraft), SourceSemanticError> {
        let rejected = |code, message: String| SourceSemanticError {
            code,
            message,
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        let id = self.next_control_block;
        self.next_control_block = id
            .checked_add(1)
            .filter(|id| *id as usize <= crate::MAX_CONTROL_BLOCKS)
            .ok_or_else(|| {
                rejected(
                    "source-semantics/control-block-limit",
                    format!(
                        "cannot allocate control block {id}: maximum control block count is {}",
                        crate::MAX_CONTROL_BLOCKS
                    ),
                )
            })?;
        let start = self.nodes.len();
        self.control_depth += 1;
        let result =
            build(self).and_then(|value| self.schema_draft_of(value).map(|schema| (value, schema)));
        self.control_depth -= 1;
        let mut nodes = self.nodes.split_off(start);
        let (mut value, schema) = result?;
        self.lower_ieee_block(start, &mut nodes, &mut value);
        let result_value = |schema: &PendingSchema| {
            schema
                .finalize_ref()
                .is_ok_and(|schema| crate::is_control_result_schema(&schema))
        };
        let intermediate_value = |schema: &PendingSchema| {
            schema
                .finalize_ref()
                .is_ok_and(|schema| !matches!(schema.body(), SchemaBody::Dynamic))
        };
        if !result_value(&schema) {
            return Err(rejected(
                "source-semantics/unsupported-control-result",
                format!(
                    "selected block result has unsupported schema: {:?}",
                    schema.body
                ),
            ));
        }
        let mut parameters = Vec::<(crate::ControlParameterSource, PendingSchema)>::new();
        let mut parameter_values = Vec::new();
        let mut resolve =
            |value: PendingValue| -> Result<PendingControlValue, SourceSemanticError> {
                match value {
                    PendingValue::Constant(index) => Ok(PendingControlValue::Constant(index)),
                    PendingValue::Node(index) if index as usize >= start => {
                        Ok(PendingControlValue::Local(index - start as u32))
                    }
                    PendingValue::UnresolvedEmpty(_) => Err(rejected(
                        "source-semantics/unresolved-control-value",
                        "selected block uses an empty value whose type is unresolved".to_owned(),
                    )),
                    _ => {
                        if let Some(index) = parameter_values
                            .iter()
                            .position(|existing| *existing == value)
                        {
                            return Ok(PendingControlValue::Parameter(index as u16));
                        }
                        let schema = self.schema_draft_of(value)?;
                        let pattern_binding = if let PendingValue::Node(index) = value {
                            pattern_bindings.get(&index).copied()
                        } else {
                            None
                        };
                        // Pattern bindings have already been checked against their
                        // projected schema. Array-rest bindings deliberately carry
                        // a per-turn dimension, so they are not ordinary closed
                        // captures and must retain that live schema into the block.
                        if pattern_binding.is_none()
                            && !schema
                                .finalize_ref()
                                .is_ok_and(|schema| crate::is_control_capture_schema(&schema))
                        {
                            return Err(rejected(
                                "source-semantics/unsupported-control-capture",
                                format!(
                                    "selected block captures a value with unsupported schema: {:?}",
                                    schema.body
                                ),
                            ));
                        }
                        let source = if matches!(pattern, crate::MatchPattern::Bind)
                            && value == scrutinee
                        {
                            crate::ControlParameterSource::Scrutinee
                        } else if let Some(local) = pattern_binding {
                            crate::ControlParameterSource::PatternBinding(local)
                        } else {
                            let input = match inputs.iter().position(|existing| *existing == value)
                            {
                                Some(index) => index,
                                None => {
                                    inputs.push(value);
                                    inputs.len() - 1
                                }
                            };
                            let input = u16::try_from(input).map_err(|_| rejected("source-semantics/control-parameter-limit", "selected block exceeds the representable input, capture, or parameter count (65536)".to_owned()))?;
                            let capture = match captures
                                .iter()
                                .position(|(existing, _, _)| *existing == input)
                            {
                                Some(index) => index,
                                None => {
                                    captures.push((
                                        input,
                                        schema.clone().into(),
                                        !matches!(value, PendingValue::Input(_)),
                                    ));
                                    captures.len() - 1
                                }
                            };
                            crate::ControlParameterSource::Capture(
                                    u16::try_from(capture).map_err(|_| rejected("source-semantics/control-parameter-limit", "selected block exceeds the representable input, capture, or parameter count (65536)".to_owned()))?,
                                )
                        };
                        let ordinal = u16::try_from(parameters.len()).map_err(|_| rejected("source-semantics/control-parameter-limit", "selected block exceeds the representable input, capture, or parameter count (65536)".to_owned()))?;
                        parameter_values.push(value);
                        parameters.push((source, schema.into()));
                        Ok(PendingControlValue::Parameter(ordinal))
                    }
                }
            };
        let mut operations = Vec::new();
        for node in nodes {
            // Intermediate results may carry per-turn dimensions through
            // pure operations. Only the selected block's final yield must be
            // an admitted control result with its actual snapshot shape.
            if node.state.is_some() {
                return Err(rejected(
                    "source-semantics/stateful-control-operation",
                    "selected block contains a state-bearing operation".to_owned(),
                ));
            }
            if !intermediate_value(&node.schema)
                && !matches!(&node.body, PendingNodeBody::Comprehension(_))
            {
                return Err(rejected(
                    "source-semantics/unsupported-control-intermediate",
                    format!(
                        "selected block operation has unsupported intermediate schema: {:?}",
                        node.schema.body
                    ),
                ));
            }
            let body = match node.body {
                PendingNodeBody::Operation {
                    operation,
                    contract: Some(contract),
                    requirement: None,
                    ..
                } if contract.interaction == mech_core::ExternalInteraction::Pure => {
                    PendingControlOperationBody::Operation {
                        operation,
                        contract,
                    }
                }
                PendingNodeBody::Match(control) => PendingControlOperationBody::Match(control),
                PendingNodeBody::Comprehension(control) => {
                    PendingControlOperationBody::Comprehension(control)
                }
                PendingNodeBody::Iteration(control) => {
                    PendingControlOperationBody::Iteration(control)
                }
                PendingNodeBody::RecursiveCall(ancestor) => {
                    PendingControlOperationBody::Recur(ancestor)
                }
                PendingNodeBody::LocalAssert => PendingControlOperationBody::Assert,

                PendingNodeBody::Suspend => PendingControlOperationBody::Suspend,
                PendingNodeBody::Publish => PendingControlOperationBody::Publish,
                body => {
                    let reason = match body {
                        PendingNodeBody::Operation { contract: None, .. } => {
                            "operation has no maintained contract"
                        }
                        PendingNodeBody::Operation {
                            requirement: Some(_),
                            ..
                        } => "operation has an unresolved application requirement",
                        PendingNodeBody::Operation { .. } => "operation is not pure",
                        PendingNodeBody::Activation(_) => {
                            "activation operation is unsupported in a selected block"
                        }
                        PendingNodeBody::Fsm(_) => {
                            "state machine operation is unsupported in a selected block"
                        }
                        PendingNodeBody::CollectionBinding => {
                            "collection binding is unsupported in a selected block"
                        }
                        _ => unreachable!("supported control operations were handled above"),
                    };
                    return Err(rejected(
                        "source-semantics/unsupported-control-operation",
                        reason.to_owned(),
                    ));
                }
            };
            operations.push(PendingControlOperation {
                body,
                inputs: node
                    .inputs
                    .into_iter()
                    .map(&mut resolve)
                    .collect::<Result<Vec<_>, _>>()?,
                schema: node.schema,
            });
        }
        let yield_value = resolve(value)?;
        Ok((
            PendingControlBlock {
                id: crate::ControlBlockId(id),
                parameters,
                operations,
                yield_value,
            },
            schema.into(),
        ))
    }
}

// Retain only pure canonical schema data on its exact immutable pending owner.
// Every table lookup and the surrounding control/factory/visit checks stay fresh.
fn retained_control_schema<S: FinalizeSourceSchema + ?Sized>(
    schemas: &SchemaTable,
    draft: &S,
) -> mech_core::SchemaId {
    schemas
        .find_by_key(
            draft
                .finalize_source_schema()
                .expect("validated control schema")
                .key(),
        )
        .expect("retained control schema")
}

fn resolve_pending_control_block(
    block: &PendingControlBlock,
    schemas: &SchemaTable,
    constants: &[mech_core::ConstantId],
) -> crate::ControlBlock<OperationContractDeclaration> {
    let value = |value| match value {
        PendingControlValue::Constant(index) => crate::ControlValue::Constant(constants[index]),
        PendingControlValue::Parameter(ordinal) => crate::ControlValue::Parameter {
            block: block.id,
            ordinal,
        },
        PendingControlValue::Local(node) => crate::ControlValue::Local {
            block: block.id,
            node,
        },
    };
    crate::ControlBlock {
        id: block.id,
        parameters: block
            .parameters
            .iter()
            .map(|(source, draft)| crate::ControlParameter {
                source: *source,
                schema: retained_control_schema(schemas, draft),
            })
            .collect(),
        operations: block
            .operations
            .iter()
            .enumerate()
            .map(|(index, operation)| crate::ControlOperation {
                node: index as u32,
                body: match &operation.body {
                    PendingControlOperationBody::Operation {
                        operation,
                        contract,
                    } => crate::ControlOperationBody::Operation {
                        operation: operation.clone(),
                        contract: contract.clone(),
                    },
                    PendingControlOperationBody::Match(nested) => {
                        crate::ControlOperationBody::Match(resolve_pending_match(
                            nested, schemas, constants,
                        ))
                    }
                    PendingControlOperationBody::Comprehension(nested) => {
                        crate::ControlOperationBody::Comprehension(resolve_comprehension(
                            nested, schemas, constants,
                        ))
                    }
                    PendingControlOperationBody::Iteration(nested) => {
                        crate::ControlOperationBody::Iteration(resolve_iteration(
                            nested, schemas, constants,
                        ))
                    }
                    PendingControlOperationBody::Recur(ancestor) => {
                        crate::ControlOperationBody::Recur(*ancestor)
                    }
                    PendingControlOperationBody::Assert => crate::ControlOperationBody::Assert,
                    PendingControlOperationBody::Suspend => crate::ControlOperationBody::Suspend,
                    PendingControlOperationBody::Publish => crate::ControlOperationBody::Publish,
                },
                inputs: operation.inputs.iter().copied().map(value).collect(),
                schema: retained_control_schema(schemas, &operation.schema),
            })
            .collect(),
        yield_value: value(block.yield_value),
    }
}

fn resolve_pending_match(
    control: &PendingMatch,
    schemas: &SchemaTable,
    constants: &[mech_core::ConstantId],
) -> crate::MatchDeclaration<OperationContractDeclaration> {
    let block =
        |block: &PendingControlBlock| resolve_pending_control_block(block, schemas, constants);
    crate::MatchDeclaration {
        scrutinee: 0,
        partial: control.partial,
        captures: control
            .captures
            .iter()
            .map(|(input, draft, freeze_on_suspend)| crate::ControlCapture {
                input: *input,
                schema: retained_control_schema(schemas, draft),
                freeze_on_suspend: *freeze_on_suspend,
            })
            .collect(),
        arms: control
            .arms
            .iter()
            .map(|arm| crate::ControlMatchArm {
                pattern: match &arm.pattern {
                    crate::MatchPattern::Literal(index) => {
                        crate::MatchPattern::Literal(constants[*index])
                    }
                    crate::MatchPattern::Wildcard => crate::MatchPattern::Wildcard,
                    crate::MatchPattern::Bind => crate::MatchPattern::Bind,
                    crate::MatchPattern::Structural(pattern) => crate::MatchPattern::Structural(
                        pattern.map(&|draft| retained_control_schema(schemas, draft), &|value| {
                            match value {
                                crate::MatchPatternValue::Literal(index) => {
                                    crate::MatchPatternValue::Literal(constants[*index])
                                }
                                crate::MatchPatternValue::Binding(local) => {
                                    crate::MatchPatternValue::Binding(*local)
                                }
                                crate::MatchPatternValue::Input(input) => {
                                    crate::MatchPatternValue::Input(*input)
                                }
                            }
                        }),
                    ),
                },
                guard: arm.guard.as_ref().map(block),
                body: block(&arm.body),
            })
            .collect(),
    }
}
