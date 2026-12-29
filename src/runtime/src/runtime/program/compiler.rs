//! Isolated compiler workspace for resident source products.
//!
//! Canonical source planning is local to one compilation and is dropped after
//! finalization. Only immutable compilation products and detached typed
//! initialization values escape this module.

#[path = "compiler_execution.rs"]
mod execution;
#[path = "compiler_retained_input.rs"]
mod retained_input;
pub use execution::ExecutableProgram;
pub use retained_input::{
    CanonicalCompilationSource, CanonicalCompilationSources, RetainedCanonicalCompilation,
};

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    sync::Arc,
};

#[cfg(feature = "compute")]
use mech_compute::{
    ComputeInitializerSet, ComputeRegionInterface, ComputeValue, TensorLayout,
    build_compute_region_interface,
};
#[cfg(feature = "compute")]
use mech_core::OperationContractDeclaration;
use mech_core::{
    ApplicationRequirement, ExecutionResourceRequest, MResult, MechError, MechErrorKind,
    ModuleManifestCatalog, ReactiveInstanceId, ResourceIntent, Value, ValueCell,
};
use mech_engine::__resident::activate_external;
#[cfg(feature = "compute")]
use mech_engine::ComputeRegionDeclaration;
use mech_engine::resident::ActivationFacts;
use mech_engine::resident::ResidentIntegrityMode;
use mech_engine::{
    CanonicalSourceFrontend, CanonicalSourceProgram, CompilerPlanningConfig, ProgramArtifact,
    ProgramArtifactCompilationProduct, ProgramCompilationProduct,
};

use crate::SourceContextCapabilityScope;
use crate::{
    ArtifactResourceSchemaPreflightReport, CapabilityRequest, HostInterfaceCatalog,
    ModuleBuildOptions, ModuleBuilder, ResidentExternalContractResolver, ResolvedSource,
    ResourceSchemaPreflight, RuntimeCapabilityOperation, RuntimeHostInputValue,
    RuntimeInvalidOperationError, RuntimeModuleDependencyMissingError, RuntimeResourceKey,
    RuntimeResourceProviderNotFound, RuntimeResourceReadRequest, RuntimeResourceRegistry,
    RuntimeResourceWriteCommand, RuntimeResourceWriteIntent, RuntimeResourceWritePreflightRequest,
    SourceContextBase, SourceDocument, SourceImportAlias, SourceImportDeclaration, SourceIndex,
    SourceRequest, SourceResolver, artifact_has_closed_resource_payloads,
    import_may_resolve_source_dependency, import_requires_source_dependency,
    module_namespace_for_import, preflight_artifact_resource_schemas, source_request_for_import,
    validate_artifact_resource_read_schema, validate_artifact_resource_schema_contract,
};

use super::{ResidentRouteFailure, ResidentRouteFailureClass, route_failure};

fn retained_root(root: &ResolvedSource) -> MResult<&SourceDocument> {
    root.source_document()
        .ok_or_else(|| canonical_compilation_error("canonical root has no retained document"))
}

fn canonical_frontend(document: &SourceDocument) -> CanonicalSourceFrontend {
    document.canonical_frontend()
}

/// This target has no sections for checked callback contracts. Reject
/// before planning any resources, even for an otherwise unused declaration.
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
fn require_artifact_syntax(document: &SourceDocument) -> MResult<()> {
    if canonical_frontend(document).needs_type_environment(&document.document()) {
        return Err(canonical_compilation_error(
            "this compilation target cannot represent the checked type or callback contract",
        ));
    }
    Ok(())
}

pub(super) fn canonical_dependency_identity_hash(
    source: &str,
    origin: Option<&mech_core::CanonicalNominalPath>,
    package_id: Option<&str>,
) -> u64 {
    if origin.is_none() && package_id.is_none() {
        return mech_core::hash_str(source);
    }
    let mut bytes = b"mech-source-dependency-provenance-v1\0".to_vec();
    bytes.extend_from_slice(&(source.len() as u64).to_le_bytes());
    bytes.extend_from_slice(source.as_bytes());
    match origin {
        Some(origin) => {
            let path = origin.canonical_bytes();
            bytes.push(1);
            bytes.extend_from_slice(&(path.len() as u64).to_le_bytes());
            bytes.extend_from_slice(&path);
        }
        None => bytes.push(0),
    }
    match package_id {
        Some(package_id) => {
            bytes.push(1);
            bytes.extend_from_slice(&(package_id.len() as u64).to_le_bytes());
            bytes.extend_from_slice(package_id.as_bytes());
        }
        None => bytes.push(0),
    }
    mech_core::hash_bytes(&bytes)
}

fn canonical_document_dependency_hash(document: &SourceDocument) -> MResult<u64> {
    let source = document.source().to_contiguous_string();
    let nominal = canonical_frontend(document)
        .has_origin_dependent_declarations(&document.document())
        .map_err(|error| canonical_compilation_error(error.to_string()))?;
    Ok(if nominal {
        canonical_dependency_identity_hash(
            &source,
            document.nominal_origin(),
            document.nominal_package_id(),
        )
    } else {
        mech_core::hash_str(&source)
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CanonicalProgramCompilationError {
    pub reason: String,
}

impl MechErrorKind for CanonicalProgramCompilationError {
    fn name(&self) -> &str {
        "CanonicalProgramCompilationError"
    }

    fn message(&self) -> String {
        self.reason.clone()
    }
}

#[derive(Clone, Debug)]
struct SourceFunctionLinkRequired;

impl MechErrorKind for SourceFunctionLinkRequired {
    fn name(&self) -> &str { "SourceFunctionLinkRequired" }

    fn message(&self) -> String { "source dependency exports a callable or kind alias".to_owned() }
}

fn canonical_compilation_error(reason: impl Into<String>) -> MechError {
    MechError::new(
        CanonicalProgramCompilationError {
            reason: reason.into(),
        },
        None,
    )
    .with_compiler_loc()
}

fn with_canonical_planning_step_limit<T>(
    limit: usize,
    execute: impl FnOnce() -> MResult<T>,
) -> MResult<T> {
    mech_engine::__resident::with_planning_step_limit(limit, execute).map_err(|limit| {
        canonical_compilation_error(format!(
            "canonical planning exceeds the configured {limit} step limit"
        ))
    })?
}

fn retained_compiler_document(source: &str) -> MResult<SourceDocument> {
    SourceDocument::parse_resolved(
        "runtime:program-compiler",
        mech_syntax::document::Revision(0),
        Arc::<str>::from(source),
        mech_syntax::document::ParseConfig::default(),
    )
    .map(SourceDocument::with_standalone_nominal_origin)
    .map_err(|error| canonical_compilation_error(format!("invalid retained source: {error:?}")))
}

fn admit_resolved_canonical_source(mut resolved: ResolvedSource) -> MResult<ResolvedSource> {
    if matches!(resolved.kind, crate::SourceKind::Mech)
        && resolved.source_document().is_none()
        && matches!(&resolved.source, mech_core::MechSourceCode::String(_))
    {
        resolved = resolved.retain_source_document(
            mech_syntax::document::Revision(0),
            mech_syntax::document::ParseConfig::default(),
        )?;
    }
    resolved.admit_canonical_document()
}

/// The sole owner of source-to-resident-artifact compilation.
///
/// Deliberately absent: input drivers, a live runtime store, runtime
/// transactions, retained reactive state, event history, and program
/// ownership.
pub struct ProgramCompiler {
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) graph_options: mech_engine::draft16::Optimizations,
    ieee_intermediates: Option<bool>,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
    function_catalog: Arc<mech_core::FunctionCatalog>,
    source_resolver: Box<dyn SourceResolver>,
    resources: RuntimeResourceRegistry,
    module_builder: ModuleBuilder,
    host_interfaces: HostInterfaceCatalog,
    module_manifests: ModuleManifestCatalog,
    program_config: CompilerPlanningConfig,
    runtime_limits: crate::RuntimeLimits,
}

#[cfg(feature = "resident-routing")]
impl ProgramCompiler {
    /// Validate the concrete target kernels/layouts using the loader's own
    /// resident admission boundary. No instance, driver, turn or effect is
    /// published; external shapes come from provider-owned planning snapshots.
    pub fn preflight_resident_artifact(
        &self,
        artifact: &ProgramArtifact,
    ) -> MResult<mech_engine::resident::ResidentActivationPreflight> {
        use mech_engine::resident::{
            ResidentActivationOptions, ResidentExternalAdmission, preflight_resident_target,
        };
        let facts = super::loading::plan_resident_activation_facts(&self.resources, artifact)?;
        let options = ResidentActivationOptions {
            integrity: ResidentIntegrityMode::Checked,
            external: if artifact.requirements().is_empty() {
                ResidentExternalAdmission::Deny
            } else {
                ResidentExternalAdmission::StructuralOnly
            },
            memory_budget: None,
        };
        with_canonical_planning_step_limit(self.program_config.limits.max_planning_steps, || {
            self.runtime_limits
                .resident_limits()
                .with(|| {
                    preflight_resident_target(artifact, &self.function_catalog, &facts, options)
                })
                .map_err(|error| {
                    route_failure(
                        ResidentRouteFailureClass::SemanticUnsupported,
                        format!(
                            "OperationUnavailableForTarget({:?}) at {:?} ({:?}): {}",
                            error.target, error.node, error.operation, error.reason
                        ),
                    )
                })
        })
    }
}

#[cfg(feature = "compute")]
#[derive(Debug)]
pub struct MixedProgramCompilation {
    pub coordinator: ProgramArtifactCompilationProduct,
    pub compute: ComputeRegionCompilation,
    /// Declaration-time values sent across the compute boundary by the
    /// coordinator. Fixed-shape backends use these ordinary Mech arrays to
    /// infer the outer broadcast extent; the inner compute interface remains
    /// the schema for one independent instance.
    pub activation_inputs: BTreeMap<String, ComputeValue>,
    /// Concrete sampled outputs admitted by the coordinator's declared read
    /// capability. These form the demand-retention contract across compatible
    /// compute-host generations; undeclared outputs remain GPU-resident.
    pub retained_outputs: BTreeSet<String>,
    /// Exact transitive retained revisions shared by both compiled products.
    pub source_dependencies: BTreeMap<String, u64>,
}

#[cfg(feature = "compute")]
struct MixedProgramPlan {
    coordinator: CanonicalSourceProgram,
    compute: ComputeRegionCompilation,
    activation_inputs: BTreeMap<String, ComputeValue>,
    retained_outputs: BTreeSet<String>,
    source_dependencies: BTreeMap<String, u64>,
}

#[cfg(feature = "compute")]
#[derive(Debug)]
pub struct ComputeRegionCompilation {
    pub declaration: ComputeRegionDeclaration,
    pub artifact: ProgramArtifact,
    pub interface: ComputeRegionInterface,
    pub initializers: ComputeInitializerSet,
}

impl std::fmt::Debug for ProgramCompiler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProgramCompiler")
            .field("function_catalog", &"<FunctionCatalog>")
            .field("source_resolver", &"<dyn SourceResolver>")
            .field("resources", &self.resources)
            .field("module_builder", &self.module_builder)
            .field("host_interfaces", &self.host_interfaces)
            .field("module_manifests", &self.module_manifests)
            .field("program_config", &self.program_config)
            .field("ieee_intermediates", &self.ieee_intermediates)
            .field("max_source_bytes", &self.runtime_limits.max_source_bytes)
            .finish()
    }
}

impl ProgramCompiler {
    pub(crate) fn new(
        function_catalog: Arc<mech_core::FunctionCatalog>,
        source_resolver: Box<dyn SourceResolver>,
        resources: RuntimeResourceRegistry,
        module_builder: ModuleBuilder,
        host_interfaces: HostInterfaceCatalog,
        module_manifests: ModuleManifestCatalog,
        program_config: CompilerPlanningConfig,
        runtime_limits: crate::RuntimeLimits,
    ) -> Self {
        Self {
            #[cfg(all(feature = "compiler", not(feature = "no_std")))]
            graph_options: Default::default(),
            ieee_intermediates: None,
            retained_result_boundary: None,
            function_catalog,
            source_resolver,
            resources,
            module_builder,
            host_interfaces,
            module_manifests,
            program_config,
            runtime_limits,
        }
    }

    /// Choose floating-point intermediate semantics for each source program
    /// compiled by this compiler, including its dependencies. Without an
    /// override the root document selects the mode, which defaults to checked.
    pub fn with_ieee_intermediates(mut self, enabled: bool) -> Self {
        self.ieee_intermediates = Some(enabled);
        self
    }

    /// Choose independent graph rewrites after checking. Execution policies
    /// such as kernel batching are selected by the activated host.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub fn with_graph_optimizations(
        mut self,
        options: mech_engine::draft16::Optimizations,
    ) -> Self {
        self.graph_options = options;
        self
    }

    /// Retain an interactive root's result at an unchanged authored prefix.
    /// Dependencies and compute kernels keep their ordinary result contracts.
    pub fn with_retained_result_boundary(
        mut self,
        boundary: mech_syntax::document::TextSize,
    ) -> Self {
        self.retained_result_boundary = Some(boundary);
        self
    }

    pub fn compile_source(&mut self, source: &str) -> MResult<ProgramCompilationProduct> {
        self.view().compile_source(source)
    }

    pub fn compile_document(
        &mut self,
        document: &SourceDocument,
    ) -> MResult<ProgramCompilationProduct> {
        self.view().compile_document(document)
    }

    /// Resolve retained source dependencies and seal their detached exports into a canonical root.
    pub fn compile_canonical_root(
        &mut self,
        request: SourceRequest,
    ) -> MResult<ProgramCompilationProduct> {
        self.view().compile_canonical_root(request, false, None)
    }

    /// Compile the supplied retained revision without resolving the root again.
    pub fn compile_canonical_resolved_root(
        &mut self,
        resolved: ResolvedSource,
    ) -> MResult<ProgramCompilationProduct> {
        self.view()
            .compile_canonical_resolved_root(resolved, false, None)
    }

    /// Compile explicit retained roots in one graph with caller-ordered results.
    pub fn compile_canonical_roots(
        &mut self,
        requests: &[SourceRequest],
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ProgramCompilationProduct> {
        self.view().compile_canonical_roots(requests, options)
    }

    /// Compile the same ordered roots for immediate execution without also
    /// allocating and serializing a durable bytecode product.
    pub fn compile_canonical_roots_artifact(
        &mut self,
        requests: &[SourceRequest],
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        self.view()
            .compile_canonical_roots_parts(requests, options)
            .map(|(artifact, _)| ProgramArtifactCompilationProduct::from_artifact(artifact))
    }

    /// Resolve a canonical graph and publish its live interactive root symbols.
    pub fn compile_canonical_interactive_root(
        &mut self,
        request: SourceRequest,
    ) -> MResult<ProgramCompilationProduct> {
        self.view().compile_canonical_root(request, true, None)
    }

    /// Preserve an already resolved interactive revision and its import referrer.
    pub fn compile_canonical_interactive_resolved_root(
        &mut self,
        resolved: ResolvedSource,
    ) -> MResult<ProgramCompilationProduct> {
        self.view()
            .compile_canonical_resolved_root(resolved, true, None)
    }

    /// Preserve the module builder's target, edition, feature and capability identity.
    pub fn compile_canonical_root_with_options(
        &mut self,
        request: SourceRequest,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ProgramCompilationProduct> {
        self.view()
            .compile_canonical_root(request, false, Some(options))
    }

    pub fn compile_canonical_interactive_root_with_options(
        &mut self,
        request: SourceRequest,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ProgramCompilationProduct> {
        self.view()
            .compile_canonical_root(request, true, Some(options))
    }

    pub fn compile_canonical_resolved_root_with_options(
        &mut self,
        resolved: ResolvedSource,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ProgramCompilationProduct> {
        self.view()
            .compile_canonical_resolved_root(resolved, false, Some(options))
    }

    pub fn compile_canonical_interactive_resolved_root_with_options(
        &mut self,
        resolved: ResolvedSource,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ProgramCompilationProduct> {
        self.view()
            .compile_canonical_resolved_root(resolved, true, Some(options))
    }

    pub fn compile_interactive_document(
        &mut self,
        document: &SourceDocument,
    ) -> MResult<ProgramCompilationProduct> {
        self.view().compile_interactive_document(document)
    }

    /// Plan an interactive retained document using this compiler's configured
    /// resource registry, including context-addressed writes.
    pub fn plan_interactive_document(
        &mut self,
        document: &SourceDocument,
        resolved_source_modules: &BTreeSet<String>,
    ) -> MResult<CanonicalSourceProgram> {
        self.view()
            .plan_interactive_document(document, resolved_source_modules)
    }

    /// Plan a retained interactive root with its resolved source dependencies.
    pub fn plan_canonical_interactive_resolved_root(
        &mut self,
        resolved: ResolvedSource,
    ) -> MResult<CanonicalSourceProgram> {
        let view = self.view();
        let resolved = view.admit_resolved_source(resolved)?;
        view.compile_canonical_graph_document(
            retained_root(&resolved)?,
            Some(&resolved),
            &mut CanonicalGraphCompilation::new(None),
            CanonicalGraphPurpose::RetainedPlan(&BTreeSet::new()),
            true,
        )
        .map(|(program, _)| program)
    }

    /// Compatibility spelling for the canonical source product.
    pub fn compile_canonical_source(&mut self, source: &str) -> MResult<ProgramCompilationProduct> {
        self.compile_source(source)
    }

    /// Admit acquired source bytes before UTF-8 decoding, then use the same
    /// canonical source entry point. File/stream callers remain responsible
    /// for bounding acquisition; a limit+1 prefix may end inside a character.
    pub fn compile_canonical_source_bytes(
        &mut self,
        source: &[u8],
    ) -> MResult<ProgramCompilationProduct> {
        super::super::limits::enforce_source_byte_limit(
            self.runtime_limits.max_source_bytes,
            u64::try_from(source.len()).unwrap_or(u64::MAX),
        )?;
        let source = std::str::from_utf8(source).map_err(|error| {
            canonical_compilation_error(format!("source is not valid UTF-8: {error}"))
        })?;
        self.compile_canonical_source(source)
    }

    /// Compiles source for immediate artifact activation without returning or
    /// retaining a duplicate durable bytecode container.
    pub fn compile_source_artifact(
        &mut self,
        source: &str,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        self.view().compile_source_artifact(source)
    }

    pub fn compile_document_artifact(
        &mut self,
        document: &SourceDocument,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        self.view().compile_document_artifact(document)
    }

    /// Compile with detached planning values; only explicitly selected names
    /// remain live inputs in the resulting artifact.
    pub fn compile_document_artifact_with_inputs(
        &mut self,
        document: &SourceDocument,
        inputs: &BTreeMap<String, RuntimeHostInputValue>,
        external_input_names: &BTreeSet<String>,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        self.view()
            .compile_document_artifact_with_input_initializers(
                document,
                inputs,
                external_input_names,
            )
            .map(|(product, _)| product)
    }

    /// Return detached declaration-time values from one temporary canonical
    /// activation. The same retained document supplies the live projection;
    /// no compiler cells or runtime host effects escape planning.
    pub fn compile_document_artifact_with_input_initializers(
        &mut self,
        document: &SourceDocument,
        inputs: &BTreeMap<String, RuntimeHostInputValue>,
        external_input_names: &BTreeSet<String>,
    ) -> MResult<(
        ProgramArtifactCompilationProduct,
        BTreeMap<String, RuntimeHostInputValue>,
    )> {
        self.view()
            .compile_document_artifact_with_input_initializers(
                document,
                inputs,
                external_input_names,
            )
    }

    pub fn evaluate_static_document_symbols(
        &mut self,
        document: &SourceDocument,
        names: &[&str],
    ) -> MResult<BTreeMap<String, RuntimeHostInputValue>> {
        self.evaluate_static_document_symbols_with_inputs(document, &BTreeMap::new(), names)
    }

    pub fn evaluate_static_document_symbols_with_inputs(
        &mut self,
        document: &SourceDocument,
        inputs: &BTreeMap<String, RuntimeHostInputValue>,
        names: &[&str],
    ) -> MResult<BTreeMap<String, RuntimeHostInputValue>> {
        let view = self.view();
        let names = names.iter().map(|name| (*name).to_owned()).collect();
        let (context, program, _) =
            view.plan_document_inputs(document, inputs, &BTreeSet::new(), Some(&names))?;
        let program = view.bind_planning_projection(program, &context, &BTreeSet::new(), true)?;
        let artifact = program.compile_artifact_with_external_contracts(
            &ResidentExternalContractResolver::new(view.resources),
        )?;
        execute_named_canonical_outputs(
            &artifact,
            &view.function_catalog,
            &names,
            view.max_planning_steps,
        )
    }

    pub fn compile_canonical_source_artifact(
        &mut self,
        source: &str,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        self.compile_source_artifact(source)
    }

    /// Compiles an inline one-document application into its ordinary resident
    /// coordinator and one backend-neutral compute region.
    #[cfg(feature = "compute")]
    pub fn compile_mixed_source(&mut self, source: &str) -> MResult<MixedProgramCompilation> {
        self.compile_mixed_document(&self.view().admit_inline_source(source)?)
    }

    #[cfg(feature = "compute")]
    pub fn compile_mixed_document(
        &mut self,
        document: &SourceDocument,
    ) -> MResult<MixedProgramCompilation> {
        self.view().compile_mixed_document(document)
    }

    /// Compile both mixed products from one retained resolved graph.
    #[cfg(feature = "compute")]
    pub fn compile_canonical_mixed_root(
        &mut self,
        request: SourceRequest,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<MixedProgramCompilation> {
        request.validate()?;
        let resolved = self.source_resolver.resolve(&request)?.ok_or_else(|| {
            canonical_compilation_error(format!("missing canonical root {}", request.specifier))
        })?;
        self.compile_canonical_mixed_resolved_root(resolved, options)
    }

    #[cfg(feature = "compute")]
    pub fn compile_canonical_mixed_resolved_root(
        &mut self,
        resolved: ResolvedSource,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<MixedProgramCompilation> {
        self.view()
            .compile_canonical_mixed_resolved_root(resolved, options)
    }

    /// Plan a mixed root's coordinator with the same compute interfaces and
    /// resolved imports used by artifact compilation. Presentation callers can
    /// inspect retained output anchors without requiring a live compute host.
    #[cfg(feature = "compute")]
    pub fn plan_canonical_mixed_resolved_root(
        &mut self,
        resolved: ResolvedSource,
    ) -> MResult<CanonicalSourceProgram> {
        Ok(self
            .view()
            .plan_canonical_mixed_resolved_root(resolved, None)?
            .coordinator)
    }

    fn view(&self) -> ProgramCompilerView<'_> {
        let mut view = ProgramCompilerView::new(
            Arc::clone(&self.function_catalog),
            self.source_resolver.as_ref(),
            &self.resources,
            &self.module_builder,
            &self.host_interfaces,
            &self.module_manifests,
            self.program_config.limits.max_planning_steps,
            self.runtime_limits.max_source_bytes,
            #[cfg(all(feature = "compiler", not(feature = "no_std")))]
            self.graph_options,
        );
        view.ieee_intermediates = self.ieee_intermediates;
        view.retained_result_boundary = self.retained_result_boundary;
        view
    }
}

/// A short-lived borrowed view used when an already constructed runtime loads
/// source through the same compiler implementation.
pub(crate) struct ProgramCompilerView<'a> {
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) graph_options: mech_engine::draft16::Optimizations,
    ieee_intermediates: Option<bool>,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
    function_catalog: Arc<mech_core::FunctionCatalog>,
    source_resolver: &'a dyn SourceResolver,
    resources: &'a RuntimeResourceRegistry,
    module_builder: &'a ModuleBuilder,
    host_interfaces: &'a HostInterfaceCatalog,
    module_manifests: &'a ModuleManifestCatalog,
    max_planning_steps: usize,
    max_source_bytes: Option<u64>,
    retained_sources: Option<&'a std::cell::RefCell<retained_input::RetainedSourceCollector>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CanonicalGraphPurpose<'a> {
    Artifact,
    RetainedPlan(&'a BTreeSet<String>),
    Dependency,
}

/// Bind typed live inputs in the same order as source planning. Each binding
/// prepends its read node, and artifact lowering preserves source node ordinals.
fn bind_canonical_live_reads(
    mut program: CanonicalSourceProgram,
    reads: BTreeMap<String, ExecutionResourceRequest>,
) -> MResult<(CanonicalSourceProgram, usize)> {
    let mut count = 0;
    for (name, request) in reads {
        if program.program().inputs.iter().any(|input| input.name == name) {
            program = program
                .bind_resource_input(&name, request)
                .map_err(|error| canonical_compilation_error(error.to_string()))?;
            count += 1;
        }
    }
    Ok((program, count))
}

type ImportCache = HashMap<SourceRequest, Option<ResolvedSource>>;

/// One resolution/planning session. Module versions use the same ModuleBuilder
/// authority as maintained rooted compilation and never enter a runtime store.
struct CanonicalGraphCompilation<'a> {
    resolved: ImportCache,
    options: Option<ModuleBuildOptions<'a>>,
    allow_callable_linking: bool,
    active: Vec<String>,
    exports: HashMap<String, BTreeMap<String, crate::RuntimeValueSnapshot>>,
    source_dependencies: BTreeMap<String, u64>,
    module_versions: HashMap<String, crate::ModuleVersionId>,
    nominal_owners: BTreeMap<Vec<String>, (Option<String>, mech_syntax::document::DocumentId)>,
    enum_paths: BTreeSet<Vec<String>>,
    // Unlike prepended ordinary inputs, inferred checked reads need not
    // occupy consecutive nodes. Cache representatives by the full contract.
    checked_reads: BTreeMap<ExecutionResourceRequest, Value>,
}

impl<'a> CanonicalGraphCompilation<'a> {
    fn new(options: Option<ModuleBuildOptions<'a>>) -> Self {
        Self {
            options,
            allow_callable_linking: false,
            resolved: HashMap::new(),
            active: Vec::new(),
            exports: HashMap::new(),
            source_dependencies: BTreeMap::new(),
            module_versions: HashMap::new(),
            nominal_owners: BTreeMap::new(),
            enum_paths: BTreeSet::new(),
            checked_reads: BTreeMap::new(),
        }
    }

    fn enum_qualifiers(&self) -> MResult<BTreeMap<mech_core::NominalKey, String>> {
        self.enum_paths
            .iter()
            .map(|path| {
                let origin =
                    mech_core::CanonicalNominalPath::new(path.clone()).map_err(|error| {
                        canonical_compilation_error(format!(
                            "invalid enum declaration path: {error:?}"
                        ))
                    })?;
                Ok((
                    mech_core::NominalKey::from_path(mech_core::NominalKind::Enum, &origin),
                    path.last()
                        .expect("registered enum paths have a name")
                        .clone(),
                ))
            })
            .collect()
    }
}

struct CanonicalDocumentRequests {
    reads: BTreeMap<String, ExecutionResourceRequest>,
    writes: BTreeMap<String, ExecutionResourceRequest>,
    observations: Vec<String>,
}

impl CanonicalDocumentRequests {
    fn plan(
        &self,
        mut plan_read: impl FnMut(RuntimeResourceReadRequest) -> MResult<Option<Value>>,
    ) -> MResult<(
        BTreeMap<String, mech_core::SchemaDraft>,
        BTreeMap<String, Value>,
    )> {
        let mut schemas = BTreeMap::new();
        let mut samples = BTreeMap::new();
        for name in &self.observations {
            let request = &self.reads[name];
            let read = RuntimeResourceReadRequest {
                base_uri: request.base_uri.clone(),
                path: request.path.clone(),
                context_name: request.context_name.clone(),
            };
            if let Some(value) = plan_read(read).map_err(classify_source_planning)? {
                schemas.insert(name.clone(), canonical_planned_read_schema(&value)?);
                samples.insert(name.clone(), value);
            }
        }
        Ok((schemas, samples))
    }
}

struct CanonicalDocumentPlanning {
    reads: BTreeMap<String, ExecutionResourceRequest>,
    values: BTreeMap<String, Value>,
}

impl<'a> ProgramCompilerView<'a> {
    pub(crate) fn new(
        function_catalog: Arc<mech_core::FunctionCatalog>,
        source_resolver: &'a dyn SourceResolver,
        resources: &'a RuntimeResourceRegistry,
        module_builder: &'a ModuleBuilder,
        host_interfaces: &'a HostInterfaceCatalog,
        module_manifests: &'a ModuleManifestCatalog,
        max_planning_steps: usize,
        max_source_bytes: Option<u64>,
        #[cfg(all(feature = "compiler", not(feature = "no_std")))]
        graph_options: mech_engine::draft16::Optimizations,
    ) -> Self {
        Self {
            #[cfg(all(feature = "compiler", not(feature = "no_std")))]
            graph_options,
            ieee_intermediates: None,
            retained_result_boundary: None,
            function_catalog,
            source_resolver,
            resources,
            module_builder,
            host_interfaces,
            module_manifests,
            max_planning_steps,
            max_source_bytes,
            retained_sources: None,
        }
    }

    pub(super) fn with_ieee_intermediates(mut self, enabled: bool) -> Self {
        self.ieee_intermediates = Some(enabled);
        self
    }

    fn ieee_for(&self, document: &SourceDocument) -> bool {
        self.ieee_intermediates
            .unwrap_or(document.ieee_intermediates())
    }

    fn frontend(&self, document: &SourceDocument) -> CanonicalSourceFrontend {
        document
            .canonical_frontend()
            .with_ieee_intermediates(self.ieee_for(document))
    }

    fn admit_resolved_source(&self, resolved: ResolvedSource) -> MResult<ResolvedSource> {
        if self.max_source_bytes.is_some() {
            let bytes = resolved
                .source
                .byte_len()
                .or_else(|| {
                    resolved
                        .source_document()
                        .map(|document| u64::from(document.source().byte_len().0))
                })
                .ok_or_else(|| {
                    canonical_compilation_error("resolved source has no known byte length")
                })?;
            super::super::limits::enforce_source_byte_limit(self.max_source_bytes, bytes)?;
        }
        let mut resolved = admit_resolved_canonical_source(resolved)?;
        if let Some(enabled) = self.ieee_intermediates {
            resolved.source_document = resolved
                .source_document
                .map(|doc| doc.with_ieee_intermediates(enabled));
        }
        Ok(resolved)
    }

    fn admit_inline_source(&self, source: &str) -> MResult<SourceDocument> {
        super::super::limits::enforce_source_byte_limit(
            self.max_source_bytes,
            u64::try_from(source.len()).unwrap_or(u64::MAX),
        )?;
        retained_compiler_document(source)
    }

    pub(crate) fn compile_source(&self, source: &str) -> MResult<ProgramCompilationProduct> {
        self.compile_document(&self.admit_inline_source(source)?)
    }

    pub(crate) fn compile_source_artifact(
        &self,
        source: &str,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        self.compile_document_artifact(&self.admit_inline_source(source)?)
    }

    fn source_product(
        (artifact, dependencies): (ProgramArtifact, BTreeMap<String, u64>),
    ) -> MResult<ProgramCompilationProduct> {
        ProgramCompilationProduct::from_canonical_artifact(artifact)
            .map(|product| product.with_source_dependencies(dependencies))
    }

    pub(crate) fn compile_document(
        &self,
        document: &SourceDocument,
    ) -> MResult<ProgramCompilationProduct> {
        Self::source_product(self.compile_document_parts(document, false)?)
    }

    pub(crate) fn compile_interactive_document(
        &self,
        document: &SourceDocument,
    ) -> MResult<ProgramCompilationProduct> {
        Self::source_product(self.compile_document_parts(document, true)?)
    }

    fn plan_interactive_document(
        &self,
        document: &SourceDocument,
        resolved_source_modules: &BTreeSet<String>,
    ) -> MResult<CanonicalSourceProgram> {
        super::super::limits::enforce_source_byte_limit(
            self.max_source_bytes,
            u64::from(document.source().byte_len().0),
        )?;
        self.compile_canonical_graph_document(
            document,
            None,
            &mut CanonicalGraphCompilation::new(None),
            CanonicalGraphPurpose::RetainedPlan(resolved_source_modules),
            true,
        )
        .map(|(program, _)| program)
    }

    pub(crate) fn compile_document_artifact(
        &self,
        document: &SourceDocument,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        self.compile_document_parts(document, false)
            .map(|(artifact, _)| ProgramArtifactCompilationProduct::from_artifact(artifact))
    }

    fn plan_document_inputs(
        &self,
        document: &SourceDocument,
        inputs: &BTreeMap<String, RuntimeHostInputValue>,
        external: &BTreeSet<String>,
        published: Option<&BTreeSet<String>>,
    ) -> MResult<(
        CanonicalDocumentPlanning,
        CanonicalSourceProgram,
        Option<CanonicalSourceProgram>,
    )> {
        super::super::limits::enforce_source_byte_limit(
            self.max_source_bytes,
            u64::from(document.source().byte_len().0),
        )?;
        let index = document.index_with_diagnostics()?;
        let mut frontend = self.frontend(document);
        #[cfg(all(feature = "compiler", not(feature = "no_std")))]
        let checked = frontend.needs_type_environment(&document.document());
        #[cfg(not(all(feature = "compiler", not(feature = "no_std"))))]
        let checked = false;
        // A detached value must never shadow a provider. Check the
        // complete input set before requesting even an ordinary sample.
        let requests =
            self.canonical_document_requests(&mut frontend, &index.root, &document.document())?;
        let reads = &requests.reads;
        let mut schemas = BTreeMap::new();
        let mut values = BTreeMap::new();
        if checked && !requests.writes.is_empty() {
            return Err(canonical_compilation_error(
                "detached projections cannot stage provider writes",
            ));
        }
        if let Some(name) = external.iter().find(|name| reads.contains_key(*name)) {
            return Err(canonical_compilation_error(format!(
                "requested live input {name} conflicts with a configured resource read"
            )));
        }
        for (name, input) in inputs {
            if reads.contains_key(name) {
                return Err(canonical_compilation_error(format!(
                    "planning input {name} conflicts with a configured resource read"
                )));
            }
            input.validate_finite()?;
            let value = input.clone().into_value()?;
            schemas.insert(
                name.clone(),
                canonical_closed_input_schema(
                    ValueCell::from_snapshot(value.clone())?.closed_schema_body()?,
                ),
            );
            values.insert(name.clone(), value);
        }
        // Select dependencies before requesting representatives for
        // explicitly typed reads. A discarded observation needs no sample.
        let select = |program: CanonicalSourceProgram| match published {
            Some(names) => program
                .retain_static_outputs(names)
                .map_err(|error| canonical_compilation_error(error.to_string())),
            None => Ok(program),
        };
        #[cfg(all(feature = "compiler", not(feature = "no_std")))]
        if checked {
            let mut planned = BTreeMap::new();
            let mut planning_error = None;
            let (live, defaults) = frontend
                .compile_checked_document_with_observations(
                    &document.document(),
                    Arc::clone(&self.function_catalog),
                    &schemas,
                    external,
                    published.unwrap_or(&BTreeSet::new()),
                    self.graph_options,
                    reads,
                    |provider, path| {
                        self.checked_observation_schema(reads, &mut planned, provider, path)
                            .map_err(|error| {
                                let message = error.display_message();
                                planning_error = Some(error);
                                message
                            })
                    },
                )
                .map_err(|message| {
                    planning_error.unwrap_or_else(|| canonical_compilation_error(message))
                })?;
            let live = select(live)?;
            // Validate declared input kinds as well as inferred ones. A
            // representative initializes a detached projection only. The
            // executable still receives an observation at every live use.
            for input in &live.program().inputs {
                if let Some(request) = reads.get(&input.name) {
                    let value = self.checked_observation_value(&mut planned, request)?;
                    value
                        .rebind(input.schema, value.shape(), live.schemas())
                        .map_err(|error| {
                            canonical_compilation_error(format!(
                                "provider read {} does not match the checked schema: {error:?}",
                                input.name
                            ))
                        })?;
                    values.insert(input.name.clone(), value.clone());
                }
            }
            return Ok((
                CanonicalDocumentPlanning {
                    reads: requests.reads,
                    values,
                },
                live,
                defaults,
            ));
        }
        let (read_schemas, samples) =
            requests.plan(|read| self.resources.plan_read(read).map(Some))?;
        schemas.extend(read_schemas);
        values.extend(samples);
        let writes = requests.writes;
        let context = CanonicalDocumentPlanning {
            reads: requests.reads,
            values,
        };
        let (live, defaults) = if let Some(names) = published {
            frontend
                .compile_document_with_planning_contract_schema_drafts(
                    &document.document(),
                    Arc::clone(&self.function_catalog),
                    schemas,
                    writes,
                    external,
                    names,
                    &BTreeSet::new(),
                )
                .map(|program| (program, None))
        } else {
            frontend.compile_document_with_input_defaults(
                &document.document(),
                Arc::clone(&self.function_catalog),
                schemas,
                writes,
                external,
            )
        }
        .map_err(|error| canonical_compilation_error(error.to_string()))?;
        Ok((context, select(live)?, defaults))
    }

    fn bind_planning_projection(
        &self,
        mut program: CanonicalSourceProgram,
        context: &CanonicalDocumentPlanning,
        external: &BTreeSet<String>,
        initialization: bool,
    ) -> MResult<CanonicalSourceProgram> {
        let referenced = program.referenced_input_names();
        let mut constants = Vec::new();
        for (ordinal, input) in program.program().inputs.iter().enumerate() {
            if !initialization
                && (external.contains(&input.name)
                    || (context.reads.contains_key(&input.name)
                        && referenced.contains(&input.name)))
            {
                continue;
            }
            let value = context.values.get(&input.name).ok_or_else(|| {
                canonical_compilation_error(format!(
                    "canonical input {} has no planning value or live declaration",
                    input.name
                ))
            })?;
            constants.push((ordinal as u32, value.clone()));
        }
        program = program
            .bind_input_constants(&constants)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        if !initialization {
            self.validate_canonical_planning_candidate(&program, &BTreeMap::new())?;
            for name in external {
                if !program
                    .program()
                    .inputs
                    .iter()
                    .any(|input| input.name == *name)
                {
                    return Err(canonical_compilation_error(format!(
                        "requested live input {name} is not defined or used by the document"
                    )));
                }
            }
            for (name, request) in &context.reads {
                if !program
                    .program()
                    .inputs
                    .iter()
                    .any(|input| input.name == *name)
                {
                    continue;
                }
                program = program
                    .bind_resource_input(name, request.clone())
                    .map_err(|error| canonical_compilation_error(error.to_string()))?;
            }
        }
        // Resource input binding can add live nodes to the final graph.
        self.validate_canonical_planning_step_limit(&program)?;
        Ok(program)
    }

    fn compile_document_artifact_with_input_initializers(
        &self,
        document: &SourceDocument,
        inputs: &BTreeMap<String, RuntimeHostInputValue>,
        external_input_names: &BTreeSet<String>,
    ) -> MResult<(
        ProgramArtifactCompilationProduct,
        BTreeMap<String, RuntimeHostInputValue>,
    )> {
        let (context, live, defaults) =
            self.plan_document_inputs(document, inputs, external_input_names, None)?;
        let program = self.bind_planning_projection(live, &context, external_input_names, false)?;
        let initializers = if let Some(defaults) = defaults {
            let initializer_program =
                self.bind_planning_projection(defaults, &context, &BTreeSet::new(), true)?;
            let artifact = initializer_program.compile_artifact_with_external_contracts(
                &ResidentExternalContractResolver::new(self.resources),
            )?;
            execute_named_canonical_outputs(
                &artifact,
                &self.function_catalog,
                external_input_names,
                self.max_planning_steps,
            )?
        } else {
            BTreeMap::new()
        };
        let artifact = program.compile_artifact_with_external_contracts(
            &ResidentExternalContractResolver::new(self.resources),
        )?;
        Ok((
            ProgramArtifactCompilationProduct::from_artifact(artifact),
            initializers,
        ))
    }

    fn validate_canonical_planning_candidate(
        &self,
        program: &CanonicalSourceProgram,
        checked_reads: &BTreeMap<ExecutionResourceRequest, Value>,
    ) -> MResult<ArtifactResourceSchemaPreflightReport> {
        self.validate_canonical_planning_step_limit(program)?;
        if !Self::has_canonical_resource_write(program) {
            return Ok(ArtifactResourceSchemaPreflightReport::default());
        }
        let artifact = program.compile_artifact_with_external_contracts(
            &ResidentExternalContractResolver::new(self.resources),
        )?;
        self.preflight_canonical_artifact(&artifact, 0, checked_reads)
    }

    fn has_canonical_resource_write(program: &CanonicalSourceProgram) -> bool {
        program.program().nodes.iter().any(|node| {
            let mech_engine::SourceNodeBody::Operation {
                requirement: Some(id),
                ..
            } = &node.body
            else {
                return false;
            };
            matches!(program.program().requirements.get(*id),
                Some(ApplicationRequirement::Resource(request))
                if matches!(request.intent, ResourceIntent::Assign | ResourceIntent::Send | ResourceIntent::Consume))
        })
    }

    fn preflight_canonical_artifact(
        &self,
        artifact: &ProgramArtifact,
        planned_read_prefix: usize,
        checked_reads: &BTreeMap<ExecutionResourceRequest, Value>,
    ) -> MResult<ArtifactResourceSchemaPreflightReport> {
        let report = preflight_artifact_resource_schemas(artifact, |site| {
            if site.request.intent == ResourceIntent::Read
                && (site.node.get() as usize) < planned_read_prefix
            {
                // These reads supplied validated schema representatives before
                // lowering. The artifact has resolved their live contracts and
                // carried those schemas over from the corresponding inputs.
                return Ok(ResourceSchemaPreflight::Validated);
            }
            let binding = self
                .resources
                .resident_provider_binding(&site.request.base_uri)?;
            if site.request.intent == ResourceIntent::Read {
                validate_artifact_resource_schema_contract(
                    &site,
                    binding.semantic_read_contract()?,
                )?;
                let planned;
                let representative = if let Some(value) = checked_reads.get(site.request) {
                    value
                } else {
                    planned = self.resources.plan_read(RuntimeResourceReadRequest {
                        base_uri: site.request.base_uri.clone(),
                        path: site.request.path.clone(),
                        context_name: site.request.context_name.clone(),
                    })?;
                    &planned
                };
                validate_artifact_resource_read_schema(artifact, &site, representative)?;
                return Ok(ResourceSchemaPreflight::Validated);
            }
            let intent = match site.request.intent {
                ResourceIntent::Assign => RuntimeResourceWriteIntent::Assign,
                ResourceIntent::Send => RuntimeResourceWriteIntent::Send,
                ResourceIntent::Consume => RuntimeResourceWriteIntent::Consume,
                ResourceIntent::Read => unreachable!(),
            };
            validate_artifact_resource_schema_contract(
                &site,
                binding.semantic_write_contract(intent)?,
            )?;
            self.resources.preflight_write_schema(
                RuntimeResourceWritePreflightRequest {
                    base_uri: site.request.base_uri.clone(),
                    path: site.request.path.clone(),
                    context_name: site.request.context_name.clone(),
                    operation: RuntimeCapabilityOperation::from_name(
                        site.request.operation.clone(),
                    )?,
                    intent,
                },
                site.schema,
            )
        })?;
        if !artifact_has_closed_resource_payloads(artifact) {
            // A deferred provider check is preserved in the report. Every
            // real effect still invokes mandatory provider preparation before
            // publication, including for legacy custom providers.
            return Ok(report);
        }
        with_canonical_planning_step_limit(self.max_planning_steps, || {
            let mut instance = activate_external(
                ReactiveInstanceId::new(0x4350_4c4e, 0),
                artifact,
                &self.function_catalog,
                &ActivationFacts::default(),
                ResidentIntegrityMode::Checked,
            )
            .map_err(|error| {
                canonical_compilation_error(format!(
                    "canonical resource planning activation failed: {error:?}"
                ))
            })?;
            let prepared = instance.prepare_initial_turn(&[]).map_err(|error| {
                canonical_compilation_error(format!(
                    "canonical resource planning failed: {error:?}"
                ))
            })?;
            preflight_canonical_effect_payloads(&prepared, artifact, self.resources)?;
            // Planning owns no publication authority. All candidate state and
            // captured effects are discarded after the provider's effect-free hook.
            prepared.abort();
            Ok(())
        })?;
        Ok(report)
    }

    fn validate_canonical_planning_step_limit(
        &self,
        program: &CanonicalSourceProgram,
    ) -> MResult<()> {
        if program.program().nodes.len() > self.max_planning_steps {
            return Err(canonical_compilation_error(format!(
                "canonical planning exceeds the configured {} step limit",
                self.max_planning_steps
            )));
        }
        Ok(())
    }

    fn compile_document_parts(
        &self,
        document: &SourceDocument,
        interactive: bool,
    ) -> MResult<(ProgramArtifact, BTreeMap<String, u64>)> {
        super::super::limits::enforce_source_byte_limit(
            self.max_source_bytes,
            u64::from(document.source().byte_len().0),
        )?;
        let mut context = CanonicalGraphCompilation::new(None);
        let (program, planned_reads) = self.compile_canonical_graph_document(
            document,
            None,
            &mut context,
            CanonicalGraphPurpose::Artifact,
            interactive,
        )?;
        self.finish_source_artifact(&program, planned_reads, context)
    }

    /// The only artifact boundary for inline and rooted documents. Both
    /// retain the same provider contracts and run preflight before admission.
    fn finish_source_artifact(
        &self,
        program: &CanonicalSourceProgram,
        planned_reads: usize,
        context: CanonicalGraphCompilation<'_>,
    ) -> MResult<(ProgramArtifact, BTreeMap<String, u64>)> {
        let artifact = program
            .compile_artifact_with_external_contracts(&ResidentExternalContractResolver::new(
                self.resources,
            ))
            .map_err(|error| {
                canonical_compilation_error(format!(
                    "unable to compile canonical ProgramArtifact: {error:?}"
                ))
            })?;
        if Self::has_canonical_resource_write(program) {
            self.preflight_canonical_artifact(&artifact, planned_reads, &context.checked_reads)?;
        }
        Ok((artifact, context.source_dependencies))
    }

    pub(crate) fn compile_canonical_roots(
        &self,
        requests: &[SourceRequest],
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ProgramCompilationProduct> {
        Self::source_product(self.compile_canonical_roots_parts(requests, options)?)
    }

    fn compile_canonical_roots_parts(
        &self,
        requests: &[SourceRequest],
        options: ModuleBuildOptions<'_>,
    ) -> MResult<(ProgramArtifact, BTreeMap<String, u64>)> {
        if requests.is_empty() {
            return Err(canonical_compilation_error(
                "ordered compilation requires at least one root",
            ));
        }
        let mut resolved = requests
            .iter()
            .map(|request| {
                request.validate()?;
                self.admit_resolved_source(self.source_resolver.resolve(request)?.ok_or_else(
                    || {
                        canonical_compilation_error(format!(
                            "missing canonical root {}",
                            request.specifier
                        ))
                    },
                )?)
            })
            .collect::<MResult<Vec<_>>>()?;
        if resolved.len() == 1 {
            let is_mixed = {
                let document = resolved[0].source_document().ok_or_else(|| {
                    canonical_compilation_error("ordered root has no retained document")
                })?;
                canonical_frontend(document)
                    .has_mixed_document_region(&document.document())
                    .map_err(|error| canonical_compilation_error(error.to_string()))?
            };
            if is_mixed {
                let root = &resolved[0];
                self.retain_compilation_source(
                    &root.canonical_uri,
                    root.source_document().expect("validated retained root"),
                    true,
                );
                #[cfg(feature = "compute")]
                {
                    let mixed = self.compile_canonical_mixed_resolved_root(
                        resolved.pop().expect("one resolved root checked"),
                        options,
                    )?;
                    return Ok((mixed.compute.artifact, mixed.source_dependencies));
                }
                #[cfg(not(feature = "compute"))]
                return self.compile_canonical_compute_metadata_root(
                    resolved.pop().expect("one resolved root checked"),
                    options,
                );
            }
            // A single Draft 16 build must publish the same outputs and
            // revision as the corresponding run. The ordered-root compiler
            // otherwise gives even a single result a different output name.
            let root = resolved.pop().expect("one resolved root checked");
            self.retain_compilation_source(
                &root.canonical_uri,
                root.source_document().expect("validated retained root"),
                true,
            );
            return self.compile_canonical_resolved_root_artifact(root, false, Some(options));
        }
        self.compile_linked_resolved_roots(resolved, HashMap::new(), Some(options))
    }

    fn compile_linked_resolved_roots(
        &self,
        mut resolved: Vec<ResolvedSource>,
        mut cache: ImportCache,
        options: Option<ModuleBuildOptions<'_>>,
    ) -> MResult<(ProgramArtifact, BTreeMap<String, u64>)> {
        use crate::resolver::{CanonicalResolvedImport, SourceScope, canonical_import_values};
        use mech_engine::{CanonicalOrderedDocument, CanonicalOrderedImport};

        let mut identities = BTreeMap::new();
        for (ordinal, root) in resolved.iter().enumerate() {
            if identities
                .insert(root.canonical_uri.clone(), ordinal)
                .is_some()
            {
                return Err(canonical_compilation_error(format!(
                    "duplicate ordered root {}",
                    root.canonical_uri
                )));
            }
        }
        // An ordered program has a single arithmetic policy, including imports.
        let ieee = resolved[0]
            .source_document()
            .is_some_and(SourceDocument::ieee_intermediates);
        if resolved.iter().any(|root| {
            root.source_document()
                .is_some_and(|doc| doc.ieee_intermediates() != ieee)
        }) {
            return Err(canonical_compilation_error(
                "ordered roots must agree on floating-point intermediate semantics",
            ));
        }
        let requested_roots = resolved.len();
        let mut indexes = Vec::new();
        let mut root_imports = Vec::new();
        let mut ordinal = 0;
        while ordinal < resolved.len() {
            let uri = resolved[ordinal].canonical_uri.clone();
            let document = resolved[ordinal].source_document().ok_or_else(|| {
                canonical_compilation_error("ordered root has no retained document")
            })?;
            #[cfg(all(feature = "compiler", not(feature = "no_std")))]
            require_artifact_syntax(document)?;
            self.retain_compilation_source(&uri, document, ordinal < requested_roots);
            let index = document.index_with_diagnostics()?;
            let mut imports = Vec::new();
            for declaration in index.root.program_imports() {
                if !import_may_resolve_source_dependency(&declaration) {
                    continue;
                }
                let Some(dependency) =
                    self.resolve_import(&declaration, Some(&uri), ieee, &mut cache)?
                else {
                    continue;
                };
                let dependency_id = if let Some(identity) =
                    identities.get(&dependency.canonical_uri).copied()
                {
                    let retained = resolved[identity].source_document().ok_or_else(|| {
                        canonical_compilation_error("ordered root has no retained document")
                    })?;
                    let current = dependency.source_document().ok_or_else(|| {
                        canonical_compilation_error("canonical dependency has no retained document")
                    })?;
                    if canonical_document_dependency_hash(retained)?
                        != canonical_document_dependency_hash(current)?
                    {
                        return Err(canonical_compilation_error(format!(
                            "canonical dependency {} changed during compilation",
                            dependency.canonical_uri
                        )));
                    }
                    identity
                } else {
                    let identity = resolved.len();
                    identities.insert(dependency.canonical_uri.clone(), identity);
                    resolved.push(dependency);
                    identity
                };
                imports.push((declaration, dependency_id));
            }
            indexes.push(index);
            root_imports.push(imports);
            ordinal += 1;
        }
        fn visit(
            root: usize,
            imports: &[Vec<(SourceImportDeclaration, usize)>],
            active: &mut BTreeSet<usize>,
            done: &mut BTreeSet<usize>,
            order: &mut Vec<usize>,
        ) -> MResult<()> {
            if done.contains(&root) {
                return Ok(());
            }
            if !active.insert(root) {
                return Err(canonical_compilation_error("ordered root dependency cycle"));
            }
            for (_, dependency) in &imports[root] {
                visit(*dependency, imports, active, done, order)?;
            }
            active.remove(&root);
            done.insert(root);
            order.push(root);
            Ok(())
        }
        let mut order = Vec::new();
        let mut done = BTreeSet::new();
        for ordinal in 0..resolved.len() {
            visit(
                ordinal,
                &root_imports,
                &mut BTreeSet::new(),
                &mut done,
                &mut order,
            )?;
        }
        let mut context = CanonicalGraphCompilation::new(options);
        // The dependency closure and every import occurrence are already
        // resolved. Keep the same owners for binding and module identity.
        for root in &resolved {
            self.register_nominal_declarations(
                root.source_document().expect("validated retained root"),
                &mut context,
            )?;
        }
        let mut documents = Vec::new();
        let mut import_uses = Vec::new();
        let mut frontends = BTreeMap::new();
        let mut reads = BTreeMap::new();
        for ordinal in order {
            let root = &resolved[ordinal];
            let document = root.source_document().expect("validated retained root");
            let index = &indexes[ordinal].root;
            let mut imports = Vec::with_capacity(root_imports[ordinal].len());
            for (declaration, dependency) in &root_imports[ordinal] {
                let target = &resolved[*dependency];
                imports.push(CanonicalResolvedImport {
                    declaration: declaration.clone(),
                    canonical_uri: target.canonical_uri.clone(),
                    exports: indexes[*dependency]
                        .root
                        .program_exports()
                        .into_iter()
                        .map(|export| {
                            (
                                export.name.clone(),
                                CanonicalOrderedImport::RootExport {
                                    root: *dependency,
                                    name: export.name,
                                },
                            )
                        })
                        .collect(),
                });
                context.source_dependencies.insert(
                    target.canonical_uri.clone(),
                    canonical_document_dependency_hash(target.source_document().unwrap())?,
                );
            }
            let modules = imports
                .iter()
                .filter_map(|import| {
                    import
                        .declaration
                        .module
                        .clone()
                        .or_else(|| module_namespace_for_import(&import.declaration))
                })
                .collect();
            let bindings = canonical_import_values(index, &SourceScope::Program, &imports)
                .map_err(|error| canonical_compilation_error(error.to_string()))?;
            let mut frontend = self.frontend(document);
            let (schemas, resource_reads, writes, _) =
                self.canonical_document_resources(&mut frontend, index, &document.document())?;
            frontends.insert(ordinal, frontend);
            for (name, request) in resource_reads {
                reads.insert(format!("root:{ordinal}/{name}"), request);
            }
            documents.push(CanonicalOrderedDocument {
                document: document.document(),
                nominal_origin: document.nominal_origin().cloned(),
                nominal_package_id: document.nominal_package_id().map(str::to_owned),
                identity: ordinal,
                publish_result: ordinal < requested_roots,
                input_schemas: schemas,
                resource_writes: writes,
                imports: bindings,
                resolved_modules: modules,
            });
            self.canonical_graph_module_identity(root, &imports, &mut context)?;
            import_uses.push((ordinal, imports));
        }
        let program = CanonicalSourceFrontend
            .with_ieee_intermediates(ieee)
            .with_imported_enum_qualifiers(context.enum_qualifiers()?)
            .compile_resolved_documents(&documents, Arc::clone(&self.function_catalog), &frontends)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        for (ordinal, imports) in import_uses {
            use mech_syntax::document::AstNode;
            let document = resolved[ordinal].source_document().unwrap().document();
            let owner = document.syntax().source();
            let inputs = program
                .program()
                .inputs
                .iter()
                .zip(program.source_map().inputs.iter())
                .filter(|(_, anchor)| {
                    anchor.document == owner.document() && anchor.revision == owner.revision()
                })
                .map(|(input, _)| input.name.as_str());
            crate::resolver::validate_canonical_import_uses(
                &indexes[ordinal].root,
                &SourceScope::Program,
                &imports,
                inputs,
            )
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        }
        self.validate_canonical_planning_step_limit(&program)?;
        let preflight_writes = Self::has_canonical_resource_write(&program);
        let (program, planned_read_prefix) = bind_canonical_live_reads(program, reads)?;
        let artifact = program.compile_artifact_with_external_contracts(
            &ResidentExternalContractResolver::new(self.resources),
        )?;
        if preflight_writes {
            self.preflight_canonical_artifact(
                &artifact,
                planned_read_prefix,
                &context.checked_reads,
            )?;
        }
        Ok((artifact, context.source_dependencies))
    }

    /// Preserve the named section in bytecode even when backend planning is
    /// excluded. Product admission still rejects packaging that bytecode as a
    /// native application; compilation does not turn it into ordinary CPU code.
    #[cfg(not(feature = "compute"))]
    fn compile_canonical_compute_metadata_root(
        &self,
        resolved: ResolvedSource,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<(ProgramArtifact, BTreeMap<String, u64>)> {
        let document = resolved
            .source_document()
            .ok_or_else(|| canonical_compilation_error("mixed root has no retained document"))?;
        let index = document.index_with_diagnostics()?;
        let mut context = CanonicalGraphCompilation::new(Some(options));
        self.register_nominal_declarations(document, &mut context)?;
        context.active.push(resolved.canonical_uri.clone());
        let imports = self.canonical_graph_imports(
            &index.root,
            &resolved.canonical_uri,
            document.ieee_intermediates(),
            &mut context,
        )?;
        self.canonical_graph_module_identity(&resolved, &imports, &mut context)?;
        let imported = crate::resolver::canonical_import_values(
            &index.root,
            &crate::resolver::SourceScope::Program,
            &imports,
        )
        .map_err(|error| canonical_compilation_error(error.to_string()))?;
        let external_inputs = canonical_declared_compute_inputs(&index.root)?;
        let retained_outputs = canonical_declared_compute_outputs(&index.root)?;
        let published_bindings = retained_outputs
            .iter()
            .map(|name| name.split('.').next().unwrap_or(name).to_owned())
            .collect();
        let mut frontend = self
            .frontend(document)
            .with_imported_enum_qualifiers(context.enum_qualifiers()?);
        let (mut input_schemas, reads, writes, _) = self
            .canonical_document_resources_with_read_planner(
                &mut frontend,
                &index.root,
                &document.document(),
                |request| {
                    if is_compute_kernel_base(&request.base_uri) {
                        Ok(None)
                    } else {
                        self.resources.plan_read(request).map(Some)
                    }
                },
            )?;
        for (name, value) in &imported {
            input_schemas.insert(
                name.clone(),
                canonical_closed_input_schema(
                    ValueCell::from_snapshot(value.to_value())?.closed_schema_body()?,
                ),
            );
        }
        let modules = imports
            .iter()
            .filter_map(|import| {
                import
                    .declaration
                    .module
                    .clone()
                    .or_else(|| module_namespace_for_import(&import.declaration))
            })
            .collect();
        if let Some(boundary) = self.retained_result_boundary {
            frontend = frontend.with_retained_result_boundary(boundary);
        }
        let prepared = frontend
            .prepare_mixed_document_with_planning_contract_schema_drafts(
                &document.document(),
                Arc::clone(&self.function_catalog),
                input_schemas,
                writes,
                &external_inputs,
                &published_bindings,
                &modules,
            )
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        let mut compute = prepared.compute;
        if !retained_outputs.is_empty() {
            compute = compute
                .project_compute_output_paths(&retained_outputs)
                .map_err(|error| canonical_compilation_error(error.to_string()))?;
        }
        let bindings = compute
            .program()
            .inputs
            .iter()
            .enumerate()
            .filter_map(|(ordinal, input)| {
                imported
                    .get(&input.name)
                    .map(|value| (ordinal as u32, value.to_value()))
            })
            .collect::<Vec<_>>();
        compute = compute
            .bind_input_constants(&bindings)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        self.validate_canonical_planning_candidate(&compute, &BTreeMap::new())?;
        for (name, request) in reads {
            if compute
                .program()
                .inputs
                .iter()
                .any(|input| input.name == name)
            {
                compute = compute
                    .bind_resource_input(&name, request)
                    .map_err(|error| canonical_compilation_error(error.to_string()))?;
            }
        }
        let artifact = compute.compile_artifact_with_external_contracts(
            &ResidentExternalContractResolver::new(self.resources),
        )?;
        Ok((artifact, context.source_dependencies))
    }

    fn compile_canonical_root(
        &self,
        request: SourceRequest,
        interactive: bool,
        options: Option<ModuleBuildOptions<'_>>,
    ) -> MResult<ProgramCompilationProduct> {
        request.validate()?;
        let resolved = self.source_resolver.resolve(&request)?.ok_or_else(|| {
            canonical_compilation_error(format!("missing canonical root {}", request.specifier))
        })?;
        self.compile_canonical_resolved_root(resolved, interactive, options)
    }

    pub(crate) fn compile_canonical_resolved_root(
        &self,
        resolved: ResolvedSource,
        interactive: bool,
        options: Option<ModuleBuildOptions<'_>>,
    ) -> MResult<ProgramCompilationProduct> {
        Self::source_product(self.compile_canonical_resolved_root_artifact(
            resolved,
            interactive,
            options,
        )?)
    }

    pub(crate) fn compile_canonical_resolved_root_artifact(
        &self,
        resolved: ResolvedSource,
        interactive: bool,
        options: Option<ModuleBuildOptions<'_>>,
    ) -> MResult<(ProgramArtifact, BTreeMap<String, u64>)> {
        let resolved = self.admit_resolved_source(resolved)?;
        let mut context = CanonicalGraphCompilation::new(options);
        context.allow_callable_linking = !interactive;
        let (program, planned_reads) = match self.compile_canonical_graph_document(
            retained_root(&resolved)?,
            Some(&resolved),
            &mut context,
            CanonicalGraphPurpose::Artifact,
            interactive,
        ) {
            // Callable declarations need the same shared graph used by AOT.
            // Value-only imports keep their detached snapshot semantics.
            Err(error) if error.kind_as::<SourceFunctionLinkRequired>().is_some() => {
                return self.compile_linked_resolved_roots(
                    vec![resolved],
                    context.resolved,
                    options,
                );
            }
            result => result?,
        };
        self.finish_source_artifact(&program, planned_reads, context)
    }

    fn compile_canonical_graph_document(
        &self,
        document: &SourceDocument,
        resolved: Option<&ResolvedSource>,
        context: &mut CanonicalGraphCompilation<'_>,
        purpose: CanonicalGraphPurpose<'_>,
        interactive: bool,
    ) -> MResult<(CanonicalSourceProgram, usize)> {
        use crate::resolver::{CanonicalDocumentCompilation, SourceScope, canonical_import_values};
        let index = document.index_with_diagnostics()?;
        let mut frontend = self.frontend(document);
        if interactive && context.active.is_empty() {
            if let Some(boundary) = self.retained_result_boundary {
                frontend = frontend.with_retained_result_boundary(boundary);
            }
        }
        #[cfg(all(feature = "compiler", not(feature = "no_std")))]
        if purpose != CanonicalGraphPurpose::Dependency
            && context.active.is_empty()
            && let Some(program) =
                self.lower_linked_types(document, &frontend, resolved, context)?
        {
            if matches!(purpose, CanonicalGraphPurpose::RetainedPlan(_)) {
                self.validate_canonical_planning_candidate(&program, &context.checked_reads)?;
            }
            return Ok((program, 0));
        }
        self.register_nominal_declarations(document, context)?;
        #[cfg(all(feature = "compiler", not(feature = "no_std")))]
        if purpose == CanonicalGraphPurpose::Dependency {
            require_artifact_syntax(document)?;
        }
        let imports = if let Some(resolved) = resolved {
            let uri = &resolved.canonical_uri;
            if context.active.iter().any(|entry| entry == uri) {
                return Err(canonical_compilation_error(format!(
                    "canonical source dependency cycle at {uri}"
                )));
            }
            context.active.push(uri.to_owned());
            self.canonical_graph_imports(&index.root, uri, document.ieee_intermediates(), context)?
        } else {
            // A detached document cannot supply a resolver-owned referrer
            // for value imports. Reject before preparing provider contracts.
            if let Some(import) = index
                .root
                .program_imports()
                .into_iter()
                .find(import_requires_source_dependency)
            {
                return Err(canonical_compilation_error(format!(
                    "declared source import {:?} requires rooted source compilation",
                    import.specifier,
                )));
            }
            Vec::new()
        };
        let mut frontend = frontend.with_imported_enum_qualifiers(context.enum_qualifiers()?);
        let imported = canonical_import_values(&index.root, &SourceScope::Program, &imports)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        let (mut schemas, reads, writes, planned_reads) =
            self.canonical_document_resources(&mut frontend, &index.root, &document.document())?;
        for (name, value) in imported {
            schemas.insert(
                name,
                canonical_closed_input_schema(
                    ValueCell::from_snapshot(value.to_value())?.closed_schema_body()?,
                ),
            );
        }
        let compile = if interactive {
            CanonicalSourceFrontend::compile_interactive_document_with_planning_contract_schema_drafts
        } else {
            CanonicalSourceFrontend::compile_document_with_planning_contract_schema_drafts
        };
        let mut modules: BTreeSet<_> = imports
            .iter()
            .filter_map(|import| {
                import
                    .declaration
                    .module
                    .clone()
                    .or_else(|| module_namespace_for_import(&import.declaration))
            })
            .collect();
        if let CanonicalGraphPurpose::RetainedPlan(known) = purpose {
            modules.extend(known.iter().cloned());
        }
        let program = compile(
            &frontend,
            &document.document(),
            Arc::clone(&self.function_catalog),
            schemas,
            writes,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &modules,
        )
        .map_err(|error| canonical_compilation_error(error.to_string()))?;
        let compilation = CanonicalDocumentCompilation {
            index: index.root.clone(),
            scope: SourceScope::Program,
            program,
        };
        let bindings = compilation
            .bind_resolved_imports(&imports)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        let mut program = compilation
            .program
            .bind_input_constants(
                &bindings
                    .into_iter()
                    .map(|binding| (binding.input, binding.value.to_value()))
                    .collect::<Vec<_>>(),
            )
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        if purpose == CanonicalGraphPurpose::Artifact {
            self.validate_canonical_planning_step_limit(&program)?;
        } else {
            self.validate_canonical_planning_candidate(&program, &context.checked_reads)?;
        }
        let planned_read_prefix;
        if purpose == CanonicalGraphPurpose::Dependency {
            let bindings = program
                .program()
                .inputs
                .iter()
                .enumerate()
                .filter_map(|(ordinal, input)| {
                    planned_reads
                        .get(&input.name)
                        .map(|value| (ordinal as u32, value.clone()))
                })
                .collect::<Vec<_>>();
            program = program
                .bind_input_constants(&bindings)
                .map_err(|error| canonical_compilation_error(error.to_string()))?;
            planned_read_prefix = 0;
        } else {
            (program, planned_read_prefix) = bind_canonical_live_reads(program, reads)?;
        }
        if let Some(resolved) = resolved {
            self.canonical_graph_module_identity(resolved, &imports, context)?;
            context.active.pop();
        }
        Ok((program, planned_read_prefix))
    }

    fn register_nominal_declarations(
        &self,
        document: &SourceDocument,
        context: &mut CanonicalGraphCompilation<'_>,
    ) -> MResult<()> {
        let Some(origin) = document.nominal_origin() else {
            return Ok(());
        };
        let keys = canonical_frontend(document)
            .declared_nominal_keys(&document.document(), origin)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        self.register_nominal_paths(
            document,
            context,
            keys.iter().map(|(path, _)| path.as_ref()),
        )
    }

    fn register_nominal_paths<'p>(
        &self,
        document: &SourceDocument,
        context: &mut CanonicalGraphCompilation<'_>,
        paths: impl Iterator<Item = &'p [String]>,
    ) -> MResult<()> {
        let Some(origin) = document.nominal_origin() else {
            return Ok(());
        };
        for relative_path in paths {
            let path = origin
                .segments()
                .iter()
                .cloned()
                .chain(relative_path.iter().cloned())
                .collect::<Vec<_>>();
            // A root enum has one component. FSM declarations include
            // the enclosing machine and never qualify an enum constructor.
            if relative_path.len() == 1 {
                context.enum_paths.insert(path.clone());
            }
            let owner = document.nominal_package_id().map(str::to_owned);
            let defining_document = document.source().document();
            if let Some(previous) = context.nominal_owners.get(&path) {
                if previous.0 != owner || previous.1 != defining_document {
                    return Err(canonical_compilation_error(format!(
                        "source-semantics/ambiguous-nominal-declaration-v1: {} has distinct defining sources",
                        path.join("/")
                    )));
                }
            } else {
                context
                    .nominal_owners
                    .insert(path, (owner, defining_document));
            }
        }
        Ok(())
    }

    fn canonical_graph_module_identity<T>(
        &self,
        resolved: &ResolvedSource,
        imports: &[crate::resolver::CanonicalResolvedImport<T>],
        context: &mut CanonicalGraphCompilation<'_>,
    ) -> MResult<()> {
        let uri = &resolved.canonical_uri;
        if let Some(options) = context.options {
            let mut resolved = resolved.clone();
            resolved.capability_requirements.extend(
                options
                    .capability_requirements
                    .iter()
                    .map(|resource| CapabilityRequest::from_keys("compiler", "use", *resource)),
            );
            let dependency_versions = imports
                .iter()
                .map(|import| {
                    context
                        .module_versions
                        .get(&import.canonical_uri)
                        .copied()
                        .ok_or_else(|| {
                            canonical_compilation_error(format!(
                                "missing canonical module identity for {}",
                                import.canonical_uri
                            ))
                        })
                })
                .collect::<MResult<Vec<_>>>()?;
            let feature_flags = options
                .feature_flags
                .iter()
                .map(|flag| (*flag).to_owned())
                .collect::<Vec<_>>();
            let requirements = resolved.capability_requirements.clone();
            let record = self.module_builder.clone().build_resolved_source(
                resolved,
                options.compiler_version,
                options.language_edition,
                options.target,
                &feature_flags,
                &dependency_versions,
                &requirements,
            )?;
            context
                .module_versions
                .insert(uri.clone(), record.module_version);
        }
        Ok(())
    }

    fn canonical_graph_imports(
        &self,
        index: &SourceIndex,
        uri: &str,
        ieee: bool,
        context: &mut CanonicalGraphCompilation<'_>,
    ) -> MResult<Vec<crate::resolver::CanonicalResolvedImport>> {
        use crate::resolver::CanonicalResolvedImport;
        let mut imports = Vec::new();
        for declaration in index.program_imports() {
            if !import_may_resolve_source_dependency(&declaration) {
                continue;
            }
            let Some(dependency) =
                self.resolve_import(&declaration, Some(uri), ieee, &mut context.resolved)?
            else {
                continue;
            };
            let dependency_document = dependency.source_document().ok_or_else(|| {
                canonical_compilation_error("canonical dependency has no retained document")
            })?;
            if context.allow_callable_linking
                && canonical_frontend(dependency_document)
                    .requires_source_linking(&dependency_document.document())
                    .map_err(|error| canonical_compilation_error(error.to_string()))?
            {
                return Err(MechError::new(SourceFunctionLinkRequired, None));
            }
            let source_hash = canonical_document_dependency_hash(dependency_document)?;
            if context
                .source_dependencies
                .insert(dependency.canonical_uri.clone(), source_hash)
                .is_some_and(|previous| previous != source_hash)
            {
                return Err(canonical_compilation_error(format!(
                    "canonical dependency {} changed during compilation",
                    dependency.canonical_uri
                )));
            }
            if !context.exports.contains_key(&dependency.canonical_uri) {
                self.retain_compilation_source(
                    &dependency.canonical_uri,
                    dependency_document,
                    false,
                );
                let (program, _) = self.compile_canonical_graph_document(
                    dependency_document,
                    Some(&dependency),
                    context,
                    CanonicalGraphPurpose::Dependency,
                    false,
                )?;
                let artifact = program.compile_artifact_with_external_contracts(
                    &ResidentExternalContractResolver::new(self.resources),
                )?;
                let values = with_canonical_planning_step_limit(self.max_planning_steps, || {
                    let mut instance = activate_external(
                        ReactiveInstanceId::new(0x4344_4550, 0),
                        &artifact,
                        &self.function_catalog,
                        &ActivationFacts::default(),
                        ResidentIntegrityMode::Checked,
                    )
                    .map_err(|error| {
                        canonical_compilation_error(format!(
                            "canonical dependency activation failed: {error:?}"
                        ))
                    })?;
                    let prepared = instance.prepare_initial_turn(&[]).map_err(|error| {
                        canonical_compilation_error(format!(
                            "canonical dependency execution failed: {error:?}"
                        ))
                    })?;
                    let values = program
                        .document_exports()
                        .iter()
                        .map(|export| {
                            let value = crate::RuntimeValueSnapshot::from_value(
                                prepared.copied_output(export.output as usize).map_err(
                                    |error| {
                                        canonical_compilation_error(format!(
                                            "canonical dependency export failed: {error:?}"
                                        ))
                                    },
                                )?,
                            )?;
                            Ok((export.name.clone(), value))
                        })
                        .collect::<MResult<BTreeMap<_, _>>>()?;
                    prepared.abort();
                    Ok(values)
                })?;
                context
                    .exports
                    .insert(dependency.canonical_uri.clone(), values);
            }
            imports.push(CanonicalResolvedImport {
                declaration,
                exports: context.exports[&dependency.canonical_uri].clone(),
                canonical_uri: dependency.canonical_uri,
            });
        }
        Ok(imports)
    }

    fn canonical_document_resources(
        &self,
        frontend: &mut CanonicalSourceFrontend,
        index: &SourceIndex,
        document: &mech_syntax::document::DocumentSyntax,
    ) -> MResult<(
        BTreeMap<String, mech_core::SchemaDraft>,
        BTreeMap<String, ExecutionResourceRequest>,
        BTreeMap<String, ExecutionResourceRequest>,
        BTreeMap<String, Value>,
    )> {
        self.canonical_document_resources_with_read_planner(frontend, index, document, |request| {
            self.resources.plan_read(request).map(Some)
        })
    }

    fn canonical_document_resources_with_read_planner(
        &self,
        frontend: &mut CanonicalSourceFrontend,
        index: &SourceIndex,
        document: &mech_syntax::document::DocumentSyntax,
        plan_read: impl FnMut(RuntimeResourceReadRequest) -> MResult<Option<Value>>,
    ) -> MResult<(
        BTreeMap<String, mech_core::SchemaDraft>,
        BTreeMap<String, ExecutionResourceRequest>,
        BTreeMap<String, ExecutionResourceRequest>,
        BTreeMap<String, Value>,
    )> {
        let requests = self.canonical_document_requests(frontend, index, document)?;
        let (schemas, samples) = requests.plan(plan_read)?;
        Ok((schemas, requests.reads, requests.writes, samples))
    }

    /// Resolve lexical grants and occurrence order without touching a
    /// provider. Retain the frontend's checked context records alongside
    /// these requests when planning is deferred.
    fn canonical_document_requests(
        &self,
        frontend: &mut CanonicalSourceFrontend,
        index: &SourceIndex,
        document: &mech_syntax::document::DocumentSyntax,
    ) -> MResult<CanonicalDocumentRequests> {
        use mech_core::type_system::context_path::path_covers;
        use mech_engine::CanonicalContextRequirement::{Operation, View};

        let imports = index.program_imports();
        let mut contexts = index.program_contexts();
        self.materialize_inline_context_imports(&imports, &mut contexts)?;
        let bindings = resolve_canonical_context_bindings(&contexts)?;
        let requirements = frontend
            .context_requirements(document)
            .map_err(|e| canonical_compilation_error(e.to_string()))?;
        let mut reads = BTreeMap::new();
        let mut writes = BTreeMap::new();
        let mut observations = Vec::new();
        for requirement in requirements {
            let context = match &requirement {
                View { context, .. } | Operation { context, .. } => context,
            };
            let binding = bindings.get(context).ok_or_else(|| {
                canonical_compilation_error(format!("unknown context @{context}"))
            })?;
            let (path, intent, expected) = match &requirement {
                View { required, .. } => {
                    for access in required {
                        let operation = access.operation.trim_start_matches(':');
                        if !binding.capabilities.is_empty()
                            && !binding.capabilities.iter().any(|cap| {
                                cap.operation == operation
                                    && path_covers(cap.scope.path(), &access.path)
                            })
                        {
                            return Err(canonical_compilation_error(format!(
                                "source-semantics/context-view: @{context} does not permit :{operation}({})",
                                access.path
                            )));
                        }
                    }
                    continue;
                }
                Operation {
                    path,
                    intent,
                    operation,
                    ..
                } => (path, *intent, operation),
            };
            let crate::RuntimeContextBase::ResourceUri(base) = &binding.base;
            let key = RuntimeResourceKey::new(base, path)?;
            let operation = context_operation(binding, &key.path, intent)?;
            if expected
                .as_deref()
                .is_some_and(|expected| expected != operation)
            {
                return Err(canonical_compilation_error(format!(
                    "source-semantics/context-view: @{context}/{path} selects incompatible operation {operation}"
                )));
            }
            let request = ExecutionResourceRequest {
                base_uri: key.base_uri,
                path: key.path,
                context_name: binding.resource_context_name.clone(),
                operation: operation.to_owned(),
                intent,
                delivery: if intent == ResourceIntent::Read {
                    mech_core::ResourceDelivery::Live
                } else {
                    mech_core::ResourceDelivery::Snapshot
                },
            };
            let name = format!("@{context}/{path}");
            match intent {
                ResourceIntent::Read => {
                    if reads.insert(name.clone(), request).is_none() {
                        observations.push(name);
                    }
                }
                ResourceIntent::Assign => {
                    writes.insert(format!("={name}"), request);
                }
                ResourceIntent::Consume => {
                    return Err(route_failure(
                        ResidentRouteFailureClass::InvalidArtifact,
                        "consumption requires a checked participant site",
                    ));
                }
                ResourceIntent::Send => {
                    writes.insert(name, request);
                }
            }
        }
        if !reads.is_empty()
            && writes
                .values()
                .any(|req| req.intent == ResourceIntent::Assign)
        {
            frontend
                .resolve_observation_origins(document, &reads)
                .map_err(|error| canonical_compilation_error(error.to_string()))?;
        }
        Ok(CanonicalDocumentRequests {
            reads,
            writes,
            observations,
        })
    }

    #[cfg(feature = "compute")]
    fn compile_canonical_mixed_resolved_root(
        &self,
        resolved: ResolvedSource,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<MixedProgramCompilation> {
        let plan = self.plan_canonical_mixed_resolved_root(resolved, Some(options))?;
        self.compile_mixed_plan(plan)
    }

    #[cfg(feature = "compute")]
    fn plan_canonical_mixed_resolved_root(
        &self,
        resolved: ResolvedSource,
        options: Option<ModuleBuildOptions<'_>>,
    ) -> MResult<MixedProgramPlan> {
        let resolved = self.admit_resolved_source(resolved)?;
        let document = resolved
            .source_document()
            .ok_or_else(|| canonical_compilation_error("mixed root has no retained document"))?;
        let index = document.index_with_diagnostics()?;
        let mut context = CanonicalGraphCompilation::new(options);
        self.register_nominal_declarations(document, &mut context)?;
        context.active.push(resolved.canonical_uri.clone());
        let imports = self.canonical_graph_imports(
            &index.root,
            &resolved.canonical_uri,
            document.ieee_intermediates(),
            &mut context,
        )?;
        self.canonical_graph_module_identity(&resolved, &imports, &mut context)?;
        let mut mixed =
            self.plan_mixed_document_with_imports(document, &imports, context.enum_qualifiers()?)?;
        mixed.source_dependencies = context.source_dependencies;
        Ok(mixed)
    }

    #[cfg(feature = "compute")]
    fn compile_mixed_document(
        &self,
        document: &SourceDocument,
    ) -> MResult<MixedProgramCompilation> {
        let plan = self.plan_mixed_document_with_imports(document, &[], BTreeMap::new())?;
        self.compile_mixed_plan(plan)
    }

    #[cfg(feature = "compute")]
    fn plan_mixed_document_with_imports(
        &self,
        document: &SourceDocument,
        imports: &[crate::resolver::CanonicalResolvedImport],
        imported_enum_qualifiers: BTreeMap<mech_core::NominalKey, String>,
    ) -> MResult<MixedProgramPlan> {
        super::super::limits::enforce_source_byte_limit(
            self.max_source_bytes,
            u64::from(document.source().byte_len().0),
        )?;
        let index = document.index_with_diagnostics()?;
        let external_input_names = canonical_declared_compute_inputs(&index.root)?;
        let retained_outputs = canonical_declared_compute_outputs(&index.root)?;
        let declared_compute_reads = canonical_declared_compute_reads(&index.root)?;
        // Retained host paths name flattened interface leaves (e.g. result.1.0).
        // Source publication owns their lexical producers; the interface below
        // remains the authority for validating exact leaf names.
        let published_compute_bindings = retained_outputs
            .iter()
            .map(|name| name.split('.').next().unwrap_or(name).to_owned())
            .collect();
        let mut frontend = self
            .frontend(document)
            .with_imported_enum_qualifiers(imported_enum_qualifiers);
        let (mut input_schemas, resource_reads, resource_writes, mut planned_reads) = self
            .canonical_document_resources_with_read_planner(
                &mut frontend,
                &index.root,
                &document.document(),
                |request| {
                    if is_compute_kernel_base(&request.base_uri) {
                        Ok(None)
                    } else {
                        self.resources.plan_read(request).map(Some)
                    }
                },
            )?;
        let imported = crate::resolver::canonical_import_values(
            &index.root,
            &crate::resolver::SourceScope::Program,
            imports,
        )
        .map_err(|error| canonical_compilation_error(error.to_string()))?;
        for (name, value) in &imported {
            input_schemas.insert(
                name.clone(),
                canonical_closed_input_schema(
                    ValueCell::from_snapshot(value.to_value())?.closed_schema_body()?,
                ),
            );
        }
        let modules = imports
            .iter()
            .filter_map(|import| {
                import
                    .declaration
                    .module
                    .clone()
                    .or_else(|| module_namespace_for_import(&import.declaration))
            })
            .collect();
        if let Some(boundary) = self.retained_result_boundary {
            frontend = frontend.with_retained_result_boundary(boundary);
        }
        let mut programs = frontend
            .prepare_mixed_document_with_planning_contract_schema_drafts(
                &document.document(),
                Arc::clone(&self.function_catalog),
                input_schemas,
                resource_writes,
                &external_input_names,
                &published_compute_bindings,
                &modules,
            )
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        if !retained_outputs.is_empty() {
            programs.compute = programs
                .compute
                .project_compute_output_paths(&retained_outputs)
                .map_err(|error| compute_planning_error(error.message))?;
        }

        let bind_imports = |program: CanonicalSourceProgram| -> MResult<CanonicalSourceProgram> {
            let values = program
                .program()
                .inputs
                .iter()
                .enumerate()
                .filter_map(|(ordinal, input)| {
                    imported
                        .get(&input.name)
                        .map(|value| (ordinal as u32, value.to_value()))
                })
                .collect::<Vec<_>>();
            program
                .bind_input_constants(&values)
                .map_err(|error| canonical_compilation_error(error.to_string()))
        };
        programs.compute = bind_imports(programs.compute)?;
        programs.compute_initializers = bind_imports(programs.compute_initializers)?;

        let initial_inputs = if external_input_names.is_empty() {
            BTreeMap::new()
        } else {
            let compute_initializer_artifact = programs
                .compute_initializers
                .compile_artifact_with_external_contracts(
                    &ResidentExternalContractResolver::new(self.resources),
                )?;
            execute_named_canonical_outputs(
                &compute_initializer_artifact,
                &self.function_catalog,
                &external_input_names,
                self.max_planning_steps,
            )?
        };
        let compute_artifact = programs.compute.compile_artifact_with_external_contracts(
            &ResidentExternalContractResolver::new(self.resources),
        )?;
        let compute = assemble_compute_region(
            ProgramArtifactCompilationProduct::from_artifact(compute_artifact),
            initial_inputs,
            &programs.region_name,
        )?;

        if !retained_outputs.is_empty() {
            let published = compute
                .interface
                .outputs
                .iter()
                .map(|port| port.name.as_ref())
                .collect::<BTreeSet<_>>();
            let retained = retained_outputs.iter().map(String::as_str).collect();
            if published != retained {
                if let Some(name) = retained_outputs
                    .iter()
                    .find(|name| !published.contains(name.as_str()))
                {
                    return Err(compute_planning_error(format!(
                        "unknown sampled compute output `{name}`"
                    )));
                }
                return Err(compute_planning_error(
                    "compute output projection exposed an undeclared sampled output",
                ));
            }
        }

        // A declared compute capability is part of the interface contract even
        // when no executable coordinator expression reads it. Validate every
        // literal path here so misspelled telemetry cannot become conditionally
        // valid based on source reachability.
        for path in &declared_compute_reads {
            let key = RuntimeResourceKey::new("compute://declared/kernel", path)?;
            plan_compute_read(&compute.interface, &key).map_err(classify_source_planning)?;
        }

        let mut compute_read_schemas = BTreeMap::new();
        for (name, request) in &resource_reads {
            if is_compute_kernel_base(&request.base_uri) {
                let key = RuntimeResourceKey::new(&request.base_uri, &request.path)?;
                let value = plan_compute_read(&compute.interface, &key)
                    .map_err(classify_source_planning)?;
                compute_read_schemas.insert(name.clone(), canonical_planned_read_schema(&value)?);
                planned_reads.insert(name.clone(), value);
            }
        }
        let coordinator = bind_imports(
            programs
                .coordinator
                .compile_schema_drafts(compute_read_schemas)
                .map_err(|error| canonical_compilation_error(error.to_string()))?,
        )?;

        let read_bindings = coordinator
            .program()
            .inputs
            .iter()
            .enumerate()
            .filter_map(|(ordinal, input)| {
                planned_reads
                    .get(&input.name)
                    .cloned()
                    .map(|value| (ordinal as u32, value))
            })
            .collect::<Vec<_>>();
        let planning_coordinator = coordinator
            .clone()
            .bind_input_constants(&read_bindings)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        let compute_contracts = CompilerExternalContractResolver {
            providers: ResidentExternalContractResolver::new(self.resources),
            compute: true,
        };
        let planning_artifact =
            planning_coordinator.compile_artifact_with_external_contracts(&compute_contracts)?;
        let activation_inputs = capture_canonical_compute_activation_inputs(
            &planning_artifact,
            &self.function_catalog,
            &compute.interface,
            self.resources,
            self.max_planning_steps,
        )?;

        let mut coordinator = coordinator;
        for (name, request) in resource_reads {
            // The source index also sees reads in local function bodies. Those
            // bodies contribute inputs only when inlined, so bind only reads
            // that survived canonical coordinator lowering.
            if coordinator
                .program()
                .inputs
                .iter()
                .any(|input| input.name == name)
            {
                coordinator = coordinator
                    .bind_resource_input(&name, request)
                    .map_err(|error| canonical_compilation_error(error.to_string()))?;
            }
        }
        Ok(MixedProgramPlan {
            coordinator,
            compute,
            activation_inputs,
            retained_outputs,
            source_dependencies: BTreeMap::new(),
        })
    }

    #[cfg(feature = "compute")]
    fn compile_mixed_plan(&self, plan: MixedProgramPlan) -> MResult<MixedProgramCompilation> {
        let contracts = CompilerExternalContractResolver {
            providers: ResidentExternalContractResolver::new(self.resources),
            compute: true,
        };
        let coordinator = plan
            .coordinator
            .compile_artifact_with_external_contracts(&contracts)?;
        Ok(MixedProgramCompilation {
            coordinator: ProgramArtifactCompilationProduct::from_artifact(coordinator),
            compute: plan.compute,
            activation_inputs: plan.activation_inputs,
            retained_outputs: plan.retained_outputs,
            source_dependencies: plan.source_dependencies,
        })
    }

    /// Resolve context imports for inline source through the same configured
    /// host-interface and module-manifest owners used by rooted compilation.
    /// Inline compilation has no persisted module record on which to attach
    /// these declarations, so keep the materialized declarations local to the
    /// compiler session.
    fn materialize_inline_context_imports(
        &self,
        imports: &[SourceImportDeclaration],
        contexts: &mut Vec<crate::SourceContextDeclaration>,
    ) -> MResult<()> {
        for import in imports {
            let Some(SourceImportAlias::Context(alias)) = &import.alias else {
                continue;
            };
            if contexts.iter().any(|context| context.name == *alias) {
                return Err(mech_core::MechError::new(
                    RuntimeInvalidOperationError {
                        operation: "compile_source",
                        reason: format!(
                            "context import duplicates an existing context binding `{alias}`"
                        ),
                    },
                    None,
                ));
            }
            let module = import
                .module
                .as_deref()
                .ok_or_else(|| invalid_context_import(&import.specifier, "module"))?;
            let item = import
                .item
                .as_deref()
                .ok_or_else(|| invalid_context_import(&import.specifier, "item"))?;
            let target = format!("{module}/{item}");
            let (base_uri, operations) =
                if let Some(export) = self.host_interfaces.resolve_optional(&target)? {
                    (export.base_uri.clone(), export.operations.clone())
                } else {
                    let export = self.module_manifests.context_export(module, item)?;
                    (export.base_uri.clone(), export.operations.clone())
                };
            contexts.push(crate::SourceContextDeclaration {
                name: alias.clone(),
                base: crate::SourceContextBase::ResourceUri(base_uri),
                capabilities: operations
                    .into_iter()
                    .map(|operation| crate::SourceContextCapability {
                        operation,
                        scope: crate::SourceContextCapabilityScope::Wildcard,
                    })
                    .collect(),
            });
        }
        Ok(())
    }
}

fn preflight_canonical_effect_payloads(
    prepared: &mech_engine::resident::PreparedResidentTurn<'_>,
    artifact: &ProgramArtifact,
    resources: &RuntimeResourceRegistry,
) -> MResult<()> {
    for effect in prepared.effect_intents() {
        let Some(ApplicationRequirement::Resource(request)) =
            artifact.requirements().get(effect.requirement)
        else {
            continue;
        };
        #[cfg(feature = "compute")]
        if is_compute_kernel_base(&request.base_uri) {
            continue;
        }
        let intent = match request.intent {
            ResourceIntent::Assign => RuntimeResourceWriteIntent::Assign,
            ResourceIntent::Send => RuntimeResourceWriteIntent::Send,
            ResourceIntent::Read | ResourceIntent::Consume => continue,
        };
        resources.plan_write(RuntimeResourceWriteCommand {
            base_uri: request.base_uri.clone(),
            path: request.path.clone(),
            context_name: request.context_name.clone(),
            operation: RuntimeCapabilityOperation::from_name(request.operation.clone())?,
            value: prepared.materialize_effect_payload(effect.ordinal)?,
            intent,
        })?;
    }
    Ok(())
}

fn execute_named_canonical_outputs(
    artifact: &ProgramArtifact,
    catalog: &Arc<mech_core::FunctionCatalog>,
    names: &BTreeSet<String>,
    max_planning_steps: usize,
) -> MResult<BTreeMap<String, RuntimeHostInputValue>> {
    with_canonical_planning_step_limit(max_planning_steps, || {
        let mut instance = activate_external(
            ReactiveInstanceId::new(0x4349_4e49, 0),
            artifact,
            catalog,
            &ActivationFacts::default(),
            ResidentIntegrityMode::Checked,
        )
        .map_err(|error| {
            canonical_compilation_error(format!(
                "canonical initializer activation failed: {error:?}"
            ))
        })?;
        let prepared = instance.prepare_initial_turn(&[]).map_err(|error| {
            canonical_compilation_error(format!(
                "canonical initializer execution failed: {error:?}"
            ))
        })?;
        let values = names
            .iter()
            .map(|name| {
                let output = artifact
                    .outputs()
                    .iter()
                    .position(|output| {
                        output
                            .interactive_binding
                            .as_ref()
                            .is_some_and(|binding| binding.lexical_name == *name)
                    })
                    .or_else(|| {
                        artifact
                            .outputs()
                            .iter()
                            .position(|output| output.name == *name)
                    })
                    .or_else(|| {
                        artifact.outputs().iter().position(|output| {
                            output.name == mech_engine::encode_interactive_symbol_output_name(name)
                        })
                    })
                    .ok_or_else(|| {
                        canonical_compilation_error(format!(
                            "canonical initializer {name} was not published"
                        ))
                    })?;
                let value = prepared.copied_output(output).map_err(|error| {
                    canonical_compilation_error(format!(
                        "canonical initializer {name} could not be materialized: {error:?}"
                    ))
                })?;
                RuntimeHostInputValue::from_numeric_value(&value).map(|value| (name.clone(), value))
            })
            .collect::<MResult<BTreeMap<_, _>>>()?;
        prepared.abort();
        Ok(values)
    })
}

#[cfg(feature = "compute")]
fn capture_canonical_compute_activation_inputs(
    artifact: &ProgramArtifact,
    catalog: &Arc<mech_core::FunctionCatalog>,
    interface: &ComputeRegionInterface,
    resources: &RuntimeResourceRegistry,
    max_planning_steps: usize,
) -> MResult<BTreeMap<String, ComputeValue>> {
    with_canonical_planning_step_limit(max_planning_steps, || {
        let mut instance = activate_external(
            ReactiveInstanceId::new(0x4343_4f4f, 0),
            artifact,
            catalog,
            &ActivationFacts::default(),
            ResidentIntegrityMode::Checked,
        )
        .map_err(|error| {
            canonical_compilation_error(format!(
                "canonical compute coordinator activation failed: {error:?}"
            ))
        })?;
        let prepared = instance.prepare_initial_turn(&[]).map_err(|error| {
            canonical_compilation_error(format!(
                "canonical compute coordinator planning failed: {error:?}"
            ))
        })?;
        preflight_canonical_effect_payloads(&prepared, artifact, resources)?;
        let effects = prepared
            .effect_intents()
            .map(|intent| (intent.ordinal, intent.requirement))
            .collect::<Vec<_>>();
        let mut activation_inputs = BTreeMap::new();
        for (ordinal, requirement) in effects {
            let Some(ApplicationRequirement::Resource(request)) =
                artifact.requirements().get(requirement)
            else {
                continue;
            };
            if !is_compute_kernel_base(&request.base_uri) {
                continue;
            }
            let key = RuntimeResourceKey::new(&request.base_uri, &request.path)?;
            let payload = prepared.materialize_effect_payload(ordinal)?;
            if let Some((name, value)) =
                plan_compute_write(interface, &key, RuntimeResourceWriteIntent::Send, &payload)?
            {
                activation_inputs.insert(name, value);
            }
        }
        prepared.abort();
        Ok(activation_inputs)
    })
}

fn canonical_declared_compute_inputs(index: &SourceIndex) -> MResult<BTreeSet<String>> {
    canonical_declared_compute_paths(index, "write", "input/")
}

fn canonical_declared_compute_outputs(index: &SourceIndex) -> MResult<BTreeSet<String>> {
    canonical_declared_compute_paths(index, "read", "sample/")
}

#[cfg(feature = "compute")]
fn canonical_declared_compute_reads(index: &SourceIndex) -> MResult<BTreeSet<String>> {
    canonical_declared_compute_paths(index, "read", "")
}

fn canonical_declared_compute_paths(
    index: &SourceIndex,
    operation: &str,
    prefix: &str,
) -> MResult<BTreeSet<String>> {
    index.validate_address_targets()?;
    Ok(index
        .all_contexts()
        .into_iter()
        .filter(|context| {
            matches!(
                &context.base,
                SourceContextBase::ResourceUri(uri)
                    if uri.starts_with("compute://") && uri.ends_with("/kernel")
            )
        })
        .flat_map(|context| context.capabilities)
        .filter(|capability| capability.operation == operation)
        .filter_map(|capability| match capability.scope {
            SourceContextCapabilityScope::Path(path) => (!path.contains('*'))
                .then(|| path.strip_prefix(prefix).map(str::to_owned))
                .flatten(),
            SourceContextCapabilityScope::Wildcard => None,
        })
        .collect())
}

#[cfg(feature = "compute")]
fn assemble_compute_region(
    compute: ProgramArtifactCompilationProduct,
    initial_inputs: BTreeMap<String, RuntimeHostInputValue>,
    expected_region_name: &str,
) -> MResult<ComputeRegionCompilation> {
    let artifact = compute.into_artifact();
    if artifact.compute_regions().len() != 1
        || artifact.compute_regions()[0].name.as_ref() != expected_region_name
    {
        return Err(MechError::new(
            RuntimeInvalidOperationError {
                operation: "compile_mixed_program",
                reason: format!(
                    "isolated section `{expected_region_name}` did not produce exactly that compute region"
                ),
            },
            None,
        ));
    }
    let declaration = artifact.compute_regions()[0].clone();
    let interface =
        build_compute_region_interface(&artifact, Some(&declaration)).map_err(|error| {
            MechError::new(
                RuntimeInvalidOperationError {
                    operation: "compile_mixed_program",
                    reason: format!("compute interface construction failed: {error}"),
                },
                None,
            )
        })?;
    let initializers = compute_initializers(&interface, initial_inputs)?;
    Ok(ComputeRegionCompilation {
        declaration,
        artifact,
        interface,
        initializers,
    })
}

#[cfg(feature = "compute")]
fn compute_initializers(
    interface: &ComputeRegionInterface,
    mut values: BTreeMap<String, RuntimeHostInputValue>,
) -> MResult<ComputeInitializerSet> {
    let mut initializers = BTreeMap::new();
    for port in &interface.inputs {
        let value = values.remove(port.name.as_ref()).ok_or_else(|| {
            MechError::new(
                RuntimeInvalidOperationError {
                    operation: "compile_mixed_program",
                    reason: format!(
                        "compute input `{}` has no declaration-time initializer",
                        port.name
                    ),
                },
                None,
            )
        })?;
        let value = match value {
            RuntimeHostInputValue::F32(value) => ComputeValue::ScalarF32(value),
            RuntimeHostInputValue::F64(value) => {
                ComputeValue::ScalarF32(narrow_compute_input_f64(port.name.as_ref(), value)?)
            }
            RuntimeHostInputValue::F32Matrix {
                rows,
                columns,
                values,
            } => ComputeValue::TensorF32 {
                dimensions: vec![rows as u64, columns as u64].into_boxed_slice(),
                layout: TensorLayout::RowMajor,
                values: Arc::from(values),
            },
            RuntimeHostInputValue::F64Matrix {
                rows,
                columns,
                values,
            } => ComputeValue::TensorF32 {
                dimensions: vec![rows as u64, columns as u64].into_boxed_slice(),
                layout: TensorLayout::RowMajor,
                values: values
                    .into_iter()
                    .map(|value| narrow_compute_input_f64(port.name.as_ref(), value))
                    .collect::<MResult<Vec<_>>>()?
                    .into(),
            },
            value => {
                return Err(MechError::new(
                    RuntimeInvalidOperationError {
                        operation: "compile_mixed_program",
                        reason: format!(
                            "compute input `{}` must be fixed-shape f32 data, found {value:?}",
                            port.name
                        ),
                    },
                    None,
                ));
            }
        };
        let normalized = port.normalize_value(value).map_err(|error| {
            MechError::new(
                RuntimeInvalidOperationError {
                    operation: "compile_mixed_program",
                    reason: format!("compute input `{}` is invalid: {error}", port.name),
                },
                None,
            )
        })?;
        initializers.insert(port.id, normalized);
    }
    if !values.is_empty() {
        return Err(MechError::new(
            RuntimeInvalidOperationError {
                operation: "compile_mixed_program",
                reason: format!(
                    "source declares compute inputs that are not connected to the region interface: {}",
                    values.keys().cloned().collect::<Vec<_>>().join(", ")
                ),
            },
            None,
        ));
    }
    Ok(ComputeInitializerSet::new(initializers))
}

#[cfg(feature = "compute")]
fn narrow_compute_input_f64(port: &str, value: f64) -> MResult<f32> {
    mech_compute::narrow_compute_f64(value).map_err(|value| {
        MechError::new(
            RuntimeInvalidOperationError {
                operation: "compile_mixed_program",
                reason: format!(
                    "compute input `{port}` contains f64 value {value} outside the f32 range"
                ),
            },
            None,
        )
    })
}

/// Resolve aliases in dependency order, retaining each binding's narrowed
/// view independently of other names referring to the same provider.
fn resolve_canonical_context_bindings(
    contexts: &[crate::SourceContextDeclaration],
) -> MResult<crate::RuntimeContextRegistry> {
    let mut declarations = BTreeMap::new();
    for context in contexts {
        if declarations
            .insert(context.name.as_str(), context)
            .is_some()
        {
            return Err(canonical_compilation_error(format!(
                "canonical context `@{}` is declared more than once",
                context.name,
            )));
        }
    }
    let mut resolved = crate::RuntimeContextRegistry::new();
    for &name in declarations.keys() {
        let mut chain = Vec::new();
        let mut next = name;
        while !resolved.contains(next) {
            let declaration = declarations.get(next).ok_or_else(|| {
                canonical_compilation_error(format!("unknown base context @{next}"))
            })?;
            if chain.len() >= declarations.len() {
                return Err(canonical_compilation_error(format!(
                    "canonical context inheritance contains a cycle at `@{next}`"
                )));
            }
            chain.push(*declaration);
            match &declaration.base {
                SourceContextBase::ResourceUri(_) => break,
                SourceContextBase::Context(base) => next = base,
            }
        }
        for declaration in chain.into_iter().rev() {
            let binding = crate::RuntimeContextBinding::from_source_with_registry(
                crate::SourceScope::Program,
                declaration,
                &resolved,
            )
            .map_err(|error| canonical_compilation_error(error.kind_message()))?;
            resolved.insert(binding)?;
        }
    }
    Ok(resolved)
}

fn resource_send_path_specificity(scope: &str, path: &str) -> Option<u8> {
    mech_core::type_system::context_path::path_covers(scope, path).then_some(if scope == path {
        2
    } else if scope == "*" {
        0
    } else {
        1
    })
}

/// A custom send operation can be more specific than a wildcard. A
/// different alias of the provider can never supply that operation.
fn context_operation<'a>(
    binding: &'a crate::RuntimeContextBinding,
    path: &str,
    intent: ResourceIntent,
) -> MResult<&'a str> {
    use mech_core::type_system::context_path::validate_path;
    validate_path(path, false).map_err(canonical_compilation_error)?;
    let expected = match intent {
        ResourceIntent::Read => "read",
        ResourceIntent::Consume => "consume",
        ResourceIntent::Assign | ResourceIntent::Send => "write",
    };
    // A bare provider URI has no source restriction. Its schema, protocol
    // and host grant are still checked independently at admission.
    if binding.capabilities.is_empty() {
        return Ok(expected);
    }
    let mut selected = None;
    for specificity in [2, 1, 0] {
        for capability in &binding.capabilities {
            let operation = capability.operation.as_str();
            let allowed = match intent {
                ResourceIntent::Send => !matches!(operation, "read" | "consume"),
                ResourceIntent::Read | ResourceIntent::Assign | ResourceIntent::Consume => {
                    operation == expected
                }
            };
            if !allowed {
                continue;
            }
            let scope = capability.scope.path();
            if resource_send_path_specificity(scope, path) != Some(specificity) {
                continue;
            }
            if let Some(first) = selected
                && first != operation
            {
                return Err(route_failure(
                    ResidentRouteFailureClass::InvalidArtifact,
                    format!(
                        "resource send `@{}/{path}` resolves to both `{first}` and `{operation}`",
                        binding.name
                    ),
                ));
            }
            selected = Some(operation);
        }
        if let Some(operation) = selected {
            return Ok(operation);
        }
    }
    Err(canonical_compilation_error(format!(
        "@{} does not permit :{expected} at {path}",
        binding.name,
    )))
}

#[cfg(test)]
mod nominal_provenance_tests {
    use super::{CanonicalGraphCompilation, SourceDocument};
    use mech_core::{CanonicalNominalPath, NominalKey, NominalKind};
    use mech_syntax::document::{ParseConfig, Revision};
    use std::collections::BTreeMap;

    #[test]
    fn fsm_ownership_does_not_publish_enum_qualifiers() {
        let origin = CanonicalNominalPath::new(["fixture".to_owned()]).unwrap();
        let document = SourceDocument::parse_resolved(
            "memory:qualifiers.mec",
            Revision(0),
            "<Drive> := :idle | :busy\n#Drive() => <f64>\n  | :Done.\n#Drive() -> :Done\n  :Done => 1.0.\n",
            ParseConfig::default(),
        )
        .unwrap()
        .with_nominal_origin(origin.clone());
        assert!(document.is_strictly_clean());
        let compiler = crate::RuntimeBuilder::new().build_compiler().unwrap();
        let mut context = CanonicalGraphCompilation::new(None);
        compiler
            .view()
            .register_nominal_declarations(&document, &mut context)
            .unwrap();
        assert_eq!(context.nominal_owners.len(), 2);
        let enum_key = NominalKey::from_path(
            NominalKind::Enum,
            &CanonicalNominalPath::new(["fixture".to_owned(), "Drive".to_owned()]).unwrap(),
        );
        let fsm_key = NominalKey::from_path(
            NominalKind::Enum,
            &CanonicalNominalPath::new([
                "fixture".to_owned(),
                "fsm".to_owned(),
                "Drive".to_owned(),
            ])
            .unwrap(),
        );
        let qualifiers = context.enum_qualifiers().unwrap();
        assert_eq!(qualifiers, BTreeMap::from([(enum_key, "Drive".to_owned())]));
        assert!(!qualifiers.contains_key(&fsm_key));
    }
}

#[cfg(test)]
mod resource_send_scope_tests {
    use super::resource_send_path_specificity;

    #[test]
    fn prefix_wildcard_resource_paths_match_descendants_with_lower_specificity() {
        assert_eq!(
            resource_send_path_specificity("messages/42", "messages/42"),
            Some(2)
        );
        assert_eq!(
            resource_send_path_specificity("messages/*", "messages/42"),
            Some(1)
        );
        assert_eq!(
            resource_send_path_specificity("messages/*", "messages/42/body"),
            Some(1)
        );
        assert_eq!(
            resource_send_path_specificity("messages/*", "messages"),
            None
        );
        assert_eq!(
            resource_send_path_specificity("other/*", "messages/42"),
            None
        );
        assert_eq!(resource_send_path_specificity("*", "messages/42"), Some(0));
    }
}

fn invalid_context_import(specifier: &str, missing: &'static str) -> mech_core::MechError {
    mech_core::MechError::new(
        RuntimeInvalidOperationError {
            operation: "compile_root",
            reason: format!("context import `{specifier}` is missing {missing} metadata"),
        },
        None,
    )
}

#[cfg(feature = "compute")]
struct CompilerExternalContractResolver<'a> {
    providers: ResidentExternalContractResolver<'a>,
    compute: bool,
}

#[cfg(feature = "compute")]
impl mech_engine::ExternalRequirementContractResolver for CompilerExternalContractResolver<'_> {
    fn resolve_external_contract(
        &self,
        requirement: &ApplicationRequirement,
    ) -> MResult<Option<&'static OperationContractDeclaration>> {
        let ApplicationRequirement::Resource(request) = requirement else {
            return mech_engine::ExternalRequirementContractResolver::resolve_external_contract(
                &self.providers,
                requirement,
            );
        };
        if self.compute && is_compute_kernel_base(&request.base_uri) {
            return Ok(match request.intent {
                ResourceIntent::Read => Some(crate::resource_observation_contract()),
                ResourceIntent::Send => Some(crate::compute_effect_contract()),
                ResourceIntent::Assign | ResourceIntent::Consume => None,
            });
        }
        mech_engine::ExternalRequirementContractResolver::resolve_external_contract(
            &self.providers,
            requirement,
        )
    }
}

fn canonical_closed_input_schema(body: mech_core::SchemaBody) -> mech_core::SchemaDraft {
    mech_core::SchemaDraft {
        body,
        dimension_parameters: Box::new([]),
    }
}

fn canonical_planned_read_schema(value: &Value) -> MResult<mech_core::SchemaDraft> {
    let schemas = value
        .schemas()
        .ok_or_else(|| canonical_compilation_error("planned resource read has no schema owner"))?;
    value.validate_against(&schemas).map_err(|error| {
        canonical_compilation_error(format!("planned resource snapshot is invalid: {error:?}"))
    })?;
    let schema = schemas.get(value.schema()).ok_or_else(|| {
        canonical_compilation_error("planned resource read schema is unavailable")
    })?;
    schema.instantiate_shape(value.shape().parameter_values().to_vec().into_boxed_slice())?;
    // The finalized schema already owns canonical parameter ordinals. Rebuild
    // those declarations without specializing its provider-declared lifetimes
    // or bounds to the representative planning value's current geometry.
    let draft = mech_core::SchemaDraft {
        body: schema.body().clone(),
        dimension_parameters: schema
            .dimension_parameters()
            .iter()
            .enumerate()
            .map(|(ordinal, parameter)| {
                let ordinal = u32::try_from(ordinal).map_err(|_| {
                    canonical_compilation_error("planned resource read has too many dimensions")
                })?;
                Ok(mech_core::DimensionParameterDeclaration {
                    id: mech_core::DimensionParameterId::new(ordinal),
                    origin: mech_core::DimensionParameterOrigin::Explicit,
                    lifetime: parameter.lifetime(),
                    lower_bound: parameter.lower_bound().clone(),
                    upper_bound: parameter.upper_bound().cloned(),
                })
            })
            .collect::<MResult<Vec<_>>>()?
            .into_boxed_slice(),
    };
    let rebuilt = draft.clone().finalize()?;
    if rebuilt != *schema || rebuilt.key() != value.schema_key() {
        return Err(canonical_compilation_error(
            "planned resource read lost its schema identity",
        ));
    }
    Ok(draft)
}

fn is_compute_kernel_base(base_uri: &str) -> bool {
    base_uri
        .strip_prefix("compute://")
        .is_some_and(|instance| !instance.is_empty() && instance.ends_with("/kernel"))
}

#[cfg(feature = "compute")]
fn plan_compute_read(
    interface: &ComputeRegionInterface,
    key: &RuntimeResourceKey,
) -> MResult<Value> {
    if let Some(name) = key.path.strip_prefix("sample/") {
        let port = interface
            .outputs
            .iter()
            .find(|port| port.name.as_ref() == name)
            .ok_or_else(|| {
                compute_planning_error(format!("unknown sampled compute output `{name}`"))
            })?;
        let elements = port.elements().map_err(|error| {
            compute_planning_error(format!(
                "sampled compute output `{name}` has an invalid shape: {error}"
            ))
        })?;
        return match port.dimensions.as_ref() {
            [] => RuntimeHostInputValue::F64(0.0).into_value(),
            [columns] => RuntimeHostInputValue::F64Matrix {
                rows: 1,
                columns: *columns as usize,
                values: vec![0.0; elements],
            }
            .into_value(),
            [rows, columns] => RuntimeHostInputValue::F64Matrix {
                rows: *rows as usize,
                columns: *columns as usize,
                values: vec![0.0; elements],
            }
            .into_value(),
            dimensions => Err(compute_planning_error(format!(
                "sampled compute output `{name}` has unsupported rank {}",
                dimensions.len(),
            ))),
        };
    }
    match key.path.as_str() {
        "backend" | "last-fault" => RuntimeHostInputValue::String(String::new()).into_value(),
        "turns" | "dispatch-ms" | "fault-count" => RuntimeHostInputValue::F64(0.0).into_value(),
        path => Err(compute_planning_error(format!(
            "unknown compute telemetry path `{path}`"
        ))),
    }
}

#[cfg(feature = "compute")]
fn plan_compute_write(
    interface: &ComputeRegionInterface,
    key: &RuntimeResourceKey,
    intent: RuntimeResourceWriteIntent,
    value: &Value,
) -> MResult<Option<(String, ComputeValue)>> {
    if intent != RuntimeResourceWriteIntent::Send {
        return Err(compute_planning_error(
            "compute inputs and turns are effects; use <-",
        ));
    }
    if key.path == "turn" {
        return Ok(None);
    }
    let name = key.path.strip_prefix("input/").ok_or_else(|| {
        compute_planning_error(format!("unknown compute input path `{}`", key.path))
    })?;
    let port = interface.input_named(name).ok_or_else(|| {
        compute_planning_error(format!("unknown compute input path `{}`", key.path))
    })?;
    let value = RuntimeHostInputValue::from_numeric_value(value).and_then(|value| match value {
        RuntimeHostInputValue::F32(value) => Ok(ComputeValue::ScalarF32(value)),
        RuntimeHostInputValue::F64(value) => Ok(ComputeValue::ScalarF32(narrow_compute_input_f64(
            port.name.as_ref(),
            value,
        )?)),
        RuntimeHostInputValue::F32Matrix {
            rows,
            columns,
            values,
        } => Ok(ComputeValue::TensorF32 {
            dimensions: vec![rows as u64, columns as u64].into_boxed_slice(),
            layout: TensorLayout::RowMajor,
            values: Arc::from(values),
        }),
        RuntimeHostInputValue::F64Matrix {
            rows,
            columns,
            values,
        } => Ok(ComputeValue::TensorF32 {
            dimensions: vec![rows as u64, columns as u64].into_boxed_slice(),
            layout: TensorLayout::RowMajor,
            values: values
                .into_iter()
                .map(|value| narrow_compute_input_f64(port.name.as_ref(), value))
                .collect::<MResult<Vec<_>>>()?
                .into(),
        }),
        value => Err(compute_planning_error(format!(
            "compute input `{}` requires fixed-shape f32 data, found `{value:?}`",
            port.name
        ))),
    })?;
    let (value, _) = port
        .normalize_broadcast_value(value, None)
        .map_err(|error| {
            compute_planning_error(format!("compute input `{}` is invalid: {error}", port.name))
        })?;
    Ok(Some((name.to_owned(), value)))
}

#[cfg(feature = "compute")]
fn compute_planning_error(message: impl Into<String>) -> MechError {
    route_failure(
        ResidentRouteFailureClass::InvalidArtifact,
        format!("compute boundary planning failed: {}", message.into()),
    )
}

fn classify_source_planning(error: mech_core::MechError) -> mech_core::MechError {
    if error.kind_as::<ResidentRouteFailure>().is_some() {
        return error;
    }
    let class = if error.kind_as::<RuntimeResourceProviderNotFound>().is_some() {
        ResidentRouteFailureClass::ProviderUnavailable
    } else {
        ResidentRouteFailureClass::InvalidArtifact
    };
    route_failure(class, format!("resident source planning failed: {error:?}"))
}
