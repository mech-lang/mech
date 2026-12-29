//! A detached source compilation owns the same artifact as bytecode activation.
use super::*;

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
use mech_engine::draft16::{Interface, Program};
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
use mech_syntax::draft16::identifier;

pub struct ExecutableProgram {
    pub(in crate::runtime::program) artifact: Arc<ProgramArtifact>,
    pub(in crate::runtime::program) interactive: bool,
}

impl ProgramCompiler {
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

    /// Traverse retained module imports once. Preserve the resolved sources
    /// for value binding, callable linking and interface verification alike.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    fn collect_module_dependencies(
        &self,
        document: &SourceDocument,
        uri: Option<&str>,
        context: &mut CanonicalGraphCompilation<'_>,
        order: &mut Vec<(String, ResolvedSource, BTreeMap<String, String>)>,
    ) -> MResult<BTreeMap<String, String>> {
        let mut imports = BTreeMap::new();
        if context.active.len() >= 64 {
            return Err(canonical_compilation_error(
                "excessively deep import closure",
            ));
        }
        for declaration in document.index_with_diagnostics()?.root.program_imports() {
            let Some(name) = declaration.module.as_deref() else {
                continue;
            };
            if !import_may_resolve_source_dependency(&declaration)
                || self.function_catalog.has_module(name)
            {
                continue;
            }
            let Some(dep) = self.resolve_import(
                &declaration,
                uri,
                self.ieee_for(document),
                &mut context.resolved,
            )?
            else {
                continue;
            };
            imports.insert(name.to_owned(), dep.canonical_uri.clone());
            let child = retained_root(&dep)?;
            let id = &dep.canonical_uri;
            if context.active.contains(id) {
                return Err(canonical_compilation_error(format!(
                    "canonical source dependency cycle at {id}"
                )));
            }
            let hash = canonical_document_dependency_hash(child)?;
            if let Some(previous) = context.source_dependencies.insert(id.clone(), hash) {
                if previous != hash {
                    return Err(canonical_compilation_error(format!(
                        "canonical dependency {id} changed during compilation"
                    )));
                }
                continue;
            }
            context.active.push(id.clone());
            let dependencies = self.collect_module_dependencies(child, Some(id), context, order)?;
            context.active.pop();
            order.push((name.to_owned(), dep, dependencies));
        }
        Ok(imports)
    }

    /// A producer may need a host schema before its interface can be
    /// checked. First reject unavailable imports throughout the closure.
    /// This pass grants nothing. The decoded interfaces still decide roles,
    /// constructor visibility, renames and signature compatibility.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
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
            let Some(name) = declaration.module.as_deref() else {
                return Err(canonical_compilation_error(format!(
                    "unsupported checked import {}",
                    declaration.specifier
                )));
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
            let published = imports
                .get(name)
                .and_then(|uri| exports.get(uri.as_str()))
                .ok_or_else(|| canonical_compilation_error(format!("missing module for {name}")))?;
            if let Some(item) = declaration.item {
                let selector = item.replace('⟨', "<").replace('⟩', ">");
                // A public constructor also publishes its kind. The converse
                // is false. Do not infer a value export from a bracketed name.
                let kind = selector.strip_prefix('<').and_then(|s| s.strip_suffix('>'));
                if !published.contains(&selector) && !kind.is_some_and(|k| published.contains(k)) {
                    return Err(canonical_compilation_error(format!(
                        "missing export {selector} from {name}"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Only an omitted host payload needs inference. Resolve all lexical
    /// grants first, using the same occurrence walk as ordinary source. Never
    /// sample a declaration alone, a write, or a consuming input.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    fn checked_read_schema(
        &self,
        doc: &SourceDocument,
        reads: &mut Option<BTreeMap<String, ExecutionResourceRequest>>,
        context: &mut CanonicalGraphCompilation<'_>,
        provider: &str,
        path: &str,
    ) -> MResult<Option<(String, mech_core::BuiltinScalarKind)>> {
        let reads = match reads {
            Some(reads) => reads,
            None => {
                let (_, requests, _, _) = self.canonical_document_resources_with_read_planner(
                    &mut self.frontend(doc),
                    &doc.index_with_diagnostics()?.root,
                    &doc.document(),
                    |_| Ok(None),
                )?;
                reads.insert(requests)
            }
        };
        self.checked_observation_schema(reads, &mut context.checked_reads, provider, path)
    }

    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) fn checked_observation_schema(
        &self,
        reads: &BTreeMap<String, ExecutionResourceRequest>,
        planned: &mut BTreeMap<ExecutionResourceRequest, Value>,
        provider: &str,
        path: &str,
    ) -> MResult<Option<(String, mech_core::BuiltinScalarKind)>> {
        let Some(request) = reads
            .values()
            .find(|r| r.base_uri == provider && r.path == path)
        else {
            return Ok(None);
        };
        let value = self.checked_observation_value(planned, request)?;
        let schema = canonical_planned_read_schema(value)?;
        let scalar = mech_core::BuiltinScalarKind::from_schema_body(&schema.body)
            .filter(|_| schema.dimension_parameters.is_empty())
            .ok_or_else(|| {
                canonical_compilation_error(format!(
                    "observation {provider}/{path} requires an explicit payload kind"
                ))
            })?;
        Ok(Some((request.context_name.clone(), scalar)))
    }

    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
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

    /// A plain consumer may depend on a producer with a nominal kind.
    /// Resolve the reachable declarations before choosing graph emitters.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) fn lower_linked_types(
        &self,
        document: &SourceDocument,
        frontend: &CanonicalSourceFrontend,
        root: Option<&ResolvedSource>,
        context: &mut CanonicalGraphCompilation<'_>,
    ) -> MResult<Option<CanonicalSourceProgram>> {
        let uri = root
            .map(|r| r.canonical_uri.as_str())
            .or_else(|| document.canonical_uri());
        let mut order = Vec::new();
        if let Some(uri) = uri {
            context.active.push(uri.to_owned());
        }
        let imports = self.collect_module_dependencies(document, uri, context, &mut order);
        if uri.is_some() {
            context.active.pop();
        }
        let imports = imports?;
        let needs_types =
            |doc: &SourceDocument| canonical_frontend(doc).needs_type_environment(&doc.document());
        if !needs_types(document)
            && !order
                .iter()
                .any(|(_, dep, _)| dep.source_document().is_some_and(needs_types))
        {
            return Ok(None);
        }
        let entry = root
            .and_then(|r| std::path::Path::new(&r.name).file_stem()?.to_str())
            .filter(|n| identifier(n).is_ok())
            .unwrap_or("main");
        // Entry imports are checked before its own context declarations.
        // Only a dependency's schema lookup can get ahead of a later import.
        let mut before_producer_read = Some(|| {
            let mut exports = BTreeMap::new();
            for (_, dependency, selected) in &order {
                let index = retained_root(dependency)?.index_with_diagnostics()?;
                self.preflight_linked_imports(&index.root, selected, &exports)?;
                exports.insert(
                    dependency.canonical_uri.as_str(),
                    index
                        .root
                        .program_exports()
                        .into_iter()
                        .map(|e| e.name)
                        .collect(),
                );
            }
            self.preflight_linked_imports(
                &document.index_with_diagnostics()?.root,
                &imports,
                &exports,
            )
        });
        let mut program = Program::default();
        let mut interfaces: BTreeMap<String, Interface> = BTreeMap::new();
        let mut link = |name: &str,
                        doc: &SourceDocument,
                        uri: Option<&str>,
                        selected: &BTreeMap<String, String>|
         -> MResult<()> {
            let mut dependencies = Vec::new();
            for (dep, id) in selected {
                let producer = interfaces.get(id).ok_or_else(|| {
                    canonical_compilation_error(format!("unresolved import {dep} from {name}"))
                })?;
                if &producer.module != dep {
                    return Err(canonical_compilation_error(format!(
                        "conflicting names for module {id}: {} and {dep}",
                        producer.module
                    )));
                }
                dependencies.push(producer.clone());
            }
            let mut reads = None;
            let mut planning_error = None;
            let module = self
                .frontend(doc)
                .with_imported_enum_qualifiers(context.enum_qualifiers()?)
                .check_module_with_read_schemas(
                    &doc.document(),
                    name,
                    &dependencies,
                    Some(Arc::clone(&self.function_catalog)),
                    |provider, path| {
                        let admission = if uri.is_some()
                            && let Some(check) = before_producer_read.take()
                        {
                            check()
                        } else {
                            Ok(())
                        };
                        admission
                            .and_then(|()| {
                                self.checked_read_schema(doc, &mut reads, context, provider, path)
                            })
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
            self.register_nominal_paths(doc, context, module.nominal_paths())?;
            if let Some(uri) = uri {
                let bytes = module
                    .interface()
                    .encode()
                    .map_err(canonical_compilation_error)?;
                interfaces.insert(
                    uri.to_owned(),
                    Interface::decode(&bytes).map_err(canonical_compilation_error)?,
                );
            }
            program.link(module).map_err(canonical_compilation_error)
        };
        for (name, dep, selected) in &order {
            let doc = retained_root(dep)?;
            self.retain_compilation_source(&dep.canonical_uri, doc, false);
            link(name, doc, Some(&dep.canonical_uri), selected)?;
        }
        if let Some(uri) = uri {
            self.retain_compilation_source(uri, document, true);
        }
        link(entry, document, None, &imports)?;
        let source = frontend
            .compile_checked_graph(
                &document.document(),
                &program,
                entry,
                Arc::clone(&self.function_catalog),
                self.graph_options,
            )
            .map_err(|e| canonical_compilation_error(e.to_string()))?;
        self.validate_canonical_planning_step_limit(&source)?;
        Ok(Some(source))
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
