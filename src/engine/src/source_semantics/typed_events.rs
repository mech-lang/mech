//! Lower disjoint, packet-driven handlers. A combined event is admissible
//! only when its body is the same ordered concatenation of those handlers.
//! All clocks, samples and state writers are ordinary artifact dependencies.
use super::*;
use crate::draft16::{Number, Optimizations, ProviderAccess, Value};

type Result<T> = std::result::Result<T, SourceSemanticError>;
/// The physical snapshot schema carries u16 magnitudes. Keep the checked
/// unit on every edge, including an alias or a producer from this packet.
#[derive(Clone, Copy)]
struct EventValue<'a> {
    edge: PendingValue,
    row: Option<&'a NumericKind>,
}

impl<'a> EventValue<'a> {
    fn new(edge: PendingValue, kind: &'a Kind) -> Self {
        let row = match kind {
            Kind::Matrix(element, _) => match element.as_ref() {
                Kind::Numeric(k) if k.repr == Repr::U16 => Some(k),
                _ => None,
            },
            _ => None,
        };
        Self { edge, row }
    }
    fn plain(edge: PendingValue) -> Self {
        Self { edge, row: None }
    }
}

type Bindings<'a> = BTreeMap<&'a str, EventValue<'a>>;

fn schedule(module: &Module) -> Option<Vec<(&str, &[Statement])>> {
    let handlers: Vec<_> = module
        .handlers
        .iter()
        .map(|(name, body)| (name.as_str(), body.as_slice()))
        .collect();
    // Two independent clocks require no synthetic combined handler.
    // The access walk below still rejects overlapping observations and writers.
    if handlers.len() <= 2 {
        return Some(handlers);
    }
    if handlers.len() != 3 {
        return None;
    }
    for (first, a) in &handlers {
        for (second, b) in &handlers {
            if first == second || a.is_empty() || b.is_empty() {
                continue;
            }
            let (_, both) = handlers
                .iter()
                .find(|(name, _)| name != first && name != second)?;
            if a.iter()
                .chain(*b)
                .map(|s| &s.form)
                .eq(both.iter().map(|s| &s.form))
            {
                return Some(vec![(*first, *a), (*second, *b)]);
            }
        }
    }
    None
}

impl SemanticBuilder {
    /// Each terminal branch has a real activation dependency. The control
    /// captures are pure graph producers, evaluated on demand. The gate
    /// protects the state write or send that consumes the result.
    pub(super) fn event_value(
        &mut self,
        event: &str,
        trigger: PendingValue,
        value: PendingValue,
        pack: bool,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let mut inputs = vec![trigger];
        let mut captures = Vec::new();
        self.next_control_block = 0;
        let pattern = crate::MatchPattern::Wildcard;
        let (block, schema) = self.control_block_with(
            syntax,
            &pattern,
            &BTreeMap::new(),
            trigger,
            &mut inputs,
            &mut captures,
            |b| {
                if pack {
                    b.pack_activation_values(vec![value], syntax)
                } else {
                    Ok(value)
                }
            },
        )?;
        let index = self.nodes.len() as u32;
        self.nodes.push(PendingNode {
            body: PendingNodeBody::Activation(PendingMatch {
                partial: false,
                captures,
                arms: vec![PendingMatchArm {
                    pattern,
                    guard: None,
                    body: block,
                }],
            }),
            inputs,
            schema: schema.into(),
            inferable_projection: false,
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: "activation".into(),
                role: "activation",
                detail: Some(event.into()),
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        let output = PendingValue::Node(index);
        if pack {
            let index = self.constant_exact(SchemaBody::Index, ValueDataDraft::Index(1));
            self.select_values(output, vec![Some(index)], syntax)
        } else {
            Ok(output)
        }
    }

    pub(super) fn event_state(
        &mut self,
        name: &str,
        initializer: PendingValue,
        source: &SyntaxNode,
    ) -> Result<PendingValue> {
        let state = self.states.len() as u32;
        let schema = self.schema_draft_of(initializer)?.into_owned();
        self.states.push(PendingState {
            initializer,
            producer_node: self.nodes.len() as u32,
        });
        self.emit_with_schema_draft(
            "core/assign",
            vec![PendingValue::State(state)],
            schema,
            source,
            "state-definition",
            Some(name.into()),
        );
        self.nodes.last_mut().unwrap().state = Some(state);
        Ok(PendingValue::State(state))
    }
}

impl<'a> Inliner<'a, '_> {
    fn event_schema(&self, kind: &Kind) -> Result<SchemaDraft> {
        match kind {
            Kind::Numeric(k) if k.interval.is_none() && k.unit.is_scalar() => match k.repr {
                Repr::F64 => Ok(builtin_schema_draft(BuiltinSchema::F64)),
                Repr::U64 => Ok(builtin_schema_draft(BuiltinSchema::U64)),
                _ => Err(self.unsupported("an unsupported scalar observation")),
            },
            Kind::Matrix(element, axes) => {
                let Kind::Numeric(k) = element.as_ref() else {
                    return Err(self.unsupported("a nonnumeric row"));
                };
                if k.interval.is_some() {
                    return Err(self.unsupported("a refined row"));
                }
                match (k.repr, axes.as_slice()) {
                    // Only an explicit row contract proves that axis 0 is one.
                    (Repr::U16, [Size::Fixed(1), Size::Any]) => comprehension::dynamic_row_schema(
                        &builtin_schema_draft(BuiltinSchema::U16),
                        self.source,
                    ),
                    (Repr::F64, [Size::Fixed(1), Size::Fixed(w)]) if k.unit.is_scalar() => {
                        Ok(SchemaDraft {
                            dimension_parameters: Box::new([]),
                            body: SchemaBody::Matrix {
                                element: Box::new(builtin_schema_draft(BuiltinSchema::F64).body),
                                dimensions: Box::new([
                                    DimensionExpr::Constant(1),
                                    DimensionExpr::Constant(*w),
                                ]),
                            },
                        })
                    }
                    _ => Err(self.unsupported(&format!("an unsupported matrix contract {kind:?}"))),
                }
            }
            _ => Err(self.unsupported("an unsupported event value")),
        }
    }

    fn initializer(
        &mut self,
        expr: &Expr,
        kind: &Kind,
        known: &Value,
        fold: bool,
    ) -> Result<PendingValue> {
        let schema = self.event_schema(kind)?;
        let bad = || self.unsupported("a nonliteral event initializer");
        let cell = |e: &Expr, k: &NumericKind, checked: &Value| {
            let literal = e
                .numeric_literal()
                .map_err(|e| self.unsupported(&e))?
                .ok_or_else(bad)?;
            let resolved;
            let value = if fold {
                checked.number().ok_or_else(bad)?
            } else {
                resolved = literal
                    .convert(k, Destination::Initializer)
                    .map_err(|e| self.unsupported(&e))?;
                &resolved
            };
            let schema = k.repr.builtin().and_then(builtin_schema).ok_or_else(bad)?;
            numeric_boundaries::magnitude(schema, value).ok_or_else(bad)
        };
        let data = match (kind, expr) {
            (Kind::Matrix(element, _), Expr::Matrix(rows)) => {
                let Kind::Numeric(k) = element.as_ref() else {
                    return Err(bad());
                };
                let items = known.items().ok_or_else(bad)?;
                if rows.iter().map(Vec::len).sum::<usize>() != items.len() {
                    return Err(bad());
                }
                let cells = rows
                    .iter()
                    .flatten()
                    .zip(items)
                    .map(|(expr, item)| cell(expr, k, item))
                    .collect::<Result<Vec<_>>>()?;
                ValueDataDraft::Matrix(cells.into_boxed_slice())
            }
            (Kind::Numeric(k), _) => cell(expr, k, known)?,
            _ => return Err(bad()),
        };
        Ok(self.builder.constant_draft(schema, data))
    }

    fn convert_event_store(
        &mut self,
        value: EventValue<'_>,
        target: &Kind,
    ) -> Result<PendingValue> {
        let destination = EventValue::new(value.edge, target);
        match (value.row, destination.row) {
            (a, b) if a == b => Ok(value.edge),
            (Some(a), Some(b))
                if a.unit.same_dimension(&b.unit)
                    && a.interval.is_none()
                    && b.interval.is_none() =>
            {
                // Reduce at compile time. The resident operation checks the
                // exact quotient at the receiving boundary on every lane.
                let ratio = a.unit.scale() / b.unit.scale();
                let invalid = || self.unsupported("a unit scale outside the u64 ratio domain");
                let numerator = u64::try_from(ratio.numer()).map_err(|_| invalid())?;
                let denominator = u64::try_from(ratio.denom()).map_err(|_| invalid())?;
                let numerator = self
                    .builder
                    .constant(BuiltinSchema::U64, ValueDataDraft::U64(numerator));
                let denominator = self
                    .builder
                    .constant(BuiltinSchema::U64, ValueDataDraft::U64(denominator));
                let schema = self.event_schema(target)?;
                Ok(self.builder.emit_with_schema_draft(
                    "core/rescale-u16",
                    vec![value.edge, numerator, denominator],
                    schema,
                    self.source,
                    "conversion",
                    None,
                ))
            }
            _ => Err(self.unsupported("an incompatible row unit or representation")),
        }
    }

    pub(super) fn events(
        mut self,
        document: &DocumentSyntax,
        module: &'a Module,
        opts: Optimizations,
    ) -> Result<CanonicalSourceProgram> {
        let handlers = schedule(module)
            .ok_or_else(|| self.unsupported("overlapping or non-compositional handlers"))?;
        let mut slots = BTreeMap::new();
        let mut selectors = BTreeMap::new();
        let mut globals = Bindings::new();
        let mut state_units = BTreeMap::new();
        let mut kinds = BTreeMap::new();
        for statement in &module.globals {
            let Form::Define {
                name,
                mutable,
                annotation: Some(kind),
                value,
            } = &statement.form
            else {
                return Err(self.unsupported("an untyped or executable event initializer"));
            };
            if let Kind::Function(signature) = kind.as_ref() {
                let Expr::Name(target) = value else {
                    return Err(self.unsupported("a dynamic callback initializer"));
                };
                if !tick::writer::is_writer(signature) {
                    return Err(
                        self.unsupported("an event callback outside the typed text protocol")
                    );
                }
                let (id, slot, selector) = self.callback_slot(module, name, signature, target)?;
                if *mutable {
                    selectors.insert(id, selector);
                }
                slots.insert(name.as_str(), slot);
                continue;
            }
            let checked = module
                .checked()
                .get(name)
                .ok_or_else(|| self.unsupported("an unavailable initializer"))?;
            let mut storage = self.initializer(value, kind, checked, opts.folding)?;
            if *mutable {
                storage = self.builder.event_state(name, storage, self.source)?;
                if let Some(k) = EventValue::new(storage, kind).row {
                    state_units.insert(name.clone(), unit_key(k));
                }
                self.builder
                    .publish_interactive_binding(name, storage, self.source);
            }
            kinds.insert(name.as_str(), kind.as_ref());
            globals.insert(name, EventValue::new(storage, kind));
        }
        let mut observed = Vec::new();
        let mut writers = BTreeSet::new();
        let mut covered = Vec::new();

        for (event, body) in handlers {
            let mut context = Handler {
                event,
                trigger: None,
                values: globals.clone(),
                read: BTreeMap::new(),
                module,
                required: module
                    .handler_requirements(event)
                    .ok_or_else(|| self.unsupported("missing handler grant evidence"))?,
                emitted: Vec::new(),
                opts,
            };
            // A later handler cannot read a previous handler's writes. On a
            // combined packet it would otherwise see stale committed state.
            context
                .values
                .retain(|_, v| !matches!(v.edge, PendingValue::State(s) if writers.contains(&s)));
            let before = self.writes;
            self.required.clear();
            self.emitted.clear();
            for action in context.required {
                if !action.assignment
                    && action.access.operation == ":write"
                    && action.access.payload == Some(Kind::String)
                {
                    self.required
                        .insert((&action.provider, &action.access.path));
                }
            }
            for statement in body {
                match &statement.form {
                    Form::Define {
                        name,
                        value,
                        mutable: false,
                        annotation: None,
                    } => {
                        let input = context.expr(&mut self, value)?;
                        context.values.insert(name, input);
                    }
                    Form::Update {
                        target: Expr::Name(name),
                        operator,
                        value,
                    } if operator == "=" => {
                        let Some(&EventValue {
                            edge: PendingValue::State(state),
                            ..
                        }) = globals.get(name.as_str())
                        else {
                            return Err(self.unsupported("a callback or non-state update"));
                        };
                        if !writers.insert(state) {
                            return Err(self.unsupported("multiple writers to one slot"));
                        }
                        let target_kind = kinds[name.as_str()];
                        let expected = match target_kind {
                            Kind::Numeric(k) => Some(k),
                            _ => None,
                        };
                        let rhs = context.expression(&mut self, value, expected)?;
                        let next = self.convert_event_store(rhs, target_kind)?;
                        let writer = self.builder.states[state as usize].producer_node as usize;
                        if self.builder.schema_draft_of(next)?.as_ref()
                            != self.builder.nodes[writer].schema.as_ref()
                        {
                            return Err(
                                self.unsupported(&format!("a representation change at {name}"))
                            );
                        }
                        let trigger = context.trigger.ok_or_else(|| {
                            self.unsupported("an update before the event observation")
                        })?;
                        let shift = matches!(next, PendingValue::State(_));
                        // The existing scheduler runs pure producers used only as
                        // activation captures only when their trigger is present.
                        let candidate = self.builder.event_value(
                            event,
                            trigger,
                            next,
                            shift && !opts.history,
                            self.source,
                        )?;
                        self.builder.nodes[writer].inputs[0] = candidate;
                        // A subsequent read in this body sees the new value.
                        // Forward the prior state edge for a direct history shift.
                        context
                            .values
                            .insert(name, EventValue::new(next, target_kind));
                    }
                    Form::Update {
                        target: Expr::Name(target),
                        operator,
                        value,
                    } if operator == "<-" => {
                        let (ctx, path) = target
                            .split_once('/')
                            .ok_or_else(|| self.unsupported("a send without a context path"))?;
                        let provider = module
                            .context_provider(ctx)
                            .ok_or_else(|| self.unsupported("a send without a checked provider"))?;
                        let kind = context.access(&self, provider, ":write", path)?;
                        let expected = self.event_schema(kind)?;
                        let hint = match kind {
                            Kind::Numeric(k) => Some(k),
                            _ => None,
                        };
                        let value = context.expression(&mut self, value, hint)?;
                        let payload = self.convert_event_store(value, kind)?;
                        if self.builder.schema_draft_of(payload)?.as_ref() != &expected {
                            return Err(
                                self.unsupported("a send with an incompatible payload schema")
                            );
                        }
                        let trigger = context.trigger.ok_or_else(|| {
                            self.unsupported("a send before its triggering observation")
                        })?;
                        let payload = self.builder.event_value(
                            event,
                            trigger,
                            payload,
                            false,
                            self.source,
                        )?;
                        self.builder.emit_resource_effect(
                            target,
                            payload,
                            self.source,
                            "resource/send",
                            ExecutionResourceRequest {
                                base_uri: provider.into(),
                                path: path.into(),
                                context_name: ctx.trim_start_matches('@').into(),
                                operation: "write".into(),
                                intent: ResourceIntent::Send,
                                delivery: ResourceDelivery::Snapshot,
                            },
                            None,
                        )?;
                        self.writes = self.writes.sequence(Bound::Finite(1));
                    }
                    Form::Evaluate(Expr::Call(key, args, _)) => {
                        let trigger = context
                            .trigger
                            .ok_or_else(|| self.unsupported("an unconditional callback"))?;
                        let slot = slots
                            .get(key.as_str())
                            .ok_or_else(|| self.unsupported("an unknown callback"))?;
                        if !args
                            .iter()
                            .all(|arg| matches!(arg, Expr::Name(_) | Expr::Text(_)))
                        {
                            return Err(self
                                .unsupported("an event argument requiring additional evaluation"));
                        }
                        self.event = Some((event, trigger));
                        let scope = Scope::new();
                        let values = args
                            .iter()
                            .map(|a| self.operand(module, &scope, a, 0))
                            .collect::<Result<Vec<_>>>()?;
                        self.writer_alternatives(&values, slot, 0)?;
                        self.event = None;
                    }
                    _ => return Err(self.unsupported("an unsupported event statement")),
                }
            }
            if context.trigger.is_none() {
                return Err(self.unsupported("missing or overlapping event sources"));
            }
            self.retain_writer_view(module)?;
            for &(provider, path) in &self.emitted {
                context.access(&self, provider, ":write", path)?;
            }
            // Check the complete view of this handler before merging paths.
            // Matching the write bound alone cannot justify deleting a grant.
            for action in context.required {
                if !context.emitted.contains(&action) {
                    return Err(self.unsupported(&format!(
                        "specializing {event} would erase the required grant {} {}/{}",
                        action.access.operation, action.provider, action.access.path
                    )));
                }
            }
            covered.extend(context.emitted);
            if before.sequence(module.handler_writes(event).unwrap_or(Bound::Unknown)) < self.writes
            {
                return Err(self.unsupported("an event exceeding its checked send contract"));
            }
            observed.extend(context.read.into_values());
        }
        if module.requirements().iter().any(|r| !covered.contains(&r)) {
            return Err(self.unsupported("unaccounted provider access"));
        }
        self.builder.order_document_state_writers();
        let mut graph = self.builder.finish()?;
        for (value, request) in observed {
            let name = format!("@{}/{}", request.context_name, request.path);
            if let Some(element) = value.row {
                graph
                    .observation_units
                    .insert(name.clone(), unit_key(element));
            }
            graph = graph.bind_resource_input(&name, request)?;
        }
        graph.document_owner = Some(document.scope_id());
        graph.callback_selectors = selectors;
        graph.state_units = state_units;
        Ok(graph)
    }
}

// Hash declaration identities in canonical order with length-delimited names
// and the reduced exact scale. Equivalent aliases have identical keys.
pub(super) fn unit_key(kind: &NumericKind) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let unit = &kind.unit;
    let mut hash = Sha256::new();
    hash.update(b"mech-state-unit-v1");
    hash.update((unit.dimensions().len() as u64).to_le_bytes());
    for (name, exponent) in unit.dimensions() {
        hash.update((name.len() as u64).to_le_bytes());
        hash.update(name.as_bytes());
        hash.update(exponent.to_le_bytes());
    }
    for n in [unit.scale().numer(), unit.scale().denom()] {
        let bytes = n.to_signed_bytes_le();
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
    if let Some(bounds) = &kind.interval {
        hash.update(b"integer-refinement-v1");
        for endpoint in [&bounds.lo, &bounds.hi] {
            let bytes = endpoint.to_signed_bytes_le();
            hash.update((bytes.len() as u64).to_le_bytes());
            hash.update(bytes);
        }
    }
    hash.finalize().into()
}

struct Handler<'a> {
    event: &'a str,
    trigger: Option<PendingValue>,
    values: Bindings<'a>,
    read: BTreeMap<&'a str, (EventValue<'a>, ExecutionResourceRequest)>,
    module: &'a Module,
    required: &'a [ProviderAccess],
    emitted: Vec<&'a ProviderAccess>,
    opts: Optimizations,
}
impl<'a> Handler<'a> {
    fn access(
        &mut self,
        graph: &Inliner<'a, '_>,
        provider: &str,
        op: &str,
        path: &str,
    ) -> Result<&'a Kind> {
        let action = self
            .required
            .iter()
            .find(|r| {
                r.provider == provider
                    && !r.assignment
                    && r.access.operation == op
                    && r.access.path == path
            })
            .ok_or_else(|| graph.unsupported("a provider operation outside its checked view"))?;
        self.emitted.push(action);
        action
            .access
            .payload
            .as_ref()
            .ok_or_else(|| graph.unsupported("an untyped provider operation"))
    }

    fn expr(&mut self, graph: &mut Inliner<'a, '_>, e: &'a Expr) -> Result<EventValue<'a>> {
        self.expression(graph, e, None)
    }

    fn literal_edge(graph: &mut Inliner<'a, '_>, number: &Number) -> Result<EventValue<'a>> {
        let schema = number
            .kind()
            .filter(|k| k.unit.is_scalar() && k.interval.is_none())
            .and_then(|k| k.repr.builtin())
            .and_then(builtin_schema)
            .ok_or_else(|| graph.unsupported("an unsupported event operand"))?;
        let data = numeric_boundaries::magnitude(schema, number)
            .ok_or_else(|| graph.unsupported("a literal outside the numeric representation"))?;
        Ok(EventValue::plain(graph.builder.constant(schema, data)))
    }

    fn expression(
        &mut self,
        graph: &mut Inliner<'a, '_>,
        e: &'a Expr,
        expected: Option<&NumericKind>,
    ) -> Result<EventValue<'a>> {
        let syntax = graph.source;
        if let Some(number) = e.numeric_literal().map_err(|e| graph.unsupported(&e))? {
            let number = number
                .resolve(expected)
                .map_err(|e| graph.unsupported(&e))?;
            return Self::literal_edge(graph, &number);
        }
        match e {
            Expr::Name(name) if name.starts_with('@') => {
                if let Some((v, _)) = self.read.get(name.as_str()) {
                    return Ok(*v);
                }
                let (ctx, path) = name
                    .split_once('/')
                    .ok_or_else(|| graph.unsupported("a context without a typed path"))?;
                let provider = self
                    .module
                    .context_provider(ctx)
                    .ok_or_else(|| graph.unsupported("an unknown provider"))?;
                let kind = self.access(graph, provider, ":read", path)?;
                let schema = graph.event_schema(kind)?;
                let index = graph.builder.inputs.len() as u32;
                if graph
                    .builder
                    .input_by_name
                    .insert(name.to_owned(), index)
                    .is_some()
                {
                    return Err(
                        graph.unsupported("a shared observation between independent handlers")
                    );
                }
                graph.builder.inputs.push(PendingInput {
                    name: name.clone(),
                    schema: schema.into(),
                    anchor: SourceSemanticAnchor::for_node(syntax),
                });
                let value = PendingValue::Input(index);
                self.trigger.get_or_insert(value);
                let value = EventValue::new(graph.builder.require_finite(value, syntax)?, kind);
                self.read.insert(
                    name,
                    (
                        value,
                        ExecutionResourceRequest {
                            base_uri: provider.into(),
                            path: path.into(),
                            context_name: ctx.trim_start_matches('@').into(),
                            operation: "read".into(),
                            intent: ResourceIntent::Read,
                            delivery: ResourceDelivery::Live,
                        },
                    ),
                );
                Ok(value)
            }
            Expr::Name(name) => self
                .values
                .get(name.as_str())
                .copied()
                .ok_or_else(|| graph.unsupported("an unbound event operand")),
            Expr::Binary(x, op, y, _) => {
                // Resolve both peers before materializing an open literal.
                // Only already typed edges can carry observations or checks.
                let mut operand = |expr: &'a Expr| -> Result<(Option<EventValue<'a>>, Number)> {
                    if let Some(n) = expr.numeric_literal().map_err(|e| graph.unsupported(&e))? {
                        return Ok((None, n));
                    }
                    let value = self.expr(graph, expr)?;
                    let kind = graph
                        .builder
                        .numeric_peer(value.edge)?
                        .and_then(|k| builtin_schema_for_body(&k.body))
                        .and_then(builtin_kind)
                        .and_then(Repr::from_builtin)
                        .ok_or_else(|| graph.unsupported("a nonnumeric event operand"))?;
                    Ok((Some(value), Number::unknown(NumericKind::scalar(kind))))
                };
                let (left, a) = operand(x)?;
                let (right, b) = operand(y)?;
                let plan = a
                    .resolve_binary(op, &b, expected)
                    .map_err(|e| graph.unsupported(&e))?;
                let lhs = match left {
                    Some(v) => v,
                    None => Self::literal_edge(graph, &plan.left)?,
                };
                let rhs = match right {
                    Some(v) => v,
                    None => Self::literal_edge(graph, &plan.right)?,
                };
                if lhs.row.is_some() || rhs.row.is_some() {
                    return Err(graph.unsupported("arithmetic on unit-bearing integer rows"));
                }
                let (left, right) = (lhs.edge, rhs.edge);
                let operator = match op.as_str() {
                    "+" => CanonicalOperator::Add,
                    "-" => CanonicalOperator::Subtract,
                    "*" => CanonicalOperator::Multiply,
                    "/" => CanonicalOperator::Divide,
                    _ => return Err(graph.unsupported("an unsupported event operator")),
                };
                let result = graph.builder.emit_operator(operator, left, right, syntax)?;
                if operator == CanonicalOperator::Divide {
                    let zero = Number::literal("0", None)
                        .and_then(|n| n.resolve(plan.right.kind()))
                        .map_err(|e| graph.unsupported(&e))?;
                    let zero = Self::literal_edge(graph, &zero)?.edge;
                    let valid = graph.builder.emit_operator(
                        CanonicalOperator::NotEqual,
                        right,
                        zero,
                        syntax,
                    )?;
                    let trigger = self.trigger.ok_or_else(|| {
                        graph.unsupported("division before the event observation")
                    })?;
                    let valid = graph
                        .builder
                        .event_value(self.event, trigger, valid, false, syntax)?;
                    graph.builder.constraints.push(PendingConstraint {
                        name: format!("{}-nonzero-{}", self.event, graph.builder.constraints.len()),
                        value: valid,
                    });
                }
                Ok(EventValue::plain(result))
            }
            Expr::Project(receiver, key) if key == "length" => {
                let r = self
                    .values
                    .get(receiver.as_str())
                    .copied()
                    .ok_or_else(|| graph.unsupported("an unbound length receiver"))?;
                let (args, schema) = graph
                    .builder
                    .resolve_maintained_call("sequence/length", vec![r.edge], syntax)?
                    .ok_or_else(|| graph.unsupported("an unavailable sequence/length"))?;
                Ok(EventValue::plain(graph.builder.emit_with_schema_draft(
                    "sequence/length",
                    args,
                    schema,
                    syntax,
                    "projection",
                    Some(receiver.clone()),
                )))
            }
            Expr::Comprehension {
                value,
                name,
                source,
                guard: Some(test),
            } => {
                let Expr::Binary(item, times, unit, _) = value.as_ref() else {
                    return Err(graph.unsupported("an unsupported filter yield"));
                };
                let Expr::Binary(subject, predicate, limit, _) = test.as_ref() else {
                    return Err(graph.unsupported("an unsupported filter predicate"));
                };
                let Expr::Number(factor, Some(suffix)) = unit.as_ref() else {
                    return Err(graph.unsupported("an untyped unit factor"));
                };
                let Expr::Number(upper, Some(base)) = limit.as_ref() else {
                    return Err(graph.unsupported("an untyped filter limit"));
                };
                let Kind::Numeric(element) = suffix.as_ref() else {
                    return Err(graph.unsupported("a nonnumeric filter factor"));
                };
                if !matches!(item.as_ref(),Expr::Name(id) if id==name)
                    || !matches!(subject.as_ref(),Expr::Name(id) if id==name)
                    || times != "*"
                    || predicate != "<="
                    || element.repr != Repr::U16
                    || element.interval.is_some()
                    || **base != Kind::Numeric(NumericKind::scalar(Repr::U16))
                {
                    return Err(graph.unsupported("an incompatible filter or unit"));
                }
                let raw = self.expr(graph, source)?;
                if !raw
                    .row
                    .is_some_and(|k| k.unit.is_scalar() && k.interval.is_none())
                {
                    return Err(graph.unsupported("a filter on a scaled input row"));
                }
                let exact = |n: &crate::draft16::Number| {
                    n.as_u64()
                        .and_then(|n| u16::try_from(n).ok())
                        .ok_or_else(|| graph.unsupported("an invalid u16 literal"))
                };
                let edge = graph.builder.typed_row_filter(
                    raw.edge,
                    exact(upper)?,
                    exact(factor)?,
                    self.opts.tagging,
                    syntax,
                )?;
                Ok(EventValue {
                    edge,
                    row: Some(element),
                })
            }
            _ => Err(graph.unsupported("an unsupported event expression")),
        }
    }
}
