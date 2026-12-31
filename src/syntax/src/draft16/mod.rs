//! Parse Platform declarations without importing modules or looking up unit names.
pub use mech_core::type_system::kind::{self, identifier};
mod parse;
use crate::document::SyntaxNode;

/// Accessors shared by declaration discovery and semantic checking.
/// Expression occurrences stay attached to their original revision.
pub mod retained {
    pub use super::parse::{
        arm, binding, integer_parts, is_extension, kirby, number_parts, only, parameter, statement,
        text, unsupported,
    };
}

pub use parse::{lower_document, parse, parse_document, uses_extensions};

#[derive(Debug, Clone)]
pub struct Statement {
    pub line: usize,
    pub node: SyntaxNode,
    pub form: Form,
}

#[derive(Debug, Clone)]
pub enum Form {
    Handler {
        trigger: crate::document::ActivationTriggerSyntax,
        statements: Vec<Statement>,
    },
    Import(crate::document::CanonicalModuleImportBodySyntax),
    Export(String),
    Kind {
        name: String,
        value: String,
        nominal: bool,
    },
    Function(Function),
    Context {
        name: String,
        provider: String,
        view: String,
    },
    Define {
        name: String,
        annotation: Option<String>,
        mutable: bool,
        value: SyntaxNode,
    },
    Destructure {
        names: Vec<(String, SyntaxNode)>,
        value: SyntaxNode,
    },
    Update {
        target: SyntaxNode,
        operator: String,
        value: SyntaxNode,
    },
    /// Each arm retains its target and its own value occurrence. The
    /// checker resolves the destination in the enclosing state scope.
    MatchUpdate {
        updates: Vec<(SyntaxNode, String, Arm)>,
    },
    Assert(String, SyntaxNode),
    Evaluate(SyntaxNode),
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub inputs: Vec<(String, String)>,
    pub output: Option<String>,
    pub result: String,
    /// The first result retains its single-output representation above.
    /// Any following named receivers remain in declaration order.
    pub additional_outputs: Vec<(String, String)>,
    pub body: Body,
}

#[derive(Debug, Clone)]
pub enum Body {
    Block(Vec<Statement>),
    Match(Vec<Arm>),
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub pattern: Option<crate::document::PatternSyntax>,
    pub guard: Option<SyntaxNode>,
    pub value: SyntaxNode,
}
