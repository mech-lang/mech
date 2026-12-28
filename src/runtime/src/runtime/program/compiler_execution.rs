//! A detached source compilation owns the same artifact as bytecode activation.
use super::*;

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
use mech_engine::{
    CanonicalTypedModule,
    draft16::{Interface, Program},
};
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
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    fn collect_source_module(&self, document: &SourceDocument) -> MResult<CanonicalTypedModule> {
        Ok(canonical_frontend(document)
            .lower_typed_module(&document.document())
            .map_err(canonical_compilation_error)?
            .with_function_catalog(Arc::clone(&self.function_catalog)))
    }

    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    fn link_typed_modules(
        &self,
        document: &SourceDocument,
        root: Option<&ResolvedSource>,
        mut graph: TypedModuleLinker,
    ) -> MResult<(TypedModuleLinker, String)> {
        let module = self.collect_source_module(document)?;
        let name = root
            .and_then(|r| std::path::Path::new(&r.name).file_stem()?.to_str())
            .filter(|n| identifier(n).is_ok())
            .unwrap_or("main");
        let uri = root
            .map(|r| r.canonical_uri.as_str())
            .or_else(|| document.canonical_uri());
        if let Some(root) = root {
            self.retain_compilation_source(&root.canonical_uri, document, true);
        }
        graph.link(self, name, uri, module)?;
        Ok((graph, name.to_owned()))
    }

    /// Resolve imported contracts and specialize into the same semantic graph
    /// as local declarations. No artifact is constructed at this boundary.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) fn lower_linked_types(
        &self,
        document: &SourceDocument,
        root: Option<&ResolvedSource>,
    ) -> MResult<Option<(CanonicalSourceProgram, BTreeMap<String, u64>)>> {
        let mut graph = TypedModuleLinker::default();
        let uri = root
            .map(|r| r.canonical_uri.as_str())
            .or_else(|| document.canonical_uri());
        if !graph.requires_environment(self, document, uri, &mut BTreeSet::new())? {
            return Ok(None);
        }
        let (graph, entry) = self.link_typed_modules(document, root, graph)?;
        let program = canonical_frontend(document)
            .compile_checked_graph(
                &document.document(),
                &graph.program,
                &entry,
                Arc::clone(&self.function_catalog),
                self.graph_options,
            )
            .map_err(|e| canonical_compilation_error(e.to_string()))?;
        self.validate_canonical_planning_step_limit(&program)?;
        Ok(Some((program, graph.dependencies)))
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

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[derive(Default)]
struct TypedModuleLinker {
    active: BTreeSet<String>,
    resolved: BTreeMap<(Option<String>, String), ResolvedSource>,
    origins: BTreeMap<String, String>,
    dependencies: BTreeMap<String, u64>,
    interfaces: BTreeMap<String, Interface>,
    program: Program,
}
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
impl TypedModuleLinker {
    /// A caller may only mention an imported function. Discover its defining
    /// environment from canonical import declarations, without re-parsing the
    /// caller or resolving the same dependency again at specialization.
    fn requires_environment(
        &mut self,
        compiler: &ProgramCompilerView<'_>,
        document: &SourceDocument,
        uri: Option<&str>,
        visited: &mut BTreeSet<String>,
    ) -> MResult<bool> {
        if canonical_frontend(document).needs_type_environment(&document.document()) {
            return Ok(true);
        }
        if visited.len() >= 64 {
            return Err(canonical_compilation_error(
                "excessively deep import closure",
            ));
        }
        for declaration in document.index_with_diagnostics()?.root.program_imports() {
            if !import_may_resolve_source_dependency(&declaration)
                || import_requires_source_dependency(&declaration)
            {
                continue;
            }
            let dep = declaration
                .module
                .as_deref()
                .unwrap_or(&declaration.specifier);
            if dep.is_empty()
                || !dep.chars().all(|c| c.is_alphanumeric() || c == '-')
                || compiler.function_catalog.has_module(dep)
            {
                continue;
            }
            let Some(resolved) = self.dependency(compiler, dep, uri)? else {
                continue;
            };
            if visited.insert(resolved.canonical_uri.clone()) {
                let needs = self.requires_environment(
                    compiler,
                    retained_root(&resolved)?,
                    Some(&resolved.canonical_uri),
                    visited,
                )?;
                visited.remove(&resolved.canonical_uri);
                if needs {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn dependency(
        &mut self,
        compiler: &ProgramCompilerView<'_>,
        dep: &str,
        uri: Option<&str>,
    ) -> MResult<Option<ResolvedSource>> {
        let key = (uri.map(str::to_owned), dep.to_owned());
        if let Some(known) = self.resolved.get(&key) {
            return Ok(Some(known.clone()));
        }
        let request = SourceRequest::import(format!("./{dep}.mec"), uri);
        let Some(resolved) = compiler.source_resolver.resolve(&request)? else {
            return Ok(None);
        };
        let resolved = compiler.admit_resolved_source(resolved)?;
        self.resolved.insert(key, resolved.clone());
        Ok(Some(resolved))
    }

    fn link(
        &mut self,
        compiler: &ProgramCompilerView<'_>,
        name: &str,
        uri: Option<&str>,
        module: CanonicalTypedModule,
    ) -> MResult<()> {
        if self.active.len() >= 64 || !self.active.insert(name.to_owned()) {
            return Err(canonical_compilation_error(format!(
                "cyclic or excessively deep import at {name}"
            )));
        }
        let mut dependencies = vec![];
        for dep in module.dependencies().collect::<BTreeSet<_>>() {
            identifier(dep).map_err(canonical_compilation_error)?;
            if !dep.chars().all(|c| c.is_alphanumeric() || c == '-') {
                return Err(canonical_compilation_error(format!(
                    "invalid module selector {dep}"
                )));
            }
            let resolved = self.dependency(compiler, dep, uri)?.ok_or_else(|| {
                canonical_compilation_error(format!("unresolved import {dep} from {name}"))
            })?;
            if let Some(origin) = self.origins.get(dep) {
                if origin != &resolved.canonical_uri {
                    return Err(canonical_compilation_error(format!(
                        "conflicting origins for module {dep}"
                    )));
                }
            } else {
                let document = retained_root(&resolved)?;
                compiler.retain_compilation_source(&resolved.canonical_uri, document, false);
                self.dependencies.insert(
                    resolved.canonical_uri.clone(),
                    canonical_document_dependency_hash(document)?,
                );
                let dependency = compiler.collect_source_module(document)?;
                self.link(compiler, dep, Some(&resolved.canonical_uri), dependency)?;
                self.origins.insert(dep.into(), resolved.canonical_uri);
            }
            dependencies.push(self.interfaces[dep].clone());
        }
        let module = module
            .check(name, &dependencies)
            .map_err(canonical_compilation_error)?;
        let bytes = module
            .interface()
            .encode()
            .map_err(canonical_compilation_error)?;
        self.interfaces.insert(
            name.to_owned(),
            Interface::decode(&bytes).map_err(canonical_compilation_error)?,
        );
        self.program
            .link(module)
            .map_err(canonical_compilation_error)?;
        self.active.remove(name);
        Ok(())
    }
}
