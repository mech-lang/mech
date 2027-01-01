//! A detached source compilation owns the same artifact as bytecode activation.
use super::*;

use mech_engine::draft16::{
    FileImport, Interface, LinkedModuleImports, ModuleImports, ModuleScope, Program,
};
use mech_syntax::draft16::identifier;

impl DocumentUnit {
    fn require_declaration_dependency(&self, name: &str) -> MResult<()> {
        use mech_syntax::document::SyntaxKind;
        if self
            .index
            .root
            .program_imports()
            .iter()
            .any(|import| matches!(&import.alias, Some(SourceImportAlias::Context(_))))
            || self.document.document().root_scope_nodes().any(|node| {
                matches!(
                    node.kind(),
                    SyntaxKind::ActivationScope | SyntaxKind::ContextDeclaration
                )
            })
        {
            return Err(canonical_compilation_error(format!(
                "ordered dependency {name} requires live top-level evaluation"
            )));
        }
        Ok(())
    }

    pub(super) fn entry_name(&self) -> &str {
        self.source
            .as_ref()
            .and_then(|r| std::path::Path::new(&r.name).file_stem()?.to_str())
            .filter(|n| identifier(n).is_ok())
            .unwrap_or("main")
    }
}

impl ResolvedDocuments {
    /// Before planning a schema, prove a path of selected value exports
    /// from a requested root. Merely importing a callable or kind does not
    /// authorize its defining document to run a hidden turn. The linked
    /// interfaces still determine the actual edges used for emission.
    fn preflight_ordered_dependencies(&self, names: &BTreeMap<usize, String>) -> MResult<()> {
        if self.units.len() == self.requested {
            return Ok(());
        }
        // Walk producer first so a re-export retains the role of the
        // original declaration, including when it is renamed.
        let mut exports = vec![BTreeSet::<String>::new(); self.units.len()];
        let mut edges = vec![BTreeSet::new(); self.units.len()];
        for &id in &self.order {
            let unit = &self.units[id];
            let mut values = canonical_frontend(&unit.document)
                .declared_root_values(&unit.document.document())
                .map_err(|error| canonical_compilation_error(error.to_string()))?;
            let mut selected = BTreeMap::new();
            for (declaration, target) in &unit.imports {
                // Only a uniquely bound value may make a hidden producer
                // live. Repeated selections of the same origin are valid.
                // Leave callable re-exports to the decoded interfaces.
                if let crate::resolver::SourceImportKind::Single { name } = &declaration.kind
                    && let Some(local) = declaration.selected_binding(name)
                {
                    let value = exports[*target].contains(name);
                    if let Some((owner, key, prior_value)) =
                        selected.insert(local.clone(), (*target, name, value))
                        && (value || prior_value)
                        && (owner, key) != (*target, name)
                    {
                        return Err(canonical_compilation_error(format!(
                            "conflicting imports for {local}"
                        )));
                    }
                }
                for export in &exports[*target] {
                    if let Some(binding) = declaration.selected_binding(export) {
                        values.insert(binding);
                        edges[id].insert(*target);
                    }
                }
            }
            exports[id] = unit
                .index
                .root
                .program_exports()
                .into_iter()
                .map(|export| export.name)
                .filter(|name| values.contains(name))
                .collect();
        }
        let mut live: BTreeSet<_> = (0..self.requested).collect();
        for &id in self.order.iter().rev() {
            if live.contains(&id) {
                live.extend(edges[id].iter().copied());
            } else {
                self.units[id].require_declaration_dependency(&names[&id])?;
            }
        }
        Ok(())
    }
}

pub struct ExecutableProgram {
    pub(in crate::runtime::program) artifact: Arc<ProgramArtifact>,
    pub(in crate::runtime::program) interactive: bool,
}

impl ProgramCompiler {
    /// Emit a program already checked and linked against public interfaces.
    /// The caller supplies dependency order and the retained source identities.
    /// There is no planning snapshot: all provider schemas must be explicit.
    /// Contract resolution and loader admission remain independent.
    pub fn compile_linked_artifact(
        &self,
        roots: &[(usize, &str, &SourceDocument)],
        requested: usize,
        program: &Program,
    ) -> MResult<ProgramArtifactCompilationProduct> {
        let view = self.view();
        let root = roots.iter().find(|(id, ..)| *id == 0)
            .ok_or_else(|| canonical_compilation_error("missing requested source"))?;
        let frontend = view.frontend(root.2);
        let mut retained = Vec::with_capacity(roots.len());
        for &(id, name, doc) in roots {
            super::super::super::limits::enforce_source_byte_limit(
                view.max_source_bytes,
                u64::from(doc.source().byte_len().0),
            )?;
            doc.index_with_diagnostics()?;
            if view.ieee_for(doc) != view.ieee_for(root.2) {
                return Err(canonical_compilation_error("inconsistent float policy"));
            }
            retained.push((id, name, doc.document()));
        }
        let graph = view.emit_linked(&frontend, &retained, requested, program)?;
        view.validate_canonical_planning_step_limit(&graph)?;
        let (artifact, _) = view.finish_source_artifact(&graph, 0, CanonicalGraphCompilation::new(None))?;
        Ok(ProgramArtifactCompilationProduct::from_artifact(artifact))
    }

    /// Compile the same product as runtime source loading without activating it.
    pub fn compile_executable(
        &self,
        document: &SourceDocument,
        interactive: bool,
    ) -> MResult<ExecutableProgram> {
        self.view().compile_executable(document, interactive, None)
    }

    pub fn compile_root_executable(
        &self,
        root: ResolvedSource,
        interactive: bool,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ExecutableProgram> {
        self.view()
            .compile_root_executable(root, interactive, options)
    }
}

impl ProgramCompilerView<'_> {
    /// An exact request and a sibling file are separate observations. Remember
    /// absence for this compilation too, so a later consumer cannot change
    /// the choice of module. A fresh compilation starts with an empty cache.
    fn admitted_import(
        &self,
        request: SourceRequest,
        ieee: bool,
        cache: &mut ImportCache,
    ) -> MResult<Option<ResolvedSource>> {
        use std::collections::hash_map::Entry;
        Ok(match cache.entry(request) {
            Entry::Occupied(entry) => entry.get().clone(),
            Entry::Vacant(entry) => {
                let source = self
                    .source_resolver
                    .resolve(entry.key())?
                    .map(|source| self.admit_resolved_source(source))
                    .transpose()?
                    .map(|mut source| {
                        source.source_document = source
                            .source_document
                            .map(|doc| doc.with_ieee_intermediates(ieee));
                        source
                    });
                entry.insert(source).clone()
            }
        })
    }

    pub(super) fn resolve_import(
        &self,
        declaration: &SourceImportDeclaration,
        uri: Option<&str>,
        ieee: bool,
        cache: &mut ImportCache,
    ) -> MResult<Option<ResolvedSource>> {
        let request = source_request_for_import(declaration, uri);
        let mut resolved = self.admitted_import(request.clone(), ieee, cache)?;
        if resolved.is_none()
            && let Some(name) = declaration.module.as_deref()
            && request.specifier == name
            && !name.is_empty()
            && name.chars().all(|c| c.is_alphanumeric() || c == '-')
            && !self.function_catalog.has_module(name)
        {
            resolved = self.admitted_import(
                SourceRequest::import(format!("./{name}.mec"), uri),
                ieee,
                cache,
            )?;
        }
        if resolved.is_none()
            && let Some(uri) = uri
            && import_requires_source_dependency(declaration)
        {
            return Err(MechError::new(
                RuntimeModuleDependencyMissingError {
                    module: uri.to_owned(),
                    specifier: request.specifier,
                    referrer: request.referrer,
                },
                None,
            ));
        }
        Ok(resolved)
    }

    /// A group retains its written root, while each selected source uses
    /// the producer and leaf already classified by the resolver.
    fn nested_selector(declaration: &SourceImportDeclaration) -> Option<(&str, &str)> {
        let root = declaration.module.as_deref()?;
        let crate::resolver::SourceImportKind::Single { name } = &declaration.kind else {
            return None;
        };
        (declaration.item.is_some() && root != declaration.specifier)
            .then_some((declaration.specifier.as_str(), name.as_str()))
    }

    /// A public constructor also publishes its kind. The converse is false.
    /// Never infer a value export from a bracketed name.
    fn require_named_export(
        name: &str,
        item: &str,
        published: &BTreeSet<String>,
    ) -> MResult<String> {
        let selector = item.replace('⟨', "<").replace('⟩', ">");
        let kind = selector.strip_prefix('<').and_then(|s| s.strip_suffix('>'));
        if !published.contains(&selector) && !kind.is_some_and(|k| published.contains(k)) {
            return Err(canonical_compilation_error(format!(
                "missing export {selector} from {name}"
            )));
        }
        Ok(selector)
    }

    /// A producer may need a host schema before its interface can be
    /// checked. First reject unavailable imports throughout the closure.
    /// This pass grants nothing. The decoded interfaces still decide roles,
    /// constructor visibility, renames and signature compatibility.
    fn preflight_linked_imports(
        &self,
        index: &SourceIndex,
        imports: &BTreeMap<String, String>,
        exports: &BTreeMap<&str, BTreeSet<String>>,
    ) -> MResult<()> {
        for declaration in index.program_imports() {
            if !import_may_resolve_source_dependency(&declaration) {
                continue;
            }
            // Explicit file selectors were resolved against the retained
            // dependency graph before any module could ask for a schema.
            let Some(name) = declaration.module.as_deref() else {
                continue;
            };
            if self.function_catalog.has_module(name) {
                if let Some(item) = declaration.item.as_deref()
                    && self.function_catalog.module_export(name, item).is_none()
                {
                    return Err(canonical_compilation_error(format!(
                        "module {name} has no function {item}"
                    )));
                }
                continue;
            }
            let (name, item) = match Self::nested_selector(&declaration) {
                Some((owner, leaf)) => (owner, Some(leaf)),
                None => (name, declaration.item.as_deref()),
            };
            let published = imports
                .get(name)
                .and_then(|uri| exports.get(uri.as_str()))
                .ok_or_else(|| canonical_compilation_error(format!("missing module for {name}")))?;
            if let Some(item) = item {
                let selector = Self::require_named_export(name, item, published)?;
                if let Some(SourceImportAlias::Value(alias)) = &declaration.alias {
                    let alias = alias.replace('⟨', "<").replace('⟩', ">");
                    mech_engine::draft16::Module::check_selector_alias(&selector, &alias)
                        .map_err(canonical_compilation_error)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn checked_observation_schema(
        &self,
        reads: &BTreeMap<String, ExecutionResourceRequest>,
        planned: &mut BTreeMap<ExecutionResourceRequest, Value>,
        provider: &str,
        path: &str,
    ) -> MResult<Option<(String, mech_core::SchemaDraft)>> {
        let Some(request) = reads
            .values()
            .find(|r| r.base_uri == provider && r.path == path)
        else {
            return Ok(None);
        };
        let value = self.checked_observation_value(planned, request)?;
        let schema = canonical_planned_read_schema(value)?;
        let scalar = |body: &mech_core::SchemaBody| {
            matches!(body, mech_core::SchemaBody::Index)
                || mech_core::BuiltinScalarKind::from_schema_body(body).is_some()
        };
        let supported = match &schema.body {
            mech_core::SchemaBody::Matrix {
                element,
                dimensions,
            } => dimensions.len() == 2 && scalar(element),
            body => schema.dimension_parameters.is_empty() && scalar(body),
        };
        if !supported {
            return Err(canonical_compilation_error(format!(
                "observation {provider}/{path} requires an explicit payload kind"
            )));
        }
        Ok(Some((request.context_name.clone(), schema)))
    }

    pub(super) fn checked_observation_value<'p>(
        &self,
        planned: &'p mut BTreeMap<ExecutionResourceRequest, Value>,
        request: &ExecutionResourceRequest,
    ) -> MResult<&'p Value> {
        let value = match planned.entry(request.clone()) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let value = self
                    .resources
                    .plan_read(RuntimeResourceReadRequest {
                        base_uri: request.base_uri.clone(),
                        path: request.path.clone(),
                        context_name: request.context_name.clone(),
                    })
                    .map_err(classify_source_planning)?;
                entry.insert(value)
            }
        };
        Ok(value)
    }

    /// Check declarations in dependency order against the retained imports.
    /// A schema supplied by a provider is needed only for an unannotated read.
    /// Before the first such lookup, check imports and lexical grants across
    /// the entire closure, including documents later in the worklist.
    pub(super) fn check_source_modules(
        &self,
        documents: &ResolvedDocuments,
        frontend: &CanonicalSourceFrontend,
        context: &mut CanonicalGraphCompilation<'_>,
        ordered: bool,
    ) -> MResult<CanonicalSourceProgram> {
        let mut names = BTreeMap::new();
        let mut imports = Vec::with_capacity(documents.units.len());
        let mut files = Vec::with_capacity(documents.units.len());
        let mut nested = Vec::with_capacity(documents.units.len());
        for unit in &documents.units {
            let mut selected = BTreeMap::new();
            let mut resolved = Vec::new();
            let mut targets = Vec::new();
            let mut selectors = Vec::new();
            for (declaration, target) in &unit.imports {
                let Some(name) = declaration.module.as_deref() else {
                    let producer = &documents.units[*target];
                    let slot = resolved.len();
                    let uri = producer.owner().canonical_uri.clone();
                    let exports = producer
                        .index
                        .root
                        .program_exports()
                        .into_iter()
                        .map(|export| (export.name.clone(), (slot, export.name)))
                        .collect();
                    resolved.push(crate::resolver::CanonicalResolvedImport {
                        declaration: declaration.clone(),
                        canonical_uri: uri.clone(),
                        exports,
                    });
                    targets.push((uri, BTreeMap::new()));
                    continue;
                };
                let producer = &documents.units[*target];
                let uri = producer.owner().canonical_uri.as_str();
                let name = if let Some((owner, leaf)) = Self::nested_selector(declaration) {
                    // Keep each occurrence. Binding repeated names depends on
                    // role and origin in the decoded interface, not spelling.
                    let published = producer
                        .index
                        .root
                        .program_exports()
                        .into_iter()
                        .map(|e| e.name)
                        .collect();
                    let key = Self::require_named_export(owner, leaf, &published)?;
                    let local = match &declaration.alias {
                        Some(SourceImportAlias::Value(alias)) => {
                            alias.replace('⟨', "<").replace('⟩', ">")
                        }
                        _ => key.clone(),
                    };
                    selectors.push((uri.to_owned(), BTreeMap::from([(local, key)])));
                    owner
                } else {
                    name
                };
                if let Some(other) = names.insert(*target, name.to_owned())
                    && other != name
                {
                    return Err(canonical_compilation_error(format!(
                        "conflicting names for module {uri}: {other} and {name}"
                    )));
                }
                if let Some(other) = selected.insert(name.to_owned(), uri.to_owned())
                    && other != uri
                {
                    return Err(canonical_compilation_error(format!(
                        "conflicting sources for module {name}"
                    )));
                }
            }
            // A file stem is a local qualifier. The URI attached to the
            // original occurrence, including its referrer, selects the owner.
            let bindings = crate::resolver::canonical_import_values(
                &unit.index.root,
                &crate::resolver::SourceScope::Program,
                &resolved,
            )
            .map_err(|e| canonical_compilation_error(e.to_string()))?;
            for (local, (slot, key)) in bindings {
                targets[slot].1.insert(local, key);
            }
            files.push(targets);
            nested.push(selectors);
            imports.push(selected);
        }
        // Imports own their public names. A file stem is only a preferred
        // private key for an otherwise unnamed root, never its identity.
        let mut used = names.values().cloned().collect::<BTreeSet<_>>();
        let mut next = 0;
        for id in 0..documents.units.len() {
            names.entry(id).or_insert_with(|| {
                let mut key = documents.units[id].entry_name().to_owned();
                while !used.insert(key.clone()) {
                    key = format!("root-{next}");
                    next += 1;
                }
                key
            });
        }
        // A single rooted program can publish ordered results without
        // imposing the declaration-only rule for extra dependencies.
        let multiple = documents.requested > 1;
        let mut roots = Vec::with_capacity(documents.units.len());
        let mut prior = None;
        let reads = std::cell::OnceCell::new();
        let mut program = Program::default();
        let mut interfaces: BTreeMap<&str, Interface> = BTreeMap::new();
        for &id in &documents.order {
            let unit = &documents.units[id];
            let doc = &unit.document;
            let name = names[&id].as_str();
            let dependencies = imports[id]
                .iter()
                .map(|(dep, uri)| {
                    interfaces.get(uri.as_str()).cloned().ok_or_else(|| {
                        canonical_compilation_error(format!("unresolved import {dep} from {name}"))
                    })
                })
                .collect::<MResult<Vec<_>>>()?;
            let mut compiler = self
                .frontend(doc)
                .with_imported_enum_qualifiers(context.enum_qualifiers()?);
            self.materialize_inline_context_imports(
                &unit.index.root.program_imports(),
                &mut compiler,
                None,
            )?;
            // Validate the entire closure before planning the first sample.
            // Unused imports can require a view but never a live host read.
            let admit = || {
                reads
                    .get_or_init(|| -> MResult<_> {
                        if multiple || id >= documents.requested {
                            let mut exports = BTreeMap::new();
                            for &index in &documents.order {
                                let source = &documents.units[index];
                                self.preflight_linked_imports(
                                    &source.index.root,
                                    &imports[index],
                                    &exports,
                                )?;
                                if let Some(uri) = source.uri() {
                                    exports.insert(
                                        uri,
                                        source
                                            .index
                                            .root
                                            .program_exports()
                                            .into_iter()
                                            .map(|e| e.name)
                                            .collect(),
                                    );
                                }
                            }
                        }
                        if multiple {
                            documents.preflight_ordered_dependencies(&names)?;
                        }
                        let admitted = documents
                            .units
                            .iter()
                            .map(|source| {
                                self.canonical_document_requests(
                                    &mut self.frontend(&source.document),
                                    &source.index.root,
                                    &source.document.document(),
                                )
                                .map(|requests| requests.reads)
                            })
                            .collect::<MResult<Vec<_>>>()?;
                        Ok(admitted)
                    })
                    .as_ref()
                    .map_err(Clone::clone)
            };
            if compiler.has_imported_reads() {
                compiler.resolve_imported_read_paths(&admit()?[id]);
            }
            let mut planning_error = None;
            let mut resolve = |provider: &str, path: &str| {
                let mut lookup = || -> MResult<_> {
                    let requests = admit()?;
                    self.checked_observation_schema(
                        &requests[id],
                        &mut context.checked_reads,
                        provider,
                        path,
                    )
                };
                lookup().map_err(|error| {
                    let message = error.display_message();
                    planning_error = Some(error);
                    message
                })
            };
            let catalog = Some(Arc::clone(&self.function_catalog));
            // Only caller roots contribute outputs and lexical values.
            // Dependencies are checked in a fresh scope.
            // The dependency order controls evaluation. The request index
            // controls output placement even if a later request runs first.
            let previous = if id < documents.requested {
                let previous = prior.and_then(|key: &str| program.module(key));
                prior = Some(name);
                previous
            } else {
                None
            };
            roots.push((id, name, doc.document()));
            let bind = |(uri, bindings): (String, BTreeMap<String, String>)| {
                let interface = interfaces.get(uri.as_str()).ok_or_else(|| {
                    canonical_compilation_error(format!("unresolved import {uri} from {name}"))
                })?;
                Ok(FileImport {
                    interface,
                    bindings,
                })
            };
            let files = std::mem::take(&mut files[id])
                .into_iter()
                .map(bind)
                .collect::<MResult<Vec<_>>>()?;
            let selectors = std::mem::take(&mut nested[id])
                .into_iter()
                .map(bind)
                .collect::<MResult<Vec<_>>>()?;
            let scope = if ordered && id < documents.requested {
                ModuleScope::Ordered(previous)
            } else {
                ModuleScope::Independent
            };
            let module = compiler
                .check_resolved_module_with_selectors(
                    &doc.document(),
                    name,
                    LinkedModuleImports {
                        imports: ModuleImports {
                            named: &dependencies,
                            files,
                        },
                        nested: selectors,
                    },
                    catalog,
                    scope,
                    &mut resolve,
                )
                .map_err(|error| {
                    planning_error.unwrap_or_else(|| source_compilation_error(error))
                })?;
            self.register_nominal_paths(doc, context, module.nominal_paths())?;
            if multiple || id >= documents.requested {
                let bytes = module
                    .interface()
                    .encode()
                    .map_err(canonical_compilation_error)?;
                interfaces.insert(
                    unit.owner().canonical_uri.as_str(),
                    Interface::decode(&bytes).map_err(canonical_compilation_error)?,
                );
            }
            program.link(module).map_err(source_compilation_error)?;
        }
        self.emit_linked(frontend, &roots, documents.requested, &program)
    }

    fn emit_linked(
        &self,
        frontend: &CanonicalSourceFrontend,
        roots: &[(usize, &str, mech_syntax::document::DocumentSyntax)],
        requested: usize,
        program: &Program,
    ) -> MResult<CanonicalSourceProgram> {
        frontend
            .compile_resolved_sources(
                roots,
                requested,
                program,
                Arc::clone(&self.function_catalog),
                self.graph_options,
            )
            .map_err(source_compilation_error)
    }

    pub(in crate::runtime::program) fn compile_inline_executable(
        &self,
        source: &str,
        interactive: bool,
    ) -> MResult<ExecutableProgram> {
        self.compile_executable(&self.admit_inline_source(source)?, interactive, None)
    }

    pub(in crate::runtime::program) fn compile_root_executable(
        &self,
        root: ResolvedSource,
        interactive: bool,
        options: ModuleBuildOptions<'_>,
    ) -> MResult<ExecutableProgram> {
        let resolved = self.admit_resolved_source(root)?;
        self.compile_executable(
            retained_root(&resolved)?,
            interactive,
            Some((&resolved, options)),
        )
    }

    pub(in crate::runtime::program) fn compile_executable(
        &self,
        document: &SourceDocument,
        interactive: bool,
        root: Option<(&ResolvedSource, ModuleBuildOptions<'_>)>,
    ) -> MResult<ExecutableProgram> {
        super::super::super::limits::enforce_source_byte_limit(
            self.max_source_bytes,
            u64::from(document.source().byte_len().0),
        )?;
        document.index_with_diagnostics()?;
        let artifact = match root {
            Some((r, options)) => {
                self.compile_canonical_resolved_root_artifact(
                    r.clone(),
                    interactive,
                    Some(options),
                )?
                .0
            }
            None => self.compile_document_parts(document, interactive)?.0,
        };
        Ok(ExecutableProgram {
            artifact: Arc::new(artifact),
            interactive,
        })
    }
}
