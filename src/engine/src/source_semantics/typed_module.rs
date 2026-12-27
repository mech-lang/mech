//! Lower a single retained revision. The checked module owns its source
//! declarations until all its dependencies have supplied verified interfaces.
use super::{CanonicalSourceFrontend, DocumentSyntax, reject_recovered_syntax};
use crate::draft16::{Interface, Module};
use mech_syntax::draft16::{Form, Statement, lower_document};

pub struct CanonicalTypedModule(Vec<Statement>);

impl CanonicalTypedModule {
    pub fn check(self, name: &str, imports: &[Interface]) -> Result<Module, String> {
        Module::from_statements(name, self.0, imports)
    }

    pub fn dependencies(&self) -> impl Iterator<Item = &str> {
        self.0.iter().filter_map(|s| {
            let Form::Import { alias, selector } = &s.form else {
                return None;
            };
            if alias.as_ref().is_some_and(|a| a.starts_with('@')) {
                return None;
            }
            let name = selector.split('/').next()?;
            (!matches!(name, "map" | "sequence" | "set")).then_some(name)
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
        let mut units = BTreeSet::new();
        let mut pending = vec![document.syntax().clone()];
        while let Some(node) = pending.pop() {
            if let Some(name) = KindDefineSyntax::cast(node.clone()).and_then(|k| k.name())
                && let Ok(name) = name.syntax().text()
            {
                declared.insert(name);
            }
            if let Some(name) = KindScalarSyntax::cast(node.clone()).and_then(|k| k.name())
                && let Ok(name) = name.syntax().text()
                && crate::draft16::Unit::builtin(&name).is_some()
            {
                units.insert(name);
            }
            pending.extend(node.children());
        }
        !units.is_subset(&declared)
    }

    /// Lower an explicitly requested module, including source dependencies.
    pub fn lower_typed_module(
        &self,
        document: &DocumentSyntax,
    ) -> Result<CanonicalTypedModule, String> {
        reject_recovered_syntax(document).map_err(|e| format!("{e:?}"))?;
        lower_document(document).map(CanonicalTypedModule)
    }
}
