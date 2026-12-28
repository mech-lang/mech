//! Specialize checked, straight-line expressions into the ordinary source graph.
//! Contexts and callees remain compile-time references. Fixed-scale arithmetic
//! and deferred sends use the same operations as unannotated source.
use super::*;
use crate::draft16::{
    Body, Bound, CheckedOperation, Destination, Dispatch, Expr, Form, Kind, Module, NumericKind,
    Program, Repr, Size, Statement,
};
use mech_core::{ExecutionResourceRequest, ResourceDelivery, ResourceIntent};

#[derive(Clone, Copy)]
enum Operand<'a> {
    Value(PendingValue),
    Numeric(PendingValue, &'a Kind),
    Function(&'a str, Option<&'a crate::draft16::Signature>),
    Lambda(&'a Module, &'a crate::draft16::CheckedLambda),
    // Index in the current call's immutable selector snapshots. Passing a
    // callback does not pick a target or issue an effect.
    Writer(usize),
    Context { provider: &'a str, name: &'a str },
}

impl<'a> Operand<'a> {
    fn function(target: &'a crate::draft16::SelectedFunction) -> Self {
        Self::Function(&target.origin, Some(&target.signature))
    }

    // The checker only supplies a target for an immutable closed binding.
    // Neither the presence of a handler nor a call's result type can turn
    // such a binding into a replaceable host selector.
    fn bound(statement: &'a Statement) -> Option<Self> {
        statement
            .checked
            .get()?
            .function
            .as_deref()
            .map(Self::function)
    }
}

#[path = "typed_scalar.rs"]
mod scalar;
use scalar::{Locals, Scalar, Scalars};

#[path = "typed_aggregates.rs"]
mod aggregates;
#[path = "typed_events.rs"]
mod events;
#[path = "typed_tick.rs"]
mod tick;

type Scope<'a> = BTreeMap<&'a str, Operand<'a>>;

// Resource sites live in the outer graph, never in lexical control blocks.
// The checker records the actual result or provider payload at the site.
// The statement need not be a call, and a call can contain other calls.
fn string_boundary(statement: &Statement) -> bool {
    statement
        .checked
        .get()
        .is_some_and(|v| v.kind == Kind::String)
}

#[derive(Clone, Copy)]
enum Trigger<'a> {
    Tick(PendingValue),
    Observation(&'a str, PendingValue),
}

struct Inliner<'a, 'd> {
    modules: &'a crate::draft16::Verified<'a>,
    builder: SemanticBuilder,
    source: &'d SyntaxNode,
    /// Retain all requirements, including the possible sends of open parameters.
    required: BTreeSet<(&'a str, &'a str)>,
    emitted: BTreeSet<(&'a str, &'a str)>,
    writes: Bound,
    send_guard: Option<PendingValue>,
    writers: Vec<tick::Slot<'a>>,
    event: Option<Trigger<'a>>,
    state_units: BTreeMap<String, [u8; 32]>,
    retained: BTreeMap<String, u32>,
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
        let verified = program.verify_checked(|site, message| {
            internal(
                site.map(SourceSemanticAnchor::for_node).unwrap_or(anchor),
                message,
            )
        })?;
        let mut inliner = Inliner {
            modules: &verified,
            builder: SemanticBuilder::with_function_catalog(anchor, catalog)?,
            source,
            required: BTreeSet::new(),
            emitted: BTreeSet::new(),
            writes: Bound::ZERO,
            send_guard: None,
            writers: Vec::new(),
            event: None,
            state_units: BTreeMap::new(),
            retained: BTreeMap::new(),
            // Cap expansion even for an acyclic but exponentially shared DAG.
            remaining: numeric_emission::SPECIALIZATION_BUDGET,
        };
        let module = program
            .module(entry)
            .ok_or_else(|| inliner.unsupported("unlinked entry"))?;
        // Retain declarations at their defining document, including those
        // reached only through a dependency or re-export.
        inliner
            .builder
            .declaration_schemas
            .extend(program.declarations().cloned());
        if module.handlers.len() == 1
            && module.has_handler("tick")
            && module
                .handler_requirements("tick")
                .unwrap_or_default()
                .iter()
                .all(|a| {
                    terminal(&a.provider).is_some()
                        || (a.access.operation == ":read"
                            && matches!(a.access.payload, Some(Kind::Numeric(_))))
                })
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
        let final_operand = inliner.block(module, &mut scope, body, 0)?;
        let (last, result_key) = match final_operand {
            Some(Operand::Numeric(last, kind)) => (last, inliner.output_identity(kind)?),
            Some(Operand::Value(last)) => (last, None),
            _ => return Err(inliner.unsupported("no concrete result")),
        };
        // In particular, a silent implementation of a broad open writer
        // cannot remove its caller's grant requirement by being inlined.
        if inliner.writes > module.writes() {
            return Err(inliner.unsupported("more sends than the checked write bound"));
        }
        inliner.retain_writer_view(module)?;
        let result = inliner.builder.publish_program_result(last, source, true);
        let mut private_states = BTreeMap::new();
        for (name, id) in inliner.retained {
            if module
                .storage_kind(&name)
                .is_some_and(Kind::has_nominal_payload)
            {
                private_states.insert(
                    id,
                    inliner
                        .state_units
                        .remove(&name)
                        .ok_or_else(|| internal(anchor, "missing nominal state key".to_owned()))?,
                );
                continue;
            }
            inliner
                .builder
                .publish_interactive_binding(&name, PendingValue::State(id), source);
        }
        inliner.builder.order_document_state_writers();
        let mut graph = inliner.builder.finish()?;
        graph.state_units = inliner.state_units;
        graph.private_states = private_states;
        if let Some(key) = result_key {
            graph.output_keys.insert(result.output, key);
        }
        graph.document_owner = Some(document.scope_id());
        graph.document_outputs = Box::new([result]);
        Ok(graph)
    }
}

impl<'a> Inliner<'a, '_> {
    /// The producer's physical value continues through the graph, including
    /// normal argument binding. Apply privacy only on its public projection.
    fn output_identity(
        &self,
        kind: &Kind,
    ) -> Result<Option<SemanticIdentity>, SourceSemanticError> {
        if kind.affine() {
            return Err(self.unsupported("export of an affine owner without a transfer boundary"));
        }
        Ok(aggregates::storage_key(kind).map(|key| {
            if kind.has_nominal_payload() {
                SemanticIdentity::Opaque(key)
            } else {
                SemanticIdentity::Public(key)
            }
        }))
    }

    /// A receiver describes the initializer. A retained binding can have
    /// different extents in later turns, even when it starts empty.
    fn binding_kind(
        &self,
        module: &'a Module,
        statement: &'a Statement,
    ) -> Result<&'a Kind, SourceSemanticError> {
        let Form::Define { name, mutable, .. } = &statement.form else {
            return Err(self.unsupported("a non-declaration used as an initializer"));
        };
        if *mutable {
            module.storage_kind(name)
        } else {
            statement.checked.get().map(|receiver| &receiver.kind)
        }
        .ok_or_else(|| self.unsupported("an unresolved binding"))
    }

    fn unsupported(&self, cause: &str) -> SourceSemanticError {
        SourceSemanticError {
            code: "source-semantics/unsupported-checked-call",
            message: format!("cannot specialize checked calls with {cause}"),
            anchor: self.builder.anchor,
        }
    }

    /// An open view remains a load, replacement and commit requirement even
    /// if no linked body uses one of its paths. An always-disabled send is
    /// an ordinary typed requirement witness. It cannot stage an intent and
    /// contributes zero to the activation plan on every load route.
    fn retain_writer_view(&mut self, module: &Module) -> Result<(), SourceSemanticError> {
        if !self.emitted.is_subset(&self.required) {
            return Err(self.unsupported("an effect outside its checked view"));
        }
        for &(provider, path) in self.required.difference(&self.emitted) {
            let (uri, name) = if let Some(terminal) = terminal(provider) {
                terminal
            } else {
                let alias = module
                    .context_for_provider(provider)
                    .ok_or_else(|| self.unsupported("a writer without a resolved provider"))?;
                (provider, alias.trim_start_matches('@'))
            };
            let payload = self
                .builder
                .constant(BuiltinSchema::String, ValueDataDraft::String("".into()));
            let disabled = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
            self.builder.emit_resource_effect(
                &format!("@{name}/{path}"),
                payload,
                self.source,
                "resource/send-if",
                ExecutionResourceRequest {
                    base_uri: uri.into(),
                    path: path.into(),
                    context_name: name.into(),
                    operation: "write".into(),
                    intent: ResourceIntent::Send,
                    delivery: ResourceDelivery::Snapshot,
                },
                Some(disabled),
            )?;
        }
        self.emitted.extend(self.required.iter().copied());
        Ok(())
    }

    fn lookup(
        &mut self,
        module: &'a Module,
        scope: &Scope<'a>,
        name: &'a str,
        depth: usize,
    ) -> Result<Operand<'a>, SourceSemanticError> {
        if let Some(value) = scope.get(name) {
            return Ok(*value);
        }
        if depth > 0
            && let Some(text) = module.capture(name).and_then(|v| v.text())
        {
            return Ok(Operand::Value(self.builder.constant(
                BuiltinSchema::String,
                ValueDataDraft::String(text.into()),
            )));
        }
        if depth == 0
            && let Some(provider) = module.context_provider(name)
        {
            return Ok(Operand::Context { provider, name });
        }
        module
            .callable(name)
            .map(|f| Operand::Function(&f.origin, Some(&f.signature)))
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
            if depth == 0 {
                if let Form::Update {
                    target,
                    operator,
                    value,
                    checked,
                } = &statement.form
                    && let Some(updated) = self.update_numeric_place(
                        module,
                        scope,
                        &mut locals,
                        target,
                        operator,
                        value,
                        checked.get().map(Box::as_ref),
                    )?
                {
                    last = Some(updated);
                    continue;
                }
                let numeric = match &statement.form {
                    Form::Define { name, value, .. } => {
                        statement.checked.get().map(|v| (Some(name), value, v))
                    }
                    Form::Evaluate(value) if i + 1 == statements.len() => {
                        statement.checked.get().map(|v| (None, value, v))
                    }
                    _ => None,
                };
                if let Some((name, expr, checked)) = numeric
                    && matches!(
                        &checked.kind,
                        Kind::Numeric(_)
                            | Kind::Atom(_)
                            | Kind::Enum { .. }
                            | Kind::Bool
                            | Kind::Matrix(..)
                            | Kind::Set(_)
                            | Kind::Map(..)
                            | Kind::Table(..)
                            | Kind::Record(_)
                            | Kind::Tuple(_)
                            | Kind::Option(_)
                            | Kind::Nominal { .. }
                    )
                {
                    let kind = &checked.kind;
                    let mut edge = self.initial_value(
                        module,
                        scope,
                        &locals,
                        expr,
                        checked,
                        &BTreeMap::new(),
                    )?;
                    if let Form::Define {
                        name,
                        mutable: true,
                        ..
                    } = &statement.form
                    {
                        edge = self.retained_value(name, edge, kind)?;
                        let PendingValue::State(id) = edge else {
                            unreachable!()
                        };
                        self.retained.insert(name.clone(), id);
                        // A read of this version carries activation-only evidence.
                        // As in an ordinary document, it is not a constant for
                        // subsequent calls or for recurring graph evaluation.
                        edge = self
                            .builder
                            .read_document_binding(PendingBinding::MutableState(id), self.source)?;
                        if let Some(key) = aggregates::storage_key(kind) {
                            self.state_units.insert(name.clone(), key);
                        }
                    }
                    let operand = Operand::Numeric(edge, kind);
                    if let Some(key) = name {
                        if let Some(scalar) = Scalar::binding(edge, checked) {
                            locals.insert(key.as_str(), scalar);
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
                    let operand = match Operand::bound(statement) {
                        Some(f) => f,
                        None => self.operand(module, scope, value, depth)?,
                    };
                    scope.insert(name, operand);
                    last = Some(operand);
                }
                Form::Evaluate(value) => last = Some(self.operand(module, scope, value, depth)?),
                Form::Update {
                    target: Expr::Name(target),
                    operator,
                    value,
                    ..
                } if operator == "<-" => {
                    let (context, path) = target
                        .split_once('/')
                        .ok_or_else(|| self.unsupported("an invalid send target"))?;
                    let Operand::Context {
                        provider,
                        name: alias,
                    } = self.lookup(module, scope, context, depth)?
                    else {
                        return Err(self.unsupported("a dynamic send target"));
                    };
                    let Operand::Value(payload) = self.operand(module, scope, value, depth)? else {
                        return Err(self.unsupported("a non-text payload"));
                    };
                    let (uri, name) = terminal(provider)
                        .or_else(|| {
                            self.event
                                .map(|_| (provider, alias.trim_start_matches('@')))
                        })
                        .ok_or_else(|| self.unsupported("a non-terminal provider"))?;
                    // A selector guard on a plain tick is itself an
                    // activation edge, including for a silent alternative.
                    // Direct sends instead need their own tick dependency.
                    let payload =
                        match self.event {
                            Some(Trigger::Observation(event, trigger)) => self
                                .builder
                                .event_value(event, trigger, payload, false, self.source)?,
                            Some(Trigger::Tick(trigger)) if self.send_guard.is_none() => self
                                .builder
                                .event_value("tick", trigger, payload, false, self.source)?,
                            _ => payload,
                        };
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
            Expr::Lambda(_, _, site) => Ok(Operand::Lambda(
                module,
                site.get()
                    .ok_or_else(|| self.unsupported("missing checked lambda"))?,
            )),
            Expr::Kind(kind) => {
                let Some(scalar) = (match kind.as_ref() {
                    Kind::String => Some(BuiltinScalarKind::String),
                    Kind::Bool => Some(BuiltinScalarKind::Bool),
                    Kind::Numeric(k) if k.unit.is_scalar() && k.interval.is_none() => {
                        k.repr.builtin()
                    }
                    _ => None,
                }) else {
                    return Err(self.unsupported("kind has no closed scalar identity"));
                };
                let data = SemanticBuilder::reified_data(
                    KindExpr::Named(scalar.kind_id()),
                    Box::new([]),
                    self.source,
                )?;
                let schema = SchemaDraft {
                    body: SchemaBody::ReifiedType,
                    dimension_parameters: Box::new([]),
                };
                Ok(Operand::Value(self.builder.constant_draft(schema, data)))
            }
            Expr::Text(text) => Ok(Operand::Value(
                self.builder
                    .constant(BuiltinSchema::String, ValueDataDraft::String(text.clone())),
            )),
            Expr::Name(name) => self.lookup(module, scope, name, depth),
            Expr::Field(..) | Expr::Index(..) | Expr::Project(..) => {
                let mut graph = Scalars {
                    depth,
                    builder: &mut self.builder,
                    aggregates: Some(scope),
                    program: self.modules,
                    syntax: self.source,
                    remaining: &mut self.remaining,
                };
                graph
                    .value(
                        module,
                        &Locals::new(),
                        expr,
                        &Kind::String,
                        Destination::Operand,
                        &BTreeMap::new(),
                    )
                    .map(Operand::Value)
            }
            Expr::Call(name, args, _, site) if depth < 32 => {
                let call = site
                    .get()
                    .ok_or_else(|| self.unsupported("missing call record"))?;
                let target = match &call.target {
                    Dispatch::Linked(id) => Operand::Function(id, None),
                    Dispatch::Slot(_) => self.lookup(module, scope, name, depth)?,
                    _ => {
                        return Err(self.unsupported("non-effectful catalog or constructor target"));
                    }
                };
                let values = args
                    .iter()
                    .enumerate()
                    .map(
                        |(i, a)| match call.functions[call.order.parameter(i)].as_deref() {
                            Some(f) => Ok(Operand::function(f)),
                            None => self.operand(module, scope, a, depth),
                        },
                    )
                    .collect::<Result<Vec<_>, _>>()?;
                let values = call.order.bind(values);
                match target {
                    Operand::Function(origin, instance) => {
                        self.invoke_text(call, origin, instance, &values, depth)
                    }
                    Operand::Writer(i) => {
                        let slot = self.writers[i].clone();
                        let returns = self.writer_alternatives(&values, &slot, call, depth)?;
                        Ok(Operand::Value(self.builder.writer_choice(
                            slot.selected,
                            &returns,
                            false,
                            self.source,
                        )?))
                    }
                    _ => Err(self.unsupported("a non-callable argument")),
                }
            }
            _ => Err(self.unsupported("an unsupported operand or recursive call")),
        }
    }

    fn invoke_text(
        &mut self,
        call: &crate::draft16::CheckedCall,
        origin: &'a str,
        instance: Option<&crate::draft16::Signature>,
        args: &[Operand<'a>],
        depth: usize,
    ) -> Result<Operand<'a>, SourceSemanticError> {
        let (home, function) = self
            .modules
            .resolve(origin, Some(call), instance)
            .map_err(|msg| self.unsupported(&msg))?;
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
        for (p, &value) in signature.inputs.iter().zip(args) {
            if p.consume
                || !matches!(
                    (&p.kind, value),
                    (Kind::String, Operand::Value(_))
                        | (
                            Kind::Function(_),
                            Operand::Function(..) | Operand::Writer(_)
                        )
                        | (Kind::Context(_), Operand::Context { .. })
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
}
