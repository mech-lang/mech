//! Unit-test oracle for the language specification. This code is absent
//! from the library, CLI, runtime, generated programs and backend binaries.
use super::host::Turn;
use super::*;
use mech_core::type_system::quantity::BinaryPlan;

/// An embedding runtime supplies live samples on demand, then validates
/// authorization, limits and output projection before the turn can commit.
pub trait TurnEnvironment {
    fn read(&self, resource: &str, path: &str) -> Result<Value>;
    fn before_write(&self, _assignment: bool) -> Result<()> {
        Ok(())
    }
    fn before_commit(&self, state: &State) -> Result<()>;
    fn charge(&self, _steps: usize) -> Result<()> {
        Ok(())
    }
}

impl Program {
    /// All visible values and pending actions change at the same commit point.
    pub fn run(&self, entry: &str, host: &mut Host<Value>, state: &mut State) -> Result<()> {
        self.run_with_constant_reuse(entry, host, state, self.optimizations.folding)
    }
    /// Disable reuse to compare execution with all initializers evaluated
    /// from source. This option never changes module checking or admission.
    pub fn run_with_constant_reuse(
        &self,
        entry: &str,
        host: &mut Host<Value>,
        state: &mut State,
        reuse: bool,
    ) -> Result<()> {
        let module = self
            .modules
            .get(entry)
            .ok_or_else(|| format!("unknown module {entry}"))?;
        self.stats.set(ExecutionStats::default());
        let mut tx = host.begin();
        if self.optimizations.staging
            && let Bound::Finite(upper) = module.writes()
        {
            tx.reserve_writes(upper);
        }
        let mut frame = Frame::new(module, 0);
        frame.program = Some(self);
        frame.selecting = true;
        frame.optimized = !self.unoptimized;
        frame.tx = Some(&mut tx);
        for stmt in &module.globals {
            if reuse
                && let Form::Define {
                    name,
                    mutable: false,
                    ..
                } = &stmt.form
                && let Some(value) = module.constants.get(name)
            {
                self.record(|s| s.folded_initializers += 1);
                frame.line = stmt.line;
                frame
                    .bind(name, value.clone(), false, false)
                    .map_err(|error| error.to_string())?;
                frame.locals.bindings.get_mut(name).unwrap().constant = true;
                frame.locals.last = Some(value.clone());
                frame.locals.result_name = Some(name.clone());
            } else {
                frame
                    .statement(stmt, None)
                    .map_err(|e| format!("line {}: {e}", stmt.line))?;
            }
        }
        let mut next = frame.finish().map_err(|error| error.to_string())?;
        next.instance = Some(module.instance.clone());
        tx.commit(state, next)
    }
}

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
        if !module.has_handler(event) {
            return Err(format!("missing handler {event}"));
        }
        self.stats.set(ExecutionStats::default());
        let mut tx = host.begin();
        if self.optimizations.staging
            && let Some(Bound::Finite(upper)) = module.handler_writes(event)
        {
            tx.reserve_writes(upper);
        }
        let mut frame = Frame::new(module, 0);
        frame.program = Some(self);
        frame.selecting = true;
        frame.optimized = !self.unoptimized;
        frame.tx = Some(&mut tx);
        frame.environment = environment;
        frame.locals = state.snapshot(self);
        for handler in module
            .handlers
            .iter()
            .filter(|handler| handler.trigger.single() == Some(event))
        {
            frame
                .block(&handler.body, None)
                .map_err(|error| error.to_string())?;
            frame
                .locals
                .bindings
                .retain(|name, _| state.bindings.contains_key(name));
        }
        let mut next = frame.finish().map_err(|error| error.to_string())?;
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

/// Counts actual execution, never dry runs of the checker.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionStats {
    pub dispatched_kernels: usize,
    pub dispatched_lanes: usize,
    pub host_lanes: usize,
    pub folded_initializers: usize,
    /// Products that required no magnitude arithmetic.
    pub tagged_products: usize,
    /// Calls to Number::prepare_binary for backend operands.
    pub binary_plans: usize,
    /// Additional lanes reusing the first lane's primitive and conversions.
    pub hoisted_lanes: usize,
    /// Successful advance reservation, actual appends, and unplanned capacity
    /// increases during guarded comprehensions, including an aborted prefix.
    pub filter_reserved: usize,
    pub filter_emitted: usize,
    pub filter_growths: usize,
    /// Snapshot work for nonempty mutable numeric matrices at turn entry.
    /// Bytes are logical payload bytes, distinct from heap allocation sizes.
    pub history_copies: usize,
    pub history_shared: usize,
    pub history_bytes_copied: usize,
    pub history_bytes_shared: usize,
}

impl Program {
    pub fn set_backend(&mut self, backend: impl NumericBackend + 'static) {
        self.backend = Some(Box::new(backend));
    }
    pub fn set_optimized(&mut self, enabled: bool) {
        self.unoptimized = !enabled;
        self.optimizations = if enabled {
            Optimizations::ALL
        } else {
            Optimizations::NONE
        };
    }
    /// Change individual passes without changing backend kernel policy.
    pub fn set_optimizations(&mut self, options: Optimizations) {
        self.optimizations = options;
    }
    pub fn backend_name(&self) -> &'static str {
        self.backend.as_ref().map_or("interpreter", |b| b.name())
    }
    pub fn execution_stats(&self) -> ExecutionStats {
        self.stats.get()
    }
    pub(super) fn record(&self, update: impl FnOnce(&mut ExecutionStats)) {
        let mut stats = self.stats.get();
        update(&mut stats);
        self.stats.set(stats);
    }

    pub(super) fn dispatch(
        &self,
        op: &str,
        kind: &NumericKind,
        left: &[f64],
        right: &[f64],
        optimized: bool,
    ) -> super::Result<Option<Vec<Value>>> {
        let Some(backend) = self.backend.as_ref() else {
            return Ok(None);
        };
        let op = match op {
            "+" => FloatOp::Add,
            "-" => FloatOp::Sub,
            "*" => FloatOp::Mul,
            "/" => FloatOp::Div,
            _ => return Err("unsupported floating primitive".into()),
        };
        let n = left.len();
        let result = match kind.repr {
            Repr::F32 => {
                let narrow = |xs: &[f64]| xs.iter().map(|&x| x as f32).collect::<Vec<_>>();
                backend.execute(
                    op,
                    FloatSlice::F32(&narrow(left)),
                    FloatSlice::F32(&narrow(right)),
                    optimized,
                )?
            }
            Repr::F64 => {
                backend.execute(op, FloatSlice::F64(left), FloatSlice::F64(right), optimized)?
            }
            _ => return Err("expected floating operands".into()),
        };
        let Some(result) = result else {
            return Ok(None);
        };
        self.record(|s| {
            s.dispatched_kernels += 1;
            s.dispatched_lanes += n;
        });
        let lane = |x| Number::from_float_lane(kind.clone(), x).map(Value::numeric);
        match result {
            FloatOutput::F32(xs) if kind.repr == Repr::F32 && xs.len() == n => xs
                .into_iter()
                .map(f64::from)
                .map(lane)
                .collect::<super::Result<Vec<_>>>()
                .map(Some),
            FloatOutput::F64(xs) if kind.repr == Repr::F64 && xs.len() == n => xs
                .into_iter()
                .map(lane)
                .collect::<super::Result<Vec<_>>>()
                .map(Some),
            _ => Err(format!(
                "{} returned incompatible shape or representation",
                backend.name()
            )),
        }
    }

    pub(super) fn scalar(
        &self,
        op: &str,
        a: &Number,
        b: &Number,
        target: Option<&NumericKind>,
        optimized: bool,
    ) -> super::Result<Value> {
        self.record(|s| s.binary_plans += 1);
        let result = match a.prepare_binary(op, b, target)? {
            BinaryPlan::Evaluated(n) => n,
            BinaryPlan::Float { kind, left, right } => {
                if let Some(mut values) = self.dispatch(op, &kind, &[left], &[right], optimized)? {
                    return Ok(values.pop().expect("validated scalar output"));
                }
                a.binary(op, b, target)?
            }
        };
        self.record(|s| s.host_lanes += 1);
        Ok(Value::numeric(result))
    }
}

// Keep the host borrow inside the oracle. The semantic frame only needs
// one lifetime, even while testing nested callback invocations.
pub(super) trait Transaction {
    fn check(&mut self, id: &str, op: Operation, path: &str, tag: &str, grant: bool) -> Result<()>;
    fn write(&mut self, id: &str, path: &str, tag: &str, data: Value, assign: bool) -> Result<()>;
    fn sample(
        &mut self,
        id: &str,
        path: &str,
        tag: &str,
        env: Option<&dyn TurnEnvironment>,
    ) -> Result<Value>;
}

impl Transaction for Turn<'_, Value> {
    fn check(&mut self, id: &str, op: Operation, path: &str, tag: &str, grant: bool) -> Result<()> {
        if grant {
            self.require(id, op, path, tag)
        } else {
            self.check_view(id, op, path, tag)
        }
    }
    fn write(&mut self, id: &str, path: &str, tag: &str, data: Value, assign: bool) -> Result<()> {
        if assign {
            self.assign(id, path, tag, data)
        } else {
            self.send(id, path, tag, data)
        }
    }
    fn sample(
        &mut self,
        id: &str,
        path: &str,
        tag: &str,
        env: Option<&dyn TurnEnvironment>,
    ) -> Result<Value> {
        match env {
            Some(env) => self.read_with(id, path, tag, || env.read(id, path)),
            None => self.read(id, path, tag),
        }
    }
}

impl Frame<'_> {
    pub(super) fn snapshot_value(&self, mut v: Value, mutable: bool) -> Value {
        if mutable && self.program.is_some_and(|p| p.optimizations.history) {
            v.share_matrix();
        }
        v
    }
}

impl Value {
    /// Construct a typed one-row provider sample, including width zero.
    /// The caller supplies already represented numbers. This checks the
    /// schema without implicitly narrowing or rescaling a host value.
    pub fn numeric_row(kind: NumericKind, values: Vec<Number>) -> Result<Self> {
        kind.validate()?;
        if values
            .iter()
            .any(|x| !x.is_known() || x.kind() != Some(&kind))
        {
            return Err("invalid or mismatched numeric row element".into());
        }
        let width = u64::try_from(values.len()).map_err(|_| "row width overflow")?;
        Ok(Self {
            kind: Kind::Matrix(
                Box::new(Kind::Numeric(kind)),
                vec![Size::Fixed(1), Size::Fixed(width)],
            ),
            data: Data::Items(values.into_iter().map(Self::numeric).collect()),
        })
    }
}
