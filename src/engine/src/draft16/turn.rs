//! A handler is checked against the declared retained slots, independently
//! of their initial values. Its temporary bindings never escape the turn.
use super::CheckResult as Result;
use super::*;
use mech_core::type_system::kind::Event;

impl Module {
    /// Compare expressions before assigning fresh witnesses to their
    /// occurrences. A packet alias describes a sequence of existing clocks.
    /// A declared local trigger is always an independent activation.
    pub(super) fn composed_handlers(&self) -> Vec<(usize, Vec<usize>)> {
        let mut aliases = Vec::new();
        for &index in &self.schedule {
            let handler = &self.handlers[index];
            let mut rest = handler.body.as_slice();
            if !handler.packet || rest.is_empty() {
                continue;
            }
            let mut parts = Vec::new();
            for &other in &self.schedule {
                let candidate = &self.handlers[other];
                let part = &candidate.body;
                if handler.producer == candidate.producer
                    || !candidate.packet
                    || part.is_empty()
                    || handler.position != candidate.position
                    || part.len() >= handler.body.len()
                    || !part
                        .iter()
                        .map(|s| &s.form)
                        .eq(rest.iter().take(part.len()).map(|s| &s.form))
                {
                    continue;
                }
                parts.push(other);
                rest = &rest[part.len()..];
            }
            if rest.is_empty() && parts.len() > 1 {
                aliases.push((index, parts));
            }
        }
        aliases
    }

    /// Syntactic equality is only a candidate for sharing execution. Every
    /// protected read must already have been proved for both the individual
    /// and the composed activation, on exactly the same observation port.
    pub(super) fn matches_components(&self, alias: usize, parts: &[usize]) -> bool {
        let combined = &self.handler_contracts[alias];
        let mut seen = BTreeSet::new();
        let mut live = BTreeMap::new();
        parts.len() > 1
            && self.handlers[alias].packet
            && parts.windows(2).all(|w| w[0] < w[1])
            && parts.iter().all(|&index| {
                if index == alias || self.schedule.binary_search(&index).is_err() {
                    return false;
                }
                let handler = &self.handlers[index];
                let part = &self.handler_contracts[index];
                handler.packet
                    && handler.position == self.handlers[alias].position
                    && handler.producer != combined.producer
                    && !part.observations.is_empty()
                    && part.observations.iter().all(|path| seen.insert(path))
                    && part
                        .live_samples
                        .iter()
                        .all(|(origin, path)| live.insert(origin.clone(), path.clone()).is_none())
            })
            && seen == combined.observations.iter().collect()
            && live == combined.live_samples
    }

    pub(super) fn resolve_schedule(&mut self, aliases: Vec<(usize, Vec<usize>)>) {
        for (alias, parts) in aliases {
            if self.matches_components(alias, &parts)
                && !self
                    .handler_contracts
                    .iter()
                    .any(|c| c.components.contains(&alias))
            {
                self.schedule.retain(|&index| index != alias);
                self.handler_contracts[alias].components = parts;
            }
        }
        let mut cursor = 0;
        for &index in &self.schedule {
            let contract = &mut self.handler_contracts[index];
            cursor = cursor.max(contract.entry);
            contract.entry = cursor;
        }
    }

    pub(crate) fn sample_compositions<'a>(
        &'a self,
        origin: &'a Event,
        path: &'a str,
    ) -> impl Iterator<Item = &'a Event> {
        self.handler_contracts.iter().filter_map(move |contract| {
            (!contract.components.is_empty()
                && contract.live_samples.get(origin).is_some_and(|p| p == path))
            .then_some(&contract.producer)
        })
    }

    pub(crate) fn scheduled_handlers(&self) -> impl Iterator<Item = (&Handler, &HandlerContract)> {
        self.schedule
            .iter()
            .map(|&i| (&self.handlers[i], &self.handler_contracts[i]))
    }

    // A named activation over a direct, immutable observation can require
    // its linked provider to attest that exact payload. The handler name
    // alone, a provider path, and a derived guard supply no such relation.
    pub(super) fn sample_source(&self, event: &str, position: usize) -> Option<&str> {
        if self.external_definitions.contains(event) {
            return None;
        }
        self.globals
            .get(..position)?
            .iter()
            .find_map(|stmt| match &stmt.form {
                Form::Define {
                    name,
                    mutable: false,
                    value: Expr::Port(path, site),
                    ..
                } if name == event && site.get()?.action == ProviderAction::Sample => {
                    Some(path.as_str())
                }
                _ => None,
            })
    }

    /// Use the exact checked context and path for this activation. A
    /// trigger's name, its body, and other reads cannot establish origin.
    pub(super) fn supplied_observation(&self, event: &Event, port: &str) -> Option<Event> {
        let Event::Named { module, name } = event else {
            return None;
        };
        let (context, path) = port.split_once('/')?;
        let base = self.context_provider(context)?;
        let mut found = self.observation_bindings.iter().filter(|b| {
            b.activation.0 == *module
                && b.activation.1 == *name
                && b.base_uri == base
                && b.path == path
        });
        let entry = found.next()?;
        if found.next().is_some() {
            return None;
        }
        Some(Event::Named {
            module: entry.producer.0.clone(),
            name: entry.producer.1.clone(),
        })
    }

    pub(super) fn required_samples(
        &self,
        handler: &Handler,
        reads: &[String],
        required: &BTreeSet<Event>,
    ) -> Result<BTreeMap<Event, String>> {
        let mut ports = BTreeMap::new();
        if required.is_empty() {
            return Ok(ports);
        }
        let event = &handler.producer;
        if required.contains(event)
            && let Some(port) = self.sample_source(&handler.event, handler.position)
        {
            ports.insert(event.clone(), port.to_owned());
        }
        for path in reads {
            if let Some(producer) = self.supplied_observation(event, path)
                && required.contains(&producer)
            {
                if !handler.packet
                    || ports
                        .insert(producer, path.clone())
                        .is_some_and(|p| p != *path)
                {
                    return Err("ambiguous protected observation".into());
                }
            }
        }
        if !ports.keys().eq(required) {
            return Err(format!(
                "handler {} lacks a required current observation",
                handler.event
            )
            .into());
        }
        Ok(ports)
    }

    pub(super) fn check_handlers(
        &self,
        requests: &mut Vec<(String, Signature)>,
        requirements: &mut Vec<ProviderAccess>,
    ) -> Result<Vec<HandlerContract>> {
        let mut contracts = Vec::with_capacity(self.handlers.len());
        for handler @ Handler {
            producer,
            event,
            body,
            position,
            ..
        } in &self.handlers
        {
            let mut frame = Frame::with_live_globals(self, self.checked.clone())?;
            frame.activation = Some(producer.clone());
            let sample = self.sample_source(event, *position);
            if sample.is_some()
                && let Some(binding) = frame.locals.bindings.get_mut(event)
            {
                // This evidence exists only in this invocation. Any dependent
                // use adds a mandatory live obligation at the producer link.
                *binding.signal = Signal::sample(producer.clone());
            }
            frame.reads = Some(Default::default());
            frame
                .block(body, None)
                .map_err(|e| e.context(format_args!("handler {event}")))?;
            requests.append(&mut frame.specializations);
            for action in &frame.flow.actions {
                if !requirements.contains(action) {
                    requirements.push(action.clone());
                }
            }
            // A handler reads its own inputs before changing state. Pure
            // output equations above it that are independent of those inputs
            // observe the candidate on the same turn, as equations below do.
            // Keep the entire input prefix, including transitive producers.
            let mut reads = frame.reads.take().unwrap().into_inner().locals;
            reads.insert(event.clone());
            let entry = crate::source_semantics::activation_entry(
                &self.globals[..*position],
                &reads,
                |stmt| {
                    let Form::Define {
                        name,
                        mutable: false,
                        ..
                    } = &stmt.form
                    else {
                        return None;
                    };
                    let kind = &stmt.checked.get()?.kind;
                    (!kind.affine() && !matches!(kind, Kind::Function(_) | Kind::Context(_)))
                        .then(|| name.clone())
                },
            );
            let live_samples =
                self.required_samples(handler, &frame.flow.observations, &frame.flow.fresh_inputs)?;
            contracts.push(HandlerContract {
                components: Vec::new(),
                live_samples,
                producer: producer.clone(),
                entry,
                observations: frame.flow.observations.clone(),
                writes: frame.flow.writes(),
                required: std::mem::take(&mut frame.flow.actions),
            });
            let after = frame.finish()?;
            for (name, prior) in &self.checked.bindings {
                if prior.value.kind.affine() && prior.moved.is_none() && after.get(name).is_none() {
                    return Err(format!("handler {event} leaves {name} without a successor").into());
                }
            }
        }
        Ok(contracts)
    }
}

impl Binding {
    pub(super) fn observed(&self) -> &Value {
        self.candidate.as_deref().unwrap_or(&self.value)
    }

    /// An edit retains the current matrix axes. Only a complete
    /// replacement or a new turn can reopen a dynamic declaration.
    pub(super) fn begin_edit(&mut self) -> Value {
        let live = Value::unknown(&self.value.kind);
        let prior = std::mem::replace(&mut self.value, live);
        if self.initial.is_none() {
            self.initial = Some(Box::new(prior.clone()));
        }
        self.candidate.take().map_or(prior, |sample| *sample)
    }

    /// Preserve the activation seed separately. A reactive reader can see
    /// different values on later turns even if it precedes the handler.
    pub(super) fn new_version(&mut self) {
        self.candidate = None;
        let next = Value::unknown(self.dynamic_matrix.as_ref().unwrap_or(&self.value.kind));
        let previous = std::mem::replace(&mut self.value, next);
        self.initial.get_or_insert_with(|| Box::new(previous));
    }
}

impl<'a> Frame<'a> {
    /// A handler and a later root start with a fresh proof scope. Register
    /// every incoming version before recovering its retained constraints.
    pub(super) fn with_live_globals(module: &'a Module, globals: State) -> Result<Self> {
        let mut frame = Self::new(module, 0);
        frame.locals = globals;
        for (name, binding) in &frame.locals.bindings {
            if !binding.mutable {
                frame.facts.update(name);
            }
        }
        frame.enter_turn()?;
        Ok(frame)
    }

    pub(super) fn enter_turn(&mut self) -> Result<()> {
        for (name, binding) in &mut self.locals.bindings {
            if binding.mutable {
                self.facts.update(name);
                binding.new_version();
            }
        }
        // Only a retained receiver is checked again at entry. A guard or
        // local from the previous turn has no authority over a new value.
        for (key, plan) in &self.locals.retained_intervals {
            self.facts.checked_interval(key, plan)?;
        }
        Ok(())
    }

    pub(super) fn iterate(
        &mut self,
        initial: &Expr,
        count: &ApplicationCount<Box<Expr>>,
        step: &Expr,
        site: &instruction::Site<CheckedRepeat>,
    ) -> Result<Value> {
        let value = self.receive(initial, None, Destination::Operand)?;
        let (trips, counts) = match count {
            ApplicationCount::Literal(n) => (Some(*n), None),
            ApplicationCount::Elements(expression) => {
                let counts = self.receive(expression, None, Destination::Operand)?;
                if !matches!(&counts.kind, Kind::Matrix(element, axes)
                    if axes.len() == 2 && eval::numeric(element).is_some_and(|k|
                        k.unit.is_scalar() && (k.repr.is_integer() || k.repr.is_float())))
                {
                    return Err("application counts require dimensionless numeric elements".into());
                }
                // Shape, exact u64 conversion, and per-element budgets are
                // checked against the actual inputs on every execution.
                self.flow.may_fail = true;
                (None, Some(counts.kind))
            }
        };
        let carrier = CheckedRepeat::carrier_for(&value.kind, counts.is_some());
        let Expr::Call(callback, ..) = step else {
            return Err("expected a call in an application stage".into());
        };
        self.transfer(initial, &value, callback)?;
        let key = CheckedRepeat::CARRIER;
        // The stage is an expression in the caller. Only entering the
        // callee changes lexical depth. In particular @o, proofs and size
        // witnesses must resolve as at an explicit direct call.
        let mut checked = Frame::new(self.module, self.depth);
        checked.enclosing_machine = self.enclosing_machine;
        checked.facts = self.facts.clone();
        checked.size_axes = self.size_axes.clone();
        checked.locals = self.locals.clone();
        checked.captures = self.captures.clone();
        checked.active = self.active.clone();
        checked.recording = self.recording;
        checked.line = self.line;
        checked.reads = self.reads.as_ref().map(|_| Default::default());
        checked.locals.bindings.remove(key);
        checked.bind(key, Value::unknown(carrier), false, false)?;
        let result = checked.expr(step, None, Destination::Operand)?;
        // A retained carrier returns a successor on each iteration. A
        // different outer place consumed by an argument has no back edge.
        for (name, binding) in &checked.locals.bindings {
            if name != key
                && let Some(taken) = &binding.moved
                && let Some(prior) = self.locals.bindings.get_mut(name)
                && prior.moved.is_none()
            {
                match trips {
                    Some(0) => {}
                    Some(1) => prior.moved = Some(taken.clone()),
                    _ => return Err(format!("repeated transfer of {name} in {callback}").into()),
                }
            }
        }
        if let (Some(reads), Some(used)) = (&self.reads, checked.reads) {
            let mut used = used.into_inner();
            used.locals.remove(key);
            let mut reads = reads.borrow_mut();
            reads.locals.append(&mut used.locals);
            reads.captures.append(&mut used.captures);
            reads.module.append(&mut used.module);
        }
        if !carrier.accepts(&result.kind) {
            return Err("iteration must preserve the input kind".into());
        }
        if counts.is_some()
            && (checked.flow.writes() != Bound::ZERO || !checked.flow.actions.is_empty())
        {
            return Err("elementwise iteration requires a pure callback".into());
        }
        if self.recording && self.checking() {
            let repeat = CheckedRepeat {
                seed: value.kind.clone(),
                counts,
                trips,
                per_step: checked.flow.writes(),
                ordered: !checked.flow.actions.is_empty() || checked.flow.writes() != Bound::ZERO,
            };
            if let Err(attempt) = site.set(Box::new(repeat))
                && site.get() != Some(&attempt)
            {
                return Err("conflicting iteration specialization".into());
            }
        }
        let cost = Bound::repetition(
            Bound::ZERO,
            Bound::ZERO,
            trips.map_or(Bound::Unknown, Bound::Finite),
            checked.flow.writes(),
        );
        self.specializations.extend(checked.specializations);
        if trips != Some(0) {
            self.flow
                .add_write(cost, "repeat", callback, self.line, site.source.as_ref());
            self.flow.include(checked.flow);
        }
        #[cfg(test)]
        if self.program.is_some() {
            let mut current = value;
            for _ in 0..trips.ok_or("unresolved trip count")? {
                let previous = self.locals.bindings.remove(key);
                self.bind(key, current, false, false)?;
                current = self.expr(step, None, Destination::Operand)?;
                self.locals.bindings.remove(key);
                if let Some(binding) = previous {
                    self.locals.bindings.insert(key.into(), binding);
                }
            }
            return Ok(current);
        }
        Ok(Value::unknown(&value.kind))
    }
}
