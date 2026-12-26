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
    /// Lower an explicitly requested module, including source dependencies.
    pub fn lower_typed_module(
        &self,
        document: &DocumentSyntax,
    ) -> Result<CanonicalTypedModule, String> {
        reject_recovered_syntax(document).map_err(|e| format!("{e:?}"))?;
        lower_document(document).map(CanonicalTypedModule)
    }
}
