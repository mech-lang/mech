//! Lexical names, before overload selection or body checking.
//! A kind and a callable may share a spelling. Importing a constructor
//! claims both entries, but a kind import never grants construction.
use super::*;
use mech_syntax::document::TupleDestructureSyntax;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) enum Role {
    Kind,
    Value,
    Function,
    Catalog,
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    Constructor,
}

#[derive(Clone, Debug)]
struct Declaration {
    role: Role,
    origin: Option<String>,
    anchor: SourceSemanticAnchor,
    line: usize,
}

impl Declaration {
    fn describe(&self, name: &str) -> String {
        let label = match self.role {
            Role::Kind => "kind",
            Role::Value => "value",
            Role::Function | Role::Catalog => "function",
            #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
            Role::Constructor => "constructor",
        };
        let origin = self.origin.as_deref().unwrap_or(name);
        format!(
            "{label} {origin} on line {} (bytes {}..{})",
            self.line, self.anchor.range.start.0, self.anchor.range.end.0
        )
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Declarations {
    kinds: BTreeMap<String, Declaration>,
    values: BTreeMap<String, Declaration>,
}

impl Declarations {
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn declares_value(&self, name: &str) -> bool {
        self.values.contains_key(name)
    }

    /// Only lexical values carry to the next requested root. Callables,
    /// constructor visibility and kind names belong to their own document.
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    pub(crate) fn into_ordered_values(mut self) -> Self {
        self.kinds.clear();
        self.values
            .retain(|_, decl| decl.role == Role::Value && decl.origin.is_none());
        self
    }

    /// Bind the retained identifiers in source order. Diagnostics highlight
    /// each stem and leave its annotation and initializer outside the range.
    pub(crate) fn bind_values(&mut self, node: &SyntaxNode) -> Result<(), SourceSemanticError> {
        Self::visit_values(node, |stem| {
            self.bind(&node_text(stem)?, Role::Value, None, stem)
        })
    }

    // Name collection and value checking must reject the same path before
    // looking up a binding, a resource, or any part of its initializer.
    pub(super) fn definition_target(
        variable: &VariableSyntax,
    ) -> Result<SyntaxNode, SourceSemanticError> {
        match required_child(variable.stem(), variable.syntax(), "a variable stem")? {
            VariableStemSyntax::Identifier(identifier) => Ok(identifier.syntax().clone()),
            VariableStemSyntax::Context(path) => Err(SourceSemanticError {
                code: "source-semantics/invalid-definition-target",
                message: "a variable definition cannot target a context-addressed resource"
                    .to_owned(),
                anchor: SourceSemanticAnchor::for_node(path.syntax()),
            }),
        }
    }

    pub(super) fn visit_values(
        node: &SyntaxNode,
        mut bind: impl FnMut(&SyntaxNode) -> Result<(), SourceSemanticError>,
    ) -> Result<(), SourceSemanticError> {
        if let Some(definition) = VariableDefineSyntax::cast(node.clone()) {
            let variable = required_child(definition.variable(), node, "a defined variable")?;
            bind(&Self::definition_target(&variable)?)?;
        } else if let Some(tuple) = TupleDestructureSyntax::cast(node.clone()) {
            for item in tuple.names() {
                bind(item.syntax())?;
            }
        }
        Ok(())
    }

    /// Only imports of the same declaration *and role* are idempotent.
    /// A second local definition is distinct even with the same signature.
    pub(crate) fn bind(
        &mut self,
        name: &str,
        role: Role,
        origin: Option<&str>,
        syntax: &SyntaxNode,
    ) -> Result<(), SourceSemanticError> {
        if role == Role::Kind
            && origin.is_none()
            && (builtin_kind_named(name).is_some() || matches!(name, "ix" | "index" | "id"))
        {
            return Err(SourceSemanticError {
                code: "source-semantics/builtin-kind-declaration",
                message: format!("kind {name} collides with a builtin kind"),
                anchor: SourceSemanticAnchor::for_node(syntax),
            });
        }
        let namespace = match role {
            Role::Kind => &mut self.kinds,
            _ => &mut self.values,
        };
        let current = Declaration {
            role,
            origin: origin.map(str::to_owned),
            anchor: SourceSemanticAnchor::for_node(syntax),
            line: syntax.source().line_index().line_of(syntax.range().start) + 1,
        };
        let Some(previous) = namespace.get(name) else {
            namespace.insert(name.to_owned(), current);
            return Ok(());
        };
        if role == previous.role && origin.is_some() && current.origin == previous.origin {
            return Ok(());
        }
        let (first, second) = if current.anchor.range.start < previous.anchor.range.start {
            (&current, previous)
        } else {
            (previous, &current)
        };
        let code = match (first.role, second.role) {
            (Role::Kind, _) => "source-semantics/duplicate-kind-declaration",
            (Role::Value, Role::Value) => "source-semantics/variable-already-defined",
            (Role::Function, Role::Function)
                if first.origin.is_none() && second.origin.is_none() =>
            {
                "source-semantics/duplicate-function"
            }
            _ => "source-semantics/conflicting-function-import",
        };
        let message = if role == Role::Kind && first.origin.is_none() && second.origin.is_none() {
            format!(
                "duplicate kind '{name}' first declared on line {}, repeated on line {}",
                first.line, second.line
            )
        } else {
            format!(
                "{} conflicts with {}. Qualify or rename {name}.",
                second.describe(name),
                first.describe(name)
            )
        };
        #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
        let message = if let Some(ctor) = [first, second]
            .into_iter()
            .find(|item| item.role == Role::Constructor)
            && let Some(path) = &ctor.origin
        {
            format!("{message} Use +> imported-{name} := {path}.")
        } else {
            message
        };
        Err(SourceSemanticError {
            code,
            message,
            anchor: second.anchor,
        })
    }
}
