//! Immediate execution products of the resident source compiler. The
//! bytecode v1 codec cannot encode a replaceable callback or typed view.
//! Never discard these obligations to produce an ordinary artifact.
use super::*;

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
use mech_engine::{
    CanonicalTypedModule,
    draft16::{Interface, Program},
};
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
use mech_syntax::draft16::identifier;

pub struct ExecutableProgram(
    pub(in crate::runtime::program) Plan,
    pub(in crate::runtime::program) bool,
);
pub(in crate::runtime::program) enum Plan {
    Artifact(Arc<ProgramArtifact>),
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    Reference {
        program: Box<Program>,
        entry: String,
    },
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
impl ExecutableProgram {
    /// Adopt a dependency-ordered set of checked modules. Activation still
    /// requires the receiving runtime's provider schemas and live grants.
    pub fn from_linked_modules(program: Program, entry: &str) -> MResult<Self> {
        if program.module(entry).is_none() {
            return Err(canonical_compilation_error("missing entry module"));
        }
        Ok(Self(
            Plan::Reference {
                program: Box::new(program),
                entry: entry.to_owned(),
            },
            false,
        ))
    }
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
    fn link_typed_modules(
        &self,
        document: &SourceDocument,
        root: Option<&ResolvedSource>,
    ) -> MResult<(Graph, String)> {
        let module = canonical_frontend(document)
            .lower_typed_module(&document.document())
            .map_err(canonical_compilation_error)?;
        let name = root
            .and_then(|r| std::path::Path::new(&r.name).file_stem()?.to_str())
            .filter(|n| identifier(n).is_ok())
            .unwrap_or("main");
        let mut graph = Graph::default();
        let uri = root
            .map(|r| r.canonical_uri.as_str())
            .or_else(|| document.canonical_uri());
        if let Some(root) = root {
            self.retain_compilation_source(&root.canonical_uri, document, true);
        }
        graph.link(self, name, uri, module)?;
        Ok((graph, name.to_owned()))
    }

    /// Specialize a closed typed call graph before artifact selection. No
    /// lexical interpreter or serialized module is installed in the result.
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    pub(super) fn lower_draft16_calls(
        &self,
        document: &SourceDocument,
        root: Option<&ResolvedSource>,
    ) -> MResult<Option<(ProgramArtifact, BTreeMap<String, u64>)>> {
        if self.source_mode != super::super::SourceMode::Draft16
            || !mech_syntax::draft16::uses_extensions(&document.document())
        {
            return Ok(None);
        }
        let (graph, entry) = self.link_typed_modules(document, root)?;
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
        let artifact = program.compile_artifact_with_external_contracts(
            &ResidentExternalContractResolver::new(self.resources),
        )?;
        if Self::has_canonical_resource_write(&program) {
            self.preflight_canonical_artifact(&artifact, 0)?;
        }
        Ok(Some((artifact, graph.dependencies)))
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
        #[cfg(all(feature = "compiler", not(feature = "no_std")))]
        if self.source_mode == super::super::SourceMode::Reference {
            let (graph, entry) =
                self.link_typed_modules(document, root.as_ref().map(|(r, _)| *r))?;
            return ExecutableProgram::from_linked_modules(graph.program, &entry);
        }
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
        Ok(ExecutableProgram(
            Plan::Artifact(Arc::new(artifact)),
            interactive,
        ))
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
#[derive(Default)]
struct Graph {
    active: BTreeSet<String>,
    origins: BTreeMap<String, String>,
    dependencies: BTreeMap<String, u64>,
    interfaces: BTreeMap<String, Interface>,
    program: Program,
}
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
impl Graph {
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
            let request = SourceRequest::import(format!("./{dep}.mec"), uri);
            let resolved = compiler.source_resolver.resolve(&request)?.ok_or_else(|| {
                canonical_compilation_error(format!("unresolved import {dep} from {name}"))
            })?;
            if let Some(origin) = self.origins.get(dep) {
                if origin != &resolved.canonical_uri {
                    return Err(canonical_compilation_error(format!(
                        "conflicting origins for module {dep}"
                    )));
                }
            } else {
                let resolved = compiler.admit_resolved_source(resolved)?;
                let document = retained_root(&resolved)?;
                compiler.retain_compilation_source(&resolved.canonical_uri, document, false);
                self.dependencies.insert(
                    resolved.canonical_uri.clone(),
                    canonical_document_dependency_hash(document)?,
                );
                let dependency = canonical_frontend(document)
                    .lower_typed_module(&document.document())
                    .map_err(canonical_compilation_error)?;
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
