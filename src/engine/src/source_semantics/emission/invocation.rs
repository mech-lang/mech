//! Emit the selected operation, preserving argument order, conversions,
//! lexical captures and the checked result of each specialization.
use super::*;
use document_lowering::document_functions::RecursiveBindings;
type Result<T> = std::result::Result<T, SourceSemanticError>;

/// A callback match produces the one-based ordinal of the chosen body.
/// Its targets remain lexical and never become ordinary stored values.
#[derive(Clone, Copy)]
pub(super) enum MatchYield<'a> {
    Value(&'a Kind, Destination),
    Target,
}

/// Lexical arguments and the data edges supplying their read obligations.
/// Authority never becomes a resident value.
#[derive(Clone, Copy)]
struct CallInputs<'a> {
    values: &'a [Operand<'a>],
    reads: &'a [(&'a crate::draft16::Requirement, PendingValue)],
}

impl<'g> Emitter<'g> {
    /// Native kernels receive no provider handles. Their sends are ordinary
    /// guarded graph sites with the same grants, ordinals and failure order
    /// as a source implementation. The result edge is evaluated only once.
    fn host_call(&mut self, host: &HostCallback, args: &[Operand<'_>]) -> Result<PendingValue> {
        let mut values = Vec::new();
        for arg in args {
            match arg {
                Operand::Value(edge, ..) => values.push(*edge),
                Operand::Context { .. } => {}
                _ => return Err(self.error("invalid host callback input")),
            }
        }
        let result = host.callable.signature.result.as_ref();
        let schema = self.cell_schema(result)?;
        let contract = mech_core::elementwise_operation_contract(
            values.len(),
            mech_core::ChangeDetectionPolicy::KernelReported,
        );
        let raw = self.builder.emit_bound_operation(
            &host.operation,
            values,
            schema.into(),
            Some(contract),
            self.syntax,
            "call",
            Some(host.callable.origin.clone()),
        );
        let output = self.builder.require_finite(raw, self.syntax)?;
        for send in &host.sends {
            let req = &host.callable.summary.requires[send.requirement];
            let Some(Operand::Context { provider, name }) = args.get(req.input) else {
                return Err(self.error("missing host callback context"));
            };
            let (edge, kind) = match send.payload {
                crate::draft16::HostPayload::Result => (output, result),
                crate::draft16::HostPayload::Argument(index) => {
                    let Some(Operand::Value(edge, kind, _)) = args.get(index) else {
                        return Err(self.error("missing host payload argument"));
                    };
                    (*edge, *kind)
                }
            };
            self.stage_write(
                provider,
                name,
                &req.access.path,
                &req.access.operation,
                ResourceIntent::Send,
                kind,
                edge,
            )?;
        }
        Ok(output)
    }

    /// Alternatives share the caller's already converted argument edges.
    /// Only the chosen target may evaluate a fallible instruction or stage
    /// a send. The declared limit is unchanged by the linked inventory.
    fn selected_call(
        &mut self,
        slot: &Slot<'_>,
        call: &crate::draft16::CheckedCall,
        args: CallInputs<'_>,
    ) -> Result<PendingValue> {
        let program = self.program;
        let depth = self.depth;
        let syntax = self.syntax;
        let emission = &mut *self.emission;
        let body = |builder: &mut SemanticBuilder, emission: &mut Emission, target: Target<'_>| {
            let mut frame = Emitter {
                builder,
                program,
                depth,
                syntax,
                scope: &Scope::new(),
                emission,
            };
            match target {
                Target::Source(origin, signature) => {
                    frame.invoke_body(Operand::Function(origin, signature), call, args)
                }
                Target::Host(host) => frame.host_call(host, args.values),
            }
        };
        if call.summary.writes == Bound::ZERO {
            return self.builder.select_cases(
                slot.selected,
                slot.targets.len(),
                syntax,
                |builder, i| body(builder, emission, slot.targets[i]),
            );
        }
        let prior = emission.writes;
        let parent = emission.guard;
        let mut maximum = Bound::ZERO;
        let mut results = Vec::with_capacity(slot.targets.len());
        for (index, &target) in slot.targets.iter().enumerate() {
            let guard = self
                .builder
                .selector_guard(slot.selected, index, parent, syntax)?;
            emission.guard = Some(guard);
            emission.writes = Bound::ZERO;
            let result = self
                .builder
                .ordered_region(Region::Guard(guard), syntax, |builder| {
                    body(builder, emission, target)
                })?;
            maximum = maximum.max(emission.writes);
            results.push(result);
        }
        emission.guard = parent;
        if maximum > call.summary.writes {
            return Err(self.error("a linked alternative exceeds the checked call bound"));
        }
        emission.writes = prior.sequence(maximum);
        self.builder
            .select_cases(slot.selected, results.len(), syntax, |_, i| Ok(results[i]))
    }

    /// A projection has exactly the same checked call as its explicit form.
    /// Result indexing and receiver conversion happen after that call.
    pub(super) fn invocation<'a>(
        &mut self,
        module: &Module,
        expr: &'a Expr,
    ) -> Result<(PendingValue, &'a Kind)> {
        let (name, args, labels, site) = match expr {
            Expr::Pipe {
                initial,
                count,
                step,
                checked,
            } => {
                let repeat = checked
                    .get()
                    .ok_or_else(|| self.error("missing counted call"))?;
                let seed = self.value(module, initial, &repeat.seed, Destination::Operand)?;
                let count = count.as_ref().try_map(|x| {
                    let kind = repeat
                        .counts
                        .as_ref()
                        .ok_or_else(|| self.error("missing count kind"))?;
                    self.value(module, x, kind, Destination::Operand)
                })?;
                let carrier = repeat.carrier();
                let parameter = if matches!(count, ApplicationCount::Literal(_))
                    && matches!(
                        self.builder.schema_draft_of(seed)?.body,
                        SchemaBody::Matrix { .. }
                    ) {
                    Some(self.frame_schema(carrier)?)
                } else {
                    None
                };
                let syntax = checked.source.as_ref().unwrap_or(self.syntax);
                let Expr::Call(name, ..) = step.as_ref() else {
                    return Err(self.error("missing iteration step"));
                };
                // The selector is an input to the entire stage. Read it
                // once, before the control block, even for a pure step.
                let mut scope = self.scope.clone();
                if let Some(Operand::Selector(slot)) = scope.get_mut(name.as_str()) {
                    slot.selected = self.builder.read_document_binding(slot.selected, syntax)?;
                }
                let result = self.builder.counted_application(
                    seed,
                    count,
                    parameter,
                    repeat.ordered.then_some(self.emission.budget.sites),
                    syntax,
                    |builder, edge| {
                        scope.insert(
                            crate::draft16::CheckedRepeat::CARRIER,
                            Operand::Value(edge, carrier, None),
                        );
                        let mut body = Emitter {
                            builder,
                            program: self.program,
                            depth: self.depth,
                            syntax,
                            scope: &scope,
                            emission: self.emission,
                        };
                        if repeat.ordered {
                            body.emission
                                .budget
                                .charge(Expansion::Sites(1))
                                .ok_or_else(|| body.error("excessive ordered specialization"))?;
                        }
                        body.value(module, step, carrier, Destination::Return)
                    },
                )?;
                return Ok((result, &repeat.seed));
            }
            Expr::Call(name, args, layout, site) => (name, args.as_slice(), &layout.names, site),
            _ => return Err(self.error("missing invocation")),
        };
        let call = site
            .get()
            .ok_or_else(|| self.error(format!("missing checked call {name}")))?;
        let edge = self.checked_call(
            module,
            name,
            args,
            call,
            Some(labels),
            site.source.as_ref().unwrap_or(self.syntax),
        )?;
        #[cfg(test)]
        crate::draft16::decision_probes::called(site, edge.test_emission());
        let kind = call.collection_lift.as_ref().map_or_else(
            || call.sizes.returns.storage(&call.signature.result),
            |(_, output)| output.as_ref(),
        );
        Ok((edge, kind))
    }

    /// Lower each actual once in caller order. Only its converted edge
    /// crosses the boundary to the concrete checked body.
    pub(super) fn checked_call<'e>(
        &mut self,
        caller: &Module,
        name: &str,
        args: impl IntoIterator<Item = &'e Expr>,
        plan: &crate::draft16::CheckedCall,
        labels: Option<&[String]>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let target = Self::call_target(name, plan, self.scope);
        let values = plan.order.evaluate(args, |i, arg| {
            let param = plan
                .sizes
                .interval(i)
                .map_or(&plan.signature.inputs[i].kind, |p| &p.storage);
            if matches!(param, Kind::Context(_)) {
                let Expr::Name(key) = arg else {
                    return Err(self.error("expected a context argument"));
                };
                return self.context(caller, key);
            }
            if let Kind::Function(signature) = param {
                let target = match arg {
                    Expr::Match(..) => self.selected_callback(caller, arg, signature)?,
                    Expr::Lambda(_, _, site) => Operand::lambda(
                        caller,
                        site.get()
                            .ok_or_else(|| self.error("missing checked lambda"))?,
                        self.scope,
                        self.syntax,
                    )?,
                    _ => plan.functions[i]
                        .as_deref()
                        .map(Operand::function)
                        .or_else(|| {
                            let Expr::Name(key) = arg else { return None };
                            self.scope.get(key.as_str()).cloned()
                        })
                        .ok_or_else(|| self.error("missing checked function argument"))?,
                };
                return Ok(target);
            }
            let from = &plan.inputs[i];
            let site = plan.conversions[i];
            if plan
                .collection_lift
                .as_ref()
                .is_some_and(|(input, _)| *input == i)
            {
                return Ok(Operand::Value(
                    self.value(caller, arg, from, site)?,
                    from,
                    None,
                ));
            }
            let edge = if matches!(param, Kind::Matrix(..)) {
                let raw = self.value(caller, arg, from, site)?;
                self.store_matrix(raw, from, param)?
            } else {
                self.value(caller, arg, param, site)?
            };
            // The checked argument has discharged the source refinement.
            // A plain integer formal (including a size witness or callback
            // parameter) must see the same physical lane on every branch.
            // Catalog operations compute their own output domains before
            // choosing a lane. Only source callees bind these formals.
            let edge = if matches!(plan.target, Dispatch::Linked(_) | Dispatch::Slot(_))
                && matches!(param, Kind::Numeric(n) if n.repr.is_integer() && n.interval.is_none())
            {
                self.builder.integer_storage(edge, syntax)?
            } else {
                edge
            };
            Ok(Operand::Value(edge, param, None))
        })?;
        // All source arguments have run. Keep their failure order before
        // entering the consumer, even when named arguments change position.
        if self
            .emission
            .trigger
            .as_ref()
            .is_some_and(|t| !t.checks.is_empty())
        {
            for source in 0..values.len() {
                let i = plan.order.parameter(source);
                self.require_samples(plan.signature.inputs[i].temporal.fresh_inputs(), syntax)?;
            }
        }
        if let Some((index, _)) = &plan.collection_lift {
            let i = *index;
            let Operand::Value(source, ..) = values[i] else {
                return Err(self.error("missing lifted collection edge"));
            };
            let cell = crate::draft16::CheckedCall::lift_element(&plan.inputs[i])
                .ok_or_else(|| self.error("missing lifted collection element"))?;
            let mut values = values;
            // Only the selected lane conversion and the scalar body belong
            // inside the generator. Other actuals are already captured.
            return self
                .builder
                .lift_collection(source, name, syntax, |builder, item| {
                    let mut body = Emitter {
                        builder,
                        program: self.program,
                        depth: self.depth,
                        syntax,
                        scope: self.scope,
                        emission: self.emission,
                    };
                    let param = &plan.signature.inputs[i].kind;
                    let item = body.receive_edge(
                        caller,
                        Operand::Value(item, cell, None),
                        param,
                        plan.conversions[i],
                    )?;
                    values[i] = Operand::Value(item, param, None);
                    body.invoke(name, plan, values, target, labels, syntax)
                });
        }
        if plan.target == Dispatch::Machine {
            let (machine, _) = caller
                .machines
                .get(name)
                .ok_or_else(|| self.error("missing machine declaration"))?;
            self.check_arguments(&plan.sizes.inputs, &values, None)?;
            let arguments = values
                .iter()
                .map(|v| match v {
                    Operand::Value(edge, ..) => Ok(*edge),
                    _ => Err(self.error("invalid machine argument")),
                })
                .collect::<Result<Vec<_>>>()?;
            let (program, emission, depth) = (self.program, &mut *self.emission, self.depth + 1);
            let result =
                self.builder
                    .checked_machine(machine, arguments, syntax, |builder, node| {
                        let anchor = SourceSemanticAnchor::for_node(node);
                        let checked = caller.machine_values.get(&anchor).ok_or_else(|| {
                            internal(anchor, "missing checked machine operand".into())
                        })?;
                        let mut scope = Scope::new();
                        for name in &checked.inputs {
                            let kind = caller.declared_inputs.get(name).ok_or_else(|| {
                                internal(anchor, format!("missing declared machine port {name}"))
                            })?;
                            let schema = SemanticBuilder::checked_payload_schema(kind, node)?;
                            builder.input_schema_overrides.insert(name.clone(), schema);
                            let input = builder.input_for_name(name.clone(), node)?;
                            scope.insert(name.as_str(), Operand::Value(input, kind, None));
                        }
                        for (name, kind) in checked.bindings.iter() {
                            let Some(edge) = builder.bindings.get(name) else {
                                return Err(internal(
                                    anchor,
                                    format!("missing machine input {name}"),
                                ));
                            };
                            scope.insert(name, Operand::Value(*edge, kind, None));
                        }
                        let mut child = Emitter {
                            depth,
                            scope: &scope,
                            builder,
                            program,
                            syntax: node,
                            emission,
                        };
                        let (binding, result) =
                            child.lexical_statement(caller, &checked.statement, &scope)?;
                        let Operand::Value(edge, ..) = result else {
                            return Err(child.error("a machine payload requires a stored value"));
                        };
                        let members = child.tuple_bindings(caller, &checked.statement, &result)?;
                        for (name, member) in members {
                            let Operand::Value(selected, ..) = member else {
                                return Err(child.error("missing machine tuple member"));
                            };
                            child.builder.bindings.insert(name.to_owned(), selected);
                        }
                        if let Some(name) = binding {
                            child.builder.bindings.insert(name.to_owned(), edge);
                        }
                        Ok(edge)
                    })?;
            self.check_arguments(&plan.sizes.returns, &values, Some(result))?;
            return Ok(result);
        }
        self.invoke(name, plan, values, target, labels, syntax)
    }

    fn call_target<'a>(
        name: &str,
        plan: &'a crate::draft16::CheckedCall,
        scope: &Scope<'a>,
    ) -> Option<Operand<'a>> {
        match &plan.target {
            Dispatch::Linked(id) => Some(Operand::Function(id, None)),
            Dispatch::Slot(_) => scope.get(name).cloned(),
            _ => None,
        }
    }

    pub(super) fn invoke(
        &mut self,
        name: &str,
        plan: &crate::draft16::CheckedCall,
        values: Vec<Operand<'_>>,
        target: Option<Operand<'_>>,
        labels: Option<&[String]>,
        syntax: &SyntaxNode,
    ) -> Result<PendingValue> {
        let inputs = || {
            values
                .iter()
                .map(|value| match value {
                    Operand::Value(edge, ..) => Ok(*edge),
                    _ => Err(self.error("invalid catalog argument")),
                })
                .collect::<Result<Vec<_>>>()
        };
        match &plan.target {
            Dispatch::IntervalMembership(test) => {
                return self.builder.checked_interval_membership(
                    &inputs()?,
                    &plan.inputs[0],
                    **test,
                    syntax,
                );
            }
            Dispatch::Fold(step) => {
                let [
                    Operand::Value(sequence, ..),
                    Operand::Value(seed, ..),
                    function,
                ] = values.as_slice()
                else {
                    return Err(self.error("missing fold input"));
                };
                let schema = self.builder.schema_draft_of(*seed)?;
                return self.builder.ordered_fold(
                    *sequence,
                    *seed,
                    &schema,
                    syntax,
                    |builder, state, index| {
                        let cell = builder.select_values(*sequence, vec![Some(index)], syntax)?;
                        let mut frame = Emitter {
                            builder,
                            depth: self.depth,
                            syntax,
                            scope: self.scope,
                            program: self.program,
                            emission: self.emission,
                        };
                        frame.invoke(
                            "sequence/fold",
                            step,
                            vec![
                                Operand::Value(state, &step.inputs[0], None),
                                Operand::Value(cell, &step.inputs[1], None),
                            ],
                            Some(function.clone()),
                            None,
                            syntax,
                        )
                    },
                );
            }
            Dispatch::Enumerate => {
                let [source] = inputs()?[..] else {
                    return Err(self.error("missing enumerate operand"));
                };
                return self.builder.enumerate_value(source, syntax);
            }
            Dispatch::Replace => {
                let [map, key, value] = inputs()?[..] else {
                    return Err(self.error("missing replacement operand"));
                };
                let (_, _, place) = self.builder.document_assignment_selection(
                    map,
                    vec![Some(key)],
                    syntax,
                    false,
                )?;
                return self.builder.emit_addressed_update(place, value, syntax);
            }
            Dispatch::Length => {
                let inputs = inputs()?;
                let [input] = inputs.as_slice() else {
                    return Err(self.error("unsupported collection intrinsic"));
                };
                return self.builder.sequence_length(*input, self.syntax);
            }
            Dispatch::Component(operation) => {
                let inputs = inputs()?;
                return self.builder.emit_component(
                    *operation,
                    inputs,
                    Some(self.cell_schema(&plan.signature.result)?.into()),
                    self.syntax,
                );
            }
            Dispatch::Catalog(call) => {
                let inputs = inputs()?;
                let name = call.binding.name();
                use mech_syntax::document::{FactorSyntax, NotOperationSyntax, OperatorSyntax};
                let (role, origin, detail) = if NotOperationSyntax::cast(syntax.clone()).is_some() {
                    ("unary", self.syntax, None)
                } else if OperatorSyntax::cast(syntax.clone()).is_some() {
                    ("operator", self.syntax, None)
                } else if FactorSyntax::cast(syntax.clone()).is_some() && name == TRANSPOSE_OPERATOR
                {
                    ("postfix", syntax, None)
                } else if labels.is_none() && matches!(name, HORIZONTAL_CONCAT | VERTICAL_CONCAT) {
                    ("matrix-row", syntax, None)
                } else {
                    let detail = labels.map(|names| {
                        let slots = if names.is_empty() {
                            ",".repeat(values.len().saturating_sub(1))
                        } else {
                            names.join(",")
                        };
                        format!("{name}({slots})")
                    });
                    ("call", syntax, detail)
                };
                let mut emit = |call: &crate::draft16::CheckedCatalog, inputs, role, detail| {
                    let name = call.binding.name();
                    if !call
                        .binding
                        .available(self.builder.function_catalog.as_deref())
                    {
                        return Err(SemanticBuilder::missing_export(name, syntax));
                    }
                    self.builder.emit_resolved_catalog_call(
                        name,
                        inputs,
                        &call.declaration,
                        &call.overload,
                        &call.rule,
                        &call.contract,
                        origin,
                        role,
                        detail,
                    )
                };
                let result = emit(call, inputs, role, detail)?;
                return match &call.negation {
                    Some(not) => emit(not, vec![result], "unary", None),
                    None => Ok(result),
                };
            }
            _ => {}
        }
        if plan.target == Dispatch::Constructor {
            let [Operand::Value(edge, ..)] = values.as_slice() else {
                return Err(self.error("invalid constructor input"));
            };
            self.check_arguments(&plan.sizes.inputs, &values, None)?;
            self.check_arguments(&plan.sizes.returns, &values, Some(*edge))?;
            return Ok(*edge);
        }
        let target = target.ok_or_else(|| self.error(format!("missing target {name}")))?;
        let mut reads = Vec::with_capacity(plan.observations.len());
        for (req, path) in plan.summary.observations().zip(&plan.observations) {
            // Prefer the caller's current formal. A recursive edge may
            // exchange two arguments of the same kind between visits.
            let edge = match self.scope.get(path.as_str()) {
                Some(Operand::Value(edge, ..)) => *edge,
                None if self.depth == 0 => *self
                    .emission
                    .samples
                    .get(path)
                    .ok_or_else(|| self.error(format!("unbound checked observation {path}")))?,
                _ => return Err(self.error(format!("missing caller observation {path}"))),
            };
            let Some(Operand::Context { provider, .. }) = values.get(req.input) else {
                return Err(self.error("missing context for a checked observation"));
            };
            let edge = self.observed_value(provider, &req.access.path, edge)?;
            reads.push((req, edge));
        }
        let inputs = CallInputs {
            values: &values,
            reads: &reads,
        };
        let invoke = |frame: &mut Emitter<'_>| {
            frame.check_arguments(&plan.sizes.inputs, &values, None)?;
            match target {
                Operand::Selector(slot) => {
                    // Preserve the call's checked parameter domains. The same
                    // literal can be safe in one target and fail in another.
                    let start = frame.builder.conditional_inputs.len();
                    frame
                        .builder
                        .conditional_inputs
                        .extend(values.iter().filter_map(|v| match v {
                            Operand::Value(edge, ..) => Some(*edge),
                            _ => None,
                        }));
                    let result = frame.selected_call(&slot, plan, inputs);
                    frame.builder.conditional_inputs.truncate(start);
                    result
                }
                _ => frame.invoke_body(target, plan, inputs),
            }
        };
        if !plan.sizes.inputs.is_empty() || !plan.sizes.returns.is_empty() {
            self.ordered_value(invoke)
        } else {
            invoke(self)
        }
    }

    /// Static, forwarded and selector-chosen calls enter the same checked
    /// body. The caller has evaluated and checked the arguments once.
    fn invoke_body(
        &mut self,
        target: Operand<'_>,
        plan: &crate::draft16::CheckedCall,
        inputs: CallInputs<'_>,
    ) -> Result<PendingValue> {
        let values = inputs.values;
        let (home, body, captures, summary) = match target {
            Operand::Function(id, _) if self.builder.in_call_frame(id) => {
                // An active frame may accept a new width. Bind its runtime
                // arguments directly after checking the original formals.
                let (bindings, arguments) = self.recursive_arguments(inputs)?;
                let edge =
                    self.builder
                        .emit_recursive_call(id, bindings, arguments, self.syntax)?;
                self.check_arguments(&plan.sizes.returns, values, Some(edge))?;
                return Ok(edge);
            }
            Operand::Function(id, selected) => {
                let (home, body, summary) = self
                    .program
                    .resolve(id, Some(plan), selected)
                    .map_err(|e| self.error(e))?;
                #[cfg(test)]
                crate::draft16::decision_probes::inlined(home, body, summary);
                if home.is_recursive(&body.name) {
                    if summary.writes != Bound::ZERO {
                        return Err(
                            self.error("recursive provider writes require a dynamic effect frame")
                        );
                    }
                    // Use the specialization's read order at entry, even if
                    // an open slot admits additional paths. Direct back edges
                    // carry the same order in their checked summaries.
                    let reads = summary
                        .observations()
                        .map(|req| {
                            let (_, edge) = inputs
                                .reads
                                .iter()
                                .find(|(r, _)| *r == req)
                                .ok_or_else(|| self.error("missing recursive observation"))?;
                            Ok((req, *edge))
                        })
                        .collect::<Result<Vec<_>>>()?;
                    let output = self.recursive_body(
                        id,
                        home,
                        body,
                        CallInputs {
                            values,
                            reads: &reads,
                        },
                    )?;
                    self.check_arguments(&plan.sizes.returns, values, Some(output))?;
                    return Ok(output);
                }
                (home, body, None, summary)
            }
            Operand::Lambda(home, literal, closure) => {
                if !plan.signature.accepts(&literal.body.signature)
                    || !plan.summary.permits(&literal.summary)
                {
                    return Err(self.error("incompatible checked lambda"));
                }
                (home, &literal.body, Some(*closure), &literal.summary)
            }
            _ => return Err(self.error("missing callable body")),
        };
        let invoke = |frame: &mut Emitter<'_>| {
            frame.inline_body(
                home,
                body,
                inputs,
                frame.depth + 1,
                Some(plan),
                captures,
                None,
            )
        };
        if summary.checks_before_return {
            self.ordered_value(invoke)
        } else {
            invoke(self)
        }
    }

    fn recursive_arguments(
        &self,
        inputs: CallInputs<'_>,
    ) -> Result<(RecursiveBindings, Vec<PendingValue>)> {
        let mut bindings = RecursiveBindings::default();
        let mut arguments = Vec::new();
        for (position, value) in inputs.values.iter().enumerate() {
            match value {
                Operand::Value(edge, ..) => arguments.push(*edge),
                Operand::Context { provider, name } => bindings.context(position, name, provider),
                Operand::Function(origin, Some(signature)) => {
                    bindings.callback(position, origin, signature);
                }
                _ => return Err(self.error("recursive callback needs a fixed function target")),
            }
        }
        arguments.extend(inputs.reads.iter().map(|(_, edge)| *edge));
        Ok((bindings, arguments))
    }

    // Formal axes are dimension witnesses. Equality obligations remain on
    // the caller and on the back edge, including after artifact decoding.
    pub(super) fn frame_schema(&self, kind: &Kind) -> Result<SchemaDraft> {
        SemanticBuilder::checked_frame_schema(kind, self.syntax)
    }

    fn recursive_body(
        &mut self,
        id: &str,
        home: &Module,
        body: &crate::draft16::Function,
        inputs: CallInputs<'_>,
    ) -> Result<PendingValue> {
        let params = &body.signature.inputs;
        let mut fields = params
            .iter()
            .filter(|p| !matches!(p.kind, Kind::Context(_) | Kind::Function(_)))
            .map(|p| {
                let name = p
                    .name
                    .clone()
                    .ok_or_else(|| self.error("unnamed recursive input"))?;
                Ok((name, self.frame_schema(&p.kind)?))
            })
            .collect::<Result<Vec<_>>>()?;
        let data_count = fields.len();
        for &(req, _) in inputs.reads {
            let kind = req
                .access
                .payload
                .as_ref()
                .ok_or_else(|| self.error("missing observation kind"))?;
            let formal = params[req.input]
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed context input"))?;
            fields.push((
                format!("{formal}/{}", req.access.path),
                self.frame_schema(kind)?,
            ));
        }
        let (bindings, mut arguments) = self.recursive_arguments(inputs)?;
        if arguments.len() != fields.len() || inputs.values.len() != params.len() {
            return Err(self.error("inconsistent recursive arguments"));
        }
        let result = self.frame_schema(&body.signature.result)?;
        let syntax = self.syntax;
        let error = |code, message| SourceSemanticError {
            code,
            message,
            anchor: SourceSemanticAnchor::for_node(syntax),
        };
        // The seed and back edges share the declared carrier. Materialize
        // only genuine changes of layout. Parameter names or local numbering
        // can differ between drafts of the same canonical schema.
        let mut direct = true;
        let mut open = false;
        for (edge, (_, declared)) in arguments.iter_mut().zip(&fields) {
            if !function_argument_shape::keeps_recursive_declaration(declared) {
                continue;
            }
            open = true;
            let actual = self.builder.schema_draft_of(*edge)?;
            if actual.as_ref() == declared
                || actual
                    .finalize_ref()
                    .is_ok_and(|a| declared.finalize_ref().is_ok_and(|b| a == b))
            {
                continue;
            }
            if matches!(actual.body, SchemaBody::Matrix { .. })
                && selected_matrix_result::admits(&actual, declared)
            {
                *edge = self.builder.emit_with_schema_draft(
                    "convert/kind",
                    vec![*edge],
                    declared.clone(),
                    syntax,
                    "implicit-conversion",
                    None,
                );
            } else {
                direct = false;
            }
        }
        // An open carrier is a tuple, even for one parameter. Only a
        // multi-argument match already packs it in that form. Observations,
        // contexts and captures still need their own lexical bindings.
        if let Body::Match(arms) = &body.body
            && inputs.reads.is_empty()
            && fields.len() == params.len()
            && direct
            && (!open || (fields.len() > 1 && arms.iter().all(|arm| arm.capture.is_none())))
        {
            for arm in arms {
                if let Some(parameter) = &arm.capture {
                    return Err(SourceSemanticError::recursive_capture(
                        &body.name,
                        parameter,
                        arm.parameters.source.as_ref().unwrap_or(syntax),
                    ));
                }
                if arm.parameters.get().is_none() {
                    return Err(self.error("missing recursive pattern bindings"));
                }
            }
            let packed = arguments.len() != 1;
            let parameters = arguments
                .iter()
                .zip(params)
                .map(|(&edge, p)| Operand::Value(edge, &p.kind, None))
                .collect::<Vec<_>>();
            let subject = self.builder.pack_tuple(arguments, syntax)?;
            return self.builder.with_pattern_frame(
                id,
                result,
                subject,
                packed,
                Some(bindings),
                |builder, partial| {
                    Emitter {
                        builder,
                        program: self.program,
                        syntax,
                        depth: self.depth,
                        scope: &Scope::new(),
                        emission: self.emission,
                    }
                    .inline_body(
                        home,
                        body,
                        CallInputs {
                            values: &parameters,
                            reads: &[],
                        },
                        self.depth + 1,
                        None,
                        None,
                        Some((subject, partial)),
                    )
                },
            );
        }
        self.builder.inline_function_body_frame(
            id,
            syntax,
            &fields,
            &arguments,
            syntax,
            result,
            &error,
            Some(bindings),
            |builder, bound| {
                // Restore the original parameter positions for selectors,
                // dependent sizes and the match subject. Only data edges
                // occupy slots in the resident recursion frame.
                let (data, observed) = bound.split_at(data_count);
                let reads = inputs
                    .reads
                    .iter()
                    .zip(observed)
                    .map(|((req, _), edge)| (*req, *edge))
                    .collect::<Vec<_>>();
                let mut data = data.iter();
                let args = params
                    .iter()
                    .zip(inputs.values)
                    .map(|(p, argument)| match argument {
                        Operand::Context { .. } | Operand::Function(..) => Ok(argument.clone()),
                        _ => data
                            .next()
                            .map(|edge| Operand::Value(*edge, &p.kind, None))
                            .ok_or_else(|| {
                                error(
                                    "source-semantics/recursive-input",
                                    "missing recursive argument".into(),
                                )
                            }),
                    })
                    .collect::<Result<Vec<_>>>()?;
                let mut frame = Emitter {
                    builder,
                    program: self.program,
                    syntax,
                    depth: self.depth,
                    scope: &Scope::new(),
                    emission: self.emission,
                };
                frame.inline_body(
                    home,
                    body,
                    CallInputs {
                        values: &args,
                        reads: &reads,
                    },
                    self.depth + 1,
                    None,
                    None,
                    None,
                )
            },
        )
    }

    /// An invocation or store with assertions must yield its value only
    /// after those checks. Reuse a surrounding tick or match block where
    /// possible. A root publication constraint would run too late.
    pub(super) fn ordered_value(
        &mut self,
        build: impl FnOnce(&mut Emitter<'_>) -> Result<PendingValue>,
    ) -> Result<PendingValue> {
        if self.builder.control_depth != 0 {
            return build(self);
        }
        self.builder
            .ordered_region(Region::Sequence, self.syntax, |builder| {
                build(&mut Emitter {
                    builder,
                    depth: self.depth,
                    syntax: self.syntax,
                    program: self.program,
                    emission: self.emission,
                    scope: self.scope,
                })
            })
    }

    fn inline_body(
        &mut self,
        module: &Module,
        f: &crate::draft16::Function,
        inputs: CallInputs<'_>,
        depth: usize,
        call: Option<&crate::draft16::CheckedCall>,
        captures: Option<Closure<'_>>,
        pattern_frame: Option<(PendingValue, bool)>,
    ) -> Result<PendingValue> {
        if depth > 32 {
            return Err(self.error("excessive function specialization depth"));
        }
        self.emission
            .budget
            .charge(Expansion::Call)
            .ok_or_else(|| self.error("excessive call specialization"))?;
        let args = inputs.values;
        let empty = crate::draft16::SizeChecks::default();
        let returns = call.map_or(&empty, |c| &c.sizes.returns);
        // Emit only the closed declarations selected by this specialization.
        // Neither a caller's bindings nor a nested formal can shadow an input
        // of the defining module while its initializer is being emitted.
        let mut scope = Scope::new();
        for source in &f.module_inputs {
            let (owner, stmt) = self
                .program
                .constant_source(module, *source)
                .map_err(|e| self.error(e))?;
            let mut declaration = Emitter {
                depth,
                builder: self.builder,
                scope: &scope,
                program: self.program,
                syntax: stmt.checked.source.as_ref().unwrap_or(self.syntax),
                emission: self.emission,
            };
            let (binding, result) = declaration.lexical_statement(owner, stmt, &scope)?;
            let members = declaration.tuple_bindings(owner, stmt, &result)?;
            scope.extend(members);
            if let Some(name) = binding {
                scope.insert(name, result);
            }
        }
        if let Some(closure) = captures {
            scope.extend(closure);
        }
        for (param, argument) in f.signature.inputs.iter().zip(args) {
            let key = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed function input"))?;
            let value = match argument {
                // The implementation can accept a wider interval. Do not
                // leak a caller's constant or a narrower selector contract.
                Operand::Value(edge, storage, _) if matches!(param.kind, Kind::Refinement(..)) => {
                    Operand::Value(*edge, storage, None)
                }
                Operand::Value(edge, ..) => Operand::Value(*edge, &param.kind, None),
                other => other.clone(),
            };
            scope.insert(key, value);
        }
        // A helper reads its formal view from the same checked observation
        // as its caller. Bind only the exact paths in this call's summary.
        let mut samples = Vec::with_capacity(inputs.reads.len());
        for &(req, edge) in inputs.reads {
            let formal = f.signature.inputs[req.input]
                .name
                .as_deref()
                .ok_or_else(|| self.error("unnamed context parameter"))?;
            let kind = req
                .access
                .payload
                .as_ref()
                .ok_or_else(|| self.error("untyped checked observation"))?;
            samples.push((format!("{formal}/{}", req.access.path), edge, kind));
        }
        for (name, edge, kind) in &samples {
            scope.insert(name, Operand::Value(*edge, kind, None));
        }
        let mut last = None;
        let statements = match &f.body {
            Body::Block(statements) => statements,
            Body::Match(arms) => {
                let mut frame = Emitter {
                    depth,
                    builder: self.builder,
                    scope: &scope,
                    program: self.program,
                    syntax: self.syntax,
                    emission: self.emission,
                };
                let result = frame.function_match(
                    module,
                    &f.signature,
                    returns.storage(&f.signature.result),
                    arms,
                    call.is_some_and(|c| c.summary.writes != Bound::ZERO),
                    pattern_frame,
                )?;
                self.check_arguments(returns, args, Some(result))?;
                return Ok(result);
            }
        };
        let output = match f.outputs.as_slice() {
            [name] => Some(name.as_str()),
            _ => None, // Expression body, including a declared tuple of results.
        };
        for (ordinal, stmt) in statements.iter().enumerate() {
            let mut callee = Emitter {
                depth,
                builder: self.builder,
                scope: &scope,
                program: self.program,
                syntax: stmt.checked.source.as_ref().unwrap_or(self.syntax),
                emission: self.emission,
            };
            if callee.provider_update(module, stmt)?.is_some() {
                continue;
            }
            let (binding, result) = callee.lexical_statement(module, stmt, &scope)?;
            if (ordinal + 1 == statements.len() || binding.is_some() && output == binding)
                && let Operand::Value(edge, ..) = &result
            {
                // Check a named value before later statements use it. The
                // final expression can read the same edge without rechecking.
                if last != Some(*edge) {
                    callee.check_arguments(returns, args, Some(*edge))?;
                }
                last = Some(*edge);
            }
            let members = callee.tuple_bindings(module, stmt, &result)?;
            for (name, value) in &members {
                if output == Some(*name)
                    && let Operand::Value(edge, ..) = value
                {
                    callee.check_arguments(returns, args, Some(*edge))?;
                    last = Some(*edge);
                }
            }
            scope.extend(members);
            if let Some(name) = binding {
                scope.insert(name, result);
            }
        }
        last.ok_or_else(|| self.error("missing checked function result"))
    }
}

impl Emitter<'_> {
    /// The subject is built once from the converted arguments, in declaration
    /// order. Pattern literals have their input kinds. Only the selected body
    /// executes its return conversion and any checks nested in that conversion.
    fn function_match(
        &mut self,
        module: &Module,
        signature: &crate::draft16::Signature,
        result: &Kind,
        alternatives: &[crate::draft16::Arm],
        effectful: bool,
        pattern_frame: Option<(PendingValue, bool)>,
    ) -> Result<PendingValue> {
        let mut arguments = Vec::new();
        let mut positions = Vec::new();
        for (i, param) in signature.inputs.iter().enumerate() {
            let name = param
                .name
                .as_deref()
                .ok_or_else(|| self.error("missing match input"))?;
            // Contexts and function targets are lexical bindings. Their
            // wildcard positions consume no storage in the scrutinee.
            if matches!(param.kind, Kind::Context(_) | Kind::Function(_)) {
                if alternatives
                    .iter()
                    .any(|a| a.fields().get(i).is_some_and(Option::is_some))
                {
                    return Err(self.error("expected a wildcard in a non-value position"));
                }
                continue;
            }
            let Some(Operand::Value(edge, ..)) = self.scope.get(name) else {
                return Err(self.error("missing checked match input"));
            };
            positions.push((i, &param.kind));
            arguments.push(*edge);
        }
        let (subject, partial) = match pattern_frame {
            Some(pair) => pair,
            None => {
                let subject = self.builder.pack_tuple(arguments, self.syntax)?;
                (subject, self.builder.partial_function_match(subject)?)
            }
        };
        self.match_result(
            module,
            subject,
            &positions,
            alternatives,
            MatchYield::Value(result, Destination::Return),
            partial,
            effectful,
            false,
        )
    }

    /// Expression and function matches share pattern conversion, guard
    /// ordering and the graph's lazy arm blocks.
    pub(super) fn match_result(
        &mut self,
        module: &Module,
        subject: PendingValue,
        positions: &[(usize, &Kind)],
        alternatives: &[crate::draft16::Arm],
        output: MatchYield<'_>,
        partial: bool,
        effectful: bool,
        activation: bool,
    ) -> Result<PendingValue> {
        use crate::{CollectionPattern, MatchPattern, MatchPatternValue};
        let mut inputs = ordered_effects::MatchInputs::new(subject);
        if activation {
            let trigger = self
                .emission
                .trigger
                .as_ref()
                .filter(|t| t.edge == subject)
                .ok_or_else(|| self.error("missing activation match trigger"))?;
            inputs.event = Some(trigger.name.clone());
        }
        let mut patterns = Vec::with_capacity(alternatives.len());
        for arm in alternatives {
            if let Some(plan) = arm.structural() {
                if effectful && !activation && !plan.bindings().is_empty() {
                    return Err(self.error("provider effects cannot capture structural bindings"));
                }
                let samples = plan
                    .samples()
                    .iter()
                    .map(|(expr, kind)| self.value(module, expr, kind, Destination::Argument))
                    .collect::<Result<Vec<_>>>()?;
                patterns.push(self.builder.emit_checked_pattern(
                    plan,
                    subject,
                    &samples,
                    &mut inputs,
                )?);
                continue;
            }
            if arm.binding().is_some() {
                let pattern = if effectful {
                    // A guarded provider region has the original selector
                    // in scope. Pure arms receive a local block parameter.
                    MatchPattern::Wildcard
                } else {
                    MatchPattern::Structural(CollectionPattern::Bind {
                        local: 0,
                        schema: self.builder.schema_draft_of(subject)?.as_ref().clone(),
                    })
                };
                patterns.push(pattern);
                continue;
            }
            let mut items = Vec::new();
            let mut bindings = arm
                .parameters
                .get()
                .into_iter()
                .flat_map(|p| p.iter())
                .enumerate()
                .peekable();
            for &(i, kind) in positions {
                if let Some((local, (_, name))) = bindings.next_if(|(_, (index, _))| *index == i) {
                    let schema = if matches!(arm.fields()[i], Some(Expr::Name(_))) {
                        let schema = self.builder.schema_draft_of(subject)?;
                        let SchemaBody::Tuple(fields) = &schema.body else {
                            return Err(self.error("missing tuple match subject"));
                        };
                        let field = fields
                            .get(i)
                            .ok_or_else(|| self.error("missing tuple field"))?;
                        schema_component(&schema, field)
                    } else {
                        let Some(Operand::Value(edge, ..)) = self.scope.get(name.as_str()) else {
                            return Err(self.error("missing checked arm input"));
                        };
                        self.builder.schema_draft_of(*edge)?.into_owned()
                    };
                    items.push(CollectionPattern::Bind {
                        local: local as u32,
                        schema,
                    });
                    continue;
                }
                let Some(literal) = arm.fields().get(i).and_then(Option::as_ref) else {
                    items.push(CollectionPattern::Wildcard);
                    continue;
                };
                let PendingValue::Constant(index) =
                    self.value(module, literal, kind, Destination::Argument)?
                else {
                    return Err(self.error("a scalar pattern must be constant"));
                };
                items.push(CollectionPattern::Equal(MatchPatternValue::Literal(index)));
            }
            if bindings.next().is_some() {
                return Err(self.error("unmatched parameter binding"));
            }
            let pattern = match items.as_slice() {
                [binding @ CollectionPattern::Bind { .. }] => {
                    MatchPattern::Structural(binding.clone())
                }
                _ if items
                    .iter()
                    .all(|item| matches!(item, CollectionPattern::Wildcard)) =>
                {
                    MatchPattern::Wildcard
                }
                [CollectionPattern::Equal(MatchPatternValue::Literal(index))] => {
                    MatchPattern::Literal(*index)
                }
                _ => MatchPattern::Structural(CollectionPattern::Tuple(items.into_boxed_slice())),
            };
            patterns.push(pattern);
        }
        let syntax = self.syntax;
        let program = self.program;
        let depth = self.depth;
        let scope = self.scope;
        let evaluate = |builder: &mut SemanticBuilder,
                        emission: &mut Emission,
                        index: usize,
                        payload: &[PendingValue],
                        expr: &Expr,
                        guard: bool| {
            let arm = &alternatives[index];
            let (result, destination) = if guard {
                (&Kind::Bool, Destination::Operand)
            } else {
                match output {
                    MatchYield::Value(kind, site) => (kind, site),
                    MatchYield::Target => {
                        return Ok(builder.constant_exact(
                            SchemaBody::Index,
                            ValueDataDraft::Index(index as u64 + 1),
                        ));
                    }
                }
            };
            let mut bound;
            let scope = if let Some(pattern) = arm.structural() {
                if payload.len() != pattern.bindings().len() {
                    return Err(internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "missing structural match bindings".into(),
                    ));
                }
                bound = scope.clone();
                for ((name, kind), edge) in pattern.bindings().iter().zip(payload) {
                    bound.insert(name, Operand::Value(*edge, kind, None));
                }
                &bound
            } else if let Some(name) = arm.binding() {
                let [(_, kind)] = positions else {
                    return Err(internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "missing match subject".into(),
                    ));
                };
                bound = scope.clone();
                let edge = if effectful {
                    subject
                } else {
                    payload.first().copied().ok_or_else(|| {
                        internal(
                            SourceSemanticAnchor::for_node(syntax),
                            "missing match arm binding".into(),
                        )
                    })?
                };
                bound.insert(name, Operand::Value(edge, kind, None));
                &bound
            } else if let Some(parameters) = arm.parameters.get().filter(|p| !p.is_empty()) {
                if payload.len() != parameters.len() {
                    return Err(internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "missing arm parameters".into(),
                    ));
                }
                bound = scope.clone();
                for ((i, name), edge) in parameters.iter().zip(payload) {
                    let Some((_, kind)) = positions.iter().find(|(slot, _)| slot == i) else {
                        return Err(internal(
                            SourceSemanticAnchor::for_node(syntax),
                            "missing arm input".into(),
                        ));
                    };
                    bound.insert(name, Operand::Value(*edge, kind, None));
                }
                &bound
            } else {
                scope
            };
            let mut block;
            let scope = if !guard && !arm.block.is_empty() {
                let trigger = emission.trigger.as_ref().ok_or_else(|| {
                    internal(
                        SourceSemanticAnchor::for_node(syntax),
                        "missing activation block owner".into(),
                    )
                })?;
                block = Bindings {
                    values: scope.clone(),
                    states: scope
                        .keys()
                        .filter_map(|&name| trigger.states.get(name).map(|id| (name, *id)))
                        .collect(),
                };
                let mut writes = BTreeMap::new();
                for statement in &arm.block {
                    block.statement(
                        module,
                        statement,
                        builder,
                        program,
                        emission,
                        syntax,
                        &mut writes,
                        None,
                    )?;
                }
                block.check_publication(builder, program, emission, syntax)?;
                &block.values
            } else {
                scope
            };
            let mut frame = Emitter {
                depth,
                builder,
                scope,
                program,
                syntax,
                emission,
            };
            frame.value(module, expr, result, destination)
        };
        if activation && effectful {
            // The activation selects its arm exactly once. Export the selector
            // and its lexical payload from the ordinary match block so that
            // provider nodes outside that block use the same decision.
            // Share a lane between mutually exclusive locals of the same schema.
            let mut lanes = Vec::<SchemaDraft>::new();
            let mut fields = Vec::new();
            for arm in alternatives {
                let mut slots = Vec::new();
                if let Some(pattern) = arm.structural() {
                    for (_, kind) in pattern.bindings() {
                        let schema = SemanticBuilder::checked_payload_schema(kind, syntax)?;
                        let index = lanes
                            .iter()
                            .enumerate()
                            .position(|(i, k)| *k == schema && !slots.contains(&i))
                            .unwrap_or_else(|| {
                                lanes.push(schema);
                                lanes.len() - 1
                            });
                        slots.push(index);
                    }
                }
                fields.push(slots);
            }
            let empty = lanes
                .iter()
                .map(|schema| self.builder.inactive_edge(schema, syntax))
                .collect::<Result<Vec<_>>>()?;
            let selected = self.builder.guarded_case_values(
                inputs,
                patterns
                    .into_iter()
                    .zip(alternatives.iter().map(|a| a.condition().is_some())),
                None,
                partial,
                syntax,
                |builder, i, guard, locals, _| {
                    let arm = &alternatives[i];
                    if guard {
                        return evaluate(
                            builder,
                            self.emission,
                            i,
                            locals,
                            arm.condition().expect("checked guard"),
                            true,
                        );
                    }
                    let ordinal = builder
                        .constant_exact(SchemaBody::Index, ValueDataDraft::Index(i as u64 + 1));
                    let mut result = vec![ordinal];
                    result.extend_from_slice(&empty);
                    for (&slot, &value) in fields[i].iter().zip(locals) {
                        result[slot + 1] = value;
                    }
                    builder.pack_activation_values(result, syntax)
                },
            )?;
            let mut projections = Vec::new();
            for i in 0..=lanes.len() {
                let key = self
                    .builder
                    .constant_exact(SchemaBody::Index, ValueDataDraft::Index(i as u64 + 1));
                projections.push(
                    self.builder
                        .select_values(selected, vec![Some(key)], syntax)?,
                );
            }
            let selector = projections[0];
            let parent = self.emission.guard;
            let prefix = self.emission.writes;
            let mut longest = prefix;
            let mut values = Vec::new();
            self.emission
                .trigger
                .as_mut()
                .expect("checked trigger")
                .dispatched = true;
            for (i, arm) in alternatives.iter().enumerate() {
                let taken = self.builder.selector_guard(selector, i, parent, syntax)?;
                let bindings = fields[i]
                    .iter()
                    .map(|slot| projections[slot + 1])
                    .collect::<Vec<_>>();
                self.emission.guard = Some(taken);
                self.emission.writes = prefix;
                values.push(
                    self.builder
                        .ordered_region(Region::Guard(taken), syntax, |b| {
                            evaluate(b, self.emission, i, &bindings, &arm.value, false)
                        })?,
                );
                longest = longest.max(self.emission.writes);
            }
            self.emission
                .trigger
                .as_mut()
                .expect("checked trigger")
                .dispatched = false;
            self.emission.guard = parent;
            self.emission.writes = longest;
            return self
                .builder
                .select_cases(selector, values.len(), syntax, |_, i| Ok(values[i]));
        }
        // A pure match can remain a single control node. Ordered provider
        // sites must be graph nodes. Thread a live predicate through their
        // original arms and reuse the same guard and result emitter.
        let mut selected = Vec::new();
        if effectful {
            let yes = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(true));
            let no = self
                .builder
                .constant(BuiltinSchema::Bool, ValueDataDraft::Bool(false));
            let PendingValue::Constant(id) = yes else {
                unreachable!()
            };
            let parent = self.emission.guard;
            let mut pending = parent.unwrap_or(yes);
            let mut prefix = self.emission.writes;
            let mut longest = prefix;
            for (i, (arm, pattern)) in alternatives.iter().zip(&patterns).enumerate() {
                let matched =
                    self.builder
                        .conditional_edge(subject, pattern.clone(), pending, no, syntax)?;
                let mut guarded = |on, expr: &Expr, guard| {
                    self.emission.guard = Some(on);
                    self.builder.ordered_region(Region::Guard(on), syntax, |b| {
                        evaluate(b, self.emission, i, &[], expr, guard)
                    })
                };
                let taken = if let Some(condition) = arm.condition() {
                    let test = guarded(matched, condition, true)?;
                    // Even a guard that returns a literal can have a prefix.
                    self.builder.conditional_edge(
                        matched,
                        MatchPattern::Literal(id),
                        test,
                        no,
                        syntax,
                    )?
                } else {
                    matched
                };
                // Only guard effects survive into a later arm. Result
                // effects are exclusive even for an open caller.
                prefix = self.emission.writes;
                self.emission.guard = Some(taken);
                let value = self
                    .builder
                    .ordered_region(Region::Guard(taken), syntax, |b| {
                        evaluate(b, self.emission, i, &[], &arm.value, false)
                    })?;
                longest = longest.max(self.emission.writes);
                self.emission.writes = prefix;
                selected.push((taken, value));
                pending = self.builder.conditional_edge(
                    taken,
                    MatchPattern::Literal(id),
                    no,
                    pending,
                    syntax,
                )?;
            }
            self.emission.guard = parent;
            self.emission.writes = longest;
        }
        fn open_shape(kind: &Kind) -> bool {
            match kind {
                Kind::Matrix(_, axes) => {
                    axes.is_empty() || axes.iter().any(|axis| !matches!(axis, Size::Fixed(_)))
                }
                Kind::Record(fields) => fields.iter().any(|(_, field)| open_shape(field)),
                Kind::Tuple(fields) => fields.iter().any(open_shape),
                _ => false,
            }
        }
        let declared = match output {
            MatchYield::Value(kind, _) if matches!(kind, Kind::Set(_)) || open_shape(kind) => {
                Some(self.frame_schema(kind)?)
            }
            _ => None,
        };
        self.builder.guarded_case_values(
            inputs,
            patterns
                .into_iter()
                .zip(alternatives.iter().map(|arm| arm.condition().is_some())),
            declared.as_ref(),
            partial,
            syntax,
            |builder, i, guard, payload, _| {
                // Effectful alternatives already have guarded graph edges.
                if let Some(&(taken, value)) = selected.get(i) {
                    return Ok(if guard { taken } else { value });
                }
                let arm = &alternatives[i];
                let expr = if guard {
                    arm.condition().expect("guarded case")
                } else {
                    &arm.value
                };
                evaluate(builder, self.emission, i, payload, expr, guard)
            },
        )
    }
}
