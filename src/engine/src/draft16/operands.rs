//! Resolve a retained expression in its module's lexical environment.
//! The declaration pass has already installed aliases and import rights.
use super::instruction::Site;
use super::*;
use mech_syntax::document::{self as d, AstNode, SyntaxKind as K, SyntaxNode as Node};
use syntax::retained::{binding, kirby, number_parts, only, parameter, text, unsupported};

pub(super) fn binding_pattern(
    node: &Node,
    kinds: Option<&Kinds>,
) -> CheckResult<instruction::GeneratorPattern> {
    let syntax = d::PatternSyntax::cast(node.clone()).ok_or_else(|| unsupported(node))?;
    let mut names = Vec::new();
    let mut annotations = BTreeMap::new();
    for (name, annotation) in crate::source_semantics::generator_bindings(&syntax)? {
        if let Some(annotation) = annotation {
            let kind = kinds
                .ok_or_else(|| unsupported(node))?
                .resolve(&kirby(annotation.syntax())?)?
                .pattern_storage();
            if let Some(previous) = annotations.insert(name.clone(), kind.clone())
                && previous != kind
            {
                return Err("repeated binding annotation differs from its established kind".into());
            }
        }
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let root = match syntax.value() {
        Some(d::PatternValueSyntax::Expression(_)) => names
            .first()
            .and_then(|name| annotations.get(name))
            .cloned(),
        _ => None,
    };
    Ok(instruction::GeneratorPattern {
        syntax,
        names,
        annotations,
        root,
    })
}

impl Module {
    pub(super) fn binding_position(
        &self,
        node: &Node,
        spelling: &str,
    ) -> CheckResult<(
        Option<Box<Kind>>,
        mech_core::type_system::turn::temporal::Contract,
    )> {
        use crate::source_semantics::{SourceSemanticAnchor, SourceSemanticError};
        let (kind, timing) = match self.kinds.position(spelling) {
            Ok(pair) => pair,
            Err(message) => {
                // Typed dimension literals are retained by the canonical
                // parser. An extended Kirby must always pass position checking.
                let annotation = d::VariableDefineSyntax::cast(node.clone())
                    .and_then(|definition| definition.variable())
                    .and_then(|variable| variable.annotation());
                if let Some(annotation) = annotation
                    && annotation
                        .kind()
                        .and_then(|v| v.kind())
                        .is_some_and(|v| v.extended().is_none())
                {
                    // The retained decoder owns typed dimensions, including
                    // their exact failing token. Keep name-resolution failures
                    // with the module that owns the declaration environment.
                    match self.types.storage_annotation(&annotation) {
                        Ok(kind) => return Ok((Some(Box::new(kind)), Default::default())),
                        Err(error)
                            if error.code == "source-semantics/unsupported-kind-dimension" =>
                        {
                            return Err(error.into());
                        }
                        Err(_) => {}
                    }
                }
                return Err(SourceSemanticError::unsupported_kind(
                    SourceSemanticAnchor::for_node(node),
                    message,
                )
                .into());
            }
        };
        let kind = match kind {
            Kind::Option(item) if *item == Kind::Any => Kind::Option(Box::new(Kind::Dynamic)),
            other => other,
        };
        Ok((Some(Box::new(kind)), timing))
    }

    pub(super) fn direct_reference(node: &Node) -> Option<String> {
        let root = Self::operand_root(node);
        (root.kind() == K::Identifier)
            .then(|| text(&root).ok())
            .flatten()
    }

    fn operand_root(n: &Node) -> Node {
        // Wrappers carry no operand decision. Walk them without keeping a
        // full expression frame for every pair of parentheses. A match or
        // any non-singleton still needs its own dispatch and diagnostic.
        let mut current = n.clone();
        while matches!(
            current.kind(),
            K::Expression
                | K::Variable
                | K::Structure
                | K::ParentheticalExpression
                | K::RangeExpression
                | K::Factor
                | K::Slice
                | K::SliceRef
                | K::TuplePattern
                | K::MatrixColumn
                | K::CallArgument
                | K::FormulaSubscript
                | K::RangeSubscript
                | K::Table
                | K::Pattern
                | K::ComprehensionQualifier
        ) {
            let mut children = current.children();
            let Some(inner) = children.next() else { break };
            if children.next().is_some()
                || d::FactorSyntax::cast(current.clone()).is_some_and(|f| f.transpose().is_some())
            {
                break;
            }
            current = inner;
        }
        current
    }

    pub(crate) fn resolve_operand(&self, n: &Node) -> CheckResult<Expr> {
        let current = Self::operand_root(n);
        // A nested arm keeps a reference to its parent until its body
        // is resolved. Keep the general expression dispatcher off that path.
        let result = match current.kind() {
            K::Expression => self.resolve_match(&current),
            K::MatrixComprehension | K::SetComprehension => self.resolve_iteration(&current),
            _ => self.resolve_expression(&current),
        };
        result.map_err(|error| error.at(&current))
    }

    fn resolve_match(&self, n: &Node) -> CheckResult<Expr> {
        let mut children = n.children();
        let subject = children.next().ok_or_else(|| unsupported(n))?;
        let subject = Box::new(self.resolve_operand(&subject)?);
        let mut arms = Vec::new();
        let mut tuple_subject = false;
        for node in children {
            if node.kind() != K::MatchArm {
                return Err(unsupported(n).into());
            }
            let arm = syntax::retained::arm(&node)?;
            // Repeated fields compare against the first binding. A nested
            // pattern also needs the whole subject. Every arm of this match
            // must agree on one subject layout, including wildcard arms.
            if let Some(pattern) = &arm.pattern
                && let Some(d::PatternValueSyntax::Tuple(tuple)) = pattern.value()
            {
                let mut unique = BTreeSet::new();
                tuple_subject |= tuple.items().iter().any(|item| {
                    !matches!(
                        item.value(),
                        Some(
                            d::PatternValueSyntax::Wildcard(_)
                                | d::PatternValueSyntax::Expression(_)
                        )
                    )
                }) || crate::source_semantics::generator_bindings(pattern)?
                    .into_iter()
                    .any(|(name, annotation)| annotation.is_some() || !unique.insert(name));
            }
            arms.push(arm);
        }
        if arms.is_empty() {
            return Err(unsupported(n).into());
        }
        let arms = arms
            .iter()
            .map(|arm| self.lower_match_arm(arm, tuple_subject))
            .collect::<CheckResult<_>>()?;
        Ok(Expr::Match(subject, arms, Site::at(n)))
    }

    fn resolve_expression(&self, n: &Node) -> CheckResult<Expr> {
        let expr = |n: &Node| self.resolve_operand(n);
        let children = n.children().collect::<Vec<_>>();
        let parts = children.as_slice();
        // Receiver notation contributes argument zero. Retain the same
        // argument order and spelling as a qualified call, including labels.
        let call = |name: String,
                    receiver: Option<Expr>,
                    arguments: Vec<d::AnyCallArgumentSyntax>,
                    site: &Node|
         -> CheckResult<Expr> {
            let (names, values) =
                crate::source_semantics::ordered_arguments(arguments, receiver.is_some())?;
            let names = if site.kind() != K::FsmPipe && names.iter().all(String::is_empty) {
                Box::default()
            } else {
                names.into_boxed_slice()
            };
            Ok(Expr::Call(
                name,
                receiver
                    .into_iter()
                    .map(Ok)
                    .chain(values.iter().map(|v| expr(v.syntax())))
                    .collect::<CheckResult<_>>()?,
                instruction::CallLayout { names, first: 0 },
                Site::at(site),
            ))
        };
        let list = |node: &Node| {
            node.children()
                .map(|e| expr(&e))
                .collect::<CheckResult<Vec<_>>>()
        };
        Ok(match (n.kind(), parts) {
            (K::Literal, _) => return self.resolve_literal(n),
            (K::TupleStruct, _) => {
                let tag = d::TupleStructSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
                let name = tag.name().ok_or_else(|| unsupported(n))?;
                let value = tag.value().ok_or_else(|| unsupported(n))?;
                Expr::Tag {
                    name: text(name.syntax())?,
                    annotation: None,
                    value: Some(Box::new(expr(value.syntax())?)),
                    checked: Site::at(n),
                }
            }
            (K::Identifier | K::PrefixedContextPath | K::ContextValue, _) => {
                let name = text(n)?;
                // Only a bare transport port is itself a standalone input.
                // A nested reference needs the provider's checked authority.
                if name.starts_with('@')
                    && name.contains('/')
                    && self.isolated_root() != Some(crate::SourceSemanticAnchor::for_node(n))
                {
                    Expr::Port(name, Site::at(n))
                } else {
                    Expr::Name(name)
                }
            }
            (K::Variable, [id, _])
                if id.kind() == K::Identifier && self.host_input_sites.contains(&n.id()) =>
            {
                return expr(id);
            }
            (K::Variable, [id, _]) if id.kind() == K::Identifier => {
                let (name, target) = parameter(n)?;
                if name.starts_with('@') {
                    return Err(unsupported(n).into());
                }
                Expr::Cast(name, Box::new(self.kinds.resolve(&target)?), Site::at(n))
            }
            (K::NegateFactor, [value]) => Expr::Negate(Box::new(expr(value)?), Site::at(n)),
            (K::NotFactor, _) => {
                let factor = d::NotFactorSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
                let op = factor.operator().ok_or_else(|| unsupported(n))?;
                let value = factor.operand().ok_or_else(|| unsupported(n))?;
                Expr::Call(
                    "logic/not".into(),
                    vec![expr(value.syntax())?],
                    Default::default(),
                    Site::at(op.syntax()),
                )
            }
            (K::Factor | K::Slice | K::SliceRef, [base, selectors @ ..]) => {
                let mut value = expr(base)?;
                if d::FactorSyntax::cast(n.clone()).is_some_and(|f| f.transpose().is_some()) {
                    value = Expr::Call(
                        crate::source_semantics::TRANSPOSE_OPERATOR.into(),
                        vec![value],
                        Default::default(),
                        Site::at(n),
                    );
                }
                for s in selectors {
                    match s.kind() {
                        K::ReceiverMember => {
                            let suffix = d::ReceiverMemberSyntax::cast(s.clone())
                                .ok_or_else(|| unsupported(s))?;
                            let member = suffix.name().ok_or_else(|| unsupported(s))?;
                            let arguments = suffix
                                .arguments()
                                .map(|a| a.arguments())
                                .unwrap_or_default();
                            value = call(text(member.syntax())?, Some(value), arguments, s)?;
                        }
                        K::SubscriptList => {
                            for sub in s.children() {
                                if sub.kind() == K::BracketSubscript {
                                    let axes = sub.children().collect::<Vec<_>>();
                                    if let [all] = axes.as_slice()
                                        && all.kind() == K::SelectAllSubscript
                                    {
                                        value = Expr::Axis(
                                            Box::new(value),
                                            Box::new([None]),
                                            Site::at(&sub),
                                        );
                                        continue;
                                    }
                                    if let [row, col] = axes.as_slice() {
                                        let selector = |item: &Node| match item.kind() {
                                            K::FormulaSubscript | K::RangeSubscript => {
                                                expr(item).map(Some)
                                            }
                                            K::SelectAllSubscript => Ok(None),
                                            _ => Err(unsupported(&sub).into()),
                                        };
                                        value = Expr::Axis(
                                            Box::new(value),
                                            Box::new([selector(row)?, selector(col)?]),
                                            Site::at(&sub),
                                        );
                                        continue;
                                    }
                                }
                                if sub.kind() == K::SwizzleSubscript {
                                    let fields = d::SwizzleSubscriptSyntax::cast(sub.clone())
                                        .ok_or_else(|| unsupported(&sub))?;
                                    let names = fields
                                        .identifiers()
                                        .map(|field| text(field.syntax()))
                                        .collect::<Result<Vec<_>>>()?;
                                    value = Expr::Field(Box::new(value), names, Site::at(&sub));
                                    continue;
                                }
                                let item = only(&sub)?;
                                value = match sub.kind() {
                                    K::DotSubscript => Expr::Field(
                                        Box::new(value),
                                        vec![text(&item)?],
                                        Site::at(&sub),
                                    ),
                                    K::DotSubscriptInt => {
                                        let integer = d::IntegerLiteralSyntax::cast(item)
                                            .ok_or_else(|| unsupported(&sub))?;
                                        let (digits, suffix) =
                                            syntax::retained::integer_parts(&integer)?;
                                        Expr::Index(
                                            Box::new(value),
                                            Box::new(self.resolve_number(
                                                digits,
                                                suffix,
                                                Some(integer.syntax()),
                                            )?),
                                            Site::at(&sub),
                                        )
                                    }
                                    K::BracketSubscript | K::BraceSubscript => Expr::Index(
                                        Box::new(value),
                                        Box::new(expr(&item)?),
                                        Site::at(&sub),
                                    ),
                                    _ => return Err(unsupported(&sub).into()),
                                };
                            }
                        }
                        _ => return Err(unsupported(s).into()),
                    }
                }
                value
            }
            (K::RangeExpression, _) => {
                let range =
                    d::RangeExpressionSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
                let bounds = range.bounds();
                let operators = range.operators();
                if !matches!(bounds.len(), 2 | 3) || bounds.len() != operators.len() + 1 {
                    return Err(unsupported(n).into());
                }
                let op = operators.last().ok_or_else(|| unsupported(n))?;
                let terminal = d::OperatorSyntax::cast(op.syntax().clone())
                    .and_then(|op| op.semantic())
                    .ok_or_else(|| unsupported(n))?;
                Expr::Range(
                    bounds
                        .iter()
                        .map(|b| expr(b.syntax()))
                        .collect::<CheckResult<_>>()?,
                    terminal,
                    Site::at(n),
                )
            }
            (
                K::PowerExpression
                | K::AdditiveExpression
                | K::MultiplicativeExpression
                | K::ComparisonExpression
                | K::LogicExpression
                | K::SetExpression
                | K::TableExpression,
                [first, rest @ ..],
            ) => {
                if rest.len() % 2 != 0 || rest.len() > 256 {
                    return Err(unsupported(n).into());
                }
                let mut value = expr(first)?;
                for (index, pair) in rest.chunks_exact(2).enumerate() {
                    if let Some(operator) =
                        d::OperatorSyntax::cast(pair[0].clone()).and_then(|node| node.semantic())
                        && let Some(name) = crate::source_semantics::catalog_operator(operator)
                    {
                        value = Expr::Call(
                            name.to_owned(),
                            vec![value, expr(&pair[1])?],
                            Default::default(),
                            Site::at(&pair[0]),
                        );
                        continue;
                    }
                    let op = text(&pair[0])?.trim().to_owned();
                    value = Expr::Binary(
                        Box::new(value),
                        op,
                        Box::new(expr(&pair[1])?),
                        // A flat operator chain has one retained node for
                        // its result. Earlier folds have distinct operators.
                        Site::at(if (index + 1) * 2 == rest.len() {
                            n
                        } else {
                            &pair[0]
                        }),
                    );
                }
                value
            }
            (K::FunctionCall | K::FsmPipe, _) => {
                let (name, arguments) = match parts {
                    [name, arguments] if n.kind() == K::FunctionCall => {
                        let list = d::ArgumentListSyntax::cast(arguments.clone())
                            .ok_or_else(|| unsupported(arguments))?;
                        (text(name)?, list.arguments())
                    }
                    _ => {
                        let pipe =
                            d::FsmPipeSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
                        let instance = pipe.instance().ok_or_else(|| unsupported(n))?;
                        let name = instance.name().ok_or_else(|| unsupported(n))?;
                        if !pipe.stages().is_empty() {
                            if !self.open_document
                                || self.machines.contains_key(&text(name.syntax())?)
                            {
                                return Err(
                                    "a declared FSM invocation cannot append an undeclared pipe"
                                        .into(),
                                );
                            }
                            let (layout, expressions) =
                                crate::source_semantics::fsm_operands(&pipe)?;
                            let inputs = expressions
                                .iter()
                                .map(|value| expr(value.syntax()))
                                .collect::<CheckResult<_>>()?;
                            return Ok(Expr::Fsm(Box::new(layout), inputs, Site::at(n)));
                        }
                        (
                            text(name.syntax())?,
                            instance
                                .arguments()
                                .map(|a| a.arguments())
                                .unwrap_or_default(),
                        )
                    }
                };
                call(name, None, arguments, n)?
            }
            (K::LambdaExpression, [inputs @ .., body]) => Expr::Lambda(
                inputs
                    .iter()
                    .map(|arg| {
                        let (name, k) = binding(arg)?;
                        let param = k.map(|k| self.kinds.parameter(&name, &k)).transpose()?;
                        Ok((name, param))
                    })
                    .collect::<CheckResult<_>>()?,
                Box::new(expr(body)?),
                Site::at(n),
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
                    let arguments = crate::source_semantics::application_arguments(&stage)?;
                    let count = crate::source_semantics::application_count(&stage)?;
                    let mut args = arguments
                        .values
                        .iter()
                        .map(|arg| match arg {
                            Some(arg) => expr(arg.syntax()),
                            None => Ok(Expr::Name(CheckedRepeat::CARRIER.into())),
                        })
                        .collect::<CheckResult<Vec<_>>>()?;
                    let labels = if arguments.names.iter().all(String::is_empty) {
                        Box::default()
                    } else {
                        arguments.names
                    };
                    let site = Site::at(stage.syntax());
                    let mut layout = instruction::CallLayout {
                        names: labels,
                        first: 0,
                    };
                    value = match count {
                        None => {
                            layout.first = arguments.carrier;
                            args[layout.first] = value;
                            args[..=layout.first].rotate_right(1);
                            Expr::Call(callback, args, layout, site)
                        }
                        Some(count) => Expr::Pipe {
                            initial: Box::new(value),
                            count: count.try_map(|x| expr(x.syntax()).map(Box::new))?,
                            step: Box::new(Expr::Call(callback, args, layout, site)),
                            checked: Site::at(stage.syntax()),
                        },
                    };
                }
                value
            }
            (K::ArrayPattern, _) => {
                let array = d::ArrayPatternSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
                let row = array
                    .elements()
                    .into_iter()
                    .map(|element| {
                        if element.rest().is_some() {
                            return Err("array values cannot contain a spread or rest item".into());
                        }
                        expr(element.pattern().ok_or_else(|| unsupported(n))?.syntax())
                    })
                    .collect::<CheckResult<_>>()?;
                Expr::Matrix(vec![row], Site::at(n))
            }
            (K::Matrix, rows) => Expr::Matrix(
                rows.iter().map(list).collect::<CheckResult<_>>()?,
                Site::at(n),
            ),
            // State transitions retain the value in pattern syntax. A
            // grouped value is transparent, while a tuple keeps its order.
            (K::Tuple | K::TuplePattern, _) => Expr::Tuple(list(n)?),
            (K::EmptySet, _) => Expr::Set(Vec::new(), Site::at(n)),
            (K::EmptyMap, _) => Expr::Map {
                entries: Vec::new(),
                checked: Site::at(n),
                unsigned_counts: false,
            },
            (K::Set, _) => Expr::Set(list(n)?, Site::at(n)),
            (K::Record, entries) => {
                let mut fields = Vec::with_capacity(entries.len());
                let mut names = BTreeSet::new();
                for entry in entries {
                    let field = d::RecordBindingSyntax::cast(entry.clone())
                        .ok_or_else(|| unsupported(entry))?;
                    let key = field.name().ok_or_else(|| unsupported(entry))?;
                    let name = text(key.syntax())?;
                    if !names.insert(name.clone()) {
                        return Err(CheckError::from(format!("duplicate field '{name}'"))
                            .occurrence(key.syntax()));
                    }
                    let kind = field
                        .annotation()
                        .map(|annotation| self.kinds.resolve(&kirby(annotation.syntax())?))
                        .transpose()?;
                    let value = field.value().ok_or_else(|| unsupported(entry))?;
                    fields.push((name, kind, expr(value.syntax())?));
                }
                Expr::Record(fields)
            }
            (K::Map, [entry, qualifiers @ ..])
                if entry.kind() == K::MapEntry
                    && qualifiers
                        .first()
                        .is_some_and(|q| q.kind() == K::ComprehensionQualifier) =>
            {
                let entry = d::MapEntrySyntax::cast(entry.clone()).ok_or_else(|| unsupported(n))?;
                let key = entry.key().ok_or_else(|| unsupported(n))?;
                let value = entry.value().ok_or_else(|| unsupported(n))?;
                let unsigned_counts = crate::source_semantics::count_map_literal(&[entry]);
                self.iteration(
                    n,
                    IterationTarget::Map {
                        unsigned_counts,
                        store: Site::at(n),
                    },
                    Expr::Tuple(vec![expr(key.syntax())?, expr(value.syntax())?]),
                    qualifiers,
                )?
            }
            (K::Map, entries) => Expr::Map {
                checked: Site::at(n),
                entries: entries
                    .iter()
                    .map(|e| {
                        let pair = e.children().collect::<Vec<_>>();
                        let [key, value] = pair.as_slice() else {
                            return Err(unsupported(e).into());
                        };
                        Ok((expr(key)?, expr(value)?))
                    })
                    .collect::<CheckResult<_>>()?,
                unsigned_counts: d::MapSyntax::cast(n.clone())
                    .is_some_and(|map| crate::source_semantics::count_map_literal(&map.entries())),
            },
            (K::InlineTable | K::RegularTable | K::FancyTable, _) => {
                let value = d::TableValueSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
                let (header, rows) = crate::source_semantics::table_parts(&value)?;
                let mut columns = Vec::with_capacity(header.len());
                for (name, annotation) in header {
                    if columns.iter().any(|(key, _)| key == &name) {
                        return Err(format!("duplicate column '{name}'").into());
                    }
                    // An absent annotation asks the checker to infer one
                    // column type. Explicit <*> allows a different kind per row.
                    let kind = match annotation {
                        Some(a) => Some(match self.kinds.resolve(&kirby(a.syntax())?)? {
                            Kind::Any => Kind::Dynamic,
                            kind => kind,
                        }),
                        None => None,
                    };
                    columns.push((name, kind));
                }
                let rows = rows
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|e| expr(e.syntax()))
                            .collect::<CheckResult<Vec<_>>>()
                    })
                    .collect::<CheckResult<Vec<_>>>()?;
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
                Expr::Table {
                    columns,
                    rows,
                    checked: Site::at(n),
                }
            }
            _ => return Err(unsupported(n).into()),
        })
    }

    fn resolve_iteration(&self, n: &Node) -> CheckResult<Expr> {
        let mut children = n.children();
        let result = children.next().ok_or_else(|| unsupported(n))?;
        let target = if n.kind() == K::SetComprehension {
            IterationTarget::Set
        } else {
            IterationTarget::Matrix
        };
        self.iteration(
            n,
            target,
            self.resolve_operand(&result)?,
            &children.collect::<Vec<_>>(),
        )
    }

    fn iteration(
        &self,
        n: &Node,
        target: IterationTarget,
        value: Expr,
        qualifiers: &[Node],
    ) -> CheckResult<Expr> {
        let expr = |n: &Node| self.resolve_operand(n);
        let clauses = qualifiers
            .iter()
            .map(|qualifier| {
                let node = only(qualifier)?;
                Ok(match node.kind() {
                    K::Generator => {
                        let children = node.children().collect::<Vec<_>>();
                        let [pattern, src] = children.as_slice() else {
                            return Err(unsupported(&node).into());
                        };
                        Clause::Generator(binding_pattern(pattern, Some(&self.kinds))?, expr(src)?)
                    }
                    K::VariableDefine => {
                        let stmt = self.lower_statement(syntax::retained::statement(&node)?)?;
                        if !matches!(stmt.form, Form::Define { mutable: false, .. }) {
                            return Err(
                                "collection definitions are immutable lexical values".into()
                            );
                        }
                        Clause::Define(Box::new(stmt))
                    }
                    _ => Clause::Filter(expr(&node)?),
                })
            })
            .collect::<CheckResult<Vec<_>>>()?;
        if clauses.is_empty() {
            return Err(unsupported(n).into());
        }
        Ok(Expr::Comprehension {
            target,
            checked: Site::at(n),
            value: Box::new(value),
            clauses,
        })
    }

    fn resolve_number(
        &self,
        digits: String,
        suffix: Option<String>,
        token: Option<&Node>,
    ) -> CheckResult<Expr> {
        let suffix = match suffix {
            Some(k) => Some(self.kinds.suffix(&k).map_err(|message| {
                match token {
                    Some(node) => {
                        CheckError::new("source-semantics/unsupported-number-kind-suffix", message)
                            .at(node)
                    }
                    None => CheckError::from(message),
                }
            })?),
            None if crate::source_semantics::explicitly_based_integer(&digits) => {
                Some(Kind::Numeric(NumericKind::scalar(Repr::I64)))
            }
            None => None,
        };
        if suffix == Some(Kind::Index) {
            return crate::source_semantics::index_literal(&digits)
                .map(Expr::IndexLiteral)
                .ok_or_else(|| {
                    CheckError::new(
                        "source-semantics/invalid-number-literal",
                        format!("invalid index {digits}"),
                    )
                });
        }
        let (unit, destination) = match suffix {
            Some(Kind::Unit(unit)) => (Some(unit), None),
            other => (None, other.map(Box::new)),
        };
        Ok(Expr::Number(
            Box::new(Number::literal(&digits, unit)?),
            destination,
            None,
        ))
    }

    fn resolve_literal(&self, n: &Node) -> CheckResult<Expr> {
        use d::LiteralValueSyntax as Value;
        let lit = d::LiteralSyntax::cast(n.clone()).ok_or_else(|| unsupported(n))?;
        if let Some(literal) = self.types.scalar_literal(&lit)? {
            let kind = payload_kind(&literal.schema(), &[])?;
            let site = Site::at(n);
            site.get_or_init(|| Box::new(kind));
            return Ok(Expr::Literal(literal, site));
        }
        // The token representation precedes any outer store. Check its
        // range and rounding before considering the receiver's kind.
        if let Some(Value::Number(number)) = lit.value() {
            let mut value = if let Some(source) = self.types.suffixed_number(&lit)? {
                let annotation = lit.annotation().ok_or_else(|| unsupported(n))?;
                let target = self.kinds.suffix(&kirby(annotation.syntax())?)?;
                Expr::Number(Box::new(source), Some(Box::new(target)), None)
            } else {
                let (digits, suffix) = number_parts(&lit)?.ok_or_else(|| unsupported(n))?;
                let digits = if suffix.is_none() {
                    crate::source_semantics::canonical_number_source(&number)?.replace('_', "")
                } else {
                    digits
                };
                let token = lit.annotation().is_none().then(|| number.syntax());
                self.resolve_number(digits, suffix, token)?
            };
            if let Expr::Number(_, Some(kind), schema) = &mut value
                && let Some(annotation) = lit.annotation()
            {
                let (payload, optional) = match kind.as_ref() {
                    Kind::Option(inner) => (inner.as_ref(), true),
                    k => (k, false),
                };
                if matches!(payload, Kind::Numeric(k) if k.unit.is_scalar() && k.interval.is_some())
                {
                    *schema = self
                        .types
                        .literal_interval(&annotation, optional)
                        .map(Box::new);
                }
            }
            return Ok(value);
        }
        if let Some(Value::Atom(atom)) = lit.value() {
            let annotation = lit
                .annotation()
                .map(|a| -> CheckResult<_> {
                    let kind = match self.types.atom_annotation(&a)? {
                        Some(kind) => kind,
                        None => self.kinds.resolve(&kirby(a.syntax())?)?,
                    };
                    Ok(Box::new(kind))
                })
                .transpose()?;
            return Ok(Expr::Tag {
                name: text(atom.syntax())?.trim_start_matches(':').to_owned(),
                annotation,
                value: None,
                checked: Site::at(n),
            });
        }
        if let Some(Value::Empty(empty)) = lit.value() {
            let declared = if let Some(annotation) = lit.annotation() {
                let target = self.kinds.resolve(&kirby(annotation.syntax())?)?;
                if !matches!(target, Kind::Option(_)) {
                    return Err(CheckError::new(
                        "source-semantics/incompatible-literal-kind",
                        "empty literals require an optional kind annotation",
                    )
                    .at(empty.syntax()));
                }
                Some(Box::new(target))
            } else {
                None
            };
            return Ok(Expr::Empty(Site::at(empty.syntax()), declared));
        }
        match lit.value() {
            Some(Value::Key(key)) if lit.annotation().is_none() => {
                let name = key.identifier().ok_or_else(|| unsupported(n))?;
                Ok(Expr::Key(text(name.syntax())?))
            }
            Some(Value::KindAnnotation(k)) => {
                let literal = self.types.type_literal(
                    &k,
                    lit.annotation().as_ref(),
                    self.kinds.resolve(&kirby(k.syntax())?),
                )?;
                let site = Site::at(k.syntax());
                site.get_or_init(|| Box::new(literal));
                Ok(Expr::Kind(site))
            }
            _ => Err(unsupported(n).into()),
        }
    }
}
