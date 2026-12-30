//! Document statements lower through the same maintained operations and state
//! slots as expression compilation. Each mutable binding retains one writer.

use mech_syntax::document::{
    ActivationScopeSyntax, CanonicalOpAssign, CodeBlockSyntax, CodeFencePresentation,
    CodeFenceScope, EvalInlineMechCodeSyntax, ExportDeclarationSyntax, InvariantDefineSyntax,
    OpAssignSyntax, SliceRefSyntax, TupleDestructureSyntax, VariableAssignSyntax,
    VariableDefineSyntax,
};

use super::*;

#[path = "document_assignment.rs"]
mod document_assignment;

#[path = "document_fsms.rs"]
pub(super) mod document_fsms;
#[path = "document_functions.rs"]
pub(super) mod document_functions;
#[path = "linked_source_functions.rs"]
pub(super) mod linked_source_functions;
use linked_source_functions::{LinkedSourceFunction, LinkedSourceScope};

#[path = "document_imports.rs"]
pub(super) mod document_imports;
#[path = "document_types.rs"]
mod document_types;
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(crate) use document_types::PendingEnums;

/// Both declaration collection and graph lowering consume the same stable
/// trigger. A tick is implicit only after local bindings are known.
pub(super) struct DocumentActivation {
    scope: ActivationScopeSyntax,
    trigger: ExpressionSyntax,
    name: String,
}

impl DocumentActivation {
    fn syntax(&self) -> &SyntaxNode {
        self.scope.syntax()
    }

    fn activation_item_value(mut item: SyntaxNode) -> Result<SyntaxNode, SourceSemanticError> {
        while item.kind() == SyntaxKind::Statement {
            item = required_child(
                item.children().next(),
                &item,
                "an activation statement body",
            )?;
        }
        Ok(item)
    }

    fn collect(activation: ActivationScopeSyntax) -> Result<Self, SourceSemanticError> {
        let trigger_syntax = required_child(
            activation.trigger(),
            activation.syntax(),
            "a stable trigger",
        )?;
        let trigger_variable =
            standalone_pattern_variable(&trigger_syntax).ok_or_else(|| SourceSemanticError {
                code: "source-semantics/invalid-activation-trigger",
                message: "an activation trigger must be a stable variable reference".to_owned(),
                anchor: SourceSemanticAnchor::for_node(trigger_syntax.syntax()),
            })?;
        let trigger_stem = required_child(
            trigger_variable.stem(),
            trigger_variable.syntax(),
            "a stable trigger name",
        )?;
        let VariableStemSyntax::Identifier(trigger_identifier) = trigger_stem else {
            return Err(SourceSemanticError {
                code: "source-semantics/invalid-activation-trigger",
                message: "an activation trigger must be a local variable reference".to_owned(),
                anchor: SourceSemanticAnchor::for_node(trigger_variable.syntax()),
            });
        };
        let trigger_name = node_text(trigger_identifier.syntax())?;
        for body in activation
            .body()
            .into_iter()
            .chain(activation.arms().into_iter().filter_map(|arm| arm.body()))
        {
            for item in body.items().into_iter().filter_map(|item| item.value()) {
                let item = Self::activation_item_value(item)?;
                if matches!(
                    item.kind(),
                    SyntaxKind::ActivationScope
                        | SyntaxKind::ContextDeclaration
                        | SyntaxKind::FunctionDefine
                ) {
                    return Err(SourceSemanticError {
                        code: "source-semantics/activation-definition-unsupported",
                        message: "activation scopes cannot declare handlers, contexts or functions"
                            .to_owned(),
                        anchor: SourceSemanticAnchor::for_node(&item),
                    });
                }
            }
        }
        Ok(Self {
            scope: activation,
            trigger: trigger_syntax,
            name: trigger_name,
        })
    }
}

pub(super) enum DocumentUnit {
    // Source imports, context binding and authority belong to the canonical
    // resolver. Retain their participation without emitting engine operations.
    ResolverDeclaration(SyntaxNode),
    Import(mech_syntax::document::ModuleImportSyntax),
    Kind(mech_syntax::document::KindDefineSyntax),
    Enum(mech_syntax::document::EnumDefineSyntax),
    FsmSpecification(mech_syntax::document::FsmSpecificationSyntax),
    FsmImplementation(mech_syntax::document::FsmImplementationSyntax),
    Activation(DocumentActivation),
    Function(SyntaxNode),
    Statement(SyntaxNode),
    ResourceSend(mech_syntax::document::ContextSendSyntax),
    Invariant(InvariantDefineSyntax),
    Inline(EvalInlineMechCodeSyntax),
    Comment(EvalInlineMechCodeSyntax),
    Fence(CodeBlockSyntax, CodeFencePresentation, Vec<DocumentUnit>),
}

pub(super) fn has_context_inputs(units: &[DocumentUnit]) -> bool {
    units.iter().any(|unit| match unit {
        DocumentUnit::Function(node) => node.children().any(|arg| {
            arg.kind() == SyntaxKind::FunctionArg && document_functions::context_parameter(&arg)
        }),
        DocumentUnit::Fence(_, _, inner) => has_context_inputs(inner),
        _ => false,
    })
}

struct CompiledDocumentValue {
    value: PendingValue,
    syntax: SyntaxNode,
    program_visible: bool,
}

struct DeferredInline<T = PendingValue> {
    inline: EvalInlineMechCodeSyntax,
    captured: BTreeMap<String, T>,
    waiting: BTreeSet<String>,
    comment: bool,
}

/// Preserve the collector's distinction between declarations and executable
/// syntax until the module's imports and aliases have been resolved.
pub(crate) enum RetainedMember {
    Declaration(SyntaxNode),
    Executable(SyntaxNode),
}

impl RetainedMember {
    fn into_node(self) -> SyntaxNode {
        match self {
            Self::Declaration(node) | Self::Executable(node) => node,
        }
    }
}

/// Walk executable root units in written order, including participating
/// fences. A named or disabled fence owns a different scope.
fn root_nodes(
    units: &[DocumentUnit],
    mut fence: impl FnMut(SyntaxNode, bool),
    mut include: impl FnMut(&DocumentUnit) -> bool,
) -> impl Iterator<Item = RetainedMember> {
    let mut pending: Vec<_> = units.iter().rev().collect();
    std::iter::from_fn(move || {
        loop {
            let node = match pending.pop()? {
                DocumentUnit::Fence(block, presentation, children) => {
                    fence(block.syntax().clone(), presentation.show_output);
                    pending.extend(children.iter().rev());
                    continue;
                }
                unit if !include(unit) => continue,
                DocumentUnit::Import(n) => n.syntax().clone(),
                DocumentUnit::Kind(n) => n.syntax().clone(),
                DocumentUnit::Function(n) | DocumentUnit::ResolverDeclaration(n) => n.clone(),
                DocumentUnit::Statement(n) => return Some(RetainedMember::Executable(n.clone())),
                DocumentUnit::ResourceSend(n) => {
                    return Some(RetainedMember::Executable(n.syntax().clone()));
                }
                DocumentUnit::Invariant(n) => {
                    return Some(RetainedMember::Executable(n.syntax().clone()));
                }
                DocumentUnit::Activation(n) => n.syntax().clone(),
                DocumentUnit::FsmSpecification(n) => n.syntax().clone(),
                DocumentUnit::FsmImplementation(n) => n.syntax().clone(),
                DocumentUnit::Enum(n) => n.syntax().clone(),
                DocumentUnit::Inline(n) | DocumentUnit::Comment(n) => n.syntax().clone(),
            };
            return Some(RetainedMember::Declaration(node));
        }
    })
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub(super) fn scalar_read_schemas(
    mut resolve: impl FnMut(&str, &str) -> Result<Option<(String, BuiltinScalarKind)>, String>,
) -> impl FnMut(&str, &str) -> Result<Option<(String, SchemaDraft)>, String> {
    move |provider, path| {
        Ok(resolve(provider, path)?.map(|(name, scalar)| {
            (
                name,
                SchemaDraft {
                    body: scalar.schema_body(),
                    dimension_parameters: Box::new([]),
                },
            )
        }))
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
use crate::draft16::{Module, Optimizations, Program, ProviderAction};
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
use mech_core::ExecutionResourceRequest;

/// How the host admits a projected document's provider requests.
/// Neither variant grants access to an executing instance.
#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
pub enum ProjectionResources<'a> {
    /// Keep each request in the live graph for the runtime to admit.
    Runtime,
    /// Check against the supplied contracts before producing the graph.
    /// A missing write map grants no writes, even for an inactive arm.
    Granted {
        reads: Option<&'a BTreeMap<String, ExecutionResourceRequest>>,
        writes: Option<&'a BTreeMap<String, ExecutionResourceRequest>>,
    },
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
impl CanonicalSourceFrontend {
    /// Compile against the host's explicit grants. Standalone projections
    /// without a read map keep live observations as resource requirements.
    /// They may retain unresolved resolver metadata and expose untyped
    /// passthrough inputs. A runtime root requires resolved bindings.
    pub fn compile_document_projection_with_grants(
        &self,
        entry: &str,
        document: &DocumentSyntax,
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
        schemas: &BTreeMap<String, SchemaDraft>,
        external: &BTreeSet<String>,
        published: &BTreeSet<String>,
        options: Optimizations,
        reads: Option<&BTreeMap<String, ExecutionResourceRequest>>,
        writes: Option<&BTreeMap<String, ExecutionResourceRequest>>,
        value_modules: Option<&BTreeSet<String>>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, SchemaDraft)>, String>,
    ) -> Result<(CanonicalSourceProgram, Option<CanonicalSourceProgram>), SourceSemanticError> {
        self.compile_document_projection(
            entry,
            document,
            catalog,
            schemas,
            external,
            published,
            options,
            ProjectionResources::Granted { reads, writes },
            value_modules,
            resolve,
        )
    }

    /// External values enter checking through their schemas. Keep admitted
    /// observations as input edges until splitting defaults or static outputs.
    pub fn compile_document_projection(
        &self,
        entry: &str,
        document: &DocumentSyntax,
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
        schemas: &BTreeMap<String, SchemaDraft>,
        external: &BTreeSet<String>,
        published: &BTreeSet<String>,
        options: Optimizations,
        resources: ProjectionResources<'_>,
        value_modules: Option<&BTreeSet<String>>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, SchemaDraft)>, String>,
    ) -> Result<(CanonicalSourceProgram, Option<CanonicalSourceProgram>), SourceSemanticError> {
        let reads = match resources {
            ProjectionResources::Runtime => None,
            ProjectionResources::Granted { reads, .. } => reads,
        };
        let setup = |message| internal(SourceSemanticAnchor::for_node(document.syntax()), message);
        let mut scope = CatalogScope::new(catalog.clone()).map_err(setup)?;
        if let Some(roots) = value_modules {
            scope.resolved_source_modules.clone_from(roots);
        }
        let mut module = Module::empty(entry, document.syntax(), scope).map_err(setup)?;
        module.external_definitions.clone_from(external);
        module.open_document =
            matches!(resources, ProjectionResources::Granted { reads: None, .. });
        module.planning_reads = reads.cloned();
        let mut exports = Vec::new();
        let module = self.collect_checked_module(
            document,
            Default::default(),
            module,
            Some(schemas),
            value_modules,
            (reads.is_some() && value_modules.is_some()).then_some(&mut exports),
            resolve,
        )?;
        if let ProjectionResources::Granted { writes, .. } = resources {
            for action in module.requirements() {
                if action.protocol == ProviderAction::Sample {
                    continue;
                }
                let context = module
                    .context_for_provider(&action.provider)
                    .ok_or_else(|| setup("missing provider context".into()))?;
                let request = action
                    .request(context, &self.provider_bases)
                    .map_err(setup)?;
                if action.protocol == ProviderAction::Take {
                    return Err(setup(
                        "explicit host projections cannot detach an effect".into(),
                    ));
                }
                if !writes.is_some_and(|grants| grants.values().any(|grant| *grant == request)) {
                    // Keep the target's spelling and source range for direct
                    // writes. A callback can require a write before it is called.
                    for stmt in &module.globals {
                        if let Some(checked) = stmt.checked.get()
                            && let Some(write) = &checked.write
                            && let Some(provider) = module.context_provider(&write.context)
                            && action.matches_port(
                                provider,
                                &write.path,
                                &write.operation,
                                write.intent,
                                &checked.kind,
                            )
                        {
                            let target = format!("{}/{}", write.context, write.path);
                            return Err(SourceSemanticError::unbound_resource_send(
                                &target,
                                stmt.checked.source.as_ref().unwrap_or(document.syntax()),
                            ));
                        }
                    }
                    return Err(SourceSemanticError::unbound_resource_send(
                        &format!("{context}/{}", request.path),
                        document.syntax(),
                    ));
                }
            }
        }
        let mut program = Program::default();
        program.link(module)?;
        let mut projection = (!external.is_empty()).then(output_projection::InputDefaults::default);
        let graph = self.emit_checked_graph(
            &[(0, entry, document.clone())],
            1,
            &program,
            catalog,
            options,
            typed_calls::Publication::Document(published, &exports),
            projection.as_mut(),
        )?;
        // Host samples store the representation alone. A synthetic output
        // can carry a unit even when the caller selected no named quantity.
        for name in published {
            if let Some(output) = graph.named_output(name)
                && graph.output_keys.contains_key(&(output as u32))
            {
                return Err(setup(format!(
                    "host port {name} would lose its checked kind"
                )));
            }
        }
        if let Some(projection) = projection {
            let (live, init) = projection.split(graph)?;
            Ok((live, Some(init)))
        } else {
            Ok((graph, None))
        }
    }

    /// Check retained syntax against body-free dependencies. The canonical
    /// collector owns document structure, participation and source ranges.
    pub fn check_module(
        &self,
        document: &DocumentSyntax,
        name: &str,
        imports: &[crate::draft16::Interface],
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
    ) -> Result<crate::draft16::Module, SourceSemanticError> {
        let module =
            self.check_module_with_read_schemas(document, name, imports, catalog, |_, _| Ok(None))?;
        // A standalone interface has no host to preflight a deferred schema.
        // Every view, including one with no current writer, must be complete.
        for (provider, view) in module.views() {
            if let Some(access) = view.iter().find(|a| a.payload.is_none()) {
                return Err(internal(
                    SourceSemanticAnchor::for_node(document.syntax()),
                    format!("provider {provider} has no schema for {}", access.path),
                ));
            }
        }
        Ok(module)
    }

    /// The host resolves omitted observation payloads and must preflight
    /// the checked write payloads before accepting the resulting graph.
    pub fn check_module_with_read_schemas(
        &self,
        document: &DocumentSyntax,
        name: &str,
        imports: &[crate::draft16::Interface],
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, BuiltinScalarKind)>, String>,
    ) -> Result<crate::draft16::Module, SourceSemanticError> {
        self.check_resolved_module(
            document,
            name,
            crate::draft16::ModuleImports {
                named: imports,
                ..Default::default()
            },
            catalog,
            crate::draft16::ModuleScope::Independent,
            resolve,
        )
    }

    /// Check another retained root using the previous requested root's
    /// value bindings. Hidden dependencies start in a fresh lexical scope.
    pub fn check_ordered_module_with_read_schemas(
        &self,
        document: &DocumentSyntax,
        name: &str,
        imports: &[crate::draft16::Interface],
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
        previous: Option<&crate::draft16::Module>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, BuiltinScalarKind)>, String>,
    ) -> Result<crate::draft16::Module, SourceSemanticError> {
        self.check_resolved_module(
            document,
            name,
            crate::draft16::ModuleImports {
                named: imports,
                ..Default::default()
            },
            catalog,
            crate::draft16::ModuleScope::Ordered(previous),
            resolve,
        )
    }

    /// Both file and namespace imports refer to the original retained
    /// declaration. Only ordered roots inherit an earlier value scope.
    pub fn check_resolved_module(
        &self,
        document: &DocumentSyntax,
        name: &str,
        imports: crate::draft16::ModuleImports<'_>,
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
        scope: crate::draft16::ModuleScope<'_>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, BuiltinScalarKind)>, String>,
    ) -> Result<crate::draft16::Module, SourceSemanticError> {
        self.check_resolved_module_with_selectors(
            document,
            name,
            crate::draft16::LinkedModuleImports {
                imports,
                ..Default::default()
            },
            catalog,
            scope,
            scalar_read_schemas(resolve),
        )
    }

    /// Retain each resolved source selection without changing the standalone
    /// embedding API's interpretation of an explicitly grouped import.
    pub fn check_resolved_module_with_selectors(
        &self,
        document: &DocumentSyntax,
        name: &str,
        imports: crate::draft16::LinkedModuleImports<'_>,
        catalog: Option<Arc<mech_core::FunctionCatalog>>,
        scope: crate::draft16::ModuleScope<'_>,
        resolve: impl FnMut(&str, &str) -> Result<Option<(String, SchemaDraft)>, String>,
    ) -> Result<crate::draft16::Module, SourceSemanticError> {
        let setup = |message| internal(SourceSemanticAnchor::for_node(document.syntax()), message);
        let scope_catalog = CatalogScope::new(catalog).map_err(setup)?;
        let mut module =
            crate::draft16::Module::empty(name, document.syntax(), scope_catalog).map_err(setup)?;
        if let crate::draft16::ModuleScope::Ordered(previous) = scope {
            module.ordered_root(previous).map_err(setup)?;
        }
        self.collect_checked_module(document, imports, module, None, None, None, resolve)
    }

    pub(super) fn collect_checked_module(
        &self,
        document: &DocumentSyntax,
        imports: crate::draft16::LinkedModuleImports<'_>,
        mut module: crate::draft16::Module,
        schemas: Option<&BTreeMap<String, SchemaDraft>>,
        resolved: Option<&BTreeSet<String>>,
        snapshot: Option<&mut Vec<ExportDeclarationSyntax>>,
        mut resolve: impl FnMut(&str, &str) -> Result<Option<(String, SchemaDraft)>, String>,
    ) -> Result<crate::draft16::Module, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        let (mut units, mut exports) = (Vec::new(), Vec::new());
        collect_document_units(document.syntax(), &mut units, &mut exports)?;
        module.declaration_preparation = exports.is_empty() && has_declarations(&units);
        // Value imports have already been selected and authorized by the
        // source resolver. The module checker still owns catalog calls and
        // contexts. Carry value exports to the graph's publication boundary.
        // Explicit host ports cannot detach handlers. A dependency instead
        // retains the complete checked graph for its initial turn, where
        // input-free handlers stay dormant.
        let snapshot_only = snapshot.is_some();
        let explicit_host = module.planning_reads.is_some() && !snapshot_only;
        // A live document root has the same input scope as a requested
        // ordered root. An independent module has no host, and both
        // detached projections and dependencies have closed input sets.
        module.infer_peer_inputs =
            module.ordered.is_some() || (schemas.is_some() && !snapshot_only && !explicit_host);
        if let Some(output) = snapshot {
            *output = std::mem::take(&mut exports);
        }
        let mut declarations = if let Some(root) = &mut module.ordered {
            std::mem::take(&mut root.values)
        } else {
            Declarations::default()
        };
        // Enum definitions already have a canonical resolver and a durable
        // identity. Install that declaration in the same namespace as aliases
        // and imports before checking any body.
        let mut enums = Vec::new();
        let mut machines = Vec::new();
        let mut inlines = BTreeMap::new();
        let record = |site, visible| module.fences.push((site, visible));
        let mut members = root_nodes(&units, record, |unit| match unit {
            DocumentUnit::Inline(n) | DocumentUnit::Comment(n) => {
                inlines.insert(
                    n.syntax().range().start,
                    (n.clone(), matches!(unit, DocumentUnit::Comment(_))),
                );
                true
            }
            // File imports belong to the resolver. Only module collection
            // consumes FileImport interfaces. A document projection receives
            // selected values from the host, never implicit file authority.
            DocumentUnit::ResolverDeclaration(node)
                if node.kind() == SyntaxKind::ImportDeclaration =>
            {
                schemas.is_none() && resolved.is_none()
            }
            DocumentUnit::Import(import) => !resolved.is_some_and(|modules| {
                import
                    .body()
                    .and_then(|body| {
                        document_imports::catalog_module(&body, import.syntax())
                            .ok()
                            .flatten()
                    })
                    .is_some_and(|module| modules.contains(&module))
            }),
            DocumentUnit::FsmSpecification(n) => {
                machines.push(DocumentUnit::FsmSpecification(n.clone()));
                false
            }
            DocumentUnit::FsmImplementation(n) => {
                machines.push(DocumentUnit::FsmImplementation(n.clone()));
                false
            }
            DocumentUnit::Enum(definition) => {
                enums.push(DocumentUnit::Enum(definition.clone()));
                false
            }
            _ => true,
        })
        .collect::<Vec<_>>();
        if explicit_host
            && members.iter().any(|member| {
                matches!(member, RetainedMember::Declaration(node)
                if node.kind() == SyntaxKind::ActivationScope)
            })
        {
            return Err(internal(
                SourceSemanticAnchor::for_node(document.syntax()),
                "explicit host projections cannot detach a handler".into(),
            ));
        }
        if !inlines.is_empty() {
            members = schedule_inline_members(&mut module, members, inlines)?;
        }
        let pending =
            PendingEnums::collect(&enums, self.nominal_origin.as_ref(), &mut declarations)?;
        module.imported_enum_qualifiers = self.imported_enum_qualifiers.clone();
        module.ieee_intermediates = self.ieee_intermediates;
        module
            .collect(
                members.into_iter().chain(
                    exports
                        .into_iter()
                        .map(|e| RetainedMember::Declaration(e.syntax().clone())),
                ),
                imports,
                &self.imported_contexts,
                declarations,
                pending,
                &mut resolve,
                |module| {
                    let mut resolved = BTreeMap::new();
                    module.types.resolve_document_fsms(
                        &machines,
                        self.nominal_origin
                            .as_ref()
                            .map_or(&[], CanonicalNominalPath::segments),
                        &mut module.declarations,
                        &mut resolved,
                        Some(&module.kinds),
                    )?;
                    for (name, machine) in resolved {
                        let signature = machine.signature()?;
                        module.machines.insert(name, (machine, signature));
                    }
                    // The scope walk needs the checked aliases and FSM bindings,
                    // but must run before any operand is resolved.
                    if let Some(supplied) = schemas {
                        declare_checked_inputs(
                            module,
                            &units,
                            supplied,
                            snapshot_only,
                            explicit_host,
                        )?;
                    }
                    Ok(())
                },
            )
            .map_err(|error| error.into_source(document.syntax()))
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
fn declare_checked_inputs(
    module: &mut crate::draft16::Module,
    units: &[DocumentUnit],
    supplied: &BTreeMap<String, SchemaDraft>,
    snapshot_only: bool,
    explicit_host: bool,
) -> crate::draft16::CheckResult<()> {
    let mut declarations = BTreeMap::new();
    if !snapshot_only {
        let mut inputs = SemanticBuilder::new(SourceSemanticAnchor::for_node(&module.source));
        inputs.types.clone_from(&module.types);
        inputs.install_machines(module);
        inputs.input_declarations.clone_from(supplied);
        inputs.input_annotation_sites = Some(Default::default());
        // Snapshot imports are existing lexical values. A supplied host
        // sample, in contrast, can specialize an annotated input port.
        let mut bindings = if explicit_host {
            BTreeSet::new()
        } else {
            supplied.keys().cloned().collect()
        };
        declare_document_inputs(&mut inputs, units, &mut bindings)
            .and_then(|_| declare_document_inline_inputs(&mut inputs, units, &bindings))?;
        module.host_input_sites = inputs.input_annotation_sites.unwrap_or_default();
        declarations = inputs.input_declarations;
        declarations.retain(|name, _| !supplied.contains_key(name));
    }
    for (name, schema) in supplied.iter().chain(&declarations) {
        let ty = ResolvedType::from_schema_body(&schema.body, &schema.dimension_parameters)
            .map_err(|error| error.to_string())?;
        // A resolved snapshot carries the complete enum schema. A storage
        // signature has only its key and cannot reconstruct that contract.
        let kind = match &schema.body {
            SchemaBody::Enum { key, .. }
                if !explicit_host
                    && supplied.contains_key(name)
                    && module.imported_enum_qualifiers.contains_key(key) =>
            {
                crate::draft16::Kind::tag_kind(&schema.body).expect("enum schema")
            }
            _ => crate::draft16::storage_kind(ty.kind())?,
        };
        // Preserve open axes on declared ports. A supplied value must
        // still have an exact closed schema, with no erased semantic key.
        if typed_calls::aggregates::storage_key(&kind).is_some()
            || (supplied.contains_key(name) && !schema.dimension_parameters.is_empty())
            || SemanticBuilder::checked_payload_schema(&kind, &module.source)? != *schema
        {
            return Err(format!("host input {name} needs an exact schema").into());
        }
        if declarations.contains_key(name) {
            module.declared_inputs.insert(name.clone(), kind.clone());
        }
        if module.infer_peer_inputs
            && module.ordered.is_none()
            && supplied.contains_key(name)
            && name.starts_with('@')
            && name.contains('/')
        {
            module.detached_observations.insert(name.clone(), kind);
        } else {
            module.host_inputs.push((name.clone(), kind));
        }
    }
    Ok(())
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
fn schedule_inline_members(
    module: &mut crate::draft16::Module,
    members: Vec<RetainedMember>,
    mut inlines: BTreeMap<mech_syntax::document::TextSize, (EvalInlineMechCodeSyntax, bool)>,
) -> Result<Vec<RetainedMember>, SourceSemanticError> {
    let mut bound = module
        .checked()
        .bindings()
        .map(|(name, _)| name.to_owned())
        .collect::<BTreeSet<_>>();
    let mut names = bound.clone();
    for member in &members {
        if let RetainedMember::Executable(node) = member {
            Declarations::visit_values(node, |stem| {
                names.insert(node_text(stem)?);
                Ok(())
            })?;
        }
    }
    let mut pending = Vec::<DeferredInline<Option<usize>>>::new();
    let mut position = 0;
    let mut ordered = Vec::with_capacity(members.len());
    for member in members {
        let mut newly_bound = false;
        if let RetainedMember::Declaration(node) = &member
            && let Some((inline, comment)) = inlines.remove(&node.range().start)
        {
            let (available, waiting) = inline_dependencies(&inline, &names, |name| {
                name == "ans" || bound.contains(name)
            })?;
            pending.push(DeferredInline {
                inline,
                comment,
                waiting,
                captured: available
                    .into_iter()
                    .map(|name| {
                        let prior = (name == "ans").then_some(position);
                        (name, prior)
                    })
                    .collect(),
            });
        } else {
            if let RetainedMember::Executable(node) = &member {
                Declarations::visit_values(node, |stem| {
                    newly_bound |= bound.insert(node_text(stem)?);
                    Ok(())
                })?;
                if !pending.is_empty()
                    && let Some(name) = assignment_stem(node)?
                {
                    for waiting in &mut pending {
                        if let Some(point) = waiting.captured.get_mut(&name) {
                            point.get_or_insert(position);
                        }
                    }
                }
                position += 1;
            }
            ordered.push(member);
            if !newly_bound {
                continue;
            }
        }
        for ready in ready_inlines(&mut pending, |_, name| {
            Ok(bound.contains(name).then_some(None))
        })? {
            let expression = required_child(
                ready.inline.expression(),
                ready.inline.syntax(),
                "an evaluated inline expression",
            )?;
            let node = expression.syntax().clone();
            module.inlines.insert(
                node.range().start,
                crate::draft16::InlineSite {
                    owner: ready.inline.syntax().clone(),
                    comment: ready.comment,
                    captures: ready
                        .captured
                        .into_iter()
                        .filter_map(|(name, point)| Some((name, point?)))
                        .collect(),
                },
            );
            ordered.push(RetainedMember::Executable(node));
            position += 1;
        }
    }
    if let Some(deferred) = pending.first() {
        return Err(internal(
            SourceSemanticAnchor::for_node(deferred.inline.syntax()),
            "a deferred inline expression never received its local definition".into(),
        ));
    }
    Ok(ordered)
}

pub(super) fn root_statement_nodes(
    document: &DocumentSyntax,
) -> Result<Vec<SyntaxNode>, SourceSemanticError> {
    let mut units = Vec::new();
    collect_document_units(document.syntax(), &mut units, &mut Vec::new())?;
    Ok(root_nodes(
        &units,
        |_, _| {},
        |unit| matches!(unit, DocumentUnit::Statement(_)),
    )
    .map(RetainedMember::into_node)
    .collect())
}

fn assignment_stem(node: &SyntaxNode) -> Result<Option<String>, SourceSemanticError> {
    VariableAssignSyntax::cast(node.clone())
        .and_then(|assignment| assignment.target())
        .or_else(|| OpAssignSyntax::cast(node.clone()).and_then(|assignment| assignment.target()))
        .and_then(|target| target.stem())
        .map(|stem| node_text(stem.syntax()))
        .transpose()
}

pub(super) fn root_state_mutation_names(
    document: &DocumentSyntax,
) -> Result<BTreeSet<String>, SourceSemanticError> {
    let mut names = BTreeSet::new();
    for node in root_statement_nodes(document)? {
        if let Some(name) = assignment_stem(&node)? {
            names.insert(name);
            continue;
        }
        if let Some(definition) = VariableDefineSyntax::cast(node.clone()) {
            if definition.mutability_marker().is_some() {
                let variable = definition
                    .variable()
                    .ok_or_else(|| missing_kind_child(definition.syntax(), "a defined variable"))?;
                let stem = variable
                    .stem()
                    .ok_or_else(|| missing_kind_child(variable.syntax(), "a variable stem"))?;
                names.insert(node_text(stem.syntax())?);
            }
            continue;
        }
        if let Some(destructure) = TupleDestructureSyntax::cast(node) {
            for name in destructure.names() {
                names.insert(node_text(name.syntax())?);
            }
        }
    }
    Ok(names)
}

pub(super) fn compile_document(
    document: &DocumentSyntax,
    frontend: &CanonicalSourceFrontend,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    compile_document_with_options(
        document,
        frontend,
        None,
        BTreeMap::new(),
        false,
        BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
    )
}

pub(super) fn compile_document_with_catalog(
    document: &DocumentSyntax,
    frontend: &CanonicalSourceFrontend,
    catalog: Arc<mech_core::FunctionCatalog>,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    compile_document_with_options(
        document,
        frontend,
        Some(catalog),
        BTreeMap::new(),
        false,
        BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
    )
}

pub(super) fn compile_interactive_document_with_catalog(
    document: &DocumentSyntax,
    frontend: &CanonicalSourceFrontend,
    catalog: Arc<mech_core::FunctionCatalog>,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    compile_document_with_options(
        document,
        frontend,
        Some(catalog),
        BTreeMap::new(),
        true,
        BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
    )
}

pub(super) fn compile_document_with_catalog_and_input_schemas(
    document: &DocumentSyntax,
    frontend: &CanonicalSourceFrontend,
    catalog: Arc<mech_core::FunctionCatalog>,
    input_schemas: BTreeMap<String, SchemaDraft>,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    compile_document_with_options(
        document,
        frontend,
        Some(catalog),
        input_schemas,
        false,
        BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
    )
}

pub(super) fn compile_document_with_catalog_and_resources(
    document: &DocumentSyntax,
    checked_contexts: Option<&Arc<ContextRecords>>,
    frontend: &CanonicalSourceFrontend,
    catalog: Arc<mech_core::FunctionCatalog>,
    input_schemas: BTreeMap<String, SchemaDraft>,
    resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    interactive: bool,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    compile_document_with_capture_options(
        document,
        checked_contexts,
        frontend,
        Some(catalog),
        input_schemas,
        interactive,
        resource_writes,
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        None,
    )
}

/// Retained coordinator units awaiting schemas from the compiled compute interface.
/// The units and source anchors belong to the same snapshot as the compute program.
/// Completing this plan does not parse, repartition, or execute the source again.
pub struct CanonicalCoordinatorPlan {
    checked_contexts: Option<Arc<ContextRecords>>,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
    owner: DocumentScopeId,
    anchor: SourceSemanticAnchor,
    frontend: CanonicalSourceFrontend,
    units: Vec<DocumentUnit>,
    nominal_declarations: Vec<PendingNominalDeclaration>,
    exports: Vec<ExportDeclarationSyntax>,
    catalog: Arc<mech_core::FunctionCatalog>,
    input_schemas: BTreeMap<String, SchemaDraft>,
    resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    resolved_source_modules: BTreeSet<String>,
}

impl CanonicalCoordinatorPlan {
    /// Complete coordinator lowering after the caller plans interface-dependent reads.
    pub fn compile(
        self,
        additional_input_schemas: BTreeMap<String, SchemaBody>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_schema_drafts(closed_input_schema_drafts(additional_input_schemas))
    }

    /// Completes coordinator lowering without closing supplied dimensions.
    pub fn compile_schema_drafts(
        mut self,
        additional_input_schemas: BTreeMap<String, SchemaDraft>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.input_schemas.extend(additional_input_schemas);
        compile_collected_document(
            self.checked_contexts,
            self.owner,
            self.anchor,
            &self.frontend,
            self.units,
            self.exports,
            Some(self.catalog),
            self.input_schemas,
            true,
            self.resource_writes,
            &BTreeSet::new(),
            &BTreeSet::new(),
            &self.resolved_source_modules,
            self.retained_result_boundary,
            Some(self.nominal_declarations),
            None,
        )
    }
}

pub(super) fn prepare_mixed_document_with_catalog_and_resources(
    document: &DocumentSyntax,
    frontend: &CanonicalSourceFrontend,
    catalog: Arc<mech_core::FunctionCatalog>,
    input_schemas: BTreeMap<String, SchemaDraft>,
    resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    external_inputs: &BTreeSet<String>,
    retained_outputs: &BTreeSet<String>,
    resolved_source_modules: &BTreeSet<String>,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
    checked_contexts: Option<&Arc<ContextRecords>>,
) -> Result<CanonicalMixedSourcePreparation, SourceSemanticError> {
    let anchor = SourceSemanticAnchor::for_node(document.syntax());
    let sections = document
        .body()
        .map(|body| body.sections())
        .unwrap_or_default();
    let mut regions = document_compute_regions(document)?;
    if regions.len() != 1 {
        return Err(SourceSemanticError {
            code: "source-semantics/mixed-region-count",
            message: format!(
                "v0.4 mixed programs require exactly one executable compute region, found {}",
                regions.len(),
            ),
            anchor,
        });
    }
    let (region_index, region_name, placement) = regions.pop().expect("one region checked");

    let mut coordinator_units = Vec::new();
    let mut coordinator_exports = Vec::new();
    if let Some(title) = document.title() {
        collect_document_units(
            title.syntax(),
            &mut coordinator_units,
            &mut coordinator_exports,
        )?;
    }
    for (index, section) in sections.iter().enumerate() {
        if index != region_index {
            collect_document_units(
                section.syntax(),
                &mut coordinator_units,
                &mut coordinator_exports,
            )?;
        }
    }
    // Each mixed projection compiles its own source environment. Imports and
    // document-level type declarations must be present in every projection,
    // even when their source section is outside the compute region.
    fn collect_shared_units(units: &[DocumentUnit], shared: &mut Vec<DocumentUnit>) {
        for unit in units {
            match unit {
                DocumentUnit::Import(import) => shared.push(DocumentUnit::Import(import.clone())),
                DocumentUnit::Kind(kind) => shared.push(DocumentUnit::Kind(kind.clone())),
                DocumentUnit::Enum(enumeration) => {
                    shared.push(DocumentUnit::Enum(enumeration.clone()));
                }
                DocumentUnit::Fence(_, _, nested) => collect_shared_units(nested, shared),
                _ => {}
            }
        }
    }
    let mut compute_units = Vec::new();
    collect_shared_units(&coordinator_units, &mut compute_units);
    let region = &sections[region_index];
    let mut region_units = Vec::new();
    let mut compute_exports = Vec::new();
    collect_document_units(region.syntax(), &mut region_units, &mut compute_exports)?;
    collect_shared_units(&region_units, &mut coordinator_units);
    let coordinator = CanonicalCoordinatorPlan {
        checked_contexts: ContextRecords::for_document(
            document,
            checked_contexts,
            &coordinator_units,
        )?,
        retained_result_boundary,
        owner: document.scope_id(),
        anchor,
        frontend: frontend.clone(),
        units: coordinator_units,
        // Retain full-source declaration schemas without moving compute FSM implementations.
        nominal_declarations: nominal_declaration_evidence(
            document,
            frontend.nominal_origin.as_ref(),
        )?,
        exports: coordinator_exports,
        catalog: Arc::clone(&catalog),
        input_schemas: input_schemas.clone(),
        resource_writes,
        resolved_source_modules: resolved_source_modules.clone(),
    };

    compute_units.extend(region_units);
    let mut defaults = output_projection::InputDefaults::default();
    let compute = compile_collected_document(
        ContextRecords::for_document(document, checked_contexts, &compute_units)?,
        document.scope_id(),
        anchor,
        frontend,
        compute_units,
        compute_exports,
        Some(catalog),
        input_schemas,
        false,
        BTreeMap::new(),
        external_inputs,
        retained_outputs,
        resolved_source_modules,
        None,
        None,
        Some(&mut defaults),
    )?;
    let (compute, compute_initializers) = defaults.split(compute)?;
    let compute = compute.with_compute_region(region_name.clone(), placement)?;

    Ok(CanonicalMixedSourcePreparation {
        region_name,
        placement,
        coordinator,
        compute,
        compute_initializers,
    })
}

pub(super) fn compile_document_with_options(
    document: &DocumentSyntax,
    frontend: &CanonicalSourceFrontend,
    catalog: Option<Arc<mech_core::FunctionCatalog>>,
    input_schemas: BTreeMap<String, SchemaDraft>,
    interactive: bool,
    resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    external_definitions: &BTreeSet<String>,
    published_bindings: &BTreeSet<String>,
    resolved_source_modules: &BTreeSet<String>,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    compile_document_with_capture_options(
        document,
        None,
        frontend,
        catalog,
        input_schemas,
        interactive,
        resource_writes,
        external_definitions,
        published_bindings,
        resolved_source_modules,
        None,
    )
}

pub(super) fn compile_document_with_capture_options(
    document: &DocumentSyntax,
    checked_contexts: Option<&Arc<ContextRecords>>,
    frontend: &CanonicalSourceFrontend,
    catalog: Option<Arc<mech_core::FunctionCatalog>>,
    input_schemas: BTreeMap<String, SchemaDraft>,
    interactive: bool,
    resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    external_definitions: &BTreeSet<String>,
    published_bindings: &BTreeSet<String>,
    resolved_source_modules: &BTreeSet<String>,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    let anchor = SourceSemanticAnchor::for_node(document.syntax());
    let mut units = Vec::new();
    let mut exports = Vec::new();
    collect_document_units(document.syntax(), &mut units, &mut exports)?;
    compile_collected_document(
        ContextRecords::for_document(document, checked_contexts, &units)?,
        document.scope_id(),
        anchor,
        frontend,
        units,
        exports,
        catalog,
        input_schemas,
        interactive,
        resource_writes,
        external_definitions,
        published_bindings,
        resolved_source_modules,
        retained_result_boundary,
        None,
        None,
    )
}

pub(super) fn compile_named_document_scope(
    document: &DocumentSyntax,
    name: &str,
    frontend: &CanonicalSourceFrontend,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    compile_named_scope(document.syntax(), document.scope_id(), name, frontend)
}

fn compile_named_scope(
    root: &SyntaxNode,
    owner: DocumentScopeId,
    name: &str,
    frontend: &CanonicalSourceFrontend,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    let anchor = SourceSemanticAnchor::for_node(root);
    let mut units = Vec::new();
    let mut exports = Vec::new();
    let mut pending = vec![root.clone()];
    while let Some(node) = pending.pop() {
        if matches!(
            node.kind(),
            SyntaxKind::MikaSection | SyntaxKind::InlineMechCode
        ) {
            continue;
        }
        if let Some(fence) = CodeBlockSyntax::cast(node.clone()) {
            if !matches!(fence.info().map(|info| info.scope), Some(CodeFenceScope::Named(scope)) if scope == name)
            {
                continue;
            }
            let presentation = fence_presentation(&fence)?;
            let body = fence.mech_code().ok_or_else(|| {
                internal(
                    SourceSemanticAnchor::for_node(fence.syntax()),
                    "executable fence has no canonical Mech body".to_owned(),
                )
            })?;
            let mut body_units = Vec::new();
            collect_document_units(body.syntax(), &mut body_units, &mut exports)?;
            units.push(DocumentUnit::Fence(fence, presentation, body_units));
            continue;
        }
        let children: Vec<_> = node.children().collect();
        pending.extend(children.into_iter().rev());
    }
    reject_isolated_nominal_declarations(&units)?;
    compile_collected_document(
        None,
        owner,
        anchor,
        frontend,
        units,
        exports,
        None,
        BTreeMap::new(),
        false,
        BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        None,
        None,
        None,
    )
}

pub(super) fn compile_mika_section(
    section: &mech_syntax::document::MikaSectionSyntax,
    name: Option<&str>,
    frontend: &CanonicalSourceFrontend,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    let anchor = SourceSemanticAnchor::for_node(section.syntax());
    let body = section
        .body()
        .ok_or_else(|| internal(anchor, "Mika section has no retained body".to_owned()))?;
    if let Some(name) = name {
        return compile_named_scope(body.syntax(), section.scope_id(), name, frontend);
    }
    let mut units = Vec::new();
    let mut exports = Vec::new();
    collect_document_units(body.syntax(), &mut units, &mut exports)?;
    reject_isolated_nominal_declarations(&units)?;
    compile_collected_document(
        None,
        section.scope_id(),
        anchor,
        frontend,
        units,
        exports,
        None,
        BTreeMap::new(),
        false,
        BTreeMap::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        &BTreeSet::new(),
        None,
        None,
        None,
    )
}

fn reject_isolated_nominal_declarations(units: &[DocumentUnit]) -> Result<(), SourceSemanticError> {
    if let Some((_, syntax)) = document_types::enum_declarations(units)?.into_iter().next() {
        return Err(SourceSemanticError {
            code: "source-semantics/isolated-nominal-origin-required",
            message:
                "isolated document scopes need a durable scope namespace before declaring enums"
                    .to_owned(),
            anchor: SourceSemanticAnchor::for_node(&syntax),
        });
    }
    Ok(())
}

/// Publish lexical exports from the actual producer edges. Both the
/// name and the output ordinal survive the resolver's value handoff.
pub(super) fn publish_document_exports<'a>(
    builder: &mut SemanticBuilder,
    exports: impl IntoIterator<Item = &'a ExportDeclarationSyntax>,
    mut resolve: impl FnMut(
        &mut SemanticBuilder,
        &str,
        &SyntaxNode,
    ) -> Result<Option<PendingValue>, SourceSemanticError>,
) -> Result<Vec<SourceDocumentExport>, SourceSemanticError> {
    let mut document_exports = Vec::new();
    let mut exported_names = BTreeSet::new();
    for export in exports {
        let name_node = builder.required(export.name(), export.syntax(), "an exported name")?;
        let name = node_text(name_node.syntax())?;
        if !exported_names.insert(name.clone()) {
            return Err(SourceSemanticError {
                code: "source-semantics/duplicate-export",
                message: format!("document exports {name} more than once"),
                anchor: SourceSemanticAnchor::for_node(export.syntax()),
            });
        }
        let value =
            resolve(builder, &name, export.syntax())?
                .ok_or_else(|| SourceSemanticError::unknown_export(&name, export.syntax()))?;
        let output = u32::try_from(builder.outputs.len()).map_err(|_| SourceSemanticError {
            code: "source-semantics/output-identity-exhausted",
            message: "canonical output count exceeds SourceProgram identity space".to_owned(),
            anchor: SourceSemanticAnchor::for_node(export.syntax()),
        })?;
        builder.publish(&name, None, value, name_node.syntax());
        document_exports.push(SourceDocumentExport { output, name });
    }
    Ok(document_exports)
}

fn has_declarations(units: &[DocumentUnit]) -> bool {
    let mut pending = units.iter().collect::<Vec<_>>();
    while let Some(unit) = pending.pop() {
        match unit {
            DocumentUnit::ResolverDeclaration(_)
            | DocumentUnit::Import(_)
            | DocumentUnit::Kind(_)
            | DocumentUnit::Enum(_)
            | DocumentUnit::FsmSpecification(_)
            | DocumentUnit::FsmImplementation(_)
            | DocumentUnit::Function(_) => return true,
            DocumentUnit::Fence(_, _, nested) => pending.extend(nested),
            _ => {}
        }
    }
    false
}

pub(super) fn finish_declarations(
    builder: SemanticBuilder,
    owner: DocumentScopeId,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    let anchor = builder.anchor;
    // Registration and schema checks still run for an interactive prompt
    // containing only declarations. It must not synthesize a resident turn.
    let mut program = builder.finish()?;
    let graph = program.program();
    if graph.requirements.is_empty()
        && graph.inputs.is_empty()
        && graph.states.is_empty()
        && graph.nodes.is_empty()
        && graph.outputs.is_empty()
        && graph.constraints.is_empty()
    {
        program.document_owner = Some(owner);
        return Ok(program);
    }
    Err(SourceSemanticError::empty_document(anchor))
}

fn compile_collected_document(
    checked_contexts: Option<Arc<ContextRecords>>,
    owner: DocumentScopeId,
    anchor: SourceSemanticAnchor,
    frontend: &CanonicalSourceFrontend,
    units: Vec<DocumentUnit>,
    exports: Vec<ExportDeclarationSyntax>,
    catalog: Option<Arc<mech_core::FunctionCatalog>>,
    input_schemas: BTreeMap<String, SchemaDraft>,
    interactive: bool,
    resource_writes: BTreeMap<String, mech_core::ExecutionResourceRequest>,
    external_definitions: &BTreeSet<String>,
    published_bindings: &BTreeSet<String>,
    resolved_source_modules: &BTreeSet<String>,
    retained_result_boundary: Option<mech_syntax::document::TextSize>,
    nominal_declarations: Option<Vec<PendingNominalDeclaration>>,
    projection: Option<&mut output_projection::InputDefaults>,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    let mut builder = match catalog {
        Some(catalog) if !input_schemas.is_empty() => {
            SemanticBuilder::with_function_catalog_and_input_schemas(
                anchor,
                catalog,
                input_schemas,
            )?
        }
        Some(catalog) => SemanticBuilder::with_function_catalog(anchor, catalog)?,
        None => SemanticBuilder::new(anchor),
    };
    let nominal_origin = frontend.nominal_origin.as_ref();
    builder.retained_result_boundary = retained_result_boundary;
    builder.checked_contexts = checked_contexts;
    builder.resource_writes = resource_writes;
    builder.imported_enum_qualifiers = frontend.imported_enum_qualifiers.clone();
    builder.ieee_intermediates = frontend.ieee_intermediates;
    builder.external_definitions = external_definitions.clone();
    builder.input_defaults = projection.as_ref().map(|_| Default::default());
    builder.resolved_source_modules = resolved_source_modules.clone();
    builder.register_document_types(&units, nominal_origin)?;
    builder.register_document_fsms(
        &units,
        nominal_origin.map_or(&[], CanonicalNominalPath::segments),
    )?;
    if let Some(declarations) = nominal_declarations {
        builder.declaration_schemas = declarations;
    }
    builder.register_document_names(&units, resolved_source_modules)?;
    let mut bindings = BTreeSet::new();
    declare_document_inputs(&mut builder, &units, &mut bindings)?;
    declare_document_inline_inputs(&mut builder, &units, &bindings)?;
    let mut presentation = Vec::new();
    let declaration_preparation = interactive && has_declarations(&units);
    let last = compile_document_units(
        &mut builder,
        units,
        &bindings,
        &mut presentation,
        interactive,
    )?;
    let Some(last) = last else {
        if declaration_preparation
            && exports.is_empty()
            && published_bindings.is_empty()
            && retained_result_boundary.is_none()
            && builder.retained_result.is_none()
            && presentation.is_empty()
        {
            return finish_declarations(builder, owner);
        }
        return Err(SourceSemanticError::empty_document(anchor));
    };
    let result = builder.publish_program_result(
        last.value,
        &last.syntax,
        last.program_visible,
        interactive,
        retained_result_boundary.is_some(),
    )?;
    let mut output_bindings = vec![result];
    let document_exports =
        publish_document_exports(&mut builder, &exports, |builder, name, syntax| {
            builder
                .bindings
                .get(name)
                .copied()
                .map(|binding| builder.read_document_binding(binding, syntax))
                .transpose()
        })?;
    for output_name in published_bindings {
        let decoded = crate::decode_interactive_symbol_output_name(output_name);
        if decoded.is_none()
            && builder
                .outputs
                .iter()
                .any(|output| output.name == *output_name)
        {
            continue;
        }
        let name = decoded.as_ref().unwrap_or(output_name);
        let value = if let Some(binding) = builder.bindings.get(name).copied() {
            builder.read_document_binding(binding, &last.syntax)?
        } else if let Some(input) = builder.input_by_name.get(name) {
            PendingValue::Input(*input)
        } else if let Some(schema) = builder.input_schema_overrides.get(name).cloned() {
            let ordinal = u32::try_from(builder.inputs.len())
                .map_err(|_| internal(anchor, "input identity exhausted".to_owned()))?;
            builder.inputs.push(PendingInput {
                name: name.clone(),
                schema: schema.into(),
                anchor,
            });
            builder.input_by_name.insert(name.clone(), ordinal);
            PendingValue::Input(ordinal)
        } else if decoded.is_some()
            && name == "result"
            && builder.outputs.iter().any(|output| output.name == *name)
        {
            // Encoded publication requests prefer a lexical binding so a
            // binding named `result` cannot be confused with the document's
            // aggregate result. When no such binding exists, however, the
            // ordinary result is the compute region's canonical publication.
            continue;
        } else {
            return Err(SourceSemanticError {
                code: "source-semantics/unknown-published-binding",
                message: format!("document does not define requested output {name}"),
                anchor,
            });
        };
        if decoded.is_some() {
            builder.publish_interactive_binding(name, value, &last.syntax);
        } else {
            builder.publish(output_name, None, value, &last.syntax);
        }
    }
    for (kind, value, owner) in source_order(presentation) {
        output_bindings.push(builder.publish_document_slot(kind, value, &owner, false));
    }
    if interactive {
        let bindings = builder
            .bindings
            .iter()
            .map(|(name, binding)| (name.clone(), *binding))
            .collect::<Vec<_>>();
        for (name, binding) in bindings {
            // Interactive identity names the retained cell, not its transient
            // next-value calculation. Replacement migrates that same cell.
            let value = match binding {
                PendingBinding::MutableState(state) => PendingValue::State(state),
                PendingBinding::Value(_) | PendingBinding::MutableLocal(_) => {
                    builder.read_document_binding(binding, &last.syntax)?
                }
            };
            builder.publish_interactive_binding(&name, value, &last.syntax);
        }
    }
    builder.publish_input_defaults()?;
    builder.order_document_state_writers();
    let mut program = builder.finish_with_projection(projection)?;
    program.document_owner = Some(owner);
    program.document_outputs = output_bindings.into_boxed_slice();
    program.document_exports = document_exports.into_boxed_slice();
    Ok(program)
}

pub(super) fn document_compute_regions(
    document: &DocumentSyntax,
) -> Result<Vec<(usize, String, mech_core::ComputePlacement)>, SourceSemanticError> {
    let mut regions = Vec::new();
    for (index, section) in document
        .body()
        .map(|body| body.sections())
        .unwrap_or_default()
        .iter()
        .enumerate()
    {
        if let Some((name, placement)) = mixed_section_identity(section)? {
            regions.push((index, name, placement));
        }
    }
    Ok(regions)
}

fn mixed_section_identity(
    section: &mech_syntax::document::SectionSyntax,
) -> Result<Option<(String, mech_core::ComputePlacement)>, SourceSemanticError> {
    let Some(subtitle) = section.subtitle() else {
        return Ok(None);
    };
    let heading = subtitle.title_text().map_err(|_| {
        internal(
            SourceSemanticAnchor::for_node(subtitle.syntax()),
            "compute section subtitle is outside retained source".to_owned(),
        )
    })?;
    let mut name_parts = Vec::new();
    let mut selected = None;
    for part in heading.split_whitespace() {
        let Some(annotation) = part.strip_prefix('@') else {
            if selected.is_none() {
                name_parts.push(part);
                continue;
            }
            return Err(SourceSemanticError {
                code: "source-semantics/section-annotation-order",
                message: "section text cannot follow a placement annotation".to_owned(),
                anchor: SourceSemanticAnchor::for_node(subtitle.syntax()),
            });
        };
        if annotation.contains(['(', ')', ',']) {
            return Err(SourceSemanticError {
                code: "source-semantics/section-placement-arguments",
                message: format!(
                    "section placement annotation @{annotation} does not accept arguments"
                ),
                anchor: SourceSemanticAnchor::for_node(subtitle.syntax()),
            });
        }
        let placement = match annotation {
            "compute" => mech_core::ComputePlacement::Compute,
            "cpu" => mech_core::ComputePlacement::Cpu,
            "gpu" => mech_core::ComputePlacement::Gpu,
            other => {
                return Err(SourceSemanticError {
                    code: "source-semantics/unsupported-section-annotation",
                    message: format!("section annotation @{other} is not supported"),
                    anchor: SourceSemanticAnchor::for_node(subtitle.syntax()),
                });
            }
        };
        if selected.replace(placement).is_some() {
            return Err(SourceSemanticError {
                code: "source-semantics/duplicate-section-placement",
                message: "section has more than one placement annotation".to_owned(),
                anchor: SourceSemanticAnchor::for_node(subtitle.syntax()),
            });
        }
    }
    let Some(placement) = selected else {
        return Ok(None);
    };
    let name = name_parts.join(" ");
    if name.is_empty() {
        return Err(SourceSemanticError {
            code: "source-semantics/empty-compute-region-name",
            message: "the executable compute region must have a nonempty section name".to_owned(),
            anchor: SourceSemanticAnchor::for_node(subtitle.syntax()),
        });
    }
    Ok(Some((name, placement)))
}

pub(super) fn has_mixed_document_region(
    document: &DocumentSyntax,
) -> Result<bool, SourceSemanticError> {
    for section in document
        .body()
        .map(|body| body.sections())
        .unwrap_or_default()
    {
        if mixed_section_identity(&section)?.is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn collect_document_units(
    node: &SyntaxNode,
    output: &mut Vec<DocumentUnit>,
    exports: &mut Vec<ExportDeclarationSyntax>,
) -> Result<(), SourceSemanticError> {
    if matches!(
        node.kind(),
        SyntaxKind::InlineMechCode | SyntaxKind::MikaSection
    ) {
        return Ok(());
    }
    if node.kind() == SyntaxKind::FunctionDefine {
        CanonicalSourceFrontend::validate_context_inputs(node)?;
        output.push(DocumentUnit::Function(node.clone()));
        return Ok(());
    }
    if let Some(send) = mech_syntax::document::ContextSendSyntax::cast(node.clone()) {
        output.push(DocumentUnit::ResourceSend(send));
        return Ok(());
    }
    if let Some(invariant) = InvariantDefineSyntax::cast(node.clone()) {
        output.push(DocumentUnit::Invariant(invariant));
        return Ok(());
    }
    if node.kind() == SyntaxKind::Comment {
        let mut rich = Vec::new();
        for child in node.children() {
            collect_document_units(&child, &mut rich, exports)?;
        }
        output.extend(rich.into_iter().map(|unit| match unit {
            DocumentUnit::Inline(inline) => DocumentUnit::Comment(inline),
            other => other,
        }));
        return Ok(());
    }
    if let Some(expression) = EvalInlineMechCodeSyntax::cast(node.clone()) {
        output.push(DocumentUnit::Inline(expression));
        return Ok(());
    }
    if let Some(fence) = CodeBlockSyntax::cast(node.clone()) {
        if !fence.participates_in_root() {
            return Ok(());
        }
        let presentation = fence_presentation(&fence)?;
        let Some(body) = fence.mech_code() else {
            return Err(internal(
                SourceSemanticAnchor::for_node(fence.syntax()),
                "executable fence has no canonical Mech body".to_owned(),
            ));
        };
        let mut units = Vec::new();
        collect_document_units(body.syntax(), &mut units, exports)?;
        output.push(DocumentUnit::Fence(fence, presentation, units));
        return Ok(());
    }
    if matches!(
        node.kind(),
        SyntaxKind::VariableDefine
            | SyntaxKind::TupleDestructure
            | SyntaxKind::Expression
            | SyntaxKind::OpAssign
            | SyntaxKind::VariableAssign
    ) {
        output.push(DocumentUnit::Statement(node.clone()));
        return Ok(());
    }
    if let Some(export) = ExportDeclarationSyntax::cast(node.clone()) {
        exports.push(export);
        return Ok(());
    }
    if let Some(import) = mech_syntax::document::ModuleImportSyntax::cast(node.clone()) {
        output.push(DocumentUnit::Import(import));
        return Ok(());
    }
    if let Some(kind) = mech_syntax::document::KindDefineSyntax::cast(node.clone()) {
        output.push(DocumentUnit::Kind(kind));
        return Ok(());
    }
    if let Some(enumeration) = mech_syntax::document::EnumDefineSyntax::cast(node.clone()) {
        output.push(DocumentUnit::Enum(enumeration));
        return Ok(());
    }
    if let Some(specification) = mech_syntax::document::FsmSpecificationSyntax::cast(node.clone()) {
        output.push(DocumentUnit::FsmSpecification(specification));
        return Ok(());
    }
    if let Some(implementation) = mech_syntax::document::FsmImplementationSyntax::cast(node.clone())
    {
        output.push(DocumentUnit::FsmImplementation(implementation));
        return Ok(());
    }
    if let Some(activation) = ActivationScopeSyntax::cast(node.clone()) {
        output.push(DocumentUnit::Activation(DocumentActivation::collect(
            activation,
        )?));
        return Ok(());
    }
    // Resolver-owned declarations participate through the canonical source
    // index and runtime handoff; they do not emit engine operations themselves.
    if matches!(
        node.kind(),
        SyntaxKind::ContextDeclaration | SyntaxKind::ImportDeclaration
    ) {
        output.push(DocumentUnit::ResolverDeclaration(node.clone()));
        return Ok(());
    }
    if matches!(
        node.kind(),
        SyntaxKind::Fsm
            | SyntaxKind::FsmDeclare
            // An expression owns a pipe's semantics. A bare pipe in a document
            // must not be traversed as unrelated child expressions.
            | SyntaxKind::FsmPipe
    ) {
        return Err(SourceSemanticError {
            code: "source-semantics/unsupported-document-unit",
            message: format!(
                "canonical document unit {:?} has no engine semantic implementation",
                node.kind()
            ),
            anchor: SourceSemanticAnchor::for_node(node),
        });
    }
    for child in node.children() {
        collect_document_units(&child, output, exports)?;
    }
    Ok(())
}

pub(super) fn declared_enum_names(
    document: &DocumentSyntax,
) -> Result<Vec<String>, SourceSemanticError> {
    let mut units = Vec::new();
    collect_document_units(document.syntax(), &mut units, &mut Vec::new())?;
    document_types::enum_declarations(&units)
        .map(|declarations| declarations.into_iter().map(|(name, _)| name).collect())
}

pub(super) fn has_origin_dependent_declarations(
    document: &DocumentSyntax,
) -> Result<bool, SourceSemanticError> {
    // Dependency identity is required before imported aliases can be
    // resolved. Inspect declaration forms without interpreting their bodies.
    fn needs_origin(units: &[DocumentUnit]) -> bool {
        units.iter().any(|unit| match unit {
            DocumentUnit::FsmSpecification(_) | DocumentUnit::Enum(_) => true,
            DocumentUnit::Kind(k) => k.is_nominal(),
            DocumentUnit::Fence(_, _, units) => needs_origin(units),
            _ => false,
        })
    }
    let mut units = Vec::new();
    collect_document_units(document.syntax(), &mut units, &mut Vec::new())?;
    Ok(needs_origin(&units))
}

fn nominal_declaration_evidence(
    document: &DocumentSyntax,
    origin: Option<&CanonicalNominalPath>,
) -> Result<Vec<PendingNominalDeclaration>, SourceSemanticError> {
    let mut units = Vec::new();
    collect_document_units(document.syntax(), &mut units, &mut Vec::new())?;
    let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(document.syntax()));
    builder.register_document_types(&units, origin)?;
    builder.register_document_fsms(&units, origin.map_or(&[], CanonicalNominalPath::segments))?;
    Ok(builder.declaration_schemas)
}

pub(super) fn declared_nominal_schemas(
    document: &DocumentSyntax,
    origin: &CanonicalNominalPath,
) -> Result<Vec<(Box<[String]>, SchemaBody)>, SourceSemanticError> {
    let anchor = SourceSemanticAnchor::for_node(document.syntax());
    nominal_declaration_evidence(document, Some(origin))?
        .into_iter()
        .map(|declaration| {
            let schema = declaration.schema.finalize().map_err(|error| {
                internal(anchor, format!("invalid declaration schema: {error:?}"))
            })?;
            Ok((declaration.relative_path, schema.body().clone()))
        })
        .collect()
}

pub(super) fn declared_nominal_keys(
    document: &DocumentSyntax,
    origin: &CanonicalNominalPath,
) -> Result<Vec<(Box<[String]>, NominalKey)>, SourceSemanticError> {
    let mut units = Vec::new();
    collect_document_units(document.syntax(), &mut units, &mut Vec::new())?;
    let enums = document_types::enum_declarations(&units)?;
    nominal_keys_for_units(&units, &enums, origin)
}

fn nominal_keys_for_units(
    units: &[DocumentUnit],
    enums: &[(String, SyntaxNode)],
    origin: &CanonicalNominalPath,
) -> Result<Vec<(Box<[String]>, NominalKey)>, SourceSemanticError> {
    fn fsms(
        units: &[DocumentUnit],
        origin: &CanonicalNominalPath,
        keys: &mut Vec<(Box<[String]>, NominalKey)>,
    ) -> Result<(), SourceSemanticError> {
        for unit in units {
            match unit {
                DocumentUnit::FsmSpecification(specification) => {
                    let anchor = SourceSemanticAnchor::for_node(specification.syntax());
                    let name = specification.name().ok_or_else(|| {
                        internal(anchor, "FSM specification has no name".to_owned())
                    })?;
                    let name = node_text(name.syntax())?;
                    let key = document_fsms::fsm_nominal_key(origin.segments(), &name).map_err(
                        |error| internal(anchor, format!("invalid FSM nominal path: {error:?}")),
                    )?;
                    keys.push((vec!["fsm".to_owned(), name].into_boxed_slice(), key));
                }
                DocumentUnit::Fence(_, _, nested) => fsms(nested, origin, keys)?,
                _ => {}
            }
        }
        Ok(())
    }
    let mut keys = enums
        .iter()
        .map(|(name, syntax)| {
            let key = document_types::enum_nominal_key(origin, name).map_err(|error| {
                internal(
                    SourceSemanticAnchor::for_node(syntax),
                    format!("invalid enum path: {error:?}"),
                )
            })?;
            Ok((vec![name.clone()].into_boxed_slice(), key))
        })
        .collect::<Result<Vec<_>, SourceSemanticError>>()?;
    fsms(units, origin, &mut keys)?;
    Ok(keys)
}

fn declare_document_inputs(
    builder: &mut SemanticBuilder,
    units: &[DocumentUnit],
    bindings: &mut BTreeSet<String>,
) -> Result<(), SourceSemanticError> {
    for unit in units {
        match unit {
            DocumentUnit::ResolverDeclaration(_)
            | DocumentUnit::Kind(_)
            | DocumentUnit::Enum(_)
            | DocumentUnit::FsmSpecification(_)
            | DocumentUnit::Function(_)
            | DocumentUnit::Import(_) => {}
            DocumentUnit::FsmImplementation(implementation) => {
                builder.declare_document_fsm_input_annotations(implementation, bindings)?
            }
            DocumentUnit::Activation(activation) => {
                builder.declare_input_annotations(activation.syntax(), bindings)?
            }
            DocumentUnit::Statement(unit) => {
                builder.declare_unit_input_annotations(unit, bindings)?
            }
            DocumentUnit::ResourceSend(send) => {
                let expression =
                    builder.required(send.expression(), send.syntax(), "a resource-send value")?;
                builder.declare_input_annotations(expression.syntax(), bindings)?;
            }
            DocumentUnit::Invariant(invariant) => {
                builder.declare_input_annotations(invariant.syntax(), bindings)?
            }
            DocumentUnit::Inline(_) | DocumentUnit::Comment(_) => {}
            DocumentUnit::Fence(_, _, units) => declare_document_inputs(builder, units, bindings)?,
        }
    }
    Ok(())
}

fn declare_document_inline_inputs(
    builder: &mut SemanticBuilder,
    units: &[DocumentUnit],
    bindings: &BTreeSet<String>,
) -> Result<(), SourceSemanticError> {
    for unit in units {
        match unit {
            DocumentUnit::ResolverDeclaration(_)
            | DocumentUnit::Kind(_)
            | DocumentUnit::Enum(_)
            | DocumentUnit::FsmSpecification(_)
            | DocumentUnit::FsmImplementation(_)
            | DocumentUnit::Activation(_)
            | DocumentUnit::Statement(_)
            | DocumentUnit::Function(_)
            | DocumentUnit::Import(_) => {}
            DocumentUnit::ResourceSend(_) => {}
            DocumentUnit::Invariant(_) => {}
            DocumentUnit::Inline(inline) | DocumentUnit::Comment(inline) => {
                builder.declare_input_annotations(inline.syntax(), bindings)?
            }
            DocumentUnit::Fence(_, _, units) => {
                declare_document_inline_inputs(builder, units, bindings)?
            }
        }
    }
    Ok(())
}

fn compile_document_units(
    builder: &mut SemanticBuilder,
    units: Vec<DocumentUnit>,
    local_bindings: &BTreeSet<String>,
    presentation: &mut Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)>,
    interactive: bool,
) -> Result<Option<CompiledDocumentValue>, SourceSemanticError> {
    compile_document_units_with_definition_context(
        builder,
        units,
        local_bindings,
        presentation,
        interactive,
        &BTreeMap::new(),
    )
}

fn compile_document_units_with_definition_context(
    builder: &mut SemanticBuilder,
    units: Vec<DocumentUnit>,
    local_bindings: &BTreeSet<String>,
    presentation: &mut Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)>,
    interactive: bool,
    expected_bindings: &BTreeMap<String, SchemaDraft>,
) -> Result<Option<CompiledDocumentValue>, SourceSemanticError> {
    let mut deferred_inline = Vec::new();
    let mut last = compile_document_units_inner(
        builder,
        units,
        local_bindings,
        presentation,
        &mut deferred_inline,
        interactive,
        expected_bindings,
    )?;
    refresh_deferred_inline(builder, &mut deferred_inline, presentation, &mut last)?;
    retain_document_boundary_result(builder, last.as_ref());
    if let Some(deferred) = deferred_inline.first() {
        return Err(internal(
            SourceSemanticAnchor::for_node(deferred.inline.syntax()),
            "a deferred inline expression never received its local definition".to_owned(),
        ));
    }
    Ok(last)
}

fn compile_document_units_inner(
    builder: &mut SemanticBuilder,
    units: Vec<DocumentUnit>,
    local_bindings: &BTreeSet<String>,
    presentation: &mut Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)>,
    deferred_inline: &mut Vec<DeferredInline>,
    interactive: bool,
    expected_bindings: &BTreeMap<String, SchemaDraft>,
) -> Result<Option<CompiledDocumentValue>, SourceSemanticError> {
    let mut last = None;
    let mut units = units;
    builder.schedule_implicit_ticks(&mut units, local_bindings)?;
    for unit in units {
        match unit {
            DocumentUnit::ResolverDeclaration(_)
            | DocumentUnit::Kind(_)
            | DocumentUnit::Enum(_)
            | DocumentUnit::FsmSpecification(_)
            | DocumentUnit::FsmImplementation(_)
            | DocumentUnit::Function(_)
            | DocumentUnit::Import(_) => {}
            DocumentUnit::Activation(activation) => {
                let value = builder.document_activation(&activation)?;
                value.resolved()?;
                if last.is_none() {
                    last = Some(CompiledDocumentValue {
                        value,
                        syntax: activation.syntax().clone(),
                        program_visible: false,
                    });
                }
                refresh_deferred_inline(builder, deferred_inline, presentation, &mut last)?;
            }
            DocumentUnit::Statement(unit) => {
                let result = match unit.kind() {
                    SyntaxKind::VariableDefine => {
                        let definition = VariableDefineSyntax::cast(unit).unwrap();
                        if builder.bind_callable_alias(&definition)? {
                            continue;
                        }
                        builder.definition_with_expected_bindings(&definition, expected_bindings)?
                    }
                    SyntaxKind::Expression => {
                        builder.expression(&ExpressionSyntax::cast(unit).unwrap())?
                    }
                    SyntaxKind::TupleDestructure => builder.document_tuple_destructure(&unit)?,
                    SyntaxKind::OpAssign | SyntaxKind::VariableAssign => {
                        builder.document_assignment(&unit)?
                    }
                    _ => unreachable!("document statement selection is closed"),
                };
                result.0.resolved()?;
                retain_later_document_value(
                    &mut last,
                    CompiledDocumentValue {
                        value: result.0,
                        syntax: result.1,
                        program_visible: true,
                    },
                );
                refresh_deferred_inline(builder, deferred_inline, presentation, &mut last)?;
            }
            DocumentUnit::ResourceSend(send) => {
                let value = builder.emit_resource_send(&send)?;
                if last.is_none() {
                    last = Some(CompiledDocumentValue {
                        value,
                        syntax: send.syntax().clone(),
                        program_visible: false,
                    });
                }
                refresh_deferred_inline(builder, deferred_inline, presentation, &mut last)?;
            }
            DocumentUnit::Invariant(invariant) => {
                let name = invariant
                    .syntax()
                    .children()
                    .find(|child| child.kind() == SyntaxKind::Identifier)
                    .ok_or_else(|| {
                        internal(
                            SourceSemanticAnchor::for_node(invariant.syntax()),
                            "invariant definition has no name".to_owned(),
                        )
                    })?;
                let expression = invariant
                    .syntax()
                    .children()
                    .find_map(ExpressionSyntax::cast)
                    .ok_or_else(|| {
                        internal(
                            SourceSemanticAnchor::for_node(invariant.syntax()),
                            "invariant definition has no expression".to_owned(),
                        )
                    })?;
                let (value, _) = builder.expression(&expression)?;
                value.resolved()?;
                if builder.schema_of(value)? != Some(BuiltinSchema::Bool) {
                    return Err(SourceSemanticError::non_boolean_invariant(expression.syntax()));
                }
                let name = format!("{}!", node_text(&name)?);
                builder.assert_condition(value, name, invariant.syntax())?;
                refresh_deferred_inline(builder, deferred_inline, presentation, &mut last)?;
            }
            DocumentUnit::Comment(inline) => {
                if let Some(deferred) = defer_inline(builder, &inline, local_bindings, true)? {
                    deferred_inline.push(deferred);
                } else {
                    let compiled = compile_inline(builder, inline, presentation)?;
                    if last.is_none() {
                        last = Some(compiled);
                    }
                }
            }
            DocumentUnit::Inline(inline) => {
                if let Some(deferred) = defer_inline(builder, &inline, local_bindings, false)? {
                    deferred_inline.push(deferred);
                } else {
                    retain_later_document_value(
                        &mut last,
                        compile_inline(builder, inline, presentation)?,
                    );
                }
            }
            DocumentUnit::Fence(fence, fence_presentation, units) => {
                if let Some(compiled) = compile_document_units_inner(
                    builder,
                    units,
                    local_bindings,
                    presentation,
                    deferred_inline,
                    interactive,
                    expected_bindings,
                )? {
                    let value = builder.read_document_binding(
                        PendingBinding::Value(compiled.value),
                        &compiled.syntax,
                    )?;
                    if fence_presentation.show_output {
                        presentation.push((
                            SourceDocumentOutputKind::Fence,
                            value,
                            fence.syntax().clone(),
                        ));
                    }
                    retain_later_document_value(
                        &mut last,
                        CompiledDocumentValue {
                            value,
                            syntax: compiled.syntax,
                            program_visible: false,
                        },
                    );
                }
                refresh_deferred_inline(builder, deferred_inline, presentation, &mut last)?;
            }
        }
        retain_document_boundary_result(builder, last.as_ref());
        // `ans` is a source-level alias of the preceding interactive value,
        // not a live input or additional recurrence cell. Selection literals
        // use this same sequential rule as ordinary submitted expressions.
        if let Some(value) = &last {
            builder
                .bindings
                .insert("ans".to_owned(), PendingBinding::Value(value.value));
        }
        if builder.active_functions.is_empty() {
            // Advance only the document's completed lexical environment.
            // Expanded function bodies cannot replace document globals.
            builder.document_bindings.clone_from(&builder.bindings);
        }
    }
    Ok(last)
}

fn inline_dependencies(
    inline: &EvalInlineMechCodeSyntax,
    local_bindings: &BTreeSet<String>,
    available: impl Fn(&str) -> bool,
) -> Result<(BTreeSet<String>, BTreeSet<String>), SourceSemanticError> {
    let references = local_references(inline.syntax(), local_bindings)?;
    if references.contains("ans") && !available("ans") {
        return Err(SourceSemanticError::missing_answer(inline.syntax()));
    }
    Ok(references.into_iter().partition(|name| available(name)))
}

fn defer_inline(
    builder: &mut SemanticBuilder,
    inline: &EvalInlineMechCodeSyntax,
    local_bindings: &BTreeSet<String>,
    comment: bool,
) -> Result<Option<DeferredInline>, SourceSemanticError> {
    let (available, waiting) = inline_dependencies(inline, local_bindings, |name| {
        builder.bindings.contains_key(name)
    })?;
    if waiting.is_empty() {
        return Ok(None);
    }
    let mut captured = BTreeMap::new();
    for name in &available {
        let binding = builder.bindings.get(name).copied().ok_or_else(|| {
            internal(
                SourceSemanticAnchor::for_node(inline.syntax()),
                format!("local inline binding {name} disappeared during capture"),
            )
        })?;
        let value = builder.read_document_binding(binding, inline.syntax())?;
        captured.insert(name.clone(), value);
    }
    Ok(Some(DeferredInline {
        inline: inline.clone(),
        captured,
        waiting,
        comment,
    }))
}

/// Capture every newly available local once. Earlier captures survive
/// while the expression waits for its remaining definitions.
fn ready_inlines<T>(
    pending: &mut Vec<DeferredInline<T>>,
    mut capture: impl FnMut(&EvalInlineMechCodeSyntax, &str) -> Result<Option<T>, SourceSemanticError>,
) -> Result<Vec<DeferredInline<T>>, SourceSemanticError> {
    for deferred in pending.iter_mut() {
        for name in &deferred.waiting {
            if let Some(value) = capture(&deferred.inline, name)? {
                deferred.captured.insert(name.clone(), value);
            }
        }
        deferred
            .waiting
            .retain(|name| !deferred.captured.contains_key(name));
    }
    Ok(pending
        .extract_if(.., |deferred| deferred.waiting.is_empty())
        .collect())
}

fn refresh_deferred_inline(
    builder: &mut SemanticBuilder,
    deferred: &mut Vec<DeferredInline>,
    presentation: &mut Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)>,
    last: &mut Option<CompiledDocumentValue>,
) -> Result<(), SourceSemanticError> {
    let ready = ready_inlines(deferred, |inline, name| {
        builder
            .bindings
            .get(name)
            .copied()
            .map(|binding| builder.read_document_binding(binding, inline.syntax()))
            .transpose()
    })?;
    for deferred in ready {
        let comment = deferred.comment;
        let compiled = compile_deferred_inline(builder, deferred, presentation)?;
        if !comment {
            retain_later_document_value(last, compiled);
        }
    }
    Ok(())
}

fn compile_deferred_inline(
    builder: &mut SemanticBuilder,
    deferred: DeferredInline,
    presentation: &mut Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)>,
) -> Result<CompiledDocumentValue, SourceSemanticError> {
    for name in deferred.captured.keys() {
        if !builder.bindings.contains_key(name) {
            return Err(internal(
                SourceSemanticAnchor::for_node(deferred.inline.syntax()),
                format!("captured inline binding {name} has no current definition"),
            ));
        }
    }
    let mut previous = Vec::new();
    for (name, value) in &deferred.captured {
        let binding = builder
            .bindings
            .insert(name.clone(), PendingBinding::Value(*value))
            .expect("captured bindings were validated before replacement");
        previous.push((name.clone(), binding));
    }
    let compiled = compile_inline(builder, deferred.inline, presentation);
    for (name, binding) in previous {
        builder.bindings.insert(name, binding);
    }
    compiled
}

fn retain_document_boundary_result(
    builder: &mut SemanticBuilder,
    value: Option<&CompiledDocumentValue>,
) {
    if let Some(value) = value {
        builder.retain_document_result(value.value, &value.syntax);
    }
}

fn retain_later_document_value(
    last: &mut Option<CompiledDocumentValue>,
    candidate: CompiledDocumentValue,
) {
    if last
        .as_ref()
        .is_none_or(|current| current.syntax.range().start < candidate.syntax.range().start)
    {
        *last = Some(candidate);
    }
}

fn compile_inline(
    builder: &mut SemanticBuilder,
    inline: EvalInlineMechCodeSyntax,
    presentation: &mut Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)>,
) -> Result<CompiledDocumentValue, SourceSemanticError> {
    let expression = builder.required(
        inline.expression(),
        inline.syntax(),
        "an evaluated inline expression",
    )?;
    let value = builder.expression(&expression)?.0;
    presentation.push((
        SourceDocumentOutputKind::Inline,
        value,
        inline.syntax().clone(),
    ));
    Ok(CompiledDocumentValue {
        value,
        syntax: inline.syntax().clone(),
        program_visible: false,
    })
}

fn local_references(
    root: &SyntaxNode,
    local_bindings: &BTreeSet<String>,
) -> Result<BTreeSet<String>, SourceSemanticError> {
    let mut references = BTreeSet::new();
    let mut pending = vec![root.clone()];
    while let Some(node) = pending.pop() {
        if let Some(variable) = VariableSyntax::cast(node.clone()) {
            if variable.context_value().is_some() {
                continue;
            }
            let stem = required_child(variable.stem(), variable.syntax(), "a variable stem")?;
            let name = node_text(stem.syntax())?;
            if name == "ans" || local_bindings.contains(&name) {
                references.insert(name);
            }
            continue;
        }
        if let Some(slice) = SliceSyntax::cast(node.clone()) {
            let stem = required_child(slice.stem(), slice.syntax(), "a slice stem")?;
            let name = node_text(stem.syntax())?;
            if name == "ans" || local_bindings.contains(&name) {
                references.insert(name);
            }
            if let Some(subscripts) = slice.subscripts() {
                pending.push(subscripts.syntax().clone());
            }
            continue;
        }
        pending.extend(node.children());
    }
    Ok(references)
}

impl SemanticBuilder {
    pub(super) fn pack_activation_values(
        &mut self,
        values: Vec<PendingValue>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        if values.is_empty() {
            return Ok(self.constant_exact(
                SchemaBody::Tuple(Box::new([])),
                ValueDataDraft::Tuple(Box::new([])),
            ));
        }
        let mut parameters = Vec::new();
        let items = values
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
            values,
            SchemaDraft {
                dimension_parameters: parameters.into_boxed_slice(),
                body: SchemaBody::Tuple(items.into_boxed_slice()),
            },
            syntax,
            "activation-registers",
            None,
        ))
    }

    /// A checked module can use transient mutable locals. A graph activation
    /// can only publish changes to state declared outside its region.
    pub(super) fn check_activation_binding(
        mutable: bool,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if mutable {
            return Err(SourceSemanticError {
                code: "source-semantics/activation-mutable-definition",
                message: "an activation body cannot declare mutable state".into(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        Ok(())
    }

    fn collect_activation_states(
        &self,
        states: &mut Vec<u32>,
        items: &[SyntaxNode],
        trigger: &str,
    ) -> Result<(), SourceSemanticError> {
        for item in items {
            if let Some(state) = self.activation_assignment_state(item, trigger)?
                && !states.contains(&state)
            {
                states.push(state);
            }
        }
        Ok(())
    }

    fn activation_assignment_state(
        &self,
        syntax: &SyntaxNode,
        trigger_name: &str,
    ) -> Result<Option<u32>, SourceSemanticError> {
        let target = match syntax.kind() {
            SyntaxKind::VariableAssign => VariableAssignSyntax::cast(syntax.clone())
                .and_then(|assignment| assignment.target()),
            SyntaxKind::OpAssign => {
                OpAssignSyntax::cast(syntax.clone()).and_then(|assignment| assignment.target())
            }
            SyntaxKind::VariableDefine => {
                let definition = self.required(
                    VariableDefineSyntax::cast(syntax.clone()),
                    syntax,
                    "an activation binding",
                )?;
                Self::check_activation_binding(definition.mutability_marker().is_some(), syntax)?;
                return Ok(None);
            }
            SyntaxKind::Expression | SyntaxKind::TupleDestructure => return Ok(None),
            _ => {
                return Err(SourceSemanticError {
                    code: "source-semantics/activation-definition-unsupported",
                    message: "activations admit local values and register assignments".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        .ok_or_else(|| missing_kind_child(syntax, "an assignment target"))?;
        let stem = self.required(target.stem(), target.syntax(), "an assignment target stem")?;
        let name = node_text(stem.syntax())?;
        Self::check_trigger_write(&name, trigger_name, syntax)?;
        self.assignment_state(&target).map(Some)
    }

    pub(super) fn claim_ordinary_state(
        &mut self,
        state: u32,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if self.activation_owned_states.contains(&state) {
            return Err(SourceSemanticError {
                code: "source-semantics/activation-state-writer-conflict",
                message:
                    "mutable state cannot have both ordinary and activation-scoped assignments"
                        .to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        self.ordinary_written_states.insert(state);
        Ok(())
    }

    pub(super) fn check_trigger_write(
        name: &str,
        trigger: &str,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if name == trigger {
            return Err(SourceSemanticError {
                code: "source-semantics/activation-trigger-write",
                message: "an activation scope cannot write its own trigger".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        Ok(())
    }

    pub(super) fn claim_activation_states(
        &mut self,
        states: &[u32],
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        for state in states {
            if self.ordinary_written_states.contains(state) {
                return Err(SourceSemanticError {
                    code: "source-semantics/activation-state-writer-conflict",
                    message:
                        "mutable state cannot have both ordinary and activation-scoped assignments"
                            .to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            if !self.activation_owned_states.insert(*state) {
                return Err(SourceSemanticError {
                    code: "source-semantics/multiple-activation-state-owners",
                    message: "mutable state can be assigned by only one activation scope"
                        .to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        Ok(())
    }

    fn schedule_implicit_ticks(
        &self,
        units: &mut [DocumentUnit],
        local_bindings: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        if local_bindings.contains("tick") {
            return Ok(());
        }
        for position in 0..units.len() {
            let DocumentUnit::Activation(activation) = &units[position] else {
                continue;
            };
            if !self.implicit_tick(activation) {
                continue;
            }
            let mut reads = local_references(activation.syntax(), local_bindings)?;
            reads.extend(document_functions::function_calls(
                activation.syntax(),
                |_| None,
            )?);
            let entry =
                crate::source_semantics::activation_entry(&units[..position], &reads, |unit| {
                    let DocumentUnit::Statement(node) = unit else {
                        return None;
                    };
                    let definition = VariableDefineSyntax::cast(node.clone())?;
                    if definition.mutability_marker().is_some() {
                        return None;
                    }
                    let VariableStemSyntax::Identifier(identifier) =
                        definition.variable()?.stem()?
                    else {
                        return None;
                    };
                    let name = node_text(identifier.syntax()).ok()?;
                    if self.external_definitions.contains(&name) {
                        return None;
                    }
                    // Context use, callback construction and provider effects
                    // retain their lexical position. Calls through a named
                    // slot also count as reads of that slot above.
                    let mut todo = vec![definition.value()?.syntax().clone()];
                    while let Some(expr) = todo.pop() {
                        if matches!(
                            expr.kind(),
                            SyntaxKind::ContextAddressPath
                                | SyntaxKind::ContextValue
                                | SyntaxKind::PrefixedContextPath
                                | SyntaxKind::ContextSend
                                | SyntaxKind::LambdaExpression
                        ) {
                            return None;
                        }
                        todo.extend(expr.children());
                    }
                    Some(name)
                });
            units[entry..=position].rotate_right(1);
        }
        Ok(())
    }

    fn implicit_tick(&self, activation: &DocumentActivation) -> bool {
        activation.name == "tick"
            && !self.bindings.contains_key("tick")
            && !self.input_schema_overrides.contains_key("tick")
    }

    fn document_activation(
        &mut self,
        declaration: &DocumentActivation,
    ) -> Result<PendingValue, SourceSemanticError> {
        let activation = &declaration.scope;
        let trigger_name = &declaration.name;
        let trigger = if self.implicit_tick(declaration) {
            self.constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true))
        } else {
            self.expression(&declaration.trigger)?.0
        };
        trigger.resolved()?;

        let activation_arms = activation.arms();
        if !activation_arms.is_empty() {
            let mut states = Vec::new();
            let mut source_arms = Vec::new();
            for arm in activation_arms {
                let items = if let Some(body) = arm.body() {
                    body.items()
                        .into_iter()
                        .filter_map(|item| item.value())
                        .map(DocumentActivation::activation_item_value)
                        .collect::<Result<Vec<_>, _>>()?
                } else {
                    vec![
                        self.required(arm.value(), arm.syntax(), "an activation arm result")?
                            .syntax()
                            .clone(),
                    ]
                };
                self.collect_activation_states(&mut states, &items, trigger_name)?;
                source_arms.push((
                    self.required(arm.pattern(), arm.syntax(), "an activation pattern")?,
                    arm.guard(),
                    items,
                    arm.syntax().clone(),
                ));
            }
            self.claim_activation_states(&states, activation.syntax())?;
            let source_arms = source_arms
                .into_iter()
                .map(|(pattern, guard, items, syntax)| SourceMatchArm {
                    pattern: Some(pattern),
                    guard,
                    body: SourceMatchBody::Activation {
                        items,
                        states: states.clone(),
                        syntax: syntax.clone(),
                    },
                    syntax,
                })
                .collect::<Vec<_>>();
            self.activation_assignment_depth += 1;
            let value = self.lower_match_expression(
                trigger,
                &source_arms,
                activation.syntax(),
                false,
                None,
                true,
            );
            self.activation_assignment_depth -= 1;
            let value = value?;
            self.publish_activation_states(value, &states, &[], activation.syntax())?;
            return Ok(value);
        }
        let items = activation
            .body()
            .map(|body| {
                body.items()
                    .into_iter()
                    .filter_map(|item| item.value())
                    .map(DocumentActivation::activation_item_value)
                    .collect::<Result<Vec<_>, _>>()
            })
            .transpose()?
            .unwrap_or_default();
        let mut states = Vec::new();
        self.collect_activation_states(&mut states, &items, trigger_name)?;
        self.claim_activation_states(&states, activation.syntax())?;

        self.begin_control_tree();
        let saved_bindings = self.bindings.clone();
        let saved_definitions = self.scope_definitions.clone();
        let saved_writer_inputs = states
            .iter()
            .map(|state| {
                let writer = self.states[*state as usize].producer_node as usize;
                (*state, self.nodes[writer].inputs[0])
            })
            .collect::<Vec<_>>();
        let pattern = crate::MatchPattern::Wildcard;
        let mut inputs = vec![trigger];
        let mut captures = Vec::new();
        self.activation_assignment_depth += 1;
        let result = self.control_block_with(
            activation.syntax(),
            &pattern,
            &BTreeMap::new(),
            trigger,
            &mut inputs,
            &mut captures,
            |builder| {
                for item in &items {
                    match item.kind() {
                        SyntaxKind::VariableDefine => {
                            builder
                                .definition(&VariableDefineSyntax::cast(item.clone()).unwrap())?;
                        }
                        SyntaxKind::TupleDestructure => {
                            builder.document_tuple_destructure(item)?;
                        }
                        SyntaxKind::VariableAssign | SyntaxKind::OpAssign => {
                            builder.document_assignment(item)?;
                        }
                        SyntaxKind::Expression => {
                            builder.expression(&ExpressionSyntax::cast(item.clone()).unwrap())?;
                        }
                        _ => unreachable!("activation body was preflighted"),
                    }
                }
                let values = states
                    .iter()
                    .map(|state| builder.current_state_value(*state))
                    .collect();
                builder.pack_activation_values(values, activation.syntax())
            },
        );
        self.activation_assignment_depth -= 1;
        self.bindings = saved_bindings;
        self.scope_definitions = saved_definitions;
        for (state, value) in saved_writer_inputs {
            let writer = self.states[state as usize].producer_node as usize;
            self.nodes[writer].inputs[0] = value;
        }
        let (block, schema) = result?;
        let index = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Activation(PendingMatch {
                partial: false,
                captures,
                arms: vec![PendingMatchArm {
                    pattern,
                    guard: None,
                    body: block,
                }],
            }),
            inferable_projection: false,
            inputs,
            schema: schema.into(),
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: "activation".to_owned(),
                role: "activation",
                detail: Some(trigger_name.clone()),
                anchor: SourceSemanticAnchor::for_node(activation.syntax()),
            },
        });
        let activation_value = PendingValue::Node(index);
        self.publish_activation_states(activation_value, &states, &[], activation.syntax())?;
        Ok(activation_value)
    }

    // A handler produces a candidate only when its trigger fires. Reads
    // after the handler depend on the retained slot, which is available
    // on every turn, including the initial publication and unrelated events.
    pub(super) fn publish_activation_states(
        &mut self,
        candidate: PendingValue,
        states: &[u32],
        forwarded: &[(u32, PendingValue)],
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        for (ordinal, state) in states.iter().copied().enumerate() {
            let selector = self.constant_exact(
                SchemaBody::Index,
                ValueDataDraft::Index((ordinal + 1) as u64),
            );
            let selected = self.select_values(candidate, vec![Some(selector)], syntax)?;
            let writer = self.states[state as usize].producer_node as usize;
            self.nodes[writer].inputs[0] = selected;
        }
        for &(state, selected) in forwarded {
            let writer = self.states[state as usize].producer_node as usize;
            self.nodes[writer].inputs[0] = selected;
        }
        // A direct history shift can capture an earlier register. All
        // captures of this activation must precede *every* writer, even
        // when they are separate nodes or registers were declared in a
        // different order. Only the completed group is visible afterwards.
        let end = self.nodes.len();
        for state in states
            .iter()
            .copied()
            .chain(forwarded.iter().map(|&(s, _)| s))
        {
            self.activation_publications.insert(state, end);
        }
        Ok(())
    }

    /// A state reference in a statement reads the latest candidate produced by
    /// preceding statements. The writer's original self input denotes the
    /// committed value from the previous turn.
    pub(super) fn read_document_binding(
        &mut self,
        binding: PendingBinding,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let value = match binding {
            PendingBinding::Value(value) | PendingBinding::MutableLocal(value) => value,
            // After the sole handler writer there can be no later version
            // in this turn. A consumer can read the retained slot directly.
            PendingBinding::MutableState(state)
                if self.activation_publications.contains_key(&state) =>
            {
                return Ok(PendingValue::State(state));
            }
            PendingBinding::MutableState(state) => self.current_state_value(state),
        };
        if let PendingValue::State(state) = value {
            // A derived read preserves the value's source-order version even
            // when it is exported after the final state writer publishes.
            let read = self.emit_with_schema_draft(
                "core/assign",
                vec![value],
                self.schema_draft_of(value)?,
                syntax,
                "state-read",
                None,
            );
            self.record_initial_read(read, state);
            Ok(read)
        } else {
            Ok(value)
        }
    }

    /// Artifact state reads before their writer refer to the previous turn.
    /// Derived candidates already encode statement order, so publication can
    /// occur after all candidates without introducing another state writer.
    pub(super) fn order_document_state_writers(&mut self) {
        let mut order = (0..self.nodes.len()).collect::<Vec<_>>();
        // Place each handler's writers at the end of its candidate
        // calculations. Ordinary writers still follow the entire document.
        order.sort_by_key(|&index| match self.nodes[index].state {
            None => (index, true),
            Some(state) => (
                self.activation_publications
                    .get(&state)
                    .copied()
                    .unwrap_or(usize::MAX),
                false,
            ),
        });
        let mut indices = vec![0; order.len()];
        for (new, old) in order.iter().enumerate() {
            indices[*old] = new as u32;
        }
        if let Some(defaults) = &mut self.input_defaults {
            defaults.nodes = defaults
                .nodes
                .iter()
                .map(|&i| indices[i] as usize)
                .collect();
        }
        let remap = |value: &mut PendingValue| {
            if let PendingValue::Node(node) = value {
                *node = indices[*node as usize];
            }
        };
        let mut nodes = core::mem::take(&mut self.nodes)
            .into_iter()
            .map(Some)
            .collect::<Vec<_>>();
        self.nodes = order
            .into_iter()
            .map(|old| {
                let mut node = nodes[old].take().unwrap();
                for input in &mut node.inputs {
                    remap(input);
                }
                node
            })
            .collect();
        for state in &mut self.states {
            state.producer_node = indices[state.producer_node as usize];
            remap(&mut state.initializer);
        }
        for output in &mut self.outputs {
            remap(&mut output.source);
        }
        for constraint in &mut self.constraints {
            remap(&mut constraint.value);
        }
        for binding in self.bindings.values_mut() {
            if let PendingBinding::Value(value) | PendingBinding::MutableLocal(value) = binding {
                remap(value);
            }
        }
    }

    pub(super) fn current_state_value(&self, state: u32) -> PendingValue {
        if self.activation_publications.contains_key(&state) {
            return PendingValue::State(state);
        }
        let writer = self.states[state as usize].producer_node as usize;
        self.nodes[writer].inputs[0]
    }

    pub(super) fn document_assignment(
        &mut self,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, SyntaxNode), SourceSemanticError> {
        let (target, expression, operation) = match syntax.kind() {
            SyntaxKind::OpAssign => {
                let assignment = OpAssignSyntax::cast(syntax.clone()).unwrap();
                let operator =
                    self.required(assignment.operator(), syntax, "an assignment operator")?;
                let selected = self.required(
                    operator.selected(),
                    operator.syntax(),
                    "an assignment primitive",
                )?;
                let operation = match self.required(
                    selected.semantic(),
                    selected.syntax(),
                    "assignment semantics",
                )? {
                    CanonicalOpAssign::Add => CanonicalOperator::Add,
                    CanonicalOpAssign::Sub => CanonicalOperator::Subtract,
                    CanonicalOpAssign::Mul => CanonicalOperator::Multiply,
                    CanonicalOpAssign::Div => CanonicalOperator::Divide,
                    CanonicalOpAssign::Exp => CanonicalOperator::Power,
                };
                (
                    self.required(assignment.target(), syntax, "an assignment target")?,
                    self.required(assignment.value(), syntax, "an assignment value")?,
                    Some(operation),
                )
            }
            SyntaxKind::VariableAssign => {
                let assignment = VariableAssignSyntax::cast(syntax.clone()).unwrap();
                (
                    self.required(assignment.target(), syntax, "an assignment target")?,
                    self.required(assignment.value(), syntax, "an assignment value")?,
                    None,
                )
            }
            _ => unreachable!("the document collector selects assignment statements"),
        };
        if let Some(SliceStemSyntax::Context(path)) = target.stem() {
            if operation.is_some() || target.subscripts().is_some() {
                return Err(SourceSemanticError {
                    code: "source-semantics/unsupported-resource-assignment",
                    message: "resource assignment requires a direct addressed target".to_owned(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
            let key = format!("={}", self.context_path(&path)?);
            let value = self.emit_resource_write(
                &key,
                mech_core::ResourceIntent::Assign,
                path.syntax(),
                &expression,
                syntax,
            )?;
            return Ok((value, syntax.clone()));
        }
        let stem = self.required(target.stem(), target.syntax(), "an assignment target stem")?;
        let name = node_text(stem.syntax())?;
        if let Some(PendingBinding::MutableLocal(current)) = self.bindings.get(&name).copied() {
            return self
                .document_local_assignment(&name, current, &target, &expression, operation, syntax)
                .map(|value| (value, syntax.clone()));
        }
        let state = self.assignment_state(&target)?;
        if self.activation_assignment_depth == 0 {
            self.claim_ordinary_state(state, syntax)?;
        }
        let expected = self.schema_draft_of(PendingValue::State(state))?;
        if let Some(subscripts) = target.subscripts() {
            let value = self.document_selected_update(
                self.current_state_value(state),
                &subscripts.items(),
                &expression,
                operation,
                syntax,
            )?;
            let writer = self.states[state as usize].producer_node as usize;
            self.nodes[writer].inputs[0] = value;
            return Ok((value, syntax.clone()));
        }
        let mut value = self.place_expression(
            self.current_state_value(state),
            &expression,
            &expected,
            operation,
            syntax,
        )?;
        value = self.conform_schema_draft(
            value,
            &expected,
            expression.syntax(),
            "source-semantics/incompatible-assignment-kind",
            "assignment value does not satisfy the mutable binding's schema",
        )?;
        let writer = self.states[state as usize].producer_node as usize;
        self.nodes[writer].inputs[0] = value;
        Ok((value, syntax.clone()))
    }

    fn assignment_state(&self, target: &SliceRefSyntax) -> Result<u32, SourceSemanticError> {
        let stem = self.required(target.stem(), target.syntax(), "an assignment target stem")?;
        let name = node_text(stem.syntax())?;
        match self.bindings.get(&name) {
            Some(PendingBinding::MutableState(state)) => Ok(*state),
            binding => Err(SourceSemanticError::assignment_target(
                stem.syntax(),
                &name,
                binding.is_some(),
            )),
        }
    }
}

impl SourceSemanticError {
    pub(crate) fn missing_answer(inline: &SyntaxNode) -> Self {
        Self {
            code: "source-semantics/missing-preceding-answer",
            message: "ans requires a preceding interactive value".to_owned(),
            anchor: SourceSemanticAnchor::for_node(inline),
        }
    }

    pub(crate) fn assignment_target(stem: &SyntaxNode, name: &str, defined: bool) -> Self {
        let (code, message) = if defined {
            (
                "source-semantics/immutable-assignment-target",
                format!("assignment target {name} is immutable"),
            )
        } else {
            (
                "source-semantics/unknown-assignment-target",
                format!("assignment target {name} has no preceding mutable definition"),
            )
        };
        Self {
            code,
            message,
            anchor: SourceSemanticAnchor::for_node(stem),
        }
    }

    pub(crate) fn assignment_selection(item: &SyntaxNode) -> Self {
        Self {
            code: "source-semantics/unsupported-assignment-target",
            message: "assignment selection requires a mutable collection".to_owned(),
            anchor: SourceSemanticAnchor::for_node(item),
        }
    }
}

fn fence_presentation(
    fence: &CodeBlockSyntax,
) -> Result<CodeFencePresentation, SourceSemanticError> {
    fence.presentation().ok_or_else(|| SourceSemanticError {
        code: "source-semantics/invalid-fence-options",
        message: "fence presentation settings require complete typed option values".to_owned(),
        anchor: SourceSemanticAnchor::for_node(fence.syntax()),
    })
}

impl SemanticBuilder {
    /// Every binding reads the same tuple edge. Tuple syntax uses a
    /// zero-based position, whereas the selection primitive is one-based.
    pub(super) fn tuple_member(
        &mut self,
        value: PendingValue,
        ordinal: usize,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue, SourceSemanticError> {
        let selector = self.constant_exact(
            SchemaBody::Index,
            ValueDataDraft::Index((ordinal + 1) as u64),
        );
        self.select_values(value, vec![Some(selector)], syntax)
    }

    /// The tuple may also be the document result, or feed another binding.
    /// Only the selected member is a default for an external port.
    pub(super) fn destructured_member(
        &mut self,
        value: PendingValue,
        ordinal: usize,
        syntax: &SyntaxNode,
        external: Option<&str>,
    ) -> Result<PendingValue, SourceSemanticError> {
        let start = self.nodes.len();
        let member = self.tuple_member(value, ordinal, syntax)?;
        let Some(name) = external else {
            return Ok(member);
        };
        self.external_definition(
            name,
            member,
            syntax,
            syntax,
            start,
            self.states.len(),
            self.constraints.len(),
            self.outputs.len(),
        )
    }

    pub(super) fn document_tuple_destructure(
        &mut self,
        syntax: &SyntaxNode,
    ) -> Result<(PendingValue, SyntaxNode), SourceSemanticError> {
        let destructure =
            mech_syntax::document::TupleDestructureSyntax::cast(syntax.clone()).unwrap();
        let expression = self.required(destructure.value(), syntax, "a destructuring value")?;
        let value = self.expression(&expression)?.0;
        let schema = self.schema_draft_of(value)?;
        let SchemaBody::Tuple(items) = &schema.body else {
            return Err(SourceSemanticError {
                code: "source-semantics/destructure-requires-tuple",
                message: "tuple destructuring requires a tuple value".to_owned(),
                anchor: SourceSemanticAnchor::for_node(expression.syntax()),
            });
        };
        let names = destructure.names();
        if names.len() > items.len() {
            return Err(SourceSemanticError {
                code: "source-semantics/destructure-arity",
                message: "tuple destructuring has more names than tuple elements".to_owned(),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let mut declared = BTreeSet::new();
        for name in &names {
            let text = node_text(name.syntax())?;
            if self.scope_definitions.contains(&text) || !declared.insert(text.clone()) {
                return Err(SourceSemanticError {
                    code: "source-semantics/variable-already-defined",
                    message: format!("variable {text} is already defined"),
                    anchor: SourceSemanticAnchor::for_node(name.syntax()),
                });
            }
        }
        for (ordinal, name) in names.iter().enumerate() {
            let text = node_text(name.syntax())?;
            let external = self
                .external_definitions
                .contains(&text)
                .then_some(text.as_str());
            let selected = self.destructured_member(value, ordinal, name.syntax(), external)?;
            self.scope_definitions.insert(text.clone());
            self.bindings.insert(text, PendingBinding::Value(selected));
        }
        Ok((value, syntax.clone()))
    }
}

pub(super) fn has_linked_exports(
    document: &DocumentSyntax,
    include_kinds: bool,
) -> Result<bool, SourceSemanticError> {
    let mut units = Vec::new();
    let mut exports = Vec::new();
    collect_document_units(document.syntax(), &mut units, &mut exports)?;
    if exports.is_empty() {
        return Ok(false);
    }
    if include_kinds
        && exports
            .iter()
            .any(|export| export.kind_selector().is_some())
    {
        return Ok(true);
    }
    // Prove a value-only handoff from the actual declarations. A generic
    // constructor or a re-export need not have a simple local kind name.
    let mut names = exports
        .iter()
        .filter_map(ExportDeclarationSyntax::name)
        .map(|name| node_text(name.syntax()))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let mut pending = units.iter().collect::<Vec<_>>();
    while let Some(unit) = pending.pop() {
        match unit {
            DocumentUnit::Function(function)
                if names.contains(&document_functions::source_function_name(function)?) =>
            {
                return Ok(true);
            }
            DocumentUnit::Statement(node) if include_kinds => {
                Declarations::visit_values(node, |stem| {
                    names.remove(&node_text(stem)?);
                    Ok(())
                })?;
            }
            DocumentUnit::Fence(_, _, children) => pending.extend(children),
            _ => {}
        }
    }
    Ok(include_kinds && !names.is_empty())
}

enum OrderedRootExport {
    Value(PendingBinding),
    Kind(SchemaDraft),
    Function(LinkedSourceFunction),
}

#[derive(Clone, Default)]
struct OrderedDocumentScope {
    input_by_name: BTreeMap<String, u32>,
    input_declarations: BTreeMap<String, SchemaDraft>,
    types: DocumentTypes,
    bindings: BTreeMap<String, PendingBinding>,
    scope_definitions: BTreeSet<String>,
    external_definitions: BTreeSet<String>,
    local_fsms: BTreeMap<String, document_fsms::DeclaredFsm>,
}

impl OrderedDocumentScope {
    fn capture(builder: &SemanticBuilder) -> Self {
        Self {
            input_by_name: builder.input_by_name.clone(),
            input_declarations: builder.input_declarations.clone(),
            types: builder.types.clone(),
            bindings: builder.bindings.clone(),
            scope_definitions: builder.scope_definitions.clone(),
            external_definitions: builder.external_definitions.clone(),
            local_fsms: builder.local_fsms.clone(),
        }
    }

    fn activate(&self, builder: &mut SemanticBuilder) {
        builder.input_by_name = self.input_by_name.clone();
        builder.input_declarations = self.input_declarations.clone();
        builder.types = self.types.clone();
        builder.document_function_plans.clear();
        builder.bindings = self.bindings.clone();
        builder.scope_definitions = self.scope_definitions.clone();
        builder.external_definitions = self.external_definitions.clone();
        builder.local_fsms = self.local_fsms.clone();
    }
}

pub(super) fn first_retained_root(
    document: Option<&DocumentSyntax>,
) -> Result<&SyntaxNode, SourceSemanticError> {
    document.map(AstNode::syntax).ok_or_else(|| {
        internal(
            SourceSemanticAnchor {
                document: DocumentId(0),
                revision: Revision(0),
                range: TextRange::empty(mech_syntax::document::TextSize::ZERO),
            },
            "ordered compilation requires at least one retained root".to_owned(),
        )
    })
}

/// A resource alias belongs to the declaring root, even when another
/// document uses the same spelling for a different provider.
pub(super) fn ordered_input_name(identity: usize, name: &str) -> String {
    format!("root:{identity}/{name}")
}

pub(super) fn ordered_result_name(
    identity: usize,
    syntax: &SyntaxNode,
    bound: impl FnOnce(&str) -> bool,
) -> Result<String, SourceSemanticError> {
    if let Some(stem) = VariableDefineSyntax::cast(syntax.clone())
        .and_then(|definition| definition.variable())
        .and_then(|variable| variable.stem())
    {
        return node_text(stem.syntax());
    }
    let text = node_text(syntax)?;
    Ok(if bound(text.trim()) {
        text.trim().to_owned()
    } else {
        format!("root:{identity}:result")
    })
}

/// A forward reference can become ready after a later presentation
/// expression. Publish each root's slots by source location.
fn source_order(
    mut slots: Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)>,
) -> Vec<(SourceDocumentOutputKind, PendingValue, SyntaxNode)> {
    slots.sort_by_key(|(_, _, owner)| owner.range().start);
    slots
}

impl SemanticBuilder {
    pub(super) fn publish_document_slot(
        &mut self,
        kind: SourceDocumentOutputKind,
        value: PendingValue,
        owner: &SyntaxNode,
        ordered: bool,
    ) -> SourceDocumentOutput {
        let role = match kind {
            SourceDocumentOutputKind::Inline => "inline",
            SourceDocumentOutputKind::Fence => "fence",
            SourceDocumentOutputKind::Program => {
                unreachable!("program output is published separately")
            }
        };
        let start = owner.range().start.0;
        let name = if ordered {
            let document = SourceSemanticAnchor::for_node(owner).document.0;
            format!("document:{document}:{role}:{start}")
        } else {
            format!("document:{role}:{start}")
        };
        let output = self.outputs.len() as u32;
        self.publish(&name, None, value, owner);
        SourceDocumentOutput {
            output,
            kind,
            visible: true,
        }
    }

    pub(super) fn publish_ordered_result(
        &mut self,
        name: &str,
        value: PendingValue,
        syntax: &SyntaxNode,
        visible: bool,
    ) -> SourceDocumentOutput {
        let output = self.outputs.len() as u32;
        self.publish(name, None, value, syntax);
        SourceDocumentOutput {
            output,
            kind: SourceDocumentOutputKind::Program,
            visible,
        }
    }
}

pub(super) fn compile_ordered_documents(
    documents: &[CanonicalOrderedDocument<SchemaDraft>],
    catalog: Arc<mech_core::FunctionCatalog>,
    frontend: &CanonicalSourceFrontend,
) -> Result<CanonicalSourceProgram, SourceSemanticError> {
    let first = first_retained_root(documents.first().map(|root| &root.document))?;
    let anchor = SourceSemanticAnchor::for_node(first);
    let mut builder = SemanticBuilder::with_function_catalog(anchor, catalog)?;
    builder.imported_enum_qualifiers = frontend.imported_enum_qualifiers.clone();
    builder.ieee_intermediates = frontend.ieee_intermediates;
    let mut exports_by_root = BTreeMap::<usize, BTreeMap<String, OrderedRootExport>>::new();
    let mut constants = BTreeMap::new();
    let mut results = BTreeMap::new();
    let mut seen_identities = BTreeSet::new();
    let mut presentation = Vec::new();
    let mut ordered_root_scope = OrderedDocumentScope::default();
    let mut nominal_owners =
        BTreeMap::<Vec<String>, (Option<String>, mech_syntax::document::DocumentId)>::new();
    for (index, root) in documents.iter().enumerate() {
        let anchor = SourceSemanticAnchor::for_node(root.document.syntax());
        if !seen_identities.insert(root.identity) {
            return Err(internal(
                anchor,
                "ordered root identity is repeated".to_owned(),
            ));
        }
        // The IR arena is shared so dependency exports can remain live, but
        // every retained document owns an independent lexical/module scope.
        // Keeping the previous root's names here makes an ordinary definition
        // such as `value := ...` collide with the same local spelling in a
        // transitive dependency.
        builder.anchor = anchor;
        if root.publish_result {
            ordered_root_scope.activate(&mut builder);
        } else {
            OrderedDocumentScope::default().activate(&mut builder);
        }
        builder.active_functions.clear();
        builder.callable_bindings.clear();
        builder.document_bindings.clone_from(&builder.bindings);
        builder.active_recursive_outputs.clear();
        builder.retained_result_boundary = None;
        builder.retained_result = None;
        // Each retained root owns its callable imports and local definitions.
        // Shared graph values do not grant another root's function visibility.
        if index != 0 {
            builder.function_environment = Some(
                crate::FunctionEnvironment::from_catalog_defaults(
                    builder
                        .function_catalog
                        .as_ref()
                        .expect("ordered roots have a catalog"),
                )
                .map_err(|error| internal(anchor, error.display_message()))?,
            );
        }
        builder.local_functions.clear();
        builder.linked_source_functions.clear();
        builder.local_fsms.clear();
        builder.types = DocumentTypes::default();
        builder.resource_writes = root.resource_writes.clone();
        builder.resolved_source_modules = root.resolved_modules.clone();
        for schema in root.input_schemas.values() {
            schema.finalize_ref().map_err(|error| {
                internal(anchor, format!("invalid declared input schema: {error:?}"))
            })?;
        }
        builder.input_schema_overrides = root.input_schemas.clone();
        for (name, imported) in &root.imports {
            let binding = match imported {
                CanonicalOrderedImport::RootExport { root, name: export } => {
                    match exports_by_root.get(root).and_then(|exports| exports.get(export)) {
                        Some(OrderedRootExport::Value(binding)) => *binding,
                        Some(OrderedRootExport::Kind(schema)) => {
                            if builtin_kind_named(name).is_some()
                                || matches!(name.as_str(), "ix" | "index" | "id")
                            {
                                return Err(SourceSemanticError {
                                    code: "source-semantics/builtin-kind-declaration",
                                    message: format!("imported kind {name} collides with a builtin kind"),
                                    anchor,
                                });
                            }
                            // Carry the defining schema, including its dimension binders.
                            // Each annotation instantiates fresh dimensions in the caller.
                            builder.types.kinds.insert(name.clone(), schema.clone());
                            continue;
                        }
                        Some(OrderedRootExport::Function(function)) => {
                            builder.linked_source_functions.insert(name.clone(), function.clone());
                            continue;
                        }
                        None => return Err(internal(anchor,
                            format!("linked root {root} has no preceding export {export}"))),
                    }
                }
                CanonicalOrderedImport::Value(value) => {
                    let schemas = value
                        .schemas()
                        .ok_or_else(|| internal(anchor, "import has no schema owner".to_owned()))?;
                    let schema = schemas.get(value.schema()).ok_or_else(|| {
                        internal(anchor, "import schema is unavailable".to_owned())
                    })?;
                    let input_name = format!("root:{}/import:{name}", root.identity);
                    let ordinal = builder.inputs.len() as u32;
                    builder.inputs.push(PendingInput {
                        name: input_name.clone(),
                        schema: SchemaDraft {
                            body: schema
                                .closed_body(value.shape())
                                .map_err(|error| internal(anchor, format!("{error:?}")))?,
                            dimension_parameters: Box::new([]),
                        }
                        .into(),
                        anchor,
                    });
                    constants.insert(input_name, value.clone());
                    PendingBinding::Value(PendingValue::Input(ordinal))
                }
            };
            builder.bindings.insert(name.clone(), binding);
        }
        let mut units = Vec::new();
        let mut exports = Vec::new();
        collect_document_units(root.document.syntax(), &mut units, &mut exports)?;
        builder.checked_contexts = ContextRecords::for_document(&root.document, None, &units)?;
        if let Some(origin) = root.nominal_origin.as_ref() {
            let enum_declarations = document_types::enum_declarations(&units)?;
            for (relative_path, _) in nominal_keys_for_units(&units, &enum_declarations, origin)? {
                let path = origin
                    .segments()
                    .iter()
                    .cloned()
                    .chain(relative_path.iter().cloned())
                    .collect::<Vec<_>>();
                let defining_document = anchor.document;
                if let Some(previous) = nominal_owners.get(&path) {
                    if previous.0 != root.nominal_package_id || previous.1 != defining_document {
                        let declaration_anchor = enum_declarations
                            .iter()
                            .find(|(name, _)| relative_path.len() == 1 && relative_path[0] == *name)
                            .map_or(anchor, |(_, syntax)| SourceSemanticAnchor::for_node(syntax));
                        return Err(SourceSemanticError {
                            code: "source-semantics/ambiguous-nominal-declaration-v1",
                            message: format!(
                                "AmbiguousNominalDeclarationV1: {} has distinct defining sources",
                                path.join("/")
                            ),
                            anchor: declaration_anchor,
                        });
                    }
                } else {
                    nominal_owners.insert(
                        path.clone(),
                        (root.nominal_package_id.clone(), defining_document),
                    );
                }
            }
            for (name, syntax) in enum_declarations {
                let key = document_types::enum_nominal_key(origin, &name).map_err(|error| {
                    internal(
                        SourceSemanticAnchor::for_node(&syntax),
                        format!("invalid enum declaration path: {error:?}"),
                    )
                })?;
                builder.imported_enum_qualifiers.insert(key, name);
            }
        }
        builder.register_document_types(&units, root.nominal_origin.as_ref())?;
        let fallback_fsm_namespace;
        let fsm_namespace = if let Some(origin) = root.nominal_origin.as_ref() {
            origin.segments()
        } else {
            fallback_fsm_namespace = vec![format!("ordered-root-{}", root.identity)];
            &fallback_fsm_namespace
        };
        builder.register_document_fsms(&units, fsm_namespace)?;
        builder.register_document_names(&units, &root.resolved_modules)?;
        let mut bindings = builder.bindings.keys().cloned().collect();
        declare_document_inputs(&mut builder, &units, &mut bindings)?;
        declare_document_inline_inputs(&mut builder, &units, &bindings)?;
        let mut root_presentation = Vec::new();
        let last = compile_document_units(
            &mut builder,
            units,
            &bindings,
            &mut root_presentation,
            false,
        )?;
        let mut root_exports = BTreeMap::new();
        let mut function_scope = None;
        for export in exports {
            let name = builder.required(export.name(), export.syntax(), "an exported name")?;
            let name = node_text(name.syntax())?;
            let binding = if let Some(binding) = builder.bindings.get(&name).copied() {
                OrderedRootExport::Value(binding)
            } else if builder.local_functions.contains_key(&name) {
                let scope = function_scope.get_or_insert_with(|| {
                    Arc::new(LinkedSourceScope::capture(&builder, root.identity))
                });
                OrderedRootExport::Function(LinkedSourceFunction {
                    name: name.clone(),
                    scope: Arc::clone(scope),
                })
            } else if let Some(function) = builder.linked_source_functions.get(&name) {
                OrderedRootExport::Function(function.clone())
            } else if let Some(schema) = builder.types.kinds.get(&name) {
                OrderedRootExport::Kind(schema.clone())
            } else {
                return Err(internal(anchor, format!("ordered root exports undefined binding {name}")));
            };
            if root_exports.insert(name.clone(), binding).is_some() {
                return Err(internal(anchor, format!("ordered root exports {name} more than once")));
            }
        }
        if root.publish_result {
            let last = last.ok_or_else(|| {
                internal(
                    anchor,
                    "ordered root has no executable source unit".to_owned(),
                )
            })?;
            let name = ordered_result_name(root.identity, &last.syntax, |text| {
                builder.bindings.contains_key(text)
            })?;
            results.insert(root.identity, (name, last));
            presentation.push((root.identity, root_presentation));
        } else if last.is_none() && root_exports.is_empty() {
            return Err(internal(anchor, "ordered root has no executable source unit".to_owned()));
        }
        exports_by_root.insert(root.identity, root_exports);
        // Resource spellings are local to a document. Their graph input names
        // carry the root identity before the next root declares its contexts.
        for name in root.input_schemas.keys() {
            if let Some(input) = builder.input_by_name.remove(name) {
                builder.inputs[input as usize].name = ordered_input_name(root.identity, name);
            }
        }
        if root.publish_result {
            ordered_root_scope = OrderedDocumentScope::capture(&builder);
        }
    }
    // Constraints remain constraints; requested roots and visible document
    // slots alone become ordinary outputs.
    builder.outputs.clear();
    let mut output_bindings = Vec::new();
    for (_, (name, last)) in results {
        output_bindings.push(builder.publish_ordered_result(
            &name,
            last.value,
            &last.syntax,
            last.program_visible,
        ));
    }
    presentation.sort_by_key(|(identity, _)| *identity);
    for (_, root_presentation) in presentation {
        for (kind, value, owner) in source_order(root_presentation) {
            output_bindings.push(builder.publish_document_slot(kind, value, &owner, true));
        }
    }
    builder.order_document_state_writers();
    let mut program = builder.finish()?;
    program.document_outputs = output_bindings.into_boxed_slice();
    let constants = program
        .program
        .inputs
        .iter()
        .enumerate()
        .filter_map(|(ordinal, input)| {
            constants
                .get(&input.name)
                .map(|value| (ordinal as u32, value.clone()))
        })
        .collect::<Vec<_>>();
    program.bind_input_constants(&constants)
}
