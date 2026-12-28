//! Resolve typed module declarations against the configured function catalog.
use super::*;
use mech_syntax::document::{CanonicalModuleImportBodySyntax, ModuleImportSyntax};

impl SemanticBuilder {
    pub(super) fn register_document_names(
        &mut self,
        units: &[DocumentUnit],
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        self.document_function_plans.clear();
        let mut names = Declarations::default();
        self.declare_units(units, resolved_source_modules, &mut names)
    }

    fn declare_units(
        &mut self,
        units: &[DocumentUnit],
        resolved: &BTreeSet<String>,
        names: &mut Declarations,
    ) -> Result<(), SourceSemanticError> {
        for unit in units {
            match unit {
                DocumentUnit::Function(function) => {
                    let name = document_functions::source_function_name(function)?;
                    names.bind(&name, Role::Function, None, function)?;
                    if self.linked_source_functions.contains_key(&name) {
                        return Err(SourceSemanticError {
                            code: "source-semantics/conflicting-function-import",
                            message: format!(
                                "function import {name} conflicts with a local function"
                            ),
                            anchor: SourceSemanticAnchor::for_node(function),
                        });
                    }
                    self.local_functions.insert(name, function.clone());
                }
                DocumentUnit::Statement(node) => {
                    if let Some(stem) = VariableDefineSyntax::cast(node.clone())
                        .and_then(|d| d.variable())
                        .and_then(|v| v.stem())
                    {
                        names.bind(&node_text(stem.syntax())?, Role::Value, None, stem.syntax())?;
                    } else if let Some(tuple) = TupleDestructureSyntax::cast(node.clone()) {
                        for item in tuple.names() {
                            names.bind(
                                &node_text(item.syntax())?,
                                Role::Value,
                                None,
                                item.syntax(),
                            )?;
                        }
                    }
                }
                DocumentUnit::Import(import) => {
                    self.register_module_import(import, names, resolved)?
                }
                DocumentUnit::Fence(_, _, nested) => self.declare_units(nested, resolved, names)?,
                _ => {}
            }
        }
        Ok(())
    }

    fn register_module_import(
        &mut self,
        import: &ModuleImportSyntax,
        names: &mut Declarations,
        resolved_source_modules: &BTreeSet<String>,
    ) -> Result<(), SourceSemanticError> {
        let syntax = import.syntax();
        let body = self.required(import.body(), syntax, "a module import body")?;
        let Some(module) = catalog_module(&body, syntax)? else {
            return Ok(());
        };
        #[cfg(feature = "dynamic-modules")]
        {
            // Resolve ABI imports at the shared canonical import boundary,
            // before namespace/glob exports are enumerated. Source modules and
            // context imports retain their resolver-owned authority.
            if !resolved_source_modules.contains(&module)
                && let Some(catalog) = self.function_catalog.as_ref()
                && !catalog.has_module(&module)
            {
                    let mut builder = mech_core::FunctionCatalogBuilder::from_catalog(catalog);
                    crate::install_dynamic_source_module(&mut builder, &module).map_err(
                        |error| SourceSemanticError {
                            code: "source-semantics/unknown-function-import",
                            message: error.display_message(),
                            anchor: SourceSemanticAnchor::for_node(syntax),
                        },
                    )?;
                    self.function_catalog = Some(Arc::new(builder.build().map_err(|error| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            error.display_message(),
                        )
                    })?));
            }
        }
        if resolved_source_modules.contains(&module) {
            return Ok(());
        }
        let Some(catalog) = self.function_catalog.as_ref() else {
            return Ok(());
        };
        // Source-module value exports are bound by the resolver. Only catalog
        // modules contribute function names at this boundary.
        if !catalog.has_module(&module) {
            return Err(SourceSemanticError {
                code: "source-semantics/unknown-function-import",
                message: format!(
                    "module {module} is not available in the configured catalog or resolved source modules"
                ),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let items = catalog_items(&module, &body, syntax, catalog.module_exports(&module))?;
        let imports_sort_order = matches!(module.as_str(), "table" | "sequence")
            && items
                .iter()
                .any(|(_, item)| item.item.as_deref() == Some("sort-indices"));
        for (name, export) in &items {
            names.bind(name, Role::Catalog, Some(&export.canonical_name), syntax)?;
            if self.linked_source_functions.contains_key(name) {
                return Err(SourceSemanticError {
                    code: "source-semantics/conflicting-function-import",
                    message: format!("function import {name} conflicts with another declaration"),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
            }
        }
        for (name, export) in items {
            self.function_environment
                .as_mut()
                .expect("a configured catalog has a function environment")
                .bind_catalog_export(export, &name)
                .map_err(|error| SourceSemanticError {
                    code: "source-semantics/invalid-function-import",
                    message: error.display_message(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                })?;
        }
        if imports_sort_order && !self.declared_kinds.contains_key("sequence/sort-order") {
            let schema = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: mech_core::sort_order_schema(),
            };
            if let SchemaBody::Enum { variants, .. } = &schema.body {
                for (ordinal, variant) in variants.iter().enumerate() {
                    self.declared_variants
                        .entry(variant.name.clone())
                        .or_default()
                        .push(DeclaredEnumVariant {
                            schema: schema.clone(),
                            ordinal: ordinal as u32,
                            payload: None,
                        });
                }
            }
            self.declared_kinds
                .insert("table/sort-order".into(), schema.clone());
            self.declared_kinds
                .insert("sequence/sort-order".into(), schema);
        }
        Ok(())
    }
}

/// Use the retained module/item nodes in either declaration collector. A
/// context alias belongs to the provider resolver, even for a catalog name.
pub(crate) fn catalog_module(
    body: &CanonicalModuleImportBodySyntax,
    syntax: &SyntaxNode,
) -> Result<Option<String>, SourceSemanticError> {
    use CanonicalModuleImportBodySyntax as Import;
    let root = match body {
        Import::Module(m) => m.module(),
        Import::Suffix(m) => m.module(),
        Import::AliasedItem(m) => {
            if m.alias().is_some_and(|alias| alias.context().is_some()) {
                return Ok(None);
            }
            m.module()
        }
    }
    .ok_or_else(|| {
        internal(
            SourceSemanticAnchor::for_node(syntax),
            "missing module name".into(),
        )
    })?;
    node_text(root.syntax()).map(Some)
}

/// Select the whole import before installing names. Keep the canonical
/// export for projection lookup even when the call spelling is renamed.
pub(crate) fn catalog_items<'a>(
    module: &str,
    body: &CanonicalModuleImportBodySyntax,
    syntax: &SyntaxNode,
    exports: impl Iterator<Item = &'a mech_core::FunctionExport>,
) -> Result<Vec<(String, &'a mech_core::FunctionExport)>, SourceSemanticError> {
    use CanonicalModuleImportBodySyntax as Import;
    let visible = exports
        .filter_map(|export| Some((export.item.as_deref()?, export)))
        .collect::<BTreeMap<_, _>>();
    let leaf = |item: &str| item.rsplit('/').next().unwrap_or(item).to_owned();
    let select = |item: String, alias: Option<String>| {
        let export = visible
            .get(item.as_str())
            .copied()
            .ok_or_else(|| SourceSemanticError {
                code: "source-semantics/unknown-function-import",
                message: format!("module {module} has no function {item}"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            })?;
        Ok((alias.unwrap_or_else(|| leaf(&item)), export))
    };
    let missing = || {
        internal(
            SourceSemanticAnchor::for_node(syntax),
            "missing module item or alias".into(),
        )
    };
    match body {
        Import::Module(_) => Ok(visible
            .into_iter()
            .map(|(name, export)| (format!("{module}/{name}"), export))
            .collect()),
        Import::AliasedItem(m) => {
            let alias = m
                .alias()
                .and_then(|a| a.value())
                .and_then(|a| a.path())
                .ok_or_else(missing)?;
            let item = m.item().ok_or_else(missing)?;
            Ok(vec![select(
                node_text(item.syntax())?,
                Some(node_text(alias.syntax())?),
            )?])
        }
        Import::Suffix(m) if m.is_glob() => Ok(visible
            .into_iter()
            .map(|(name, export)| (leaf(name), export))
            .collect()),
        Import::Suffix(m) => {
            if let Some(group) = m.group() {
                group
                    .items()
                    .map(|item| select(node_text(item.path().ok_or_else(missing)?.syntax())?, None))
                    .collect()
            } else {
                Ok(vec![select(
                    node_text(m.item().ok_or_else(missing)?.syntax())?,
                    None,
                )?])
            }
        }
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
mod catalog {
    use super::*;
    use crate::{FunctionBinding, FunctionEnvironment};
    use mech_core::{FunctionCatalog, FunctionExport, FunctionExposure, OperationId};
    use std::sync::LazyLock;
    // The standalone checker has no distribution dependency. Its intrinsic
    // declarations are only for checking a module without a host. A configured
    // distribution (including an empty one) supplies the entire visible surface.
    static LANGUAGE_EXPORTS: LazyLock<Vec<FunctionExport>> = LazyLock::new(|| {
        use FunctionExposure::{ModuleOnly, Prelude};
        mech_core::DIMENSIONLESS_MATH_FUNCTIONS
            .iter()
            .map(|&op| (op, ModuleOnly))
            .chain([
                ("combinatorics/n-choose-k", ModuleOnly),
                ("map/keys", ModuleOnly),
                ("sequence/length", Prelude),
                ("set/proper-subset", Prelude),
                ("set/not-equals", Prelude),
            ])
            .map(|(name, exposure)| {
                let (module, item) = name.split_once('/').expect("qualified operation");
                FunctionExport {
                    operation: OperationId::from_name(name),
                    canonical_name: name.into(),
                    module: Some(module.into()),
                    item: Some(item.into()),
                    exposure,
                }
            })
            .collect()
    });

    fn has_module(catalog: Option<&FunctionCatalog>, name: &str) -> bool {
        match catalog {
            Some(catalog) => catalog.has_module(name),
            None => LANGUAGE_EXPORTS
                .iter()
                .any(|e| e.module.as_deref() == Some(name)),
        }
    }

    #[derive(Clone)]
    pub(crate) struct CatalogScope {
        pub distribution: Option<Arc<FunctionCatalog>>,
        pub names: FunctionEnvironment,
    }

    impl std::fmt::Debug for CatalogScope {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.names.fmt(f)
        }
    }

    impl CatalogScope {
        pub(crate) fn new(catalog: Option<Arc<FunctionCatalog>>) -> Result<Self, String> {
            let names = match &catalog {
                Some(catalog) => FunctionEnvironment::from_catalog_defaults(catalog),
                None => FunctionEnvironment::from_exports(LANGUAGE_EXPORTS.iter()),
            }
            .map_err(|e| e.display_message())?;
            Ok(Self {
                distribution: catalog,
                names,
            })
        }

        pub(crate) fn prelude(&self, name: &str) -> Option<&FunctionExport> {
            let FunctionBinding::CatalogOperation(id) = self.names.resolve_name(name)? else {
                return None;
            };
            let entries = match self.distribution.as_deref() {
                Some(catalog) => catalog.exports_for_operation(id),
                None => LANGUAGE_EXPORTS.as_slice(),
            };
            entries
                .iter()
                .find(|e| e.operation == id && e.exposure == FunctionExposure::Prelude)
        }

        pub(crate) fn select(
            &self,
            node: &SyntaxNode,
        ) -> Result<Option<Vec<(String, FunctionExport)>>, String> {
            let body = ModuleImportSyntax::cast(node.clone())
                .and_then(|m| m.body())
                .ok_or("missing import body")?;
            let Some(module) = catalog_module(&body, node).map_err(|e| e.to_string())? else {
                return Ok(None);
            };
            if !has_module(self.distribution.as_deref(), &module) {
                return Ok(None);
            }
            match self.distribution.as_deref() {
                Some(catalog) => {
                    catalog_items(&module, &body, node, catalog.module_exports(&module))
                }
                None => catalog_items(
                    &module,
                    &body,
                    node,
                    LANGUAGE_EXPORTS
                        .iter()
                        .filter(|e| e.module.as_ref() == Some(&module)),
                ),
            }
            .map(|items| Some(items.into_iter().map(|(k, v)| (k, v.clone())).collect()))
            .map_err(|e| e.to_string())
        }
    }
}
#[cfg(all(feature = "compiler", not(feature = "no_std")))]
pub(crate) use catalog::CatalogScope;
