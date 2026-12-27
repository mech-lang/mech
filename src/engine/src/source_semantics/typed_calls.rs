//! Specialize checked, straight-line expressions into the ordinary source graph.
//! Contexts and callees remain compile-time references. Fixed-scale arithmetic
//! and deferred sends use the same operations as unannotated source.
use super::*;
use crate::draft16::{
    Body, Bound, Destination, Expr, Form, Kind, Module, NumericKind, Program, Repr, Size, Statement,
};
use mech_core::{ExecutionResourceRequest, ResourceDelivery, ResourceIntent};

#[derive(Clone, Copy)]
enum Operand<'a> {
    Value(PendingValue),
    Numeric(PendingValue, &'a Kind),
    Function(&'a str),
    Context(&'a str),
}

#[path = "typed_scalar.rs"]
mod scalar;
use scalar::{Locals, Scalar, Scalars};

#[path = "typed_tick.rs"]
mod tick;
#[path = "typed_events.rs"]
mod events;

type Scope<'a> = BTreeMap<&'a str, Operand<'a>>;

struct Inliner<'a, 'd> {
    modules: &'a Program,
    builder: SemanticBuilder,
    source: &'d SyntaxNode,
    /// Retain all requirements, including the possible sends of open parameters.
    required: BTreeSet<(&'a str, &'a str)>,
    emitted: BTreeSet<(&'a str, &'a str)>,
    writes: Bound,
    send_guard: Option<PendingValue>,
    remaining: usize,
}

fn terminal(provider: &str) -> Option<(&'static str, &'static str)> {
    match provider {
        "cli/stdout" | "cli://stdout" | "cli://cli/stdout" => Some(("cli://cli/stdout", "stdout")),
        "cli/stderr" | "cli://stderr" | "cli://cli/stderr" => Some(("cli://cli/stderr", "stderr")),
        _ => None,
    }
}

impl CanonicalSourceFrontend {
    /// Lower only already checked and linked implementations. The retained
    /// document supplies the owner and diagnostic anchor, never source text.
    pub fn compile_checked_calls(
        &self,
        document: &DocumentSyntax,
        program: &Program,
        entry: &str,
        catalog: Arc<mech_core::FunctionCatalog>,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        self.compile_checked_graph(document, program, entry, catalog, Default::default())
    }

    pub fn compile_checked_graph(
        &self,
        document: &DocumentSyntax,
        program: &Program,
        entry: &str,
        catalog: Arc<mech_core::FunctionCatalog>,
        options: crate::draft16::Optimizations,
    ) -> Result<CanonicalSourceProgram, SourceSemanticError> {
        reject_recovered_syntax(document)?;
        let source = document.syntax();
        let anchor = SourceSemanticAnchor::for_node(source);
        let mut inliner = Inliner {
            modules: program,
            builder: SemanticBuilder::with_function_catalog(anchor, catalog)?,
            source,
            required: BTreeSet::new(),
            emitted: BTreeSet::new(),
            writes: Bound::ZERO,
            send_guard: None,
            // Cap expansion even for an acyclic but exponentially shared DAG.
            remaining: 4096,
        };
        let module = program
            .module(entry)
            .ok_or_else(|| inliner.unsupported("unlinked entry"))?;
        if module.handlers.len() == 1
            && module.has_handler("tick")
            && module.views().all(|(p, _)| terminal(p).is_some())
        {
            return inliner.tick(document, module);
        }
        if !module.handlers.is_empty() {
            return inliner.events(document, module, options);
        }
        let body = module
            .straight_line_entry()
            .ok_or_else(|| inliner.unsupported("reactive handlers"))?;
        // For now specialize only the fixed, send-only text interfaces. An
        // unused view is still a schema obligation, independent of its grant.
        for (provider, view) in module.views() {
            if terminal(provider).is_none()
                || view.iter().any(|access| {
                    access.operation != ":write"
                        || !matches!(access.path.as_str(), "line" | "text")
                        || access.payload != Some(Kind::String)
                })
            {
                return Err(inliner.unsupported("provider view outside the terminal text contract"));
            }
        }
        for action in module.requirements() {
            if action.assignment
                || action.access.operation != ":write"
                || action.access.payload != Some(Kind::String)
            {
                return Err(inliner.unsupported("a non-send provider action"));
            }
            inliner
                .required
                .insert((&action.provider, &action.access.path));
        }
        let mut scope = Scope::new();
        let Some(Operand::Value(last) | Operand::Numeric(last, _)) =
            inliner.block(module, &mut scope, body, 0)?
        else {
            return Err(inliner.unsupported("no concrete result"));
        };
        // In particular, a silent implementation of a broad open writer
        // cannot remove its caller's grant requirement by being inlined.
        if inliner.writes > module.writes() {
            return Err(inliner.unsupported("more sends than the checked write bound"));
        }
        if inliner.required != inliner.emitted {
            return Err(inliner.unsupported("inlining would erase a callback grant requirement"));
        }
        inliner.builder.publish("result", None, last, source);
        let mut graph = inliner.builder.finish()?;
        graph.document_owner = Some(document.scope_id());
        graph.document_outputs = Box::new([SourceDocumentOutput {
            output: 0,
            kind: SourceDocumentOutputKind::Program,
            visible: true,
        }]);
        Ok(graph)
    }
}

impl<'a> Inliner<'a, '_> {
    fn unsupported(&self, cause: &str) -> SourceSemanticError {
        SourceSemanticError {
            code: "source-semantics/unsupported-checked-call",
            message: format!("cannot specialize checked calls with {cause}"),
            anchor: self.builder.anchor,
        }
    }

    fn lookup(
        &self,
        module: &'a Module,
        scope: &Scope<'a>,
        name: &str,
        depth: usize,
    ) -> Result<Operand<'a>, SourceSemanticError> {
        if let Some(value) = scope.get(name) {
            return Ok(*value);
        }
        if depth == 0
            && let Some(provider) = module.context_provider(name)
        {
            return Ok(Operand::Context(provider));
        }
        module
            .callable_origin(name)
            .map(Operand::Function)
            .ok_or_else(|| self.unsupported(&format!("unresolved static operand {name}")))
    }

    fn block(
        &mut self,
        module: &'a Module,
        scope: &mut Scope<'a>,
        statements: &'a [Statement],
        depth: usize,
    ) -> Result<Option<Operand<'a>>, SourceSemanticError> {
        let mut last = None;
        let mut locals = Locals::new();
        for (i, statement) in statements.iter().enumerate() {
            // Only closed bindings have a complete, checked storage kind.
            // Never generate a plain f64 state slot for a mutable quantity:
            // the state migration identity would lose its dimension.
            if depth == 0 && module.views().next().is_none() {
                let numeric = match &statement.form {
                    Form::Define {
                        name,
                        mutable: false,
                        value,
                        ..
                    } => module.checked().get(name).map(|v| (Some(name), value, v)),
                    Form::Evaluate(value) if i + 1 == statements.len() => {
                        module.checked().last().map(|v| (None, value, v))
                    }
                    _ => None,
                };
                if let Some((name, expr, checked)) = numeric
                    && checked.kind() == &Kind::Bool
                    && matches!(expr, Expr::Binary(..))
                {
                    let mut graph = Scalars {
                        builder: &mut self.builder,
                        program: self.modules,
                        syntax: self.source,
                        remaining: &mut self.remaining,
                    };
                    let result = Operand::Value(graph.comparison(
                        module,
                        &locals,
                        expr,
                        &BTreeMap::new(),
                    )?);
                    if let Some(key) = name {
                        scope.insert(key, result);
                    }
                    last = Some(result);
                    continue;
                }
                if let Some((name, expr, checked)) = numeric
                    && matches!(checked.kind(), Kind::Numeric(_) | Kind::Matrix(..))
                {
                    let kind = checked.kind();
                    let edge = if let Kind::Numeric(k) = kind {
                        let mut graph = Scalars {
                            builder: &mut self.builder,
                            program: self.modules,
                            syntax: self.source,
                            remaining: &mut self.remaining,
                        };
                        let expected = matches!(
                            &statement.form,
                            Form::Define {
                                annotation: Some(_),
                                ..
                            }
                        )
                        .then_some(k);
                        let raw = graph.expression(
                            module,
                            &locals,
                            expr,
                            expected,
                            Destination::Initializer,
                            0,
                        )?;
                        graph.convert(raw, k, Destination::Initializer)?.edge()
                    } else {
                        self.quantity(scope, expr, kind, Destination::Initializer)?
                    };
                    let operand = Operand::Numeric(edge, kind);
                    if let Some(key) = name {
                        if let Kind::Numeric(k) = kind {
                            locals.insert(key.as_str(), Scalar::stored(edge, k));
                        }
                        scope.insert(key, operand);
                    }
                    last = Some(operand);
                    continue;
                }
            }
            match &statement.form {
                Form::Define {
                    name,
                    mutable: false,
                    value,
                    ..
                } => {
                    let operand = self.operand(module, scope, value, depth)?;
                    scope.insert(name, operand);
                    last = Some(operand);
                }
                Form::Evaluate(value) => last = Some(self.operand(module, scope, value, depth)?),
                Form::Update {
                    target: Expr::Name(target),
                    operator,
                    value,
                } if operator == "<-" => {
                    let (context, path) = target
                        .split_once('/')
                        .ok_or_else(|| self.unsupported("an invalid send target"))?;
                    let Operand::Context(provider) = self.lookup(module, scope, context, depth)?
                    else {
                        return Err(self.unsupported("a dynamic send target"));
                    };
                    let Operand::Value(payload) = self.operand(module, scope, value, depth)? else {
                        return Err(self.unsupported("a non-text payload"));
                    };
                    let (uri, name) = terminal(provider)
                        .ok_or_else(|| self.unsupported("a non-terminal provider"))?;
                    if !self.required.contains(&(provider, path)) {
                        return Err(
                            self.unsupported("a send not authorized by the checked interface")
                        );
                    }
                    self.emitted.insert((provider, path));
                    self.writes = self.writes.sequence(Bound::Finite(1));
                    let request = ExecutionResourceRequest {
                        base_uri: uri.into(),
                        path: path.into(),
                        context_name: name.into(),
                        operation: "write".into(),
                        intent: ResourceIntent::Send,
                        delivery: ResourceDelivery::Snapshot,
                    };
                    self.builder.emit_resource_effect(
                        &format!("@{name}/{path}"),
                        payload,
                        self.source,
                        if self.send_guard.is_some() {
                            "resource/send-if"
                        } else {
                            "resource/send"
                        },
                        request,
                        self.send_guard,
                    )?;
                }
                _ => return Err(self.unsupported("a mutable binding or local declaration")),
            }
        }
        Ok(last)
    }

    // A unit disappears from a machine operation only after comparing its
    // normalized dimension, scale, representation and every axis on both
    // inputs and the result. The ordinary builder still resolves the physical
    // operation and owns its artifact contract.
    fn quantity(
        &mut self,
        scope: &Scope<'a>,
        expr: &'a Expr,
        kind: &Kind,
        site: Destination,
    ) -> Result<PendingValue, SourceSemanticError> {
        let element = match kind {
            Kind::Matrix(element, _) => element.as_ref(),
            scalar => scalar,
        };
        let Kind::Numeric(k) = element else {
            return Err(self.unsupported("a non-numeric element"));
        };
        if k.repr != Repr::F64 || k.interval.is_some() {
            return Err(self.unsupported("a non-f64 quantity"));
        }
        match expr {
            Expr::Name(name) => match scope.get(name.as_str()) {
                Some(Operand::Numeric(edge, actual)) if *actual == kind => Ok(*edge),
                _ => Err(self.unsupported("a change of scale, representation or shape")),
            },
            Expr::Binary(left, op, right) if matches!(op.as_str(), "+" | "-") => {
                let left = self.quantity(scope, left, kind, Destination::Operand)?;
                let right = self.quantity(scope, right, kind, Destination::Operand)?;
                let op = if op == "+" {
                    CanonicalOperator::Add
                } else {
                    CanonicalOperator::Subtract
                };
                self.builder.emit_operator(op, left, right, self.source)
            }
            Expr::Matrix(rows) if let Kind::Matrix(_, axes) = kind => {
                let [Size::Fixed(h), Size::Fixed(w)] = axes.as_slice() else {
                    return Err(self.unsupported("dynamic quantity axes"));
                };
                if rows.len() as u64 != *h || rows.iter().any(|r| r.len() as u64 != *w) {
                    return Err(self.unsupported("incompatible quantity axes"));
                }
                let items = rows
                    .iter()
                    .flatten()
                    .map(|value| self.literal(value, k, site))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(self.builder.constant_exact(
                    SchemaBody::Matrix {
                        element: Box::new(builtin_schema_draft(BuiltinSchema::F64).body),
                        dimensions: Box::new([
                            DimensionExpr::Constant(*h),
                            DimensionExpr::Constant(*w),
                        ]),
                    },
                    ValueDataDraft::Matrix(items.into_boxed_slice()),
                ))
            }
            _ if matches!(kind, Kind::Numeric(_)) => {
                let data = self.literal(expr, k, site)?;
                Ok(self.builder.constant(BuiltinSchema::F64, data))
            }
            _ => Err(self.unsupported("an unsupported matrix expression")),
        }
    }

    fn literal(
        &self,
        expr: &Expr,
        k: &NumericKind,
        site: Destination,
    ) -> Result<ValueDataDraft, SourceSemanticError> {
        let (value, negate) = match expr {
            Expr::Negate(inner) => (inner.as_ref(), true),
            _ => (expr, false),
        };
        let Expr::Number(n, suffix) = value else {
            return Err(self.unsupported("a non-literal scalar initializer"));
        };
        if suffix
            .as_deref()
            .is_some_and(|suffix| !matches!(suffix, Kind::Numeric(actual) if actual == k))
            || n.unit().is_some_and(|unit| unit != &k.unit)
        {
            return Err(self.unsupported("a literal requiring scale or representation conversion"));
        }
        let n = n
            .convert(
                k,
                if suffix.is_some() {
                    Destination::Initializer
                } else {
                    site
                },
            )
            .map_err(|e| self.unsupported(&e))?;
        let magnitude = n
            .as_f64()
            .ok_or_else(|| self.unsupported("an unknown quantity"))?;
        Ok(ValueDataDraft::F64(F64Bits::from_f64(if negate {
            -magnitude
        } else {
            magnitude
        })))
    }

    fn operand(
        &mut self,
        module: &'a Module,
        scope: &Scope<'a>,
        expr: &'a Expr,
        depth: usize,
    ) -> Result<Operand<'a>, SourceSemanticError> {
        self.remaining = self
            .remaining
            .checked_sub(1)
            .ok_or_else(|| self.unsupported("excessive inline expansion"))?;
        match expr {
            Expr::Text(text) => Ok(Operand::Value(
                self.builder
                    .constant(BuiltinSchema::String, ValueDataDraft::String(text.clone())),
            )),
            Expr::Name(name) => self.lookup(module, scope, name, depth),
            Expr::Call(name, args) if depth < 32 => {
                let Operand::Function(origin) = self.lookup(module, scope, name, depth)? else {
                    return Err(self.unsupported("a non-static callback"));
                };
                let (home, key) = origin
                    .rsplit_once('/')
                    .ok_or_else(|| self.unsupported("an invalid call origin"))?;
                let home = self
                    .modules
                    .module(home)
                    .ok_or_else(|| self.unsupported("an unlinked call"))?;
                let function = home
                    .implementation(key)
                    .ok_or_else(|| self.unsupported("an absent body"))?;
                let Body::Block(body) = &function.body else {
                    return Err(self.unsupported("a conditional callback"));
                };
                let signature = &function.signature;
                if signature.inputs.len() != args.len() || *signature.result != Kind::String {
                    return Err(self.unsupported("a non-text result or incompatible arity"));
                }
                // Evaluate actuals in order before emitting any instruction
                // in the body. Reuse the resulting edge at every observation.
                let mut locals = Scope::new();
                for (p, arg) in signature.inputs.iter().zip(args) {
                    let value = self.operand(module, scope, arg, depth)?;
                    if p.consume
                        || !matches!(
                            (&p.kind, value),
                            (Kind::String, Operand::Value(_))
                                | (Kind::Function(_), Operand::Function(_))
                                | (Kind::Context(_), Operand::Context(_))
                        )
                    {
                        return Err(self.unsupported("a nontrivial parameter conversion"));
                    }
                    let key = p
                        .name
                        .as_deref()
                        .ok_or_else(|| self.unsupported("an unnamed parameter"))?;
                    locals.insert(key, value);
                }
                let last = self.block(home, &mut locals, body, depth + 1)?;
                let result = match &function.output {
                    Some(output) => locals.get(output.as_str()).copied(),
                    None => last,
                };
                if let Some(text @ Operand::Value(_)) = result {
                    Ok(text)
                } else {
                    Err(self.unsupported("an absent text result"))
                }
            }
            _ => Err(self.unsupported("an unsupported operand or recursive call")),
        }
    }
}
