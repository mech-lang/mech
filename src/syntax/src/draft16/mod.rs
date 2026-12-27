//! Parse Platform declarations without importing modules or looking up unit names.
pub use mech_core::type_system::kind::{self, identifier};
mod parse;

pub use parse::{lower_document, lower_module, parse, parse_document, uses_extensions};

#[derive(Debug, Clone)]
pub struct Statement {
    pub line: usize,
    pub form: Form,
}

#[derive(Debug, Clone)]
pub enum Form {
    Handler {
        event: String,
        statements: Vec<Statement>,
    },
    Import {
        selector: String,
        alias: Option<String>,
    },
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
        value: Expr,
    },
    Update {
        target: Expr,
        operator: String,
        value: Expr,
    },
    Assert(String, Expr),
    Evaluate(Expr),
}

#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub inputs: Vec<(String, String)>,
    pub output: Option<String>,
    pub result: String,
    pub body: Body,
}

#[derive(Debug, Clone)]
pub enum Body {
    Block(Vec<Statement>),
    Match(Vec<Arm>),
}

#[derive(Debug, Clone)]
pub struct Arm {
    pub patterns: Vec<Option<Expr>>,
    pub guard: Option<Expr>,
    pub value: Expr,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Pipe {
        initial: Box<Expr>,
        count: String,
        callback: String,
    },
    Name(String),
    Number(String, Option<String>),
    Empty,
    Text(String),
    Bool(bool),
    Kind(String),
    Negate(Box<Expr>),
    Binary(Box<Expr>, String, Box<Expr>),
    Call(String, Vec<Expr>),
    Lambda(Vec<(String, Option<String>)>, Box<Expr>),
    Project(String, String),
    Index(Box<Expr>, Box<Expr>),
    /// A single selected row or column. The other axis is retained in full.
    Axis(Box<Expr>, usize, Box<Expr>),
    Field(Box<Expr>, String),
    Tuple(Vec<Expr>),
    Matrix(Vec<Vec<Expr>>),
    Table {
        columns: Vec<(String, String)>,
        rows: Vec<Vec<Expr>>,
    },
    Record(Vec<(String, Expr)>),
    Set(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    Comprehension {
        value: Box<Expr>,
        name: String,
        source: Box<Expr>,
        guard: Option<Box<Expr>>,
    },
}
