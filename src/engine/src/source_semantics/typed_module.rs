//! Lower a single retained revision. The checked module owns its source
//! declarations until all its dependencies have supplied verified interfaces.
use super::{CanonicalSourceFrontend, DocumentSyntax, reject_recovered_syntax};
use crate::draft16::{Interface, Module};
use mech_syntax::draft16::{
    Body, Expr, Form, Statement, lower_document, lower_module, uses_extensions,
};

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

    /// Select the storage format from canonical nodes before backend
    /// selection. A semantic error can never change a document's format.
    pub fn prepare_execution_module(
        &self,
        document: &DocumentSyntax,
        catalog: &mech_core::FunctionCatalog,
    ) -> Result<Option<CanonicalTypedModule>, String> {
        reject_recovered_syntax(document).map_err(|e| format!("{e:?}"))?;
        if uses_extensions(document) {
            return self.lower_typed_module(document).map(Some);
        }
        let Some(statements) = lower_module(document)? else {
            return Ok(None);
        };
        if document_only(&statements, catalog) {
            return Ok(None);
        }
        // Unannotated dataflow retains the artifact's host inputs, output
        // projection and migration. Check closed scalar operations first.
        if statements.iter().all(|s| match &s.form {
            Form::Define {
                annotation: None,
                value,
                ..
            }
            | Form::Evaluate(value)
            | Form::Update { value, .. } => !typed_value(value),
            Form::Export(_) | Form::Kind { nominal: false, .. } => true,
            _ => false,
        }) {
            if common_scalar(&statements) {
                Module::from_statements("main", statements, &[])?;
            }
            return Ok(None);
        }
        Ok(Some(CanonicalTypedModule(statements)))
    }
}

/// Existing catalog resolution, input drivers and named event bindings
/// require artifact storage. This classification is only applied to standard
/// document productions. Extended kinds always require checked lowering.
fn document_only(statements: &[Statement], catalog: &mech_core::FunctionCatalog) -> bool {
    statements.iter().any(|s| match &s.form {
        Form::Import { selector, alias } => {
            if alias.as_deref().is_some_and(|a| a.starts_with('@')) {
                return !matches!(
                    selector.as_str(),
                    "cli/args" | "cli/env" | "cli/stdout" | "cli/stderr"
                );
            }
            let module = selector.split('/').next().unwrap_or_default();
            selector.starts_with('.')
                || selector.contains("://")
                || selector.ends_with(".mec")
                || (!matches!(module, "map" | "sequence" | "set") && catalog.has_module(module))
        }
        Form::Context { provider, .. } => {
            !provider.starts_with('@') && !provider.starts_with("cli://")
        }
        Form::Kind { value, .. } => value.starts_with(':'),
        // Ordinary counted applications carry migration state in the
        // resident artifact. An extended callback slot was handled above.
        Form::Define {
            value: Expr::Pipe { .. },
            ..
        }
        | Form::Evaluate(Expr::Pipe { .. }) => true,
        Form::Define { name, .. } => name.ends_with('!'),
        Form::Function(f) => {
            let Body::Match(arms) = &f.body else {
                return false;
            };
            arms.iter()
                .flat_map(|arm| &arm.patterns)
                .any(|p| matches!(p, Some(Expr::Name(n)) if n != "*"))
        }
        Form::Handler { event, .. } => statements.iter().any(|s| {
            matches!(&s.form,
            Form::Define { name, .. } if name == event)
        }),
        _ => false,
    })
}

// Unannotated document bindings and projections use the artifact's persistent
// identity and publication machinery. The common scalar subset can be
// checked before artifact compilation without resolving any host inputs.
fn plain_scalar(expr: &Expr) -> bool {
    match expr {
        Expr::Bool(_) | Expr::Text(_) | Expr::Number(_, None) => true,
        Expr::Name(name) => !name.starts_with('@'),
        Expr::Negate(x) => plain_scalar(x),
        Expr::Matrix(rows) => rows.iter().flatten().all(plain_scalar),
        Expr::Tuple(xs) | Expr::Set(xs) => xs.iter().all(plain_scalar),
        Expr::Record(fields) => fields.iter().all(|(_, x)| plain_scalar(x)),
        Expr::Map(items) => items
            .iter()
            .all(|(k, v)| plain_scalar(k) && plain_scalar(v)),
        Expr::Binary(a, op, b) => {
            matches!(
                op.as_str(),
                "+" | "-" | "*" | "/" | "%" | "<" | ">" | "<=" | ">=" | "==" | "!="
            ) && plain_scalar(a)
                && plain_scalar(b)
        }
        _ => false,
    }
}
fn common_scalar(statements: &[Statement]) -> bool {
    statements.iter().all(|s| match &s.form {
        Form::Define {
            annotation: None,
            value,
            ..
        }
        | Form::Evaluate(value) => plain_scalar(value),
        Form::Update { target, value, .. } => plain_scalar(target) && plain_scalar(value),
        _ => false,
    })
}

// A suffix on an operand fixes its kind even without a binding annotation.
fn typed_value(v: &Expr) -> bool {
    match v {
        Expr::Number(_, Some(_))
        | Expr::Project(..)
        | Expr::Kind(_)
        | Expr::Lambda(..)
        | Expr::Pipe { .. } => true,
        Expr::Binary(a, _, b) | Expr::Index(a, b) => typed_value(a) || typed_value(b),
        Expr::Field(e, _) | Expr::Negate(e) => typed_value(e),
        Expr::Tuple(items) | Expr::Set(items) | Expr::Call(_, items) => {
            items.iter().any(typed_value)
        }
        Expr::Matrix(rows) => rows.iter().flatten().any(typed_value),
        Expr::Table { .. } => true,
        Expr::Record(fields) => fields.iter().any(|(_, v)| typed_value(v)),
        Expr::Map(items) => items.iter().any(|(k, v)| typed_value(k) || typed_value(v)),
        Expr::Comprehension {
            value,
            source,
            guard,
            ..
        } => typed_value(value) || typed_value(source) || guard.as_deref().is_some_and(typed_value),
        _ => false,
    }
}
