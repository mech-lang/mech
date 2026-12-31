//! Resolve typed module declarations against the configured function catalog.
use super::*;
use mech_syntax::document::CanonicalModuleImportBodySyntax;

/// Value modules own their qualified spellings before catalog lookup.
/// A similarly named module is independent unless a slash separates it
/// from the item. A local or linked callable is resolved before this step.
pub(crate) fn source_module_owns(roots: &BTreeSet<String>, name: &str) -> bool {
    name.match_indices('/')
        .any(|(index, _)| roots.contains(&name[..index]))
}

pub(crate) fn admit_catalog_call(
    roots: &BTreeSet<String>,
    name: &str,
    site: &SyntaxNode,
) -> Result<(), SourceSemanticError> {
    if !source_module_owns(roots, name) {
        return Ok(());
    }
    let function = mech_syntax::document::FunctionCallSyntax::cast(site.clone())
        .and_then(|call| call.function());
    Err(SourceSemanticError {
        code: "source-semantics/source-module-value-not-callable",
        message: format!("{name} belongs to a resolved source module, not a catalog function"),
        anchor: SourceSemanticAnchor::for_node(function.as_ref().map_or(site, AstNode::syntax)),
    })
}

impl Declarations {
    pub(crate) fn bind_function(
        &mut self,
        function: &SyntaxNode,
    ) -> Result<String, SourceSemanticError> {
        let name = document_functions::source_function_name(function)?;
        self.bind(&name, Role::Function, None, function)?;
        Ok(name)
    }
}

impl DocumentTypes {
    pub(crate) fn register_catalog_types<'a>(
        &mut self,
        module: &str,
        mut items: impl Iterator<Item = Option<&'a str>>,
    ) {
        if !matches!(module, "table" | "sequence")
            || !items.any(|item| item == Some("sort-indices"))
        {
            return;
        }
        if !self.kinds.contains_key("sequence/sort-order") {
            let schema = SchemaDraft {
                dimension_parameters: Box::new([]),
                body: mech_core::sort_order_schema(),
            };
            if let SchemaBody::Enum { variants, .. } = &schema.body {
                for (ordinal, variant) in variants.iter().enumerate() {
                    self.variants.entry(variant.name.clone()).or_default().push(
                        DeclaredEnumVariant {
                            schema: schema.clone(),
                            ordinal: ordinal as u32,
                            payload: None,
                        });
                }
            }
            self.kinds.insert("table/sort-order".into(), schema.clone());
            self.kinds.insert("sequence/sort-order".into(), schema);
        }
    }
}

/// Use the retained module/item nodes in either declaration collector. A
/// context alias belongs to the provider resolver, even for a catalog name.
pub(crate) fn catalog_module(
    body: &CanonicalModuleImportBodySyntax,
    syntax: &SyntaxNode,
) -> Result<Option<String>, SourceSemanticError> {
    if body.alias().is_some_and(|alias| alias.context().is_some()) {
        return Ok(None);
    }
    let root = body.module().ok_or_else(|| {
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
        Import::Suffix(m) if m.is_glob() => Ok(visible
            .into_iter()
            .map(|(name, export)| (leaf(name), export))
            .collect()),
        _ => {
            let alias = body
                .alias()
                .map(|alias| {
                    let path = alias.value().and_then(|a| a.path()).ok_or_else(missing)?;
                    node_text(path.syntax())
                })
                .transpose()?;
            body.explicit_items()
                .ok_or_else(missing)?
                .into_iter()
                .map(|item| select(node_text(item.syntax())?, alias.clone()))
                .collect()
        }
    }
}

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
        use mech_syntax::document::CanonicalOperator::{DotProduct, MatrixMultiply, MatrixSolve};
        mech_core::DIMENSIONLESS_MATH_FUNCTIONS
            .iter()
            .map(|&op| (op, ModuleOnly))
            .chain([
                ("combinatorics/n-choose-k", ModuleOnly),
                ("map/keys", ModuleOnly),
                ("map/new", ModuleOnly),
                ("map/insert", ModuleOnly),
                ("map/contains-key", ModuleOnly),
                ("math/sub", ModuleOnly),
                ("set/powerset", ModuleOnly),
                ("set/cartesian-product", ModuleOnly),
                ("table/join", ModuleOnly),
                ("table/left-outer-join", ModuleOnly),
                ("table/right-outer-join", ModuleOnly),
                ("table/full-outer-join", ModuleOnly),
                ("table/left-semi-join", ModuleOnly),
                ("table/left-anti-join", ModuleOnly),
                ("text/lines", ModuleOnly),
                ("text/join", ModuleOnly),
                ("stats/sum", ModuleOnly),
                ("stats/sum/column", ModuleOnly),
                ("stats/sum/row", ModuleOnly),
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
            // Matrix operations are prelude names without a module alias.
            .chain(
                [
                    checked_operator_name(MatrixMultiply),
                    checked_operator_name(MatrixSolve),
                    checked_operator_name(DotProduct),
                    TRANSPOSE_OPERATOR,
                    HORIZONTAL_CONCAT,
                    VERTICAL_CONCAT,
                ]
                .into_iter()
                .map(|name| FunctionExport {
                    operation: OperationId::from_name(name),
                    canonical_name: name.into(),
                    module: None,
                    item: None,
                    exposure: Prelude,
                }),
            )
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
        pub resolved_source_modules: BTreeSet<String>,
    }

    impl std::fmt::Debug for CatalogScope {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            self.names.fmt(f)
        }
    }

    impl CatalogScope {
        pub(crate) fn language_export(export: &FunctionExport) -> bool {
            LANGUAGE_EXPORTS.contains(export)
        }

        pub(crate) fn new(catalog: Option<Arc<FunctionCatalog>>) -> Result<Self, String> {
            let names = match &catalog {
                Some(catalog) => FunctionEnvironment::from_catalog_defaults(catalog),
                None => FunctionEnvironment::from_exports(LANGUAGE_EXPORTS.iter()),
            }
            .map_err(|e| e.display_message())?;
            Ok(Self {
                distribution: catalog,
                names,
                resolved_source_modules: BTreeSet::new(),
            })
        }

        /// A standalone document can spell a maintained module function
        /// directly. Explicit imports keep their complete name selection.
        /// Operator contracts alone do not create callable names.
        pub(crate) fn standalone(
            &self,
            name: &str,
            imports: &BTreeMap<String, FunctionExport>,
        ) -> Option<&'static FunctionExport> {
            if self.distribution.is_some() || !name.contains('/') {
                return None;
            }
            LANGUAGE_EXPORTS
                .iter()
                .find(|e| e.canonical_name == name && self.allows_standalone(e, imports))
        }

        pub(crate) fn allows_standalone(
            &self,
            export: &FunctionExport,
            imports: &BTreeMap<String, FunctionExport>,
        ) -> bool {
            self.distribution.is_none()
                && export.exposure == FunctionExposure::ModuleOnly
                && !imports.values().any(|e| e.module == export.module)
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
            module: &str,
            body: &CanonicalModuleImportBodySyntax,
        ) -> Result<Option<Vec<(String, FunctionExport)>>, SourceSemanticError> {
            let node = body.syntax();
            if !has_module(self.distribution.as_deref(), module) {
                return Ok(None);
            }
            match self.distribution.as_deref() {
                Some(catalog) => catalog_items(module, body, node, catalog.module_exports(module)),
                None => catalog_items(
                    module,
                    body,
                    node,
                    LANGUAGE_EXPORTS
                        .iter()
                        .filter(|e| e.module.as_deref() == Some(module)),
                ),
            }
            .map(|items| Some(items.into_iter().map(|(k, v)| (k, v.clone())).collect()))
        }
    }
}
pub(crate) use catalog::CatalogScope;
