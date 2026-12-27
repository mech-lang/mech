//! A handler is checked against the declared retained slots, independently
//! of their initial values. Its temporary bindings never escape the turn.
use super::*;

impl Program {
    pub fn trigger(
        &self,
        entry: &str,
        event: &str,
        host: &mut Host<Value>,
        state: &mut State,
    ) -> Result<()> {
        self.trigger_in(entry, event, host, state, None)
    }
    pub fn trigger_in(
        &self,
        entry: &str,
        event: &str,
        host: &mut Host<Value>,
        state: &mut State,
        environment: Option<&dyn TurnEnvironment>,
    ) -> Result<()> {
        let module = self
            .modules
            .get(entry)
            .ok_or_else(|| format!("unknown module {entry}"))?;
        if !state
            .instance
            .as_ref()
            .is_some_and(|id| Arc::ptr_eq(id, &module.instance))
        {
            return Err("activate the entry module before triggering it".into());
        }
        let statements = module
            .handlers
            .get(event)
            .ok_or_else(|| format!("missing handler {event}"))?;
        self.stats.set(ExecutionStats::default());
        let mut tx = host.begin();
        if self.optimizations.staging
            && let Some(Bound::Finite(upper)) = module.handler_writes(event)
        {
            tx.reserve_writes(upper);
        }
        let mut frame = Frame::new(module, Some(self), Some(&mut tx), 0);
        frame.environment = environment;
        frame.locals = state.snapshot(self);
        frame.block(statements, None)?;
        let mut next = frame.finish()?;
        next.bindings
            .retain(|name, _| state.bindings.contains_key(name));
        // Local handler temporaries cannot replace the published root
        // result. Refresh its retained binding when the slot advances.
        next.result_name = state.result_name.clone();
        next.last = match next.result_name.as_deref() {
            Some(name) => next.get(name).cloned(),
            None => state.last.clone(),
        };
        if let Some(env) = environment {
            env.before_commit(&next)?;
        }
        tx.commit(state, next)
    }
}

impl State {
    /// All mutations occur on the candidate, so every previously committed
    /// row remains available to readers and for rollback. Numeric matrix
    /// slots opted into sharing at the last store carry an Arc. Owned slots
    /// continue to use the ordinary deep clone, including the first turn
    /// after enabling sharing on a previously unoptimized instance.
    fn snapshot(&self, program: &Program) -> Self {
        let mut next = self.clone();
        for b in next.bindings.values_mut().filter(|b| b.mutable) {
            let Kind::Matrix(element, _) = &b.value.kind else {
                continue;
            };
            let Kind::Numeric(k) = element.as_ref() else {
                continue;
            };
            let Some(xs) = b.value.items() else { continue };
            let n = xs.len();
            if n == 0 {
                continue;
            }
            use Repr::*;
            let bytes = n * match k.repr {
                U8 | I8 => 1,
                U16 | I16 => 2,
                U32 | I32 | F32 => 4,
                U64 | I64 | F64 | C32 => 8,
                U128 | I128 | R64 | C64 => 16,
                Cr64 => 32,
            };
            let mut shared = false;
            if let Data::SharedMatrix(xs) = &b.value.data {
                if program.optimizations.history {
                    shared = true;
                } else {
                    b.value.data = Data::Items(xs.as_ref().clone());
                }
            } else if program.optimizations.history {
                b.value.share_matrix();
            }
            program.record(|s| {
                if shared {
                    s.history_shared += 1;
                    s.history_bytes_shared += bytes;
                } else {
                    s.history_copies += 1;
                    s.history_bytes_copied += bytes;
                }
            });
        }
        next
    }
}

impl Module {
    pub(super) fn check_handlers(
        &self,
        requests: &mut Vec<(String, Signature)>,
        requirements: &mut Vec<ProviderAccess>,
    ) -> Result<BTreeMap<String, HandlerContract>> {
        let mut contracts = BTreeMap::new();
        for (event, body) in &self.handlers {
            let mut frame = Frame::new(self, None, None, 0);
            frame.locals = self.checked.clone();
            for b in frame.locals.bindings.values_mut() {
                if b.mutable {
                    b.value = Value::unknown(b.dynamic_matrix.as_ref().unwrap_or(&b.value.kind));
                }
            }
            frame
                .block(body, None)
                .map_err(|e| format!("handler {event}: {e}"))?;
            requests.append(&mut frame.specializations);
            for action in &frame.flow.actions {
                if !requirements.contains(action) {
                    requirements.push(action.clone());
                }
            }
            contracts.insert(
                event.clone(),
                HandlerContract {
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

impl Frame<'_, '_, '_> {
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
        let mut checked = Frame::new(self.module, None, None, self.depth + 1);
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
        if self.program.is_none() {
            return Ok(Value::unknown(&value.kind));
        }
        let mut current = value;
        for _ in 0..trips.ok_or("unresolved trip count")? {
            self.bind(&key, current, false, false)?;
            current = self.call(callback, std::slice::from_ref(&arg))?;
            self.locals.bindings.remove(&key);
        }
        Ok(current)
    }
}
