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
                if handler.producers.values().eq(candidate.producers.values())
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
                    && !handler.producers.values().eq(combined.producers.values())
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
            .then(|| contract.producers.values().next())
            .flatten()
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
    pub(crate) fn direct_observation(&self, handler: &Handler) -> bool {
        handler
            .trigger
            .single()
            .and_then(|name| self.sample_source(name, handler.position))
            .is_some()
    }

    fn sample_source(&self, event: &str, position: usize) -> Option<&str> {
        self.sample_origin(event, position).map(|(_, port)| port)
    }

    // Two reads of the same port need not be the same occurrence. Only
    // immutable name projections of one definition inherit its evidence.
    fn sample_origin(&self, event: &str, position: usize) -> Option<(&str, &str)> {
        let mut target = event;
        for statement in self.globals.get(..position)?.iter().rev() {
            if let Form::Define {
                name,
                mutable: false,
                value,
                ..
            } = &statement.form
                && name == target
            {
                if self.external_definitions.contains(name) {
                    return None;
                }
                match value {
                    Expr::Name(source) => target = source,
                    Expr::Port(path, site) if site.get()?.action == ProviderAction::Sample => {
                        return Some((name, path));
                    }
                    _ => return None,
                }
            }
        }
        None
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

    /// Form the single lexical input of an activation from checked bindings.
    /// Crossing a comma makes each child potentially historical, even when
    /// this particular invocation happens to receive both observations.
    pub(super) fn trigger_payload(
        &self,
        handler: &Handler,
        fields: &mut BTreeMap<mech_core::NominalKey, Vec<Option<Kind>>>,
    ) -> Result<Option<(Kind, Signal)>> {
        use crate::source_semantics::CheckedPattern;
        use mech_core::{CanonicalNominalPath, EnumVariantSchema, NominalKey, NominalKind};
        use mech_syntax::document::ActivationTriggerSyntax as Trigger;
        // Budget the expanded schema before constructing any nested choice.
        // A sum's two children also occur in its simultaneous payload.
        fn weight(tree: &Trigger) -> Result<usize> {
            let size = match tree {
                Trigger::Name { .. } => 1,
                Trigger::Rendezvous { children, .. } => {
                    children.iter().try_fold(1usize, |total, child| {
                        weight(child).map(|cost| total.saturating_add(cost))
                    })?
                }
                Trigger::And { left, right, .. } => 1 + weight(left)? + weight(right)?,
                Trigger::Or { left, right, .. } => 2 * (1 + weight(left)? + weight(right)?),
            };
            if size > 262_144 {
                return Err(CheckError::new(
                    "source-semantics/activation-schema-limit",
                    "activation payload exceeds the expanded schema budget",
                ));
            }
            Ok(size)
        }
        // Source offsets belong to diagnostics. The choice namespace follows
        // the written tree, including grouping and observable labels. Checked
        // schemas and the linked observation contracts qualify its payloads.
        fn choice_path(tree: &Trigger, h: &Handler, path: &mut Vec<String>) {
            match tree {
                Trigger::Name { name, .. } => match &h.producers[name] {
                    Event::Tick => path.push("tick".into()),
                    Event::Named {
                        module,
                        name: producer,
                    } => {
                        path.extend([
                            "input".into(),
                            name.clone(),
                            module.clone(),
                            producer.clone(),
                        ]);
                    }
                },
                Trigger::And { left, right, .. } | Trigger::Or { left, right, .. } => {
                    path.push(
                        if matches!(tree, Trigger::Or { .. }) {
                            "or"
                        } else {
                            "and"
                        }
                        .into(),
                    );
                    choice_path(left, h, path);
                    choice_path(right, h, path);
                }
                Trigger::Rendezvous { children, .. } => {
                    path.extend(["pair".into(), children.len().to_string()]);
                    for child in children {
                        choice_path(child, h, path);
                    }
                }
            }
        }
        fn tuple(parts: Vec<(Kind, Signal)>) -> (Kind, Signal) {
            let (kinds, fields): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
            (
                Kind::Tuple(kinds),
                Signal::aggregate(
                    fields
                        .into_iter()
                        .enumerate()
                        .map(|(i, s)| (i.to_string(), s)),
                ),
            )
        }
        fn visit(
            module: &Module,
            h: &Handler,
            tree: &Trigger,
            current: bool,
            fields: &mut BTreeMap<NominalKey, Vec<Option<Kind>>>,
        ) -> Result<(Kind, Signal)> {
            Ok(match tree {
                Trigger::Name { name, node } => {
                    let producer = &h.producers[name];
                    let kind = if *producer == Event::Tick {
                        Kind::Bool
                    } else {
                        let value = module.checked.get(name).ok_or_else(|| {
                            CheckError::new(
                                "source-semantics/invalid-activation-trigger",
                                format!("unknown activation producer {name}"),
                            )
                            .at(node)
                        })?;
                        if value.kind.affine()
                            || matches!(value.kind, Kind::Function(_) | Kind::Context(_))
                        {
                            return Err(
                                CheckError::from("activation needs a copyable payload").at(node)
                            );
                        }
                        value.kind.clone()
                    };
                    let signal = if module.sample_source(name, h.position).is_some() {
                        let sample = Signal::sample(producer.clone());
                        if current {
                            sample
                        } else {
                            sample.project_unknown()
                        }
                    } else {
                        Signal::default()
                    };
                    (kind, signal)
                }
                Trigger::Rendezvous { children, .. } => tuple(
                    children
                        .iter()
                        .map(|t| visit(module, h, t, false, fields))
                        .collect::<Result<_>>()?,
                ),
                Trigger::And { left, right, .. } => tuple(vec![
                    visit(module, h, left, current, fields)?,
                    visit(module, h, right, current, fields)?,
                ]),
                Trigger::Or {
                    left,
                    right,
                    operator,
                } => {
                    let names = match (left.single(), right.single()) {
                        (Some(a), Some(b)) if a != b && a != "both" && b != "both" => {
                            [a, b, "both"]
                        }
                        _ => ["left", "right", "both"],
                    };
                    let a = visit(module, h, left, current, fields)?;
                    let b = visit(module, h, right, current, fields)?;
                    let both = tuple(vec![a.clone(), b.clone()]);
                    let mut signal = a.1.clone();
                    signal.join(&b.1);
                    signal.join(&both.1);
                    let mut variants = Vec::new();
                    let mut semantic = Vec::new();
                    let mut parts = Vec::new();
                    for (label, (kind, part)) in names.into_iter().zip([a, b, both]) {
                        let schema = CheckedPattern::payload(&kind, operator)?;
                        if !schema.dimension_parameters.is_empty() {
                            return Err(CheckError::from("open activation variant").at(operator));
                        }
                        variants.push(EnumVariantSchema {
                            name: label.into(),
                            payload: Some(schema.body),
                        });
                        semantic.push(Some(kind));
                        parts.push((label.to_owned(), part));
                    }
                    let mut identity = vec![module.name.clone(), "$activation".into()];
                    choice_path(tree, h, &mut identity);
                    let path = CanonicalNominalPath::new(identity).map_err(|_| {
                        CheckError::from("invalid activation namespace").at(operator)
                    })?;
                    let key = NominalKey::from_path(NominalKind::Enum, &path);
                    fields.insert(key, semantic);
                    (
                        Kind::Enum {
                            key,
                            variants: variants.into(),
                        },
                        signal.with_parts(parts),
                    )
                }
            })
        }
        if handler.packet {
            return Ok(None);
        }
        weight(&handler.trigger).map_err(|e| e.at(&handler.syntax))?;
        visit(self, handler, &handler.trigger, true, fields).map(Some)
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
        for (name, event) in &handler.producers {
            if required.contains(event)
                && let Some(port) = self.sample_source(name, handler.position)
                && ports
                    .insert(event.clone(), port.to_owned())
                    .is_some_and(|prior| prior != port)
            {
                return Err("ambiguous protected producer".into());
            }
        }
        for path in reads {
            if let Some(producer) = handler
                .trigger
                .single()
                .and_then(|name| self.supplied_observation(&handler.producers[name], path))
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
                handler.trigger.single().unwrap_or("compound activation")
            )
            .into());
        }
        Ok(ports)
    }

    pub(super) fn check_handlers(
        &mut self,
        requests: &mut Vec<(String, Signature)>,
        requirements: &mut Vec<ProviderAccess>,
    ) -> Result<Vec<HandlerContract>> {
        let mut contracts = Vec::with_capacity(self.handlers.len());
        for handler in &self.handlers {
            let Handler { body, position, .. } = handler;
            let mut fields = BTreeMap::new();
            let checked_payload = self.trigger_payload(handler, &mut fields)?;
            self.types.enum_fields.extend(fields);
            let mut frame = Frame::with_live_globals(self, self.checked.clone())?;
            let event = handler.trigger.single().unwrap_or("compound activation");
            if let Some(name) = handler.trigger.single() {
                let producer = &handler.producers[name];
                frame.activation = Some(producer.clone());
            }
            // A conjunct is current on every firing. An unrefined choice
            // or a retained child cannot refresh a captured name.
            fn guaranteed<'a>(
                trigger: &'a mech_syntax::document::ActivationTriggerSyntax,
                names: &mut Vec<&'a str>,
            ) {
                use mech_syntax::document::ActivationTriggerSyntax as T;
                match trigger {
                    T::Name { name, .. } => names.push(name),
                    T::And { left, right, .. } => {
                        guaranteed(left, names);
                        guaranteed(right, names);
                    }
                    T::Or { .. } | T::Rendezvous { .. } => {}
                }
            }
            let mut names = Vec::new();
            guaranteed(&handler.trigger, &mut names);
            let roots = names
                .into_iter()
                .filter_map(|name| {
                    let (binding, _) = self.sample_origin(name, *position)?;
                    Some((binding, &handler.producers[name]))
                })
                .collect::<BTreeMap<_, _>>();
            if !roots.is_empty() {
                for (name, binding) in &mut frame.locals.bindings {
                    if let Some((root, _)) = self.sample_origin(name, *position)
                        && let Some(event) = roots.get(root)
                    {
                        *binding.signal = Signal::sample((*event).clone());
                    }
                }
            }
            let payload = if let Some((kind, signal)) = checked_payload {
                frame.bind(ACTIVATION_PAYLOAD, Value::unknown(&kind), false, false)?;
                *frame
                    .locals
                    .bindings
                    .get_mut(ACTIVATION_PAYLOAD)
                    .unwrap()
                    .signal = signal;
                Some(kind)
            } else {
                None
            };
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
            reads.remove(ACTIVATION_PAYLOAD);
            reads.extend(handler.producers.keys().cloned());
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
                producers: handler.producers.clone(),
                payload,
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
        checked.activation.clone_from(&self.activation);
        checked.formals.clone_from(&self.formals);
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
        let seed = self.signal(initial);
        *checked.locals.bindings.get_mut(key).unwrap().signal = if counts.is_some() {
            seed.project_unknown()
        } else {
            seed.clone()
        };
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
        if !carrier.accepts(&result.kind) {
            return Err("iteration must preserve the input kind".into());
        }
        if counts.is_some()
            && (checked.flow.writes() != Bound::ZERO || !checked.flow.actions.is_empty())
        {
            return Err("elementwise iteration requires a pure callback".into());
        }
        if self.recording && self.checking() {
            let (signal, back_edge) = checked.repeat_signal(seed, count, step)?;
            let repeat = CheckedRepeat {
                signal: Box::new(signal),
                back_edge,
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
        if let (Some(reads), Some(used)) = (&self.reads, checked.reads) {
            let mut used = used.into_inner();
            used.locals.remove(key);
            let mut reads = reads.borrow_mut();
            reads.locals.append(&mut used.locals);
            reads.captures.append(&mut used.captures);
            reads.module.append(&mut used.module);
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
