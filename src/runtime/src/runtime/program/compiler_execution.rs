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

fn retained_root(root: &ResolvedSource) -> MResult<&SourceDocument> {
    root.source_document()
        .ok_or_else(|| canonical_compilation_error("canonical root has no retained document"))
}

impl ProgramCompilerView<'_> {
    /// Resolve one import in the caller's scope. A resolver can expose an
    /// exact virtual name or a sibling file. Only absence permits fallback.
    /// Keep admission and referrer identity in the cache key.
    pub(super) fn resolve_import(
        &self,
        declaration: &SourceImportDeclaration,
        uri: Option<&str>,
        ieee: bool,
        cache: &mut HashMap<SourceRequest, ResolvedSource>,
    ) -> MResult<Option<ResolvedSource>> {
        let request = source_request_for_import(declaration, uri);
        if let Some(resolved) = cache.get(&request) {
            return Ok(Some(resolved.clone()));
        }
        let mut resolved = self.source_resolver.resolve(&request)?;
        if resolved.is_none()
            && let Some(name) = declaration.module.as_deref()
            && request.specifier == name
            && !name.is_empty()
            && name.chars().all(|c| c.is_alphanumeric() || c == '-')
            && !self.function_catalog.has_module(name)
        {
            resolved = self
                .source_resolver
                .resolve(&SourceRequest::import(format!("./{name}.mec"), uri))?;
        }
        let Some(resolved) = resolved else {
            return Ok(None);
        };
        // The import cache belongs to one compilation. Apply the root's
        // arithmetic policy to a private copy, leaving resolver caches intact.
        let mut source = self.admit_resolved_source(resolved)?;
        source.source_document = source
            .source_document
            .map(|doc| doc.with_ieee_intermediates(ieee));
        cache.insert(request, source.clone());
        Ok(Some(source))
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

    /// A plain consumer may depend on a producer with a nominal kind.
    /// Resolve the reachable declarations before choosing graph emitters.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) fn lower_linked_types(
        &self,
        document: &SourceDocument,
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
            let module = self
                .frontend(doc)
                .with_imported_enum_qualifiers(context.enum_qualifiers()?)
                .check_module(
                    &doc.document(),
                    name,
                    &dependencies,
                    Some(Arc::clone(&self.function_catalog)),
                )
                .map_err(canonical_compilation_error)?;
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
        let source = self
            .frontend(document)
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
        super::super::super::limits::enforce_source_byte_limit(
            self.max_source_bytes,
            source.len() as u64,
        )?;
        self.compile_executable(&retained_compiler_document(source)?, interactive, None)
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
            None => self.canonical_document_artifact_with_projection(document, interactive)?,
        };
        Ok(ExecutableProgram {
            artifact: Arc::new(artifact),
            interactive,
        })
    }
}
