//! Lower disjoint, packet-driven handlers. A combined event is admissible
//! only when its body is the same ordered concatenation of those handlers.
//! All clocks, samples and state writers are ordinary artifact dependencies.
use super::*;
use crate::draft16::{Optimizations, ProviderAccess, Value};

type Result<T> = std::result::Result<T, SourceSemanticError>;

impl SemanticBuilder {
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
                        comprehension::matrix_schema(
                            &builtin_schema_draft(BuiltinSchema::F64),
                            &[Some(1), Some(*w)],
                            self.source,
                        )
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
            crate::numeric_storage::data(value).ok_or_else(bad)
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
                value,
                ..
            } = &statement.form
            else {
                return Err(self.unsupported("an executable event initializer"));
            };
            if let Some(target) = Operand::bound(statement) {
                globals.insert(name, target);
                continue;
            }
            let kind = self.binding_kind(module, statement)?;
            if let Kind::Function(signature) = kind {
                let Expr::Name(target) = value else {
                    return Err(self.unsupported("a dynamic callback initializer"));
                };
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
            kinds.insert(name.as_str(), kind);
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
            self.begin_effects(
                context.required,
                Some(Trigger::Observation(event.into(), trigger)),
            )?;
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
                let mut graph = Scalars {
                    depth: 0,
                    aggregates: Some(&scope),
                    builder: &mut self.builder,
                    syntax: statement.checked.source.as_ref().unwrap_or(self.source),
                    emission: &mut self.emission,
                    program: self.modules,
                };
                if graph.provider_update(module, &locals, statement, &slots)? {
                    continue;
                }
                match &statement.form {
                    Form::Evaluate(value) => {
                        let receiver = statement
                            .checked
                            .get()
                            .ok_or_else(|| graph.error("missing event value"))?;
                        graph.checked_value(module, &locals, value, receiver, &slots)?;
                    }
                    Form::Define {
                        name,
                        value,
                        mutable: false,
                        ..
                    } => {
                        let receiver = statement
                            .checked
                            .get()
                            .ok_or_else(|| graph.error("missing event receiver"))?;
                        let edge = graph.checked_value(module, &locals, value, receiver, &slots)?;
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
                        let next = graph.value(
                            module,
                            &locals,
                            value,
                            target_kind,
                            Destination::Assignment,
                            &slots,
                        )?;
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
                    _ => return Err(self.unsupported("an unsupported event statement")),
                }
            }
            self.finish_effects(
                module,
                module.handler_writes(event).unwrap_or(Bound::Unknown),
            )?;
            for requirement in &self.emission.requirements {
                context.access(
                    &self,
                    &requirement.provider,
                    ":write",
                    &requirement.access.path,
                )?;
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
