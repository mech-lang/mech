//! Lower the *retained* Platform tree. Parsing, precedence, delimiters, and
//! source locations all belong to the document parser, including for clients
//! of the string convenience entry point.
use super::*;
use crate::document::{
    self as d, AstNode, DocumentSyntax, NodeFlags, SyntaxKind as K, SyntaxNode as Node,
};

type Result<T, E = String> = std::result::Result<T, E>;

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
    document.root_scope_nodes().any(|node| is_extension(&node))
}

/// Test a retained node without starting a second tree traversal.
pub fn is_extension(node: &Node) -> bool {
    match node.kind() {
        K::ExtendedKind | K::ContextValue | K::LambdaExpression => true,
        K::KindDefine => d::KindDefineSyntax::cast(node.clone()).is_some_and(|k| k.is_nominal()),
        // A bound can refer to a declaration on either side of the range.
        // Use the retained endpoints, including nested size expressions.
        K::KindScalar => {
            let Some(range) = d::KindScalarSyntax::cast(node.clone()).and_then(|k| k.constraint())
            else {
                return false;
            };
            let mut rest = vec![range.syntax().clone()];
            while let Some(part) = rest.pop() {
                if part.kind() == K::Identifier {
                    return true;
                }
                rest.extend(part.children());
            }
            false
        }
        K::FunctionArg => has_token(node, K::At),
        K::ExportDeclaration | K::ContextCapabilityDeclaration => {
            node.children().any(|c| c.kind() == K::KindAnnotation)
        }
        K::ModuleImportNameSegment | K::ModuleImportAliasSegment => has_token(node, K::LeftAngle),
        _ => false,
    }
}

pub fn lower_document(document: &DocumentSyntax) -> Result<Vec<Statement>> {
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

pub fn unsupported(n: &Node) -> String {
    format!(
        "line {}: unsupported Platform node {}",
        line(n),
        n.kind().name()
    )
}

pub fn text(n: &Node) -> Result<String> {
    n.text().map_err(|e| format!("{e:?}"))
}

pub fn kirby(n: &Node) -> Result<String> {
    Ok(text(n)?.replace('⟨', "<").replace('⟩', ">"))
}

pub fn only(n: &Node) -> Result<Node> {
    let mut children = n.children();
    let child = children.next().ok_or_else(|| unsupported(n))?;
    if children.next().is_some() {
        return Err(unsupported(n));
    }
    Ok(child)
}

pub fn binding(n: &Node) -> Result<(String, Option<String>)> {
    let children = n.children().collect::<Vec<_>>();
    let [id, ..] = &children[..] else {
        return Err(unsupported(n));
    };
    if id.kind() != K::Identifier || children.len() > 2 {
        return Err(unsupported(n));
    }
    // Canonical identifiers include symbolic names such as ☉. The retained
    // grammar already validated the spelling of this binding.
    let mut name = text(id)?;
    if has_token(n, K::At) {
        name.insert(0, '@');
    }
    let annotation = children.get(1).map(kirby).transpose()?;
    Ok((name, annotation))
}

pub fn parameter(n: &Node) -> Result<(String, String)> {
    let (name, annotation) = binding(n)?;
    Ok((name, annotation.ok_or_else(|| unsupported(n))?))
}

pub fn statement(n: &Node) -> Result<Statement> {
    let children = n.children().collect::<Vec<_>>();
    let form = match (n.kind(), children.as_slice()) {
        (K::Statement, [item]) => return statement(item),
        (K::Expression, _) => Form::Evaluate(n.clone()),
        (K::ActivationScope, _) => {
            let handler =
                d::ActivationScopeSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
            let trigger = handler.trigger().ok_or_else(|| unsupported(n))?;
            let event = text(trigger.syntax())?;
            identifier(&event)?;
            let mut statements = Vec::new();
            let alternatives = handler.arms();
            if let Some(body) = handler.body() {
                collect(body.syntax(), &mut statements)?;
            } else if !alternatives.is_empty() {
                let mut updates = Vec::with_capacity(alternatives.len());
                for alternative in alternatives {
                    let mut choice = arm(alternative.syntax())?;
                    let body = alternative
                        .body()
                        .ok_or_else(|| unsupported(alternative.syntax()))?;
                    let mut items = Vec::new();
                    collect(body.syntax(), &mut items)?;
                    let mut items = items.into_iter();
                    let (
                        Some(Form::Update {
                            target,
                            operator,
                            value,
                        }),
                        None,
                    ) = (items.next().map(|s| s.form), items.next())
                    else {
                        return Err(unsupported(alternative.syntax()));
                    };
                    choice.value = value;
                    updates.push((target, operator, choice));
                }
                statements.push(Statement {
                    line: line(n),
                    node: n.clone(),
                    form: Form::MatchUpdate {
                        subject: trigger.syntax().clone(),
                        updates,
                    },
                });
            }
            if statements
                .iter()
                .any(|s| matches!(s.form, Form::Handler { .. } | Form::Function(_)))
            {
                return Err("a turn handler cannot contain a declaration".into());
            }
            Form::Handler { event, statements }
        }
        (K::InvariantDefine, [name, rhs]) => Form::Assert(text(name)?, rhs.clone()),
        (K::TupleDestructure, _) => {
            let tuple = d::TupleDestructureSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
            let names = tuple
                .names()
                .into_iter()
                .map(|name| Ok((text(name.syntax())?, name.syntax().clone())))
                .collect::<Result<Vec<_>>>()?;
            let rhs = tuple.value().ok_or_else(|| unsupported(n))?;
            Form::Destructure {
                names,
                value: rhs.syntax().clone(),
            }
        }
        (K::VariableDefine, [target, rhs]) => {
            let (name, annotation) = binding(target)?;
            Form::Define {
                name,
                annotation,
                mutable: has_token(n, K::Tilde),
                value: rhs.clone(),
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
                target: target.clone(),
                operator,
                value: rhs.clone(),
            }
        }
        (K::ModuleImport, _) => Form::Import(
            d::ModuleImportSyntax::cast(n.clone())
                .and_then(|m| m.body())
                .ok_or_else(|| unsupported(n))?,
        ),
        (K::ExportDeclaration, [name]) => Form::Export(kirby(name)?),
        (K::KindDefine, [lhs, rhs]) => {
            let name = if lhs.kind() == K::Identifier {
                format!("<{}>", text(lhs)?)
            } else {
                kirby(lhs)?
            };
            let declaration = d::KindDefineSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
            if let Some(prefix) = name.trim_start_matches('<').split(['(', '!', '>']).next() {
                identifier(prefix).map_err(|error| {
                    // A complete kind application is legal on the left. Only
                    // its head is a declaration name. Locate the failing byte
                    // in the original kirby, whose delimiters may be Unicode.
                    let raw = lhs.text().unwrap_or_default();
                    if let Some(offset) = raw.find('_').filter(|_| prefix.contains('_')) {
                        let start = lhs.range().start.0 as usize + offset;
                        format!(
                            "line {}: {error} (source bytes {start}..{})",
                            line(lhs),
                            start + 1
                        )
                    } else {
                        format!("line {}: {error}", line(lhs))
                    }
                })?;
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
            let (output, result, additional_outputs) = match first.kind() {
                K::KindAnnotation => (None, kirby(&first)?, Vec::new()),
                K::FunctionOutArg | K::FunctionOutArgs => {
                    let mut fields = first.children().map(|arg| parameter(&arg));
                    let (id, kind) = fields.next().ok_or_else(|| unsupported(&first))??;
                    let mut seen = std::collections::BTreeSet::from([id.clone()]);
                    let mut rest = Vec::new();
                    for field in fields {
                        let (key, annotation) = field?;
                        if !seen.insert(key.clone()) {
                            return Err(format!(
                                "source-semantics/duplicate-function-output: output {key} is declared twice"
                            ));
                        }
                        rest.push((key, annotation));
                    }
                    (Some(id), kind, rest)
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
                additional_outputs,
                body,
            })
        }
        _ => return Err(unsupported(n)),
    };
    Ok(Statement {
        node: n.clone(),
        line: line(n),
        form,
    })
}

pub fn arm(n: &Node) -> Result<Arm> {
    let parts = n.children().collect::<Vec<_>>();
    // A final function arm may give a result without a written pattern.
    if let [value] = parts.as_slice()
        && n.kind() == K::FunctionMatchArm
        && value.kind() == K::Expression
    {
        return Ok(Arm {
            pattern: None,
            guard: None,
            value: value.clone(),
        });
    }
    let [pattern, guards @ .., rhs] = parts.as_slice() else {
        return Err(unsupported(n));
    };
    let pattern = d::PatternSyntax::cast(pattern.clone()).ok_or_else(|| unsupported(pattern))?;
    let guard = match guards {
        [] => None,
        [g] => Some(g.clone()),
        _ => return Err(unsupported(n)),
    };
    Ok(Arm {
        pattern: Some(pattern),
        guard,
        value: rhs.clone(),
    })
}

/// Use the same token and representation split for integer dot selectors
/// and ordinary numeric literals. Keep the complete number for exponents.
fn numeric_parts(
    n: &Node,
    integer: Option<d::IntegerLiteralSyntax>,
    suffix: Option<String>,
) -> Result<(String, Option<String>)> {
    if let Some(typed) = integer.and_then(|i| i.typed())
        && !typed.has_exponent_suffix()
    {
        if suffix.is_some() {
            return Err("duplicate numeric suffix".into());
        }
        let repr = text(typed.suffix().ok_or_else(|| unsupported(n))?.syntax())?;
        let digits = typed.digits().ok_or_else(|| unsupported(n))?;
        return Ok((
            text(digits.syntax())?.replace('_', ""),
            Some(format!("<{repr}>")),
        ));
    }
    Ok((text(n)?.replace('_', ""), suffix))
}

pub fn integer_parts(integer: &d::IntegerLiteralSyntax) -> Result<(String, Option<String>)> {
    numeric_parts(integer.syntax(), Some(integer.clone()), None)
}

/// Split a numeric token without first converting its magnitude.
pub fn number_parts(lit: &d::LiteralSyntax) -> Result<Option<(String, Option<String>)>> {
    use d::LiteralValueSyntax as Value;
    let suffix = lit
        .annotation()
        .map(|node| kirby(node.syntax()))
        .transpose()?;
    if let Some(Value::Number(num)) = lit.value() {
        let integer = num
            .real()
            .and_then(|r| r.value())
            .and_then(d::IntegerLiteralSyntax::cast);
        return numeric_parts(num.syntax(), integer, suffix).map(Some);
    }
    Ok(None)
}
