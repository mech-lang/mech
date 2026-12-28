//! Lower a single retained revision. The checked module owns its source
//! declarations until all its dependencies have supplied verified interfaces.
use super::{CanonicalSourceFrontend, DocumentSyntax, reject_recovered_syntax};
use crate::draft16::{Interface, Module};
use mech_syntax::draft16::{Form, Statement, lower_document};

use crate::{FunctionBinding, FunctionEnvironment};
use mech_core::{FunctionCatalog, FunctionExport, FunctionExposure, OperationId};
use mech_syntax::document::{AstNode, ModuleImportSyntax, SyntaxNode};
use std::sync::{Arc, LazyLock};

pub struct CanonicalTypedModule {
    statements: Vec<Statement>,
    catalog: Option<Arc<FunctionCatalog>>,
}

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
    fn new(catalog: Option<Arc<FunctionCatalog>>) -> Result<Self, String> {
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
        use super::document_lowering::document_imports::{catalog_items, catalog_module};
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
            Some(catalog) => catalog_items(&module, &body, node, catalog.module_exports(&module)),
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

impl CanonicalTypedModule {
    /// Bind discovery and checking to the very same distribution.
    pub fn with_function_catalog(mut self, catalog: Arc<FunctionCatalog>) -> Self {
        self.catalog = Some(catalog);
        self
    }

    pub fn check(self, name: &str, imports: &[Interface]) -> Result<Module, String> {
        Module::from_statements(
            name,
            self.statements,
            imports,
            CatalogScope::new(self.catalog)?,
        )
    }

    pub fn dependencies(&self) -> impl Iterator<Item = &str> {
        self.statements.iter().filter_map(|s| {
            let Form::Import { alias, selector } = &s.form else {
                return None;
            };
            if alias.as_ref().is_some_and(|a| a.starts_with('@')) {
                return None;
            }
            let name = selector.split('/').next()?;
            (!has_module(self.catalog.as_deref(), name)).then_some(name)
        })
    }
}

impl CanonicalSourceFrontend {
    /// Determine which declarations need a linked type environment. A plain
    /// scalar kirby can name a unit (also inside a matrix or literal suffix).
    /// Only look up kind positions, never expression names or source text.
    pub fn needs_type_environment(&self, document: &DocumentSyntax) -> bool {
        use mech_syntax::document::{AstNode, KindDefineSyntax, KindScalarSyntax};
        use std::collections::BTreeSet;
        if mech_syntax::draft16::uses_extensions(document) {
            return true;
        }
        // Collect both sides before resolving a bare name. Local aliases
        // such as <A> shadow built-in units regardless of declaration order.
        let mut declared = BTreeSet::new();
        let mut external_kinds = BTreeSet::new();
        let mut pending = vec![document.syntax().clone()];
        while let Some(node) = pending.pop() {
            if let Some(name) = KindDefineSyntax::cast(node.clone()).and_then(|k| k.name())
                && let Ok(name) = name.syntax().text()
            {
                declared.insert(name);
            }
            if let Some(name) = KindScalarSyntax::cast(node.clone()).and_then(|k| k.name())
                && let Ok(name) = name.syntax().text()
                // Scalar kind names may denote units or representations
                // without a legacy BuiltinScalarKind ordinal. In both cases
                // resolve through the declaration environment, respecting aliases.
                && (crate::draft16::Unit::builtin(&name).is_some()
                    || crate::draft16::Repr::parse(&name).is_some_and(|r| r.builtin().is_none()))
            {
                external_kinds.insert(name);
            }
            pending.extend(node.children());
        }
        !external_kinds.is_subset(&declared)
    }

    /// Lower an explicitly requested module, including source dependencies.
    pub fn lower_typed_module(
        &self,
        document: &DocumentSyntax,
    ) -> Result<CanonicalTypedModule, String> {
        reject_recovered_syntax(document).map_err(|e| format!("{e:?}"))?;
        Ok(CanonicalTypedModule {
            statements: lower_document(document)?,
            catalog: None,
        })
    }
}
