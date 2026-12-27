//! Lower the *retained* Platform tree. Parsing, precedence, delimiters, and
//! source locations all belong to the document parser, including for clients
//! of the string convenience entry point.
use super::*;
use crate::document::{
    self as d, AstNode, DocumentSyntax, NodeFlags, SyntaxKind as K, SyntaxNode as Node,
};

type Result<T, E = LoweringError> = std::result::Result<T, E>;
enum LoweringError {
    Unsupported(String),
    Invalid(String),
}
impl From<String> for LoweringError {
    fn from(e: String) -> Self {
        Self::Invalid(e)
    }
}
impl From<&str> for LoweringError {
    fn from(e: &str) -> Self {
        Self::Invalid(e.to_owned())
    }
}
impl LoweringError {
    fn message(self) -> String {
        match self {
            Self::Invalid(e) | Self::Unsupported(e) => e,
        }
    }
}

pub fn parse_document(source: &str) -> Result<DocumentSyntax, String> {
    let snapshot = d::TextSnapshot::new(d::DocumentId(1), d::Revision(0), source)
        .map_err(|err| format!("{err:?}"))?;
    let parsed = d::parser::parse_canonical_document_tree(snapshot, d::ParseConfig::default());
    if !parsed.is_strictly_clean() {
        let snapshot = parsed.into_snapshot();
        let messages = snapshot
            .diagnostics
            .iter()
            .map(|diagnostic| d::render_plain(diagnostic, &snapshot.source, &snapshot.nodes))
            .collect::<String>();
        return Err(format!("invalid Platform syntax: {}", messages.trim_end()));
    }
    Ok(parsed.document())
}

pub fn parse(source: &str) -> Result<Vec<Statement>, String> {
    lower_document(&parse_document(source)?)
}

fn has_token(n: &Node, kind: K) -> bool {
    n.children_with_tokens()
        .iter()
        .any(|e| matches!(e,d::SyntaxElement::Token(t) if t.kind()==kind))
}

pub fn uses_extensions(document: &DocumentSyntax) -> bool {
    let mut pending = vec![document.syntax().clone()];
    while let Some(n) = pending.pop() {
        match n.kind() {
            K::ExtendedKind | K::ContextValue | K::LambdaExpression => return true,
            K::KindDefine
                if d::KindDefineSyntax::cast(n.clone()).is_some_and(|k| k.is_nominal()) =>
            {
                return true;
            }
            K::FunctionArg if has_token(&n, K::At) => return true,
            K::ExportDeclaration | K::ContextCapabilityDeclaration
                if n.children().any(|c| c.kind() == K::KindAnnotation) =>
            {
                return true;
            }
            K::ModuleImportNameSegment | K::ModuleImportAliasSegment
                if has_token(&n, K::LeftAngle) =>
            {
                return true;
            }
            _ => pending.extend(n.children()),
        }
    }
    false
}

/// Classify standard documents the typed subset cannot express separately from
/// invalid programs. A typed extension is never sent to a different checker.
pub fn lower_module(document: &DocumentSyntax) -> Result<Option<Vec<Statement>>, String> {
    match lower(document) {
        Ok(body) => Ok(Some(body)),
        Err(LoweringError::Unsupported(_)) if !uses_extensions(document) => Ok(None),
        Err(e) => Err(e.message()),
    }
}
pub fn lower_document(document: &DocumentSyntax) -> Result<Vec<Statement>, String> {
    lower(document).map_err(LoweringError::message)
}
fn lower(document: &DocumentSyntax) -> Result<Vec<Statement>> {
    let root = document.syntax();
    if root
        .flags()
        .intersects(NodeFlags::CONTAINS_MISSING | NodeFlags::CONTAINS_ERROR)
    {
        return Err("cannot lower recovered Platform syntax".into());
    }
    let mut statements = vec![];
    collect(root, &mut statements)?;
    Ok(statements)
}

fn collect(node: &Node, out: &mut Vec<Statement>) -> Result<()> {
    for item in node.children() {
        match item.kind() {
            K::Body | K::Section | K::MechCode => collect(&item, out)?,
            K::MechCodeAlt => {
                let code = only(&item)?;
                if code.kind() != K::Comment {
                    out.push(statement(&code)?);
                }
            }
            K::CodeTerminal | K::Comment => (),
            _ => return Err(unsupported(&item)),
        }
    }
    Ok(())
}

fn line(n: &Node) -> usize {
    n.source().line_index().line_of(n.range().start) + 1
}

fn unsupported(n: &Node) -> LoweringError {
    LoweringError::Unsupported(format!(
        "line {}: unsupported Platform node {}",
        line(n),
        n.kind().name()
    ))
}

fn text(n: &Node) -> Result<String> {
    n.text()
        .map_err(|e| LoweringError::Invalid(format!("{e:?}")))
}

fn kirby(n: &Node) -> Result<String> {
    Ok(text(n)?.replace('⟨', "<").replace('⟩', ">"))
}

fn only(n: &Node) -> Result<Node> {
    let mut children = n.children();
    let child = children.next().ok_or_else(|| unsupported(n))?;
    if children.next().is_some() {
        return Err(unsupported(n));
    }
    Ok(child)
}

fn binding(n: &Node) -> Result<(String, Option<String>)> {
    let children = n.children().collect::<Vec<_>>();
    let [id, ..] = &children[..] else {
        return Err(unsupported(n));
    };
    if id.kind() != K::Identifier || children.len() > 2 {
        return Err(unsupported(n));
    }
    let mut name = text(id)?;
    identifier(&name)?;
    if has_token(n, K::At) {
        name.insert(0, '@');
    }
    let annotation = children.get(1).map(kirby).transpose()?;
    Ok((name, annotation))
}

fn parameter(n: &Node) -> Result<(String, String)> {
    let (name, annotation) = binding(n)?;
    Ok((name, annotation.ok_or_else(|| unsupported(n))?))
}

fn import(n: &Node) -> Result<Form> {
    use d::CanonicalModuleImportBodySyntax as Import;
    let site = d::ModuleImportSyntax::cast(n.clone())
        .and_then(|m| m.body())
        .ok_or_else(|| unsupported(n))?;
    let (selector, alias) = match site {
        Import::Module(m) => (text(m.syntax())?, None),
        Import::AliasedItem(m) => {
            let root = m.module().ok_or_else(|| unsupported(n))?;
            let item = m.item().ok_or_else(|| unsupported(n))?;
            let alias = m.alias().ok_or_else(|| unsupported(n))?;
            (
                format!("{}/{}", text(root.syntax())?, kirby(item.syntax())?),
                Some(kirby(alias.syntax())?),
            )
        }
        Import::Suffix(m) => {
            let root = m.module().ok_or_else(|| unsupported(n))?;
            let suffix = if m.is_glob() {
                "*".into()
            } else if let Some(items) = m.group() {
                let names = items
                    .items()
                    .map(|i| kirby(i.syntax()))
                    .collect::<Result<Vec<_>>>()?;
                format!("{{{}}}", names.join(","))
            } else {
                kirby(m.item().ok_or_else(|| unsupported(n))?.syntax())?
            };
            (format!("{}/{}", text(root.syntax())?, suffix), None)
        }
    };
    Ok(Form::Import { selector, alias })
}

fn statement(n: &Node) -> Result<Statement> {
    let children = n.children().collect::<Vec<_>>();
    let form = match (n.kind(), children.as_slice()) {
        (K::Statement, [item]) => return statement(item),
        (K::Expression, _) => Form::Evaluate(expr(n)?),
        (K::ActivationScope, _) => {
            let handler =
                d::ActivationScopeSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
            if !handler.arms().is_empty() {
                return Err(unsupported(n));
            }
            let trigger = handler.trigger().ok_or_else(|| unsupported(n))?;
            let Expr::Name(event) = expr(trigger.syntax())? else {
                return Err(unsupported(n));
            };
            identifier(&event)?;
            let mut statements = Vec::new();
            if let Some(body) = handler.body() {
                collect(body.syntax(), &mut statements)?;
            }
            if statements
                .iter()
                .any(|s| matches!(s.form, Form::Handler { .. } | Form::Function(_)))
            {
                return Err("a turn handler cannot contain a declaration".into());
            }
            Form::Handler { event, statements }
        }
        (K::InvariantDefine, [name, rhs]) => Form::Assert(text(name)?, expr(rhs)?),
        (K::VariableDefine, [target, rhs]) => {
            let (name, annotation) = binding(target)?;
            Form::Define {
                name,
                annotation,
                mutable: has_token(n, K::Tilde),
                value: expr(rhs)?,
            }
        }
        (K::VariableAssign | K::OpAssign | K::ContextSend, [target, operators @ .., rhs]) => {
            let operator = match operators {
                [] if n.kind() == K::ContextSend => "<-".into(),
                [] => "=".into(),
                [op] => text(op)?.trim().to_owned(),
                _ => return Err(unsupported(n)),
            };
            Form::Update {
                target: expr(target)?,
                operator,
                value: expr(rhs)?,
            }
        }
        (K::ModuleImport, _) => import(n)?,
        (K::ExportDeclaration, [name]) => Form::Export(kirby(name)?),
        (K::KindDefine, [lhs, rhs]) => {
            let name = if lhs.kind() == K::Identifier {
                format!("<{}>", text(lhs)?)
            } else {
                kirby(lhs)?
            };
            let declaration = d::KindDefineSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
            if let Some(prefix) = name.trim_start_matches('<').split(['(', '!', '>']).next() {
                identifier(prefix)?;
            }
            Form::Kind {
                name,
                nominal: declaration.is_nominal(),
                value: kirby(rhs)?,
            }
        }
        (K::ContextDeclaration, [name, base, views @ ..]) => {
            let views = views.iter().map(kirby).collect::<Result<Vec<_>>>()?;
            Form::Context {
                name: format!("@{}", text(name)?),
                provider: text(base)?,
                view: format!("{{{}}}", views.join(",")),
            }
        }
        (K::FunctionDefine, [id, args @ .., definition]) => {
            let name = text(id)?;
            identifier(&name)?;
            let inputs = args.iter().map(parameter).collect::<Result<_>>()?;
            let mut parts = definition.children();
            let first = parts.next().ok_or_else(|| unsupported(definition))?;
            let (output, result) = match first.kind() {
                K::KindAnnotation => (None, kirby(&first)?),
                K::FunctionOutArgs => {
                    let (id, kind) = parameter(&only(&first)?)?;
                    (Some(id), kind)
                }
                _ => return Err(unsupported(&first)),
            };
            let body = match definition.kind() {
                K::FunctionDefineMatchArms => {
                    Body::Match(parts.map(|p| arm(&p)).collect::<Result<_>>()?)
                }
                K::FunctionDefineExpression | K::FunctionDefineStatements => {
                    Body::Block(parts.map(|p| statement(&p)).collect::<Result<_>>()?)
                }
                _ => return Err(unsupported(definition)),
            };
            Form::Function(Function {
                name,
                inputs,
                output,
                result,
                body,
            })
        }
        _ => return Err(unsupported(n)),
    };
    Ok(Statement {
        line: line(n),
        form,
    })
}

fn arm(n: &Node) -> Result<Arm> {
    let parts = n.children().collect::<Vec<_>>();
    let [pattern, guards @ .., rhs] = parts.as_slice() else {
        return Err(unsupported(n));
    };
    let pattern = only(pattern)?;
    let items = if pattern.kind() == K::TuplePattern {
        pattern
            .children()
            .map(|p| only(&p))
            .collect::<Result<Vec<_>>>()?
    } else {
        vec![pattern]
    };
    let patterns = items
        .iter()
        .map(|p| {
            if p.kind() == K::WildcardPattern {
                Ok(None)
            } else {
                expr(p).map(Some)
            }
        })
        .collect::<Result<_>>()?;
    let guard = match guards {
        [] => None,
        [g] => Some(expr(g)?),
        _ => return Err(unsupported(n)),
    };
    Ok(Arm {
        patterns,
        guard,
        value: expr(rhs)?,
    })
}

fn literal(n: &Node) -> Result<Expr> {
    use d::LiteralValueSyntax as Value;
    let lit = d::LiteralSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
    let suffix = lit
        .annotation()
        .map(|node| kirby(node.syntax()))
        .transpose()?;
    if let Some(Value::Number(num)) = lit.value() {
        if let Some(typed) = num
            .real()
            .and_then(|r| r.value())
            .and_then(d::IntegerLiteralSyntax::cast)
            .and_then(|integer| integer.typed())
        {
            let repr = text(typed.suffix().ok_or_else(|| unsupported(n))?.syntax())?;
            // Ordered number selection retains 5e-324 as a TypedInteger
            // with suffix e-324. It contributes to the magnitude, while a
            // subsequent kirby still selects the destination representation.
            if repr.strip_prefix(['e', 'E']).is_some_and(|exp| {
                let digits = exp.strip_prefix(['+', '-']).unwrap_or(exp);
                !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
            }) {
                return Ok(Expr::Number(text(num.syntax())?.replace('_', ""), suffix));
            }
            if suffix.is_some() {
                return Err("duplicate numeric suffix".into());
            }
            let digits = typed.digits().ok_or_else(|| unsupported(n))?;
            return Ok(Expr::Number(
                text(digits.syntax())?.replace('_', ""),
                Some(format!("<{repr}>")),
            ));
        }
        return Ok(Expr::Number(text(num.syntax())?.replace('_', ""), suffix));
    }
    if suffix.is_some() {
        return Err(unsupported(n));
    }
    match lit.value() {
        Some(Value::Empty(_)) => Ok(Expr::Empty),
        Some(Value::KindAnnotation(kind)) => Ok(Expr::Kind(kirby(kind.syntax())?)),
        Some(Value::String(s)) => Ok(Expr::Text(s.decoded_text().ok_or_else(|| unsupported(n))?)),
        None if lit.true_token().is_some() => Ok(Expr::Bool(true)),
        None if lit.false_token().is_some() => Ok(Expr::Bool(false)),
        _ => Err(unsupported(n)),
    }
}

fn expr(n: &Node) -> Result<Expr> {
    let children = n.children().collect::<Vec<_>>();
    let parts = children.as_slice();
    let list = |node: &Node| {
        node.children()
            .map(|e| expr(&e))
            .collect::<Result<Vec<_>>>()
    };
    Ok(match (n.kind(), parts) {
        (
            K::Expression
            | K::Structure
            | K::ParentheticalExpression
            | K::MatrixColumn
            | K::CallArgument
            | K::FormulaSubscript
            | K::Table
            | K::Pattern
            | K::ComprehensionQualifier,
            [inner],
        ) => return expr(inner),
        (K::Literal, _) => return literal(n),
        (K::Identifier | K::PrefixedContextPath | K::ContextValue, _) => Expr::Name(text(n)?),
        (K::Variable, [id]) => return expr(id),
        (K::NegateFactor, [value]) => Expr::Negate(Box::new(expr(value)?)),
        (K::Factor | K::Slice | K::SliceRef, [base, selectors @ ..]) => {
            let mut value = expr(base)?;
            for s in selectors {
                match s.kind() {
                    K::ReceiverMember => {
                        let Expr::Name(name) = value else {
                            return Err(
                                "use an intermediate binding for successive projections".into()
                            );
                        };
                        let member = s.first_child(K::Identifier).ok_or_else(|| unsupported(s))?;
                        if s.first_child(K::ArgumentList).is_some() {
                            return Err(format!(
                                "use an explicit call, e.g. {name}-{}(...)",
                                text(&member)?
                            )
                            .into());
                        }
                        value = Expr::Project(name, text(&member)?);
                    }
                    K::SubscriptList => {
                        for sub in s.children() {
                            if sub.kind() == K::BracketSubscript {
                                let axes = sub.children().collect::<Vec<_>>();
                                if let [row, col] = axes.as_slice() {
                                    let (axis, item) = match (row.kind(), col.kind()) {
                                        (K::FormulaSubscript, K::SelectAllSubscript) => (0, row),
                                        (K::SelectAllSubscript, K::FormulaSubscript) => (1, col),
                                        _ => return Err(unsupported(&sub)),
                                    };
                                    value =
                                        Expr::Axis(Box::new(value), axis, Box::new(expr(item)?));
                                    continue;
                                }
                            }
                            let item = only(&sub)?;
                            value = match sub.kind() {
                                K::DotSubscript => Expr::Field(Box::new(value), text(&item)?),
                                K::BracketSubscript => {
                                    Expr::Index(Box::new(value), Box::new(expr(&item)?))
                                }
                                _ => return Err(unsupported(&sub)),
                            };
                        }
                    }
                    _ => return Err(unsupported(s)),
                }
            }
            value
        }
        (
            K::PowerExpression
            | K::AdditiveExpression
            | K::MultiplicativeExpression
            | K::ComparisonExpression
            | K::RangeExpression
            | K::SetExpression,
            [first, rest @ ..],
        ) => {
            if rest.len() % 2 != 0 || rest.len() > 256 {
                return Err(unsupported(n));
            }
            let mut value = expr(first)?;
            for pair in rest.chunks_exact(2) {
                let op = text(&pair[0])?.trim().to_owned();
                value = Expr::Binary(Box::new(value), op, Box::new(expr(&pair[1])?));
            }
            value
        }
        (K::FunctionCall, [name, arguments]) => Expr::Call(text(name)?, list(arguments)?),
        (K::LambdaExpression, [inputs @ .., body]) => Expr::Lambda(
            inputs.iter().map(binding).collect::<Result<_>>()?,
            Box::new(expr(body)?),
        ),
        (K::ApplicationExpression, [first, stages @ ..]) => {
            let mut value = expr(first)?;
            for stage in stages {
                let stage = d::ApplicationStageSyntax::cast(stage.clone())
                    .ok_or_else(|| unsupported(stage))?;
                let callback = text(
                    stage
                        .function()
                        .ok_or_else(|| unsupported(stage.syntax()))?
                        .syntax(),
                )?;
                value = match stage.count() {
                    Ok(None) => Expr::Call(callback, vec![value]),
                    Ok(Some(count)) => Expr::Pipe {
                        initial: Box::new(value),
                        count: count.to_string(),
                        callback,
                    },
                    Err(d::ApplicationCountError::Invalid) => {
                        return Err(unsupported(stage.syntax()));
                    }
                    Err(d::ApplicationCountError::Overflow) => {
                        return Err("application count exceeds u64".into());
                    }
                };
            }
            value
        }
        (K::Matrix, rows) => Expr::Matrix(rows.iter().map(list).collect::<Result<_>>()?),
        (K::Tuple, _) => Expr::Tuple(list(n)?),
        (K::Set, _) => Expr::Set(list(n)?),
        (K::Record, entries) => Expr::Record(
            entries
                .iter()
                .map(|e| {
                    let pair = e.children().collect::<Vec<_>>();
                    let [id, value] = pair.as_slice() else {
                        return Err(unsupported(e));
                    };
                    Ok((text(id)?, expr(value)?))
                })
                .collect::<Result<_>>()?,
        ),
        (K::Map, entries) => Expr::Map(
            entries
                .iter()
                .map(|e| {
                    let pair = e.children().collect::<Vec<_>>();
                    let [key, value] = pair.as_slice() else {
                        return Err(unsupported(e));
                    };
                    Ok((expr(key)?, expr(value)?))
                })
                .collect::<Result<_>>()?,
        ),
        (K::MatrixComprehension, [result, qualifier, rest @ ..]) => {
            let generator = only(qualifier)?;
            if generator.kind() != K::Generator {
                return Err(unsupported(&generator));
            }
            let inputs = generator.children().collect::<Vec<_>>();
            let [pattern, src] = inputs.as_slice() else {
                return Err(unsupported(&generator));
            };
            let Expr::Name(name) = expr(pattern)? else {
                return Err(unsupported(pattern));
            };
            let guard = match rest {
                [] => None,
                [g] => Some(Box::new(expr(g)?)),
                _ => return Err(unsupported(n)),
            };
            Expr::Comprehension {
                value: Box::new(expr(result)?),
                name,
                source: Box::new(expr(src)?),
                guard,
            }
        }
        (K::InlineTable | K::RegularTable, [header, rows @ ..]) => {
            let mut columns = vec![];
            for field in header.children() {
                let (name, k) = parameter(&field)?;
                if columns.iter().any(|(key, _)| key == &name) {
                    return Err(format!("duplicate column '{name}'").into());
                }
                columns.push((name, k));
            }
            let rows = rows.iter().map(list).collect::<Result<Vec<_>>>()?;
            for (i, row) in rows.iter().enumerate() {
                if row.len() != columns.len() {
                    return Err(format!(
                        "table row {} requires {} cells, found {}",
                        i + 1,
                        columns.len(),
                        row.len()
                    )
                    .into());
                }
            }
            Expr::Table { columns, rows }
        }
        _ => return Err(unsupported(n)),
    })
}
