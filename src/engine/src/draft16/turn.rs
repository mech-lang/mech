//! A handler is checked against the declared retained slots, independently
//! of their initial values. Its temporary bindings never escape the turn.
use super::*;

impl Module {
    /// Compare expressions before assigning fresh witnesses to their
    /// occurrences. A packet alias describes a sequence of existing clocks.
    /// A declared local trigger is always an independent activation.
    pub(super) fn composed_handlers(&self) -> Vec<(String, Vec<String>)> {
        let packet = |name: &str| {
            name != "tick"
                && !self
                    .globals
                    .iter()
                    .any(|s| matches!(&s.form, Form::Define { name: key, .. } if key == name))
        };
        let mut aliases = Vec::new();
        for (name, _) in &self.schedule {
            let mut rest = self.handlers[name].as_slice();
            if !packet(name) || rest.is_empty() {
                continue;
            }
            let mut parts = Vec::new();
            for (candidate, _) in &self.schedule {
                let part = &self.handlers[candidate];
                if name == candidate
                    || !packet(candidate)
                    || part.is_empty()
                    || self.handler_positions[name] != self.handler_positions[candidate]
                    || part.len() >= self.handlers[name].len()
                    || !part
                        .iter()
                        .map(|s| &s.form)
                        .eq(rest.iter().take(part.len()).map(|s| &s.form))
                {
                    continue;
                }
                parts.push(candidate.clone());
                rest = &rest[part.len()..];
            }
            if rest.is_empty() && parts.len() > 1 {
                aliases.push((name.clone(), parts));
            }
        }
        aliases
    }

    /// Only disjoint clocks with exactly the same observations can be
    /// scheduled by the constituent activations. Keep source order for
    /// effects, including when independent output equations move later.
    pub(super) fn resolve_schedule(&mut self, aliases: Vec<(String, Vec<String>)>) {
        for (alias, parts) in aliases {
            let mut seen = BTreeSet::new();
            if parts.iter().all(|name| {
                let packet = &self.handler_contracts[name].observations;
                !packet.is_empty() && packet.iter().all(|path| seen.insert(path))
            }) && seen.into_iter().eq(self.handler_contracts[&alias]
                .observations
                .iter()
                .collect::<BTreeSet<_>>())
            {
                self.schedule.retain(|(name, _)| name != &alias);
            }
        }
        let mut cursor = 0;
        for (name, _) in &self.schedule {
            let contract = self.handler_contracts.get_mut(name).unwrap();
            cursor = cursor.max(contract.entry);
            contract.entry = cursor;
        }
    }

    pub(crate) fn scheduled_handlers(
        &self,
    ) -> impl Iterator<Item = (usize, &str, &mech_syntax::document::SyntaxNode)> {
        self.schedule
            .iter()
            .map(|(name, syntax)| (self.handler_contracts[name].entry, name.as_str(), syntax))
    }

    pub(super) fn check_handlers(
        &self,
        requests: &mut Vec<(String, Signature)>,
        requirements: &mut Vec<ProviderAccess>,
    ) -> Result<BTreeMap<String, HandlerContract>> {
        let mut contracts = BTreeMap::new();
        for (event, body) in &self.handlers {
            let mut frame = Frame::new(self, 0);
            frame.locals = self.checked.clone();
            frame.enter_turn();
            frame.reads = Some(Default::default());
            frame
                .block(body, None)
                .map_err(|e| format!("handler {event}: {e}"))?;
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
            let mut reads = frame.reads.take().unwrap().into_inner();
            reads.insert(event.clone());
            let entry = crate::source_semantics::activation_entry(
                &self.globals[..self.handler_positions[event]],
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
            contracts.insert(
                event.clone(),
                HandlerContract {
                    entry,
                    observations: frame.flow.observations.clone(),
                    writes: frame.flow.writes(),
                    required: std::mem::take(&mut frame.flow.actions),
                },
            );
            let after = frame.finish()?;
            for (name, prior) in &self.checked.bindings {
                if prior.value.kind.affine() && prior.moved.is_none() && after.get(name).is_none() {
                    return Err(format!("handler {event} leaves {name} without a successor"));
                }
            }
        }
        Ok(contracts)
    }
}

impl Binding {
    /// Preserve the activation seed separately. A reactive reader can see
    /// different values on later turns even if it precedes the handler.
    pub(super) fn new_version(&mut self) {
        let next = Value::unknown(self.dynamic_matrix.as_ref().unwrap_or(&self.value.kind));
        let previous = std::mem::replace(&mut self.value, next);
        self.initial.get_or_insert_with(|| Box::new(previous));
    }
}

impl Frame<'_> {
    pub(super) fn enter_turn(&mut self) {
        for (name, binding) in &mut self.locals.bindings {
            if binding.mutable {
                self.facts.update(name);
                binding.new_version();
            }
        }
    }

    pub(super) fn iterate(&mut self, initial: &Expr, count: &str, callback: &str) -> Result<Value> {
        let value = self.receive(initial, None, Destination::Operand)?;
        let trips = if count.starts_with(|c: char| c.is_ascii_digit()) {
            Some(
                count
                    .trim_end_matches("u64")
                    .replace('_', "")
                    .parse::<u64>()
                    .map_err(|_| "invalid trip count")?,
            )
        } else {
            let bound = self.read(count)?;
            let Some(n) = bound.number() else {
                return Err("an iteration requires an integer trip count".into());
            };
            if !n
                .kind()
                .is_some_and(|k| k.repr == Repr::U64 && k.unit.is_scalar())
            {
                return Err("expected a u64 trip count".into());
            }
            n.as_u64()
        };
        self.transfer(initial, &value, callback)?;
        let key = format!("#carrier-{}", self.depth);
        let arg = Expr::Name(key.clone());
        let mut checked = Frame::new(self.module, self.depth + 1);
        checked.locals = self.locals.clone();
        checked.captures = self.captures.clone();
        checked.active = self.active.clone();
        checked.bind(&key, Value::unknown(&value.kind), false, false)?;
        let result = checked.call(callback, std::slice::from_ref(&arg))?;
        if !value.kind.accepts(&result.kind) {
            return Err("iteration must preserve the input kind".into());
        }
        let cost = Bound::repetition(
            Bound::ZERO,
            Bound::ZERO,
            trips.map_or(Bound::Unknown, Bound::Finite),
            checked.flow.writes(),
        );
        self.specializations.extend(checked.specializations);
        if trips != Some(0) {
            let total = self.flow.writes().sequence(cost);
            self.flow.join(checked.flow);
            self.flow.bound = Some(total);
        }
        #[cfg(test)]
        if self.program.is_some() {
            let mut current = value;
            for _ in 0..trips.ok_or("unresolved trip count")? {
                self.bind(&key, current, false, false)?;
                current = self.call(callback, std::slice::from_ref(&arg))?;
                self.locals.bindings.remove(&key);
            }
            return Ok(current);
        }
        Ok(Value::unknown(&value.kind))
    }
}
