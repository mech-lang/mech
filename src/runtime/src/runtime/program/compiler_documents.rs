//! Retained source owners and dependency edges for one compilation.
use super::*;
use crate::resolver::CanonicalResolvedImport;

pub(super) struct DocumentUnit {
    pub source: Option<ResolvedSource>,
    pub document: SourceDocument,
    pub index: Arc<crate::CanonicalDocumentIndex>,
    pub imports: Vec<(SourceImportDeclaration, usize)>,
}

impl DocumentUnit {
    pub(super) fn new(document: &SourceDocument, source: Option<ResolvedSource>) -> MResult<Self> {
        Ok(Self {
            index: document.index_with_diagnostics()?,
            document: document.clone(),
            source,
            imports: Vec::new(),
        })
    }

    pub(super) fn rooted(source: ResolvedSource) -> MResult<Self> {
        let document = retained_root(&source)?.clone();
        Self::new(&document, Some(source))
    }

    pub(super) fn uri(&self) -> Option<&str> {
        self.source
            .as_ref()
            .map(|root| root.canonical_uri.as_str())
            .or_else(|| self.document.canonical_uri())
    }

    pub(super) fn owner(&self) -> &ResolvedSource {
        self.source
            .as_ref()
            .expect("resolved dependency or ordered root")
    }
}

pub(super) struct ResolvedDocuments {
    pub units: Vec<DocumentUnit>,
    pub requested: usize,
    pub order: Vec<usize>,
}

impl ResolvedDocuments {
    pub(super) fn imports<T>(
        &self,
        unit: &DocumentUnit,
        exports: impl Fn(usize) -> BTreeMap<String, T>,
    ) -> Vec<CanonicalResolvedImport<T>> {
        unit.imports
            .iter()
            .map(|(declaration, id)| CanonicalResolvedImport {
                declaration: declaration.clone(),
                canonical_uri: self.units[*id].owner().canonical_uri.clone(),
                exports: exports(*id),
            })
            .collect()
    }

    /// Resolve every selected export and alias in dependency order before
    /// an earlier producer can sample a provider. The same names describe
    /// ordered graph edges and value snapshots, without needing their data.
    pub(super) fn declared_imports<T: Clone>(
        &self,
        target: impl Fn(usize, String) -> T,
        mut admit: impl FnMut(usize, Vec<CanonicalResolvedImport<T>>, BTreeMap<String, T>),
    ) -> MResult<()> {
        use crate::resolver::{SourceScope, canonical_import_values};
        for &id in &self.order {
            let unit = &self.units[id];
            let imports = self.imports(unit, |dep| {
                self.units[dep]
                    .index
                    .root
                    .program_exports()
                    .into_iter()
                    .map(|export| (export.name.clone(), target(dep, export.name)))
                    .collect()
            });
            let bindings =
                canonical_import_values(&unit.index.root, &SourceScope::Program, &imports)
                    .map_err(|error| canonical_compilation_error(error.to_string()))?;
            admit(id, imports, bindings);
        }
        Ok(())
    }

    pub(super) fn requires_source_linking(&self) -> MResult<bool> {
        for unit in &self.units[self.requested..] {
            if canonical_frontend(&unit.document)
                .requires_source_linking(&unit.document.document())
                .map_err(|e| canonical_compilation_error(e.to_string()))?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl ProgramCompilerView<'_> {
    /// Collect the import occurrences once. Authorize each referrer and compare
    /// repeated URIs before sharing their retained owner. No observation,
    /// snapshot execution or graph construction happens during discovery.
    pub(super) fn resolve_documents(
        &self,
        mut units: Vec<DocumentUnit>,
        context: &mut CanonicalGraphCompilation<'_>,
    ) -> MResult<ResolvedDocuments> {
        let requested = units.len();
        let mut identities = BTreeMap::new();
        let ieee = self.ieee_for(&units[0].document);
        for (ordinal, unit) in units.iter().enumerate() {
            if self.ieee_for(&unit.document) != ieee {
                return Err(canonical_compilation_error(
                    "ordered roots must agree on floating-point intermediate semantics",
                ));
            }
            if let Some(uri) = unit.uri()
                && identities.insert(uri.to_owned(), ordinal).is_some()
            {
                return Err(canonical_compilation_error(format!(
                    "duplicate ordered root {uri}"
                )));
            }
        }
        let mut cache = ImportCache::new();
        let mut depth = vec![1usize; requested];
        let mut ordinal = 0;
        while ordinal < units.len() {
            let uri = units[ordinal].uri().map(str::to_owned);
            if let Some(uri) = uri.as_deref() {
                self.retain_compilation_source(uri, &units[ordinal].document, ordinal < requested);
            }
            for declaration in units[ordinal].index.root.program_imports() {
                if !import_may_resolve_source_dependency(&declaration) {
                    continue;
                }
                // Inline modules may import a named module, but a file import
                // requires an admitted root to supply its referrer.
                if units[ordinal].source.is_none()
                    && import_requires_source_dependency(&declaration)
                {
                    return Err(canonical_compilation_error(format!(
                        "declared source import {:?} requires rooted source compilation",
                        declaration.specifier,
                    )));
                }
                if declaration
                    .module
                    .as_deref()
                    .is_some_and(|name| self.function_catalog.has_module(name))
                {
                    continue;
                }
                let Some(dep) =
                    self.resolve_import(&declaration, uri.as_deref(), ieee, &mut cache)?
                else {
                    continue;
                };
                let hash = canonical_document_dependency_hash(retained_root(&dep)?)?;
                let id = if let Some(&id) = identities.get(&dep.canonical_uri) {
                    if hash != canonical_document_dependency_hash(&units[id].document)? {
                        return Err(canonical_compilation_error(format!(
                            "canonical dependency {} changed during compilation",
                            dep.canonical_uri
                        )));
                    }
                    id
                } else {
                    let id = units.len();
                    if depth[ordinal] >= 64 {
                        return Err(canonical_compilation_error(
                            "excessively deep import closure",
                        ));
                    }
                    depth.push(depth[ordinal] + 1);
                    identities.insert(dep.canonical_uri.clone(), id);
                    units.push(DocumentUnit::rooted(dep)?);
                    id
                };
                context
                    .source_dependencies
                    .insert(units[id].uri().expect("resolved URI").to_owned(), hash);
                units[ordinal].imports.push((declaration, id));
            }
            ordinal += 1;
        }

        // Keep the caller's output ordinals. The worklist visits every
        // dependency before its consumers, including explicit requested roots.
        fn visit(
            id: usize,
            units: &[DocumentUnit],
            active: &mut BTreeSet<usize>,
            done: &mut BTreeSet<usize>,
            order: &mut Vec<usize>,
        ) -> MResult<()> {
            if done.contains(&id) {
                return Ok(());
            }
            if !active.insert(id) {
                return Err(canonical_compilation_error(format!(
                    "canonical source dependency cycle at {}",
                    units[id].uri().unwrap_or("root")
                )));
            }
            if active.len() > 64 {
                return Err(canonical_compilation_error(
                    "excessively deep import closure",
                ));
            }
            for (_, target) in &units[id].imports {
                visit(*target, units, active, done, order)?;
            }
            active.remove(&id);
            done.insert(id);
            order.push(id);
            Ok(())
        }
        let mut order = Vec::with_capacity(units.len());
        let mut done = BTreeSet::new();
        for id in 0..requested {
            visit(id, &units, &mut BTreeSet::new(), &mut done, &mut order)?;
        }
        for &id in &order {
            let unit = &units[id];
            if let Some(source) = unit.source.as_ref() {
                self.canonical_graph_module_identity(
                    source,
                    unit.imports
                        .iter()
                        .map(|(_, target)| units[*target].owner().canonical_uri.as_str()),
                    context,
                )?;
            }
        }
        Ok(ResolvedDocuments {
            units,
            requested,
            order,
        })
    }
}
