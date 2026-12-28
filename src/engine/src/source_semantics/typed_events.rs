//! Lower disjoint, packet-driven handlers. A combined event is admissible
//! only when its body is the same ordered concatenation of those handlers.
//! All clocks, samples and state writers are ordinary artifact dependencies.
use super::*;
use crate::draft16::{Optimizations, ProviderAccess, Value};

type Result<T> = std::result::Result<T, SourceSemanticError>;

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
    pub(super) fn observation(
        &mut self,
        name: &str,
        provider: &str,
        path: &str,
        ctx: &str,
        schema: SchemaDraft,
    ) -> Result<(PendingValue, ExecutionResourceRequest)> {
        let index = self.builder.inputs.len() as u32;
        if self
            .builder
            .input_by_name
            .insert(name.to_owned(), index)
            .is_some()
        {
            return Err(self.unsupported("a shared observation between independent handlers"));
        }
        self.builder.inputs.push(PendingInput {
            name: name.into(),
            schema: schema.into(),
            anchor: SourceSemanticAnchor::for_node(self.source),
        });
        let edge = self
            .builder
            .require_finite(PendingValue::Input(index), self.source)?;
        Ok((
            edge,
            ExecutionResourceRequest {
                base_uri: provider.into(),
                path: path.into(),
                context_name: ctx.trim_start_matches('@').into(),
                operation: "read".into(),
                intent: ResourceIntent::Read,
                delivery: ResourceDelivery::Live,
            },
        ))
    }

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

    pub(super) fn events(
        mut self,
        document: &DocumentSyntax,
        module: &'a Module,
        opts: Optimizations,
    ) -> Result<CanonicalSourceProgram> {
        let handlers = module
            .scheduled_handlers()
            .ok_or_else(|| self.unsupported("overlapping or non-compositional handlers"))?;
        let mut slots = BTreeMap::new();
        let mut selectors = BTreeMap::new();
        let mut globals = Scope::new();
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
                .initializer(name)
                .ok_or_else(|| self.unsupported("an unavailable initializer"))?;
            let mut storage = self.initializer(value, kind, checked, opts.folding)?;
            if *mutable {
                storage = self.builder.event_state(name, storage, self.source)?;
                if let Some(key) = aggregates::storage_key(kind) {
                    state_units.insert(name.clone(), key);
                }
                self.builder
                    .publish_interactive_binding(name, storage, self.source);
            }
            kinds.insert(name.as_str(), kind.as_ref());
            globals.insert(name, Operand::Numeric(storage, kind));
        }
        let mut observed = Vec::new();
        let mut writers = BTreeSet::new();
        let mut covered = Vec::new();

        for (event, body) in handlers {
            let mut context = Handler {
                required: module
                    .handler_requirements(event)
                    .ok_or_else(|| self.unsupported("missing handler grant evidence"))?,
                emitted: Vec::new(),
            };
            let mut scope = globals.clone();
            // Overlapping state writers cannot be combined independently.
            scope.retain(|_,v|!matches!(v,Operand::Numeric(PendingValue::State(s),_) if writers.contains(s)));
            let mut trigger = None;
            for name in module.handler_observations(event) {
                let (ctx, path) = name
                    .split_once('/')
                    .ok_or_else(|| self.unsupported("missing provider path"))?;
                let provider = module
                    .context_provider(ctx)
                    .ok_or_else(|| self.unsupported("unknown observation context"))?;
                let kind = context.access(&self, provider, ":read", path)?;
                let schema = self.event_schema(kind)?;
                let (edge, request) = self.observation(name, provider, path, ctx, schema)?;
                trigger.get_or_insert(edge);
                scope.insert(name, Operand::Numeric(edge, kind));
                observed.push((kind, request));
            }
            let trigger =
                trigger.ok_or_else(|| self.unsupported("missing or overlapping event sources"))?;
            self.builder.collection_identities = opts.tagging;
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
                // The same checked operations and stores supply ordinary,
                // tick and packet expressions. Only publication is gated.
                let locals: Locals<'_> = scope
                    .iter()
                    .filter_map(|(&name, operand)| match operand {
                        Operand::Numeric(edge, k) => Scalar::declared(*edge, k).map(|v| (name, v)),
                        _ => None,
                    })
                    .collect();
                let lower = |graph: &mut Self, expr: &Expr, kind: &Kind, site: Destination| {
                    Scalars {
                        depth: 0,
                        aggregates: Some(&scope),
                        builder: &mut graph.builder,
                        syntax: statement.checked.source.as_ref().unwrap_or(graph.source),
                        remaining: &mut graph.remaining,
                        program: graph.modules,
                    }
                    .value(module, &locals, expr, kind, site, &slots)
                };
                match &statement.form {
                    Form::Define {
                        name,
                        value,
                        mutable: false,
                        ..
                    } => {
                        let receiver = statement
                            .checked
                            .get()
                            .ok_or_else(|| self.unsupported("missing event receiver"))?;
                        let edge = lower(&mut self, value, &receiver.kind, receiver.site)?;
                        scope.insert(name, Operand::Numeric(edge, &receiver.kind));
                    }
                    Form::Update {
                        target: Expr::Name(name),
                        operator,
                        value,
                        ..
                    } if operator == "=" => {
                        let Some(&Operand::Numeric(PendingValue::State(state), _)) =
                            globals.get(name.as_str())
                        else {
                            return Err(self.unsupported("a callback or non-state update"));
                        };
                        if !writers.insert(state) {
                            return Err(self.unsupported("multiple writers to one slot"));
                        }
                        let target_kind = kinds[name.as_str()];
                        let next = lower(&mut self, value, target_kind, Destination::Assignment)?;
                        let writer = self.builder.states[state as usize].producer_node as usize;
                        if self.builder.schema_draft_of(next)?.as_ref()
                            != self.builder.nodes[writer].schema.as_ref()
                        {
                            return Err(
                                self.unsupported(&format!("a representation change at {name}"))
                            );
                        }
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
                        scope.insert(name, Operand::Numeric(next, target_kind));
                    }
                    Form::Update {
                        target: Expr::Name(target),
                        operator,
                        value,
                        ..
                    } if operator == "<-" => {
                        let (ctx, path) = target
                            .split_once('/')
                            .ok_or_else(|| self.unsupported("a send without a context path"))?;
                        let provider = module
                            .context_provider(ctx)
                            .ok_or_else(|| self.unsupported("a send without a checked provider"))?;
                        let kind = context.access(&self, provider, ":write", path)?;
                        let expected = self.event_schema(kind)?;
                        let payload = lower(&mut self, value, kind, Destination::Argument)?;
                        if self.builder.schema_draft_of(payload)?.as_ref() != &expected {
                            return Err(
                                self.unsupported("a send with an incompatible payload schema")
                            );
                        }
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
        }
        if module.requirements().iter().any(|r| !covered.contains(&r)) {
            return Err(self.unsupported("unaccounted provider access"));
        }
        self.builder.order_document_state_writers();
        let mut graph = self.builder.finish()?;
        for (kind, request) in observed {
            let name = format!("@{}/{}", request.context_name, request.path);
            if let Some(key) = aggregates::storage_key(kind) {
                graph.observation_units.insert(name.clone(), key);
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
    required: &'a [ProviderAccess],
    emitted: Vec<&'a ProviderAccess>,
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
}
