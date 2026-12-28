//! Compiler terms for checking and specialization. Only the resident graph
//! crosses the bytecode boundary.
use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Statement {
    pub line: usize,
    pub form: Form,
    /// The receiving boundary for a binding or expression statement.
    /// Owned by the checked body, so two specializations never share a kind.
    pub checked: std::sync::OnceLock<Box<CheckedValue>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedValue {
    pub kind: Kind,
    pub site: Destination,
    pub witnesses: ReceiverSizes,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ReceiverSizes {
    pub sources: Vec<String>,
    pub checks: Vec<(Extent, Extent)>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Form {
    Define {
        name: String,
        annotation: Option<Box<Kind>>,
        mutable: bool,
        value: Expr,
    },
    Update {
        target: Expr,
        operator: String,
        value: Expr,
        checked: std::sync::OnceLock<Box<CheckedBinary>>,
    },
    Function(Function),
    Assert(String, Expr),
    Evaluate(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Function {
    pub name: String,
    pub signature: Signature,
    pub output: Option<String>,
    pub body: Body,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Body {
    Block(Vec<Statement>),
    Match(Vec<Arm>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Arm {
    pub patterns: Vec<Option<Expr>>,
    pub guard: Option<Expr>,
    pub value: Expr,
}

/// Monomorphic operand and result kinds before a store. A receiving
/// annotation may differ in precision, scale and refinement from all three.
/// Specializations inside functions must never share an instantiation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedBinary {
    pub left: Kind,
    pub right: Kind,
    pub result: Kind,
    // Matrix operations carry the same scalar lane plan. Graph edges
    // supply live operands, only immediate literals use the stored values.
    pub operation: Option<CheckedOperation>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CheckedOperation {
    Arithmetic(mech_core::type_system::quantity::ResolvedBinary<Number>),
    Comparison(mech_core::type_system::quantity::ResolvedBinary<Option<bool>>),
}

/// Argument roles and conversions at a checked call site. Open literals
/// are materialized at the specialized parameter, never at their default.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedCall {
    /// Selected canonical operation, including calls through local aliases.
    pub catalog: Option<&'static str>,
    pub signature: Signature,
    pub inputs: Vec<Kind>,
    pub conversions: Vec<Destination>,
    pub sizes: CallSizes,
}

/// Identities belong to one invocation. A result-only binder has no
/// relationship to an identically spelled binder at another call site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Extent {
    Constant(u64),
    Scalar(usize),
    InputAxis(usize, usize),
    ResultAxis(usize),
    Computed(&'static str, Box<[Extent; 2]>),
}

impl Extent {
    pub(super) fn resolve(
        term: &Size,
        lookup: &mut impl FnMut(&String) -> Result<Self>,
    ) -> Result<Self> {
        let mut pair = |op, a, b| -> Result<Self> {
            Ok(Self::Computed(
                op,
                Box::new([Self::resolve(a, lookup)?, Self::resolve(b, lookup)?]),
            ))
        };
        match term {
            Size::Fixed(n) => Ok(Self::Constant(*n)),
            Size::Bind(name) | Size::Name(name) => lookup(name),
            Size::Add(a, b) => pair("math/add", a, b),
            Size::Mul(a, b) => pair("math/mul", a, b),
            Size::Min(a, b) => pair("compare/min", a, b),
            Size::Max(a, b) => pair("compare/max", a, b),
            _ => Err("invalid live size expression".into()),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CallSizes {
    pub inputs: Vec<(Extent, Extent)>,
    pub returns: Vec<(Extent, Extent)>,
}

impl CallSizes {
    /// Substitution chooses kinds. It cannot replace an obligation to
    /// compare the actual values, even if it chose a fixed representative.
    pub fn collect(
        declared: &Signature,
        specialized: &Signature,
        constants: &BTreeMap<String, u64>,
    ) -> Result<Self> {
        let mut witnesses = BTreeMap::new();
        let mut computed = Vec::new();
        for (i, p) in declared.inputs.iter().enumerate() {
            if let Some(name) = &p.name
                && matches!(&p.kind, Kind::Numeric(k) if k.repr == Repr::U64 && k.unit.is_scalar())
            {
                let value = constants
                    .get(name)
                    .copied()
                    .map_or(Extent::Scalar(i), Extent::Constant);
                witnesses.insert(name, value);
            }
        }
        let mut checks = Self::default();
        let inputs = declared
            .inputs
            .iter()
            .zip(&specialized.inputs)
            .enumerate()
            .map(|(i, (a, b))| (Some(i), &a.kind, &b.kind));
        let output = (None, declared.result.as_ref(), specialized.result.as_ref());
        for (input, formal, resolved) in inputs.chain([output]) {
            let (Kind::Matrix(_, axes), Kind::Matrix(_, concrete)) = (formal, resolved) else {
                continue;
            };
            for (axis, (size, extent)) in axes.iter().zip(concrete).enumerate() {
                // The argument or return store enforces each fixed axis.
                // It can witness a live scalar without measuring the row.
                let actual = match (input, extent) {
                    (_, Size::Fixed(n)) => Extent::Constant(*n),
                    (Some(i), _) => Extent::InputAxis(i, axis),
                    (None, _) => Extent::ResultAxis(axis),
                };
                let name = match size {
                    Size::Bind(name) | Size::Name(name) => name,
                    Size::Any | Size::Fixed(_) => continue,
                    _ if matches!(extent, Size::Fixed(_)) => continue,
                    _ => {
                        computed.push((input, actual, size));
                        continue;
                    }
                };
                let witness = witnesses.entry(name).or_insert_with(|| actual.clone());
                if *witness != actual {
                    let list = if input.is_some() {
                        &mut checks.inputs
                    } else {
                        &mut checks.returns
                    };
                    list.push((witness.clone(), actual.clone()));
                    if matches!(actual, Extent::Constant(_)) {
                        *witness = actual;
                    }
                }
            }
        }
        // Resolve after collecting every direct witness, independent of
        // parameter order. Never invert a live computed dimension.
        for (input, actual, term) in computed {
            let list = if input.is_some() {
                &mut checks.inputs
            } else {
                &mut checks.returns
            };
            list.push((
                Extent::resolve(term, &mut |name| {
                    witnesses
                        .get(name)
                        .cloned()
                        .ok_or_else(|| format!("missing live size witness for '{name}'"))
                })?,
                actual,
            ));
        }
        Ok(checks)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CheckedSelection {
    pub base: Kind,
    /// A matrix index gathers, a scalar index selects a single ordinal.
    pub indices: Option<Kind>,
    pub result: Kind,
}

pub(crate) type SelectionSite = std::sync::OnceLock<Box<CheckedSelection>>;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expr {
    Pipe {
        initial: Box<Expr>,
        count: String,
        callback: String,
    },
    Name(String),
    // Keep the magnitude open until the operation or receiving boundary
    // fixes its representation. A suffix is a checked conversion site.
    Number(Box<Number>, Option<Box<Kind>>),
    Empty,
    Text(String),
    Bool(bool),
    Kind(Box<Kind>),
    Negate(Box<Expr>),
    Binary(
        Box<Expr>,
        String,
        Box<Expr>,
        std::sync::OnceLock<Box<CheckedBinary>>,
    ),
    Call(String, Vec<Expr>, std::sync::OnceLock<Box<CheckedCall>>),
    Lambda(Vec<(String, Option<Param>)>, Box<Expr>),
    Project(String, String),
    Index(Box<Expr>, Box<Expr>, SelectionSite),
    /// A single selected row or column. The other axis is retained in full.
    Axis(Box<Expr>, usize, Box<Expr>, SelectionSite),
    Field(Box<Expr>, String),
    Tuple(Vec<Expr>),
    Matrix(Vec<Vec<Expr>>),
    Table {
        columns: Vec<(String, Kind)>,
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

#[cfg(feature = "compiler")]
impl Module {
    pub(super) fn lower_block(&self, body: Vec<syntax::Statement>) -> Result<Vec<Statement>> {
        body.into_iter()
            .map(|stmt| {
                use syntax::Form as S;
                let line = stmt.line;
                let form = match stmt.form {
                    S::Define {
                        name,
                        annotation,
                        mutable,
                        value,
                    } => Form::Define {
                        name,
                        annotation: annotation
                            .map(|k| self.kinds.resolve(&k).map(Box::new))
                            .transpose()?,
                        mutable,
                        value: self.lower_operand(value)?,
                    },
                    S::Update {
                        target,
                        operator,
                        value,
                    } => Form::Update {
                        target: self.lower_operand(target)?,
                        checked: Default::default(),
                        operator,
                        value: self.lower_operand(value)?,
                    },
                    S::Function(f) => Form::Function(self.lower_function(f, line)?),
                    S::Assert(label, expr) => Form::Assert(label, self.lower_operand(expr)?),
                    S::Evaluate(value) => Form::Evaluate(self.lower_operand(value)?),
                    _ => return Err(format!("line {line}: expected a value statement")),
                };
                Ok(Statement {
                    line,
                    form,
                    checked: Default::default(),
                })
            })
            .collect()
    }

    pub(super) fn lower_function(&self, f: syntax::Function, line: usize) -> Result<Function> {
        let signature = self.signature(&f, line)?;
        let body = match f.body {
            syntax::Body::Block(stmts) => Body::Block(self.lower_block(stmts)?),
            syntax::Body::Match(arms) => Body::Match(
                arms.into_iter()
                    .map(|arm| {
                        let operand = |e: Option<_>| e.map(|e| self.lower_operand(e)).transpose();
                        Ok(Arm {
                            patterns: arm
                                .patterns
                                .into_iter()
                                .map(operand)
                                .collect::<Result<_>>()?,
                            guard: operand(arm.guard)?,
                            value: self.lower_operand(arm.value)?,
                        })
                    })
                    .collect::<Result<_>>()?,
            ),
        };
        Ok(Function {
            name: f.name,
            output: f.output,
            signature,
            body,
        })
    }

    fn lower_operand(&self, value: syntax::Expr) -> Result<Expr> {
        use syntax::Expr as S;
        let item = |e| self.lower_operand(e);
        let boxed = |e: Box<_>| item(*e).map(Box::new);
        let many = |xs: Vec<_>| xs.into_iter().map(item).collect::<Result<Vec<_>>>();
        let matrix = |rows: Vec<_>| rows.into_iter().map(many).collect::<Result<Vec<_>>>();
        Ok(match value {
            S::Pipe {
                initial,
                count,
                callback,
            } => Expr::Pipe {
                initial: boxed(initial)?,
                count,
                callback,
            },
            S::Name(key) => Expr::Name(key),
            S::Number(text, suffix) => {
                let suffix = suffix.map(|k| self.kinds.suffix(&k)).transpose()?;
                let (unit, destination) = match suffix {
                    Some(Kind::Unit(unit)) => (Some(unit), None),
                    other => (None, other.map(Box::new)),
                };
                Expr::Number(Box::new(Number::literal(&text, unit)?), destination)
            }
            S::Empty => Expr::Empty,
            S::Text(text) => Expr::Text(text),
            S::Bool(b) => Expr::Bool(b),
            S::Kind(k) => Expr::Kind(Box::new(self.kinds.resolve(&k)?)),
            S::Negate(x) => Expr::Negate(boxed(x)?),
            S::Binary(x, op, y) => Expr::Binary(boxed(x)?, op, boxed(y)?, Default::default()),
            S::Call(name, args) => Expr::Call(name, many(args)?, Default::default()),
            S::Lambda(args, body) => Expr::Lambda(
                args.into_iter()
                    .map(|(name, k)| {
                        let param = k.map(|k| self.kinds.parameter(&name, &k)).transpose()?;
                        Ok((name, param))
                    })
                    .collect::<Result<_>>()?,
                boxed(body)?,
            ),
            S::Project(name, item) => Expr::Project(name, item),
            S::Axis(base, axis, i) => Expr::Axis(boxed(base)?, axis, boxed(i)?, Default::default()),
            S::Index(base, i) => Expr::Index(boxed(base)?, boxed(i)?, Default::default()),
            S::Field(base, k) => Expr::Field(boxed(base)?, k),
            S::Tuple(xs) => Expr::Tuple(many(xs)?),
            S::Matrix(rows) => Expr::Matrix(matrix(rows)?),
            S::Table { columns, rows } => Expr::Table {
                columns: columns
                    .into_iter()
                    .map(|(k, t)| Ok((k, self.kinds.resolve(&t)?)))
                    .collect::<Result<_>>()?,
                rows: matrix(rows)?,
            },
            S::Record(fields) => Expr::Record(
                fields
                    .into_iter()
                    .map(|(k, v)| Ok((k, item(v)?)))
                    .collect::<Result<_>>()?,
            ),
            S::Set(xs) => Expr::Set(many(xs)?),
            S::Map(xs) => Expr::Map(
                xs.into_iter()
                    .map(|(k, v)| Ok((item(k)?, item(v)?)))
                    .collect::<Result<_>>()?,
            ),
            S::Comprehension {
                value,
                name,
                source,
                guard,
            } => Expr::Comprehension {
                value: boxed(value)?,
                name,
                source: boxed(source)?,
                guard: guard.map(boxed).transpose()?,
            },
        })
    }
}

impl Expr {
    /// Apply the spelling's own suffix before the receiving context.
    /// A signed minimum must be negated before checking the positive
    /// magnitude against its representation. Nominals need lexical rights
    /// and are resolved separately in their defining environment.
    pub(crate) fn numeric_literal(&self) -> Result<Option<Number>> {
        let (literal, negative) = match self {
            Expr::Negate(inner) => (inner.as_ref(), true),
            expr => (expr, false),
        };
        let Expr::Number(raw, suffix) = literal else {
            return Ok(None);
        };
        let value = match suffix.as_deref() {
            None => (**raw).clone(),
            Some(Kind::Numeric(k)) => {
                if negative && k.repr.domain().is_some_and(|d| d.lo < 0.into()) {
                    return raw.negate()?.convert(k, Destination::Initializer).map(Some);
                }
                raw.convert(k, Destination::Initializer)?
            }
            Some(_) => return Ok(None),
        };
        Ok(Some(if negative { value.negate()? } else { value }))
    }
}
