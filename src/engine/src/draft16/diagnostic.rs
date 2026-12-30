//! Keep a checker's failure structured until its nearest retained occurrence
//! is known. Kind and quantity operations alone have no source identity.
use crate::source_semantics::{SourceSemanticAnchor, SourceSemanticError};
use mech_syntax::document::SyntaxNode;
use std::fmt::{self, Display};

pub(crate) type CheckResult<T> = Result<T, CheckError>;

#[derive(Debug)]
pub(crate) struct CheckError {
    code: &'static str,
    message: String,
    anchor: Option<SourceSemanticAnchor>,
}

impl CheckError {
    pub(crate) fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            anchor: None,
        }
    }

    // Keep the first independent failure's identity and include the other
    // diagnostics in its detail without revisiting any source expression.
    pub(super) fn combined(errors: Vec<Self>) -> Self {
        let mut errors = errors.into_iter();
        let mut first = errors.next().expect("expected at least one diagnostic");
        for error in errors {
            first.message.push('\n');
            first.message.push_str(&error.to_string());
        }
        first
    }

    pub(super) fn occurrence(mut self, node: &SyntaxNode) -> Self {
        if self.anchor.is_none() {
            use mech_syntax::document::{AstNode, OperatorSyntax};
            // The expression owns the diagnostic range. For the final fold
            // of a flat chain, point at the operator that actually failed.
            let operator = node.children().filter_map(OperatorSyntax::cast).last();
            let (line, byte) =
                super::instruction::location(operator.as_ref().map_or(node, |op| op.syntax()));
            self.message
                .push_str(&format!(" (line {line}, byte {byte})"));
            self.anchor = Some(SourceSemanticAnchor::for_node(node));
        }
        self
    }

    pub(crate) fn at(mut self, node: &SyntaxNode) -> Self {
        self.anchor
            .get_or_insert_with(|| SourceSemanticAnchor::for_node(node));
        self
    }

    pub(super) fn declaration(error: impl Into<Self>, name: &str, node: &SyntaxNode) -> Self {
        let line = node.source().line_index().line_of(node.range().start) + 1;
        error.into().context(format_args!("{name}:{line}")).at(node)
    }

    pub(super) fn operator(mut self, syntax: Option<super::catalog::CatalogOperator>) -> Self {
        if let Some(super::catalog::CatalogOperator::Symbol(operator)) = syntax {
            self.code = crate::source_semantics::operator_diagnostic(operator, self.code);
        }
        self
    }

    pub(super) fn definition(mut self, node: &SyntaxNode) -> Self {
        if self.code == "source-semantics/incompatible-definition-kind" {
            self.anchor = Some(SourceSemanticAnchor::for_node(node));
        }
        self
    }

    // The innermost receiver owns a failed store. Do not replace a more
    // specific numeric, authority, shape or missing-value diagnostic.
    pub(super) fn member(mut self, code: &'static str) -> Self {
        if self.code == "source-semantics/incompatible-definition-kind" {
            self.code = code;
        }
        self
    }

    pub(super) fn negation(mut self) -> Self {
        if self.code == "source-semantics/incompatible-call-kind" {
            self.code = "source-semantics/non-boolean-negation-kind";
        }
        self
    }

    pub(super) fn receiver(mut self, code: &'static str) -> Self {
        self.code = code;
        self
    }

    pub(crate) fn context(mut self, context: impl Display) -> Self {
        self.message = format!("{context}: {}", self.message);
        self
    }

    pub(crate) fn into_source(self, root: &SyntaxNode) -> SourceSemanticError {
        SourceSemanticError {
            code: self.code,
            message: self.message,
            anchor: self
                .anchor
                .unwrap_or_else(|| SourceSemanticAnchor::for_node(root)),
        }
    }
}

impl From<SourceSemanticError> for CheckError {
    fn from(error: SourceSemanticError) -> Self {
        Self {
            code: error.code,
            message: error.message,
            anchor: Some(error.anchor),
        }
    }
}

impl From<String> for CheckError {
    fn from(message: String) -> Self {
        Self::new("source-semantics/internal", message)
    }
}

impl From<&str> for CheckError {
    fn from(message: &str) -> Self {
        Self::from(message.to_owned())
    }
}

impl Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
