//! A handler is checked against the declared retained slots, independently
//! of their initial values. Its temporary bindings never escape the turn.
use super::*;

impl Module {
    /// Compare handler declarations in the same lexical environment before
    /// assigning fresh witnesses. Two copies of the same generator have
    /// distinct output IDs, even when their declarations are identical.
    pub(super) fn resolve_schedule(&self) -> Option<Vec<String>> {
        let handlers: Vec<_> = self
            .handlers
            .iter()
            .map(|(name, body)| (name.as_str(), body.as_slice()))
            .collect();
        // Two independent clocks require no synthetic combined handler.
        // The access walk below still rejects overlapping observations and writers.
        if handlers.len() <= 2 {
            return Some(
                handlers
                    .into_iter()
                    .map(|(name, _)| name.to_owned())
                    .collect(),
            );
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
                    return Some(vec![first.to_string(), second.to_string()]);
                }
            }
        }
        None
    }

    pub(crate) fn scheduled_handlers(&self) -> Option<impl Iterator<Item = (&str, &[Statement])>> {
        Some(
            self.schedule
                .as_ref()?
                .iter()
                .map(|key| (key.as_str(), self.handlers[key].as_slice())),
        )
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
            let reads = frame.reads.take().unwrap().into_inner();
            let mut entry = self.handler_positions[event];
            while entry > 0 {
                let stmt = &self.globals[entry - 1];
                let Form::Define {
                    name,
                    mutable: false,
                    ..
                } = &stmt.form
                else {
                    break;
                };
                if reads.contains(name)
                    || !stmt.checked.get().is_some_and(|v| {
                        !v.kind.affine() && !matches!(v.kind, Kind::Function(_) | Kind::Context(_))
                    })
                {
                    break;
                }
                entry -= 1;
            }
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
