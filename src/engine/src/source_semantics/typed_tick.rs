//! A tick with real scalar registers uses the ordinary activation block.
//! Function-valued registers contain a target index, never a source tree.
//! The alternative bodies are compiled into lazy control blocks.
use super::*;
use crate::artifact::CallbackSelector;
use crate::draft16::Signature;
use sha2::{Digest, Sha256};

#[path = "typed_writer.rs"]
pub(super) mod writer;

type Result<T> = std::result::Result<T, SourceSemanticError>;

pub(super) type Slots<'a> = BTreeMap<&'a str, Slot<'a>>;

#[derive(Clone)]
pub(super) struct Slot<'a> {
    pub(super) selected: PendingValue,
    signature: &'a Signature,
    origins: Vec<&'a str>,
}

impl<'a> Inliner<'a, '_> {
    pub(super) fn callback_slot(
        &mut self,
        module: &'a Module,
        name: &str,
        signature: &'a Signature,
        initial: &str,
    ) -> Result<(u32, Slot<'a>, CallbackSelector)> {
        let writer = writer::is_writer(signature);
        if !writer
            && (signature
                .inputs
                .iter()
                .any(|p| p.consume || !matches!(p.kind, Kind::Numeric(_)))
                || !matches!(*signature.result, Kind::Numeric(_)))
        {
            return Err(self.unsupported("a callback outside the scalar or text writer contracts"));
        }
        let first = module
            .callable_origin(initial)
            .ok_or_else(|| self.unsupported("unknown initial callback"))?;
        let mut origins = Vec::new();
        let mut targets = Vec::new();
        // Candidate admission is per slot. The initial target and private
        // assignment targets can run locally but do not become host exports.
        for f in module.linked_callables() {
            let origin = f.origin.as_str();
            if !signature.accepts(&f.signature)
                || f.summary.check_slot_protocol().is_err()
                || (!writer && (f.summary.writes != Bound::ZERO || !f.summary.requires.is_empty()))
                || origins.contains(&origin)
            {
                continue;
            }
            let (home, key) = origin
                .rsplit_once('/')
                .ok_or_else(|| self.unsupported("missing callback origin"))?;
            let public = self.modules.module(home).is_some_and(|m| {
                m.interface()
                    .function(key)
                    .is_ok_and(|d| d.origin == origin)
            });
            let assigned = module.handlers.values().flatten().any(|s| {
                matches!(&s.form,Form::Update{
                target:Expr::Name(n),value:Expr::Name(v),..
            } if n==name && module.callable_origin(v)==Some(origin))
            });
            if origin != first && !assigned && !public {
                continue;
            }
            origins.push(origin);
            targets.push(public.then(|| (home.to_owned(), key.to_owned())));
        }
        let start = origins
            .iter()
            .position(|v| *v == first)
            .ok_or_else(|| self.unsupported("a callback without a compatible contract"))?;
        origins.swap(0, start);
        targets.swap(0, start);
        // An index must not survive a signature change or a reordering of
        // alternatives during live editing, even when the layout is identical.
        let contract = Sha256::digest(
            serde_json::to_vec(&(signature, &origins))
                .map_err(|e| self.unsupported(&e.to_string()))?,
        )
        .into();
        let index = self
            .builder
            .constant_exact(SchemaBody::Index, ValueDataDraft::Index(1));
        let selected = self.builder.event_state(name, index, self.source)?;
        let PendingValue::State(id) = selected else {
            unreachable!()
        };
        Ok((
            id,
            Slot {
                selected,
                signature,
                origins,
            },
            CallbackSelector {
                name: name.into(),
                contract,
                targets: targets.into_boxed_slice(),
            },
        ))
    }

    pub(super) fn tick(
        mut self,
        document: &DocumentSyntax,
        module: &'a Module,
    ) -> Result<CanonicalSourceProgram> {
        // A checked tick may consume a packet of scalar observations. Preserve
        // the quantity on the binding and in the migration key. Only the
        // representation crosses the resident input ABI.
        let mut observations = BTreeMap::new();
        for access in module.handler_requirements("tick").unwrap_or_default() {
            if access.access.operation != ":read" {
                continue;
            }
            let Some(Kind::Numeric(kind)) = &access.access.payload else {
                return Err(self.unsupported("a non-scalar tick observation"));
            };
            let repr = match kind.repr {
                Repr::F64 => BuiltinSchema::F64,
                Repr::U64 => BuiltinSchema::U64,
                _ => return Err(self.unsupported("an unsupported scalar observation")),
            };
            if kind.interval.is_some() || access.assignment {
                return Err(self.unsupported("a refined or destructive observation"));
            }
            let ctx = module
                .context_for_provider(&access.provider)
                .ok_or_else(|| self.unsupported("unknown observation context"))?;
            let path = &access.access.path;
            let name = format!("{ctx}/{path}");
            let (edge, request) = self.observation(
                &name,
                &access.provider,
                path,
                ctx,
                builtin_schema_draft(repr),
            )?;
            observations.insert(
                name,
                (Scalar::stored(edge, kind), request, events::unit_key(kind)),
            );
        }
        if !observations.is_empty() {
            let trigger = self.builder.pack_activation_values(
                observations
                    .values()
                    .map(|(value, _, _)| value.edge())
                    .collect(),
                self.source,
            )?;
            self.event = Some(("tick", trigger));
        }
        let mut text = Scope::new();
        let mut slots = BTreeMap::new();
        let mut selectors = BTreeMap::new();
        let mut locals = Locals::new();
        let mut states = BTreeMap::new();
        let mut units = BTreeMap::new();
        let mut output_keys = BTreeMap::new();
        let mut private_states = BTreeMap::new();
        let mut values = Scope::new();
        let mut last = None;
        let mut result_expr = None;
        // Keep the handler at its source boundary. The scratch edges in
        // the handler are private to that activation. Later definitions
        // read the public state edges (initializer or checked successor).
        for i in 0..=module.globals.len() {
            if i == module.handler_positions["tick"] {
                let mut values = values.clone();
                let mut locals = locals.clone();
                for (name, (value, _, _)) in &observations {
                    locals.insert(name, value.clone());
                }
                self.prepare_writer_view(module)?;
                let body = &module.handlers["tick"];
                let mut start = 0;
                for (ordinal, statement) in body.iter().enumerate() {
                    let Some((expr, binding, keys)) = writer::writer_call(statement, &slots) else {
                        continue;
                    };
                    self.numeric_segment(
                        module,
                        &body[start..ordinal],
                        &mut slots,
                        &states,
                        &mut locals,
                        &mut values,
                    )?;
                    self.emit_writer_call(module, &mut text, &slots, expr, binding, &keys)?;
                    start = ordinal + 1;
                }
                self.numeric_segment(
                    module,
                    &body[start..],
                    &mut slots,
                    &states,
                    &mut locals,
                    &mut values,
                )?;
                if self.writes > module.handler_writes("tick").unwrap_or(Bound::ZERO)
                    || module.requirements().iter().any(|a| {
                        if a.access.operation == ":read" {
                            return !module
                                .handler_requirements("tick")
                                .unwrap_or_default()
                                .contains(a);
                        }
                        !self
                            .required
                            .contains(&(a.provider.as_str(), a.access.path.as_str()))
                    })
                {
                    return Err(self.unsupported("a tick exceeding its checked writer contract"));
                }
                self.retain_writer_view(module)?;
            }
            let Some(stmt) = module.globals.get(i) else {
                break;
            };
            if let Form::Evaluate(expr) = &stmt.form
                && i + 1 == module.globals.len()
            {
                result_expr = Some(expr);
                continue;
            }
            let Form::Define {
                name,
                annotation,
                mutable,
                value,
            } = &stmt.form
            else {
                return Err(self.unsupported("an executable tick initializer"));
            };
            let checked = module
                .checked()
                .get(name)
                .ok_or_else(|| self.unsupported("an unresolved tick binding"))?;
            if let Kind::Function(sig) = checked.kind() {
                let Expr::Name(initial) = value else {
                    return Err(self.unsupported("an anonymous callback initializer"));
                };
                let (id, slot, selector) = self.callback_slot(module, name, sig, initial)?;
                if *mutable {
                    selectors.insert(id, selector);
                    states.insert(name.as_str(), id);
                }
                slots.insert(name.as_str(), slot);
                continue;
            }
            if checked.kind() == &Kind::String && !*mutable {
                let v = self.operand(module, &mut text, value, 0)?;
                if !matches!(v, Operand::Value(_)) {
                    return Err(self.unsupported("a non-text initializer"));
                }
                text.insert(name.as_str(), v);
                continue;
            }
            let kind = checked.kind();
            let mut edge =
                self.initial_value(module, &values, &locals, value, kind, annotation.is_some())?;
            let identity = aggregates::storage_key(kind);
            let opaque = matches!(kind, Kind::Nominal { .. });
            if *mutable {
                edge = self.builder.event_state(name, edge, self.source)?;
                let PendingValue::State(id) = edge else {
                    unreachable!()
                };
                states.insert(name.as_str(), id);
                if let Some(key) = identity {
                    if opaque {
                        private_states.insert(id, key);
                    } else {
                        units.insert(name.clone(), key);
                    }
                }
            }
            values.insert(name.as_str(), Operand::Numeric(edge, kind));
            if let Some(value) = Scalar::declared(edge, kind) {
                locals.insert(name, value);
            }
            if opaque {
                continue;
            }
            if let Some(key) = identity {
                output_keys.insert(self.builder.outputs.len() as u32, key);
            }
            self.builder
                .publish_interactive_binding(name, edge, self.source);
            last = Some(edge);
        }

        if let Some(expr) = result_expr {
            let kind = module
                .checked()
                .last()
                .ok_or_else(|| self.unsupported("an unresolved tick output"))?
                .kind();
            if matches!(kind, Kind::Nominal { .. }) || kind.affine() {
                return Err(self.unsupported("publication of a private representation"));
            }
            let value = self.initial_value(module, &values, &locals, expr, kind, false)?;
            if let Some(key) = aggregates::storage_key(kind) {
                output_keys.insert(self.builder.outputs.len() as u32, key);
            }
            self.builder.publish("result", None, value, self.source);
        } else if last.is_none() {
            // A callback binding has no publicly inspectable numeric value.
            let unit = self.builder.pack_activation_values(vec![], self.source)?;
            self.builder.publish("result", None, unit, self.source);
        }
        self.builder.order_document_state_writers();
        let mut graph = self.builder.finish()?;
        for (name, (_, request, key)) in observations {
            graph.observation_units.insert(name.clone(), key);
            graph = graph.bind_resource_input(&name, request)?;
        }
        graph.callback_selectors = selectors;
        graph.state_units = units;
        graph.output_keys = output_keys;
        graph.private_states = private_states;
        graph.document_owner = Some(document.scope_id());
        Ok(graph)
    }
    // Keep each fallible region in source order relative to provider actions.
    // Only projected, already converted values can cross a block boundary.
    fn numeric_segment<'local>(
        &mut self,
        module: &'a Module,
        body: &'a [Statement],
        slots: &mut Slots<'a>,
        states: &BTreeMap<&'a str, u32>,
        locals: &mut Locals<'local>,
        values: &mut Scope<'a>,
    ) -> Result<()>
    where
        'a: 'local,
    {
        if body.is_empty() {
            return Ok(());
        }
        let trigger = match self.event {
            Some((_, trigger)) => trigger,
            None => self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true)),
        };
        let pattern = crate::MatchPattern::Wildcard;
        let mut inputs = vec![trigger];
        let mut captures = Vec::new();
        let mut outputs = BTreeMap::new();
        let syntax = self.source;
        self.builder.next_control_block = 0;
        let (block, schema) = self.builder.control_block_with(
            syntax,
            &pattern,
            &BTreeMap::new(),
            trigger,
            &mut inputs,
            &mut captures,
            |builder| {
                for stmt in body {
                    let mut graph = Scalars {
                        aggregates: Some(values),
                        builder,
                        program: self.modules,
                        syntax,
                        remaining: &mut self.remaining,
                    };
                    if let Form::Assert(label, condition) = &stmt.form {
                        let edge = graph.comparison(module, locals, condition, 0, slots)?;
                        graph
                            .builder
                            .lexical_assertion(edge, label.clone(), syntax)?;
                        continue;
                    }
                    if let Form::Update {
                        target,
                        operator,
                        value,
                        checked,
                    } = &stmt.form
                    {
                        let root = match target {
                            Expr::Name(key) => key.as_str(),
                            _ => aggregates::address(target).map(|p| p.0).unwrap_or_default(),
                        };
                        if let Some(Operand::Numeric(current, kind)) = values.get(root).copied() {
                            if !states.contains_key(root) {
                                return Err(graph.error("invalid state update"));
                            }
                            let next = graph.updated_value(
                                module,
                                locals,
                                target,
                                operator,
                                value,
                                current,
                                kind,
                                slots,
                                checked.get().map(Box::as_ref),
                            )?;
                            outputs.insert(root, next);
                            if let Some(scalar) = Scalar::declared(next, kind) {
                                locals.insert(root, scalar);
                            }
                            values.insert(root, Operand::Numeric(next, kind));
                            continue;
                        }
                    }
                    let (target, expr, op, annotation) = match &stmt.form {
                        Form::Evaluate(value) => (None, value, "", None),
                        Form::Define {
                            name,
                            value,
                            mutable: false,
                            annotation,
                        } => (Some(name.as_str()), value, ":=", annotation.as_deref()),
                        Form::Update {
                            target: Expr::Name(name),
                            operator,
                            value,
                            ..
                        } => (Some(name.as_str()), value, operator.as_str(), None),
                        _ => return Err(graph.error("unsupported scalar tick statement")),
                    };
                    if let Some(name) = target
                        && let Some(slot) = slots.get_mut(name)
                    {
                        let Expr::Name(key) = expr else {
                            return Err(graph.error("expected a linked replacement"));
                        };
                        if !states.contains_key(name) {
                            return Err(graph.error("immutable callback"));
                        };
                        let index = slot
                            .origins
                            .iter()
                            .position(|&n| Some(n) == module.callable_origin(key))
                            .ok_or_else(|| graph.error("invalid callback replacement"))?;
                        let next = graph.builder.constant_exact(
                            SchemaBody::Index,
                            ValueDataDraft::Index(index as u64 + 1),
                        );
                        outputs.insert(name, next);
                        slot.selected = next;
                        continue;
                    }
                    if op == "=" || (target.is_some() && op != ":=") {
                        return Err(graph.error("unknown retained place"));
                    }
                    let inferred = match expr {
                        Expr::Binary(_, _, _, plan) => plan.get().map(|p| &p.result),
                        Expr::Call(_, _, plan) => plan.get().map(|p| p.signature.result.as_ref()),
                        _ => None,
                    };
                    if let (Some(name), Some(kind @ Kind::Matrix(..))) =
                        (target, annotation.or(inferred))
                    {
                        let edge = graph.aggregate(module, values, locals, expr, kind)?;
                        values.insert(name, Operand::Numeric(edge, kind));
                        outputs.insert(name, edge);
                        continue;
                    }
                    if let (Some(name), Some(kind @ Kind::Option(_))) = (target, annotation) {
                        let edge = graph.optional_store(
                            module,
                            locals,
                            expr,
                            kind,
                            Destination::Initializer,
                        )?;
                        values.insert(name, Operand::Numeric(edge, kind));
                        outputs.insert(name, edge);
                        continue;
                    }
                    let expected = annotation.map(|k| graph.representation(k)).transpose()?;
                    let raw = graph.expression_in(
                        module,
                        locals,
                        expr,
                        expected,
                        Destination::Initializer,
                        0,
                        slots,
                    )?;
                    if let Some(name) = target {
                        let value = match annotation {
                            Some(kind) => {
                                graph.convert_kind(module, raw, kind, Destination::Initializer)?
                            }
                            None if raw.number.kind().is_some() => raw,
                            None => {
                                let k =
                                    raw.number.resolved_kind(None).map_err(|e| graph.error(e))?;
                                graph.convert(raw, &k, Destination::Initializer)?
                            }
                        };
                        outputs.insert(name, value.edge());
                        locals.insert(name, value);
                    }
                }
                builder.pack_activation_values(outputs.values().copied().collect(), syntax)
            },
        )?;
        let activation = self.builder.push_selected(
            true,
            inputs,
            captures,
            vec![PendingMatchArm {
                pattern,
                guard: None,
                body: block,
            }],
            schema,
            syntax,
        );
        for (i, &name) in outputs.keys().enumerate() {
            let index = self
                .builder
                .constant_exact(SchemaBody::Index, ValueDataDraft::Index(i as u64 + 1));
            let value = self
                .builder
                .select_values(activation, vec![Some(index)], syntax)?;
            if let Some(Operand::Numeric(edge, _)) = values.get_mut(name) {
                *edge = value;
            }
            if let Some(local) = locals.get_mut(name) {
                local.set_edge(value);
            }
            let Some(&state) = states.get(name) else {
                continue;
            };
            let writer = self.builder.states[state as usize].producer_node;
            self.builder.nodes[writer as usize].inputs[0] = value;
            self.builder.activation_publications.insert(state);
        }
        Ok(())
    }
}

impl Slot<'_> {
    pub(super) fn call(
        &self,
        graph: &mut Scalars<'_>,
        module: &Module,
        locals: &Locals<'_>,
        args: &[Expr],
        depth: usize,
        slots: &Slots<'_>,
    ) -> Result<Scalar> {
        if self.signature.inputs.len() != args.len() {
            return Err(graph.error("callback arity mismatch"));
        }
        // Arguments belong to the caller and are evaluated exactly once.
        let mut values = Vec::new();
        for (p, arg) in self.signature.inputs.iter().zip(args) {
            let k = graph.numeric(&p.kind)?;
            let raw = graph.expression_in(
                module,
                locals,
                arg,
                Some(k),
                Destination::Argument,
                depth,
                slots,
            )?;
            values.push(graph.convert(raw, k, Destination::Argument)?);
        }
        let result = graph.numeric(&self.signature.result)?;
        let mut inputs = vec![self.selected];
        let mut captures = Vec::new();
        let mut arms = Vec::new();
        let mut output = None;
        for (i, origin) in self.origins.iter().enumerate() {
            let pattern = if i + 1 == self.origins.len() {
                crate::MatchPattern::Wildcard
            } else {
                let PendingValue::Constant(c) = graph
                    .builder
                    .constant_exact(SchemaBody::Index, ValueDataDraft::Index(i as u64 + 1))
                else {
                    unreachable!()
                };
                crate::MatchPattern::Literal(c)
            };
            let (body, schema) = graph.builder.control_block_with(
                graph.syntax,
                &pattern,
                &BTreeMap::new(),
                self.selected,
                &mut inputs,
                &mut captures,
                |builder| {
                    let mut arm = Scalars {
                        aggregates: None,
                        builder,
                        program: graph.program,
                        syntax: graph.syntax,
                        remaining: graph.remaining,
                    };
                    let raw = arm.call(module, origin, values.clone(), None, depth)?;
                    Ok(arm.convert(raw, result, Destination::Return)?.edge())
                },
            )?;
            output = Some(schema);
            arms.push(PendingMatchArm {
                pattern,
                guard: None,
                body,
            });
        }
        let edge = graph.builder.push_selected(
            false,
            inputs,
            captures,
            arms,
            output.unwrap(),
            graph.syntax,
        );
        Ok(Scalar::stored(edge, result))
    }
}

impl SemanticBuilder {
    pub(super) fn push_selected(
        &mut self,
        activation: bool,
        inputs: Vec<PendingValue>,
        captures: Vec<(u16, PendingSchema, bool)>,
        arms: Vec<PendingMatchArm>,
        schema: SchemaDraft,
        syntax: &SyntaxNode,
    ) -> PendingValue {
        let index = self.nodes.len() as u32;
        let control = PendingMatch {
            partial: false,
            captures,
            arms,
        };
        let role = if activation { "activation" } else { "match" };
        self.nodes.push(PendingNode {
            body: if activation {
                PendingNodeBody::Activation(control)
            } else {
                PendingNodeBody::Match(control)
            },
            inputs,
            schema: schema.into(),
            inferable_projection: false,
            exposes_output: true,
            state: None,
            semantic: SourceSemanticNode {
                operation: role.into(),
                role,
                detail: activation.then(|| "tick".to_owned()),
                anchor: SourceSemanticAnchor::for_node(syntax),
            },
        });
        PendingValue::Node(index)
    }
}
