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

// The occurrence ordinal indexes the original import, including its
// declaration and canonical URI. Identical names in two dependencies do
// not identify a common owner.
#[derive(Clone)]
pub(super) struct Selection {
    occurrence: usize,
    dependency: usize,
    export: String,
}

pub(super) struct DeclaredImports {
    origins: Vec<CanonicalResolvedImport<Selection>>,
    selected: BTreeMap<String, Selection>,
}

pub(super) struct SnapshotImports {
    origins: Vec<CanonicalResolvedImport<Selection>>,
    pub values: BTreeMap<String, crate::RuntimeValueSnapshot>,
}

impl SnapshotImports {
    pub(super) fn modules(&self) -> BTreeSet<String> {
        self.origins
            .iter()
            .filter_map(|origin| {
                origin
                    .declaration
                    .module
                    .clone()
                    .or_else(|| module_namespace_for_import(&origin.declaration))
            })
            .collect()
    }

    pub(super) fn bind(
        &self,
        compilation: &crate::resolver::CanonicalDocumentCompilation,
    ) -> Result<
        Vec<crate::resolver::CanonicalDocumentInputBinding>,
        crate::resolver::CanonicalDocumentHandoffError,
    > {
        compilation.bind_import_environment(&self.origins, &self.values)
    }
}

impl DeclaredImports {
    pub(super) fn select_exports(
        index: &SourceIndex,
        origins: Vec<CanonicalResolvedImport<Selection>>,
    ) -> MResult<Self> {
        use crate::resolver::{SourceScope, canonical_import_values};
        let selected = canonical_import_values(index, &SourceScope::Program, &origins)
            .map_err(|error| canonical_compilation_error(error.to_string()))?;
        Ok(Self { origins, selected })
    }

    pub(super) fn apply(
        self,
        exports: &BTreeMap<usize, BTreeMap<String, crate::RuntimeValueSnapshot>>,
    ) -> MResult<SnapshotImports> {
        let mut values = BTreeMap::new();
        for (alias, key) in self.selected {
            let value = exports
                .get(&key.dependency)
                .and_then(|current| current.get(&key.export))
                .ok_or_else(|| {
                    canonical_compilation_error(format!(
                        "missing current export {} from {} for {alias}",
                        key.export, self.origins[key.occurrence].canonical_uri
                    ))
                })?;
            values.insert(alias, value.clone());
        }
        Ok(SnapshotImports {
            origins: self.origins,
            values,
        })
    }
}

impl ResolvedDocuments {
    /// Resolve all occurrences in dependency order before a provider can
    /// be read. Keep the result local to this graph and this compilation.
    pub(super) fn declared_imports(&self) -> MResult<BTreeMap<usize, DeclaredImports>> {
        let mut plans = BTreeMap::new();
        for &id in &self.order {
            let unit = &self.units[id];
            let origins = unit
                .imports
                .iter()
                .enumerate()
                .map(|(occurrence, (declaration, dep))| {
                    let owner = &self.units[*dep];
                    let exports = owner
                        .index
                        .root
                        .program_exports()
                        .into_iter()
                        .map(|item| {
                            (
                                item.name.clone(),
                                Selection {
                                    occurrence,
                                    dependency: *dep,
                                    export: item.name,
                                },
                            )
                        })
                        .collect();
                    CanonicalResolvedImport {
                        declaration: declaration.clone(),
                        canonical_uri: owner.owner().canonical_uri.clone(),
                        exports,
                    }
                })
                .collect();
            plans.insert(id, DeclaredImports::select_exports(&unit.index.root, origins)?);
        }
        Ok(plans)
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

#[cfg(test)]
#[test]
fn temporal_snapshot_aliases_bind_current_exports_by_occurrence() {
    let doc = SourceDocument::parse_resolved(
        "memory:client.mec",
        mech_syntax::document::Revision(0),
        "+> a := left/reading\n+> b := right/reading\n(a,b)",
        Default::default(),
    )
    .unwrap();
    let index = doc.index_with_diagnostics().unwrap();
    let bind = || {
        let origins = index
            .root
            .program_imports()
            .into_iter()
            .enumerate()
            .map(|(occurrence, declaration)| CanonicalResolvedImport {
                declaration,
                canonical_uri: format!("memory:{occurrence}"),
                exports: [(
                    "reading".to_owned(),
                    Selection {
                        occurrence,
                        dependency: 2 - occurrence,
                        export: "reading".to_owned(),
                    },
                )]
                .into(),
            })
            .collect();
        DeclaredImports::select_exports(&index.root, origins).unwrap()
    };
    let readings = |v| {
        BTreeMap::from([(
            "reading".to_owned(),
            crate::RuntimeValueSnapshot::from_value(
                RuntimeHostInputValue::U64(v).into_value().unwrap(),
            )
            .unwrap(),
        )])
    };
    let missing = bind().apply(&[(1, readings(15))].into()).err().unwrap();
    assert!(
        missing
            .kind_message()
            .contains("missing current export reading from memory:0 for a"),
        "{missing:?}"
    );
    for (x, y) in [(7, 9), (17, 19)] {
        let current = bind()
            .apply(&[(1, readings(y)), (2, readings(x))].into())
            .unwrap();
        for (key, n) in [("a", x), ("b", y)] {
            assert_eq!(
                current.values[key]
                    .to_value()
                    .canonical_data_draft()
                    .unwrap(),
                mech_core::ValueDataDraft::U64(n)
            );
        }
    }
}
