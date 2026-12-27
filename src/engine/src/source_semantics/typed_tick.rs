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
        let mut text = Scope::new();
        let mut slots = BTreeMap::new();
        let mut selectors = BTreeMap::new();
        let mut locals = Locals::new();
        let mut states = BTreeMap::new();
        let mut units = BTreeMap::new();
        let mut last = None;
        for stmt in &module.globals {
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
            let Kind::Numeric(k) = checked.kind() else {
                return Err(self.unsupported("a nonscalar tick state"));
            };
            let mut scalar = Scalars {
                facts: None,
                aggregates: None,
                builder: &mut self.builder,
                program: self.modules,
                syntax: self.source,
                remaining: &mut self.remaining,
            };
            let raw = scalar.expression(
                module,
                &locals,
                value,
                annotation.is_some().then_some(k),
                Destination::Initializer,
                0,
            )?;
            let mut edge = scalar.convert(raw, k, Destination::Initializer)?.edge();
            if *mutable {
                edge = self.builder.event_state(name, edge, self.source)?;
                let PendingValue::State(id) = edge else {
                    unreachable!()
                };
                states.insert(name.as_str(), id);
                if !k.unit.is_scalar() || k.interval.is_some() {
                    units.insert(name.clone(), events::unit_key(k));
                }
            }
            self.builder
                .publish_interactive_binding(name, edge, self.source);
            locals.insert(name.as_str(), Scalar::stored(edge, k));
            last = Some(edge);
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
            )?;
            self.emit_writer_call(module, &mut text, &slots, expr, binding, &keys)?;
            start = ordinal + 1;
        }
        self.numeric_segment(module, &body[start..], &mut slots, &states, &mut locals)?;
        if self.writes > module.handler_writes("tick").unwrap_or(Bound::ZERO)
            || module.requirements().iter().any(|a| {
                !self
                    .required
                    .contains(&(a.provider.as_str(), a.access.path.as_str()))
            })
        {
            return Err(self.unsupported("a tick exceeding its checked writer contract"));
        }
        self.retain_writer_view(module)?;
        if last.is_none() {
            // A callback binding has no publicly inspectable numeric value.
            let unit = self.builder.pack_activation_values(vec![], self.source)?;
            self.builder.publish("result", None, unit, self.source);
        }
        self.builder.order_document_state_writers();
        let mut graph = self.builder.finish()?;
        graph.callback_selectors = selectors;
        graph.state_units = units;
        graph.document_owner = Some(document.scope_id());
        Ok(graph)
    }
    // Keep each fallible region in source order relative to provider actions.
    // Only projected, already converted values can cross a block boundary.
    fn numeric_segment(
        &mut self,
        module: &'a Module,
        body: &'a [Statement],
        slots: &mut Slots<'a>,
        states: &BTreeMap<&'a str, u32>,
        locals: &mut Locals<'a>,
    ) -> Result<()> {
        if body.is_empty() {
            return Ok(());
        }
        let trigger = self
            .builder
            .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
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
                let mut graph = Scalars {
                    facts: None,
                    aggregates: None,
                    builder,
                    program: self.modules,
                    syntax,
                    remaining: &mut self.remaining,
                };
                for stmt in body {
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
                    let current = target.and_then(|name| locals.get(name)).cloned();
                    let site = match op {
                        ":=" => Destination::Initializer,
                        "=" => Destination::Assignment,
                        _ => Destination::Operand,
                    };
                    let expected = if let Some(kind) = annotation {
                        Some(graph.numeric(kind)?)
                    } else if op == "=" {
                        current.as_ref().and_then(|v| v.number.kind())
                    } else {
                        None
                    };
                    let mut next =
                        graph.expression_in(module, &locals, expr, expected, site, 0, &slots)?;
                    if let Some(name) = target {
                        if op == ":=" {
                            let kind = match expected {
                                Some(k) => k.clone(),
                                None => next
                                    .number
                                    .resolved_kind(None)
                                    .map_err(|e| graph.error(e))?,
                            };
                            next = graph.convert(next, &kind, site)?;
                        } else {
                            if !states.contains_key(name) {
                                return Err(graph.error("invalid state update"));
                            };
                            let prior = current
                                .as_ref()
                                .ok_or_else(|| graph.error("missing prior state"))?;
                            let kind = prior.number.kind().unwrap();
                            if op != "=" {
                                let binary = op
                                    .strip_suffix('=')
                                    .ok_or_else(|| graph.error("unsupported compound operator"))?;
                                next = graph.binary(prior.clone(), binary, next, Some(kind))?;
                            }
                            next = graph.convert(next, kind, Destination::Assignment)?;
                        }
                        outputs.insert(name, next.edge());
                        locals.insert(name, next);
                    }
                }
                graph
                    .builder
                    .pack_activation_values(outputs.values().copied().collect(), syntax)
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
                        facts: None,
                        aggregates: None,
                        builder,
                        program: graph.program,
                        syntax: graph.syntax,
                        remaining: graph.remaining,
                    };
                    let raw = arm.call(module, origin, values.clone(), &[], depth)?;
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
