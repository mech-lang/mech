//! Value dependencies join the same specialization worklist as access effects.
//! Argument evaluation order and access obligations remain independent.
use super::*;
use mech_core::type_system::turn::temporal::{Contract, Event, Facts};
use std::sync::Arc;

/// Formal indices refer to the declaration, never to a labelled call's
/// evaluation order. Selectors influence changes but cannot supply data.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Signal {
    base: Facts,
    data: BTreeSet<usize>,
    control: BTreeSet<usize>,
    possible: BTreeSet<usize>,
    writers: BTreeSet<(Event, usize)>,
    // A choice and its joint alternative reference the same children.
    // Copy only the branch whose evidence a join or selector changes.
    parts: Arc<[(String, Signal)]>,
}

impl Signal {
    pub fn stability(&self) -> Contract {
        self.base.stability()
    }
    pub fn contract(contract: &Contract) -> Self {
        Self {
            base: Facts::from_contract(contract),
            ..Self::default()
        }
    }

    pub(super) fn sample(event: Event) -> Self {
        Self {
            base: Facts::sample(event),
            ..Self::default()
        }
    }

    pub(super) fn constant() -> Self {
        Self::contract(&Contract::Constant)
    }

    pub fn formal(i: usize) -> Self {
        let mut result = Self::constant();
        result.data.insert(i);
        result
    }

    fn dependencies(&self) -> impl Iterator<Item = usize> + '_ {
        self.data
            .iter()
            .chain(&self.possible)
            .chain(&self.control)
            .copied()
    }

    fn combine(&mut self, other: &Self) {
        self.base.combine(&other.base);
        self.writers.extend(other.writers.iter().cloned());
        self.data.extend(&other.data);
        self.possible.extend(&other.possible);
        self.control.extend(&other.control);
    }

    pub(super) fn select(&mut self, other: &Self) {
        self.base.select(&other.base);
        self.control.extend(other.dependencies());
        self.writers.extend(other.writers.iter().cloned());
        for (_, part) in Arc::make_mut(&mut self.parts) {
            part.select(other);
        }
    }

    pub fn join(&mut self, other: &Self) {
        self.base.join(&other.base);
        self.writers.extend(other.writers.iter().cloned());
        self.control.extend(&other.control);
        self.possible.extend(&other.possible);
        self.possible
            .extend(self.data.symmetric_difference(&other.data).copied());
        self.data.retain(|i| other.data.contains(i));
        if self
            .parts
            .iter()
            .map(|p| &p.0)
            .eq(other.parts.iter().map(|p| &p.0))
        {
            for ((_, a), (_, b)) in Arc::make_mut(&mut self.parts)
                .iter_mut()
                .zip(other.parts.iter())
            {
                a.join(b);
            }
        } else {
            self.parts = Arc::default();
        }
    }

    pub(super) fn aggregate(parts: impl IntoIterator<Item = (String, Self)>) -> Self {
        let mut out = Self::constant();
        let parts: Arc<[_]> = parts.into_iter().collect();
        for (_, part) in parts.iter() {
            out.combine(part);
        }
        out.parts = parts;
        out
    }

    /// A yield contributes data only when at least one iteration must
    /// succeed. The resulting collection has its own component layout.
    pub(super) fn collected(mut self, nonempty: bool) -> Self {
        self.parts = Arc::default();
        if nonempty {
            self
        } else {
            self.project_unknown()
        }
    }

    pub(super) fn with_parts(mut self, parts: Vec<(String, Self)>) -> Self {
        self.parts = parts.into();
        self
    }

    pub fn part(&self, i: usize) -> Self {
        self.parts
            .get(i)
            .map(|p| p.1.clone())
            .unwrap_or_else(|| self.project_unknown())
    }

    pub(super) fn project_unknown(&self) -> Self {
        let mut result = self.clone();
        result.parts = Arc::default();
        result.base.clear_current();
        result.possible.append(&mut result.data);
        result
    }

    fn forwarded_input(&self) -> Option<usize> {
        if self.data.len() == 1
            && self.control.is_empty()
            && self.possible.is_empty()
            && self.parts.is_empty()
            && self.base.satisfies(&Contract::Constant)
        {
            self.data.first().copied()
        } else {
            None
        }
    }

    pub(super) fn substitute(&self, args: &[Self]) -> Self {
        if self.dependencies().any(|i| i >= args.len()) {
            return Self::default();
        }
        if let Some(input) = self.forwarded_input() {
            return args[input].clone();
        }
        let mut out = Self {
            base: self.base.clone(),
            writers: self.writers.clone(),
            ..Self::default()
        };
        for &i in &self.data {
            out.combine(&args[i]);
        }
        for &i in &self.possible {
            out.combine(&args[i].project_unknown());
        }
        for &i in &self.control {
            out.select(&args[i]);
        }
        out.parts = self
            .parts
            .iter()
            .map(|(name, part)| (name.clone(), part.substitute(args)))
            .collect();
        out
    }

    pub fn check(&self, requirement: &Contract, subject: &str) -> CheckResult<()> {
        if requirement.unrestricted() || self.base.satisfies(requirement) {
            return Ok(());
        }
        let actual = match requirement {
            Contract::Fresh(_) => self
                .base
                .current_origins()
                .next()
                .map(|event| Contract::Fresh(event.clone()))
                .unwrap_or_else(|| self.base.stability()),
            _ => self.base.stability(),
        };
        let reason = self
            .writers
            .iter()
            .find(|(event, _)| {
                !requirement
                    .change_bound()
                    .is_some_and(|events| events.contains(event))
            })
            .map(|(event, line)| format!(", {} writer at line {line}", event.name()))
            .unwrap_or_default();
        Err(CheckError::new(
            "source-semantics/temporal-contract",
            format!("{subject} requires {requirement}, inferred {actual}{reason}"),
        ))
    }

    pub fn verify_output(&self, sig: &Signature) -> Result<()> {
        if !self.valid_for(sig.inputs.len()) {
            return Err("invalid temporal result input".into());
        }
        if sig.guarantees.is_empty() {
            return Ok(());
        }
        let inputs: Vec<_> = sig
            .inputs
            .iter()
            .map(|p| Self::contract(&p.temporal))
            .collect();
        let result = self.substitute(&inputs);
        if sig.guarantees.len() > 1 && result.parts.len() != sig.guarantees.len() {
            return Err("temporal result component count mismatch".into());
        }
        for (i, requirement) in sig.guarantees.iter().enumerate() {
            let component = if sig.guarantees.len() == 1 {
                &result
            } else {
                &result
                    .parts
                    .get(i)
                    .ok_or("missing temporal result component")?
                    .1
            };
            if !component.base.satisfies(requirement) {
                return Err("unproved temporal result".into());
            }
        }
        Ok(())
    }

    pub fn valid_for(&self, arity: usize) -> bool {
        self.dependencies().all(|i| i < arity)
            && self.parts.iter().all(|(_, part)| part.valid_for(arity))
    }

    pub fn open(sig: &Signature) -> Self {
        match sig.guarantees.as_slice() {
            [] => Self::default(),
            [one] => Self::contract(one),
            many => Self::aggregate(many.iter().map(|g| (String::new(), Self::contract(g)))),
        }
    }
}

impl Module {
    pub(super) fn collect_writers(&mut self) {
        let mut writers = BTreeMap::<String, BTreeSet<(Event, usize)>>::new();
        let mut scan = |statements: &[Statement], event: Event| {
            for stmt in statements.iter().flat_map(|s| {
                std::iter::once(s).chain(
                    s.activation_arms()
                        .into_iter()
                        .flatten()
                        .flat_map(|a| &a.block),
                )
            }) {
                if let Form::Update { target, .. } = &stmt.form
                    && let Some(name) = target.place_root()
                {
                    writers
                        .entry(name.into())
                        .or_default()
                        .insert((event.clone(), stmt.line));
                }
            }
        };
        scan(&self.globals, Event::Tick);
        for handler in &self.handlers {
            for producer in handler.producers.values() {
                scan(&handler.body, producer.clone());
            }
        }
        self.writers = writers;
    }
}

impl Frame<'_> {
    /// A single expression can already forward a formal before a generic
    /// body has concrete kinds. Use the same dependency rule as substitution.
    /// Unchecked calls and unresolved projections cannot establish forwarding.
    pub(super) fn forwarded_result(&self, function: &Function) -> Option<Box<Signal>> {
        let Body::Block(block) = &function.body else {
            return None;
        };
        let [statement] = block.as_slice() else {
            return None;
        };
        let Form::Evaluate(result) = &statement.form else {
            return None;
        };
        let signal = self.signal(result);
        signal.forwarded_input()?;
        Some(Box::new(signal))
    }

    pub(super) fn actual_signal(&self, value: &Signal) -> Signal {
        if self.formals.is_empty() {
            value.clone()
        } else {
            value.substitute(&self.formals)
        }
    }

    pub(super) fn definition_signal(
        &self,
        name: &str,
        value: &Expr,
        mutable: bool,
        host_controlled: bool,
    ) -> Signal {
        if host_controlled {
            return Signal::default();
        }
        let mut signal = self.signal(value);
        if mutable {
            if self.depth != 0 {
                return Signal::default();
            }
            let writers = self.module.writers.get(name).cloned().unwrap_or_default();
            let changes = writers.iter().map(|p| p.0.clone()).collect();
            signal.base.retain(Some(changes));
            if !writers.is_empty() {
                // A later version can contain a held sample of any origin.
                signal.base = Facts::from_contract(&signal.base.stability());
                signal.parts = Arc::default();
            }
            signal.writers = writers;
        }
        signal
    }

    /// The initial call checks the seed. For later calls join the possible
    /// incoming versions using the already selected step, without evaluating
    /// any arguments or repeating effects. Each join can only widen changes,
    /// remove guaranteed origins or discard component information.
    pub(super) fn repeat_signal(
        &mut self,
        seed: Signal,
        count: &ApplicationCount<Box<Expr>>,
        step: &Expr,
    ) -> CheckResult<(Signal, Option<Box<Decision>>)> {
        let trips = match count {
            ApplicationCount::Literal(0) => return Ok((seed, None)),
            ApplicationCount::Literal(n) => *n,
            ApplicationCount::Elements(_) => u64::MAX,
        };
        let key = CheckedRepeat::CARRIER;
        let mut result = self.signal(step);
        for _ in 1..trips {
            let carrier = &mut self.locals.bindings.get_mut(key).unwrap().signal;
            let before = carrier.clone();
            carrier.join(&result);
            if *carrier == before {
                break;
            }
            result = self.signal(step);
        }
        let mut back_edge = None;
        if trips > 1
            && !self.module.solving
            && let Expr::Call(name, args, _, site) = step
            && let Some(call) = site.get()
            && let Some(i) = args
                .iter()
                .position(|arg| matches!(arg, Expr::Name(k) if k == key))
        {
            let param = &call.signature.inputs[call.order.parameter(i)];
            if !param.temporal.unrestricted() {
                let actual = self.actual_signal(&self.locals.bindings[key].signal);
                actual
                    .check(&param.temporal, param.name.as_deref().unwrap_or(name))
                    .map_err(|error| site.argument_error(i, error))?;
                back_edge = Some(Box::new(Decision::new(
                    site.source.as_ref(),
                    Some(i),
                    actual,
                )));
            }
        }
        if let ApplicationCount::Elements(counts) = count {
            // A lane may take zero steps. A count controls which value wins
            // and does not contribute current data to that value.
            result.join(&seed);
            result.select(&self.signal(counts));
            result = result.project_unknown();
        }
        Ok((result, back_edge))
    }

    pub(super) fn lexical_callback(
        &self,
        expr: &Expr,
        value: &Value,
    ) -> Option<Arc<instruction::CheckedChoice>> {
        if !matches!(value.kind, Kind::Function(_)) {
            return None;
        }
        match expr {
            Expr::Match(_, _, site) => site.get()?.callback.clone(),
            Expr::Name(name) => {
                if let Some(binding) = self.locals.bindings.get(name) {
                    return binding.callback.clone();
                }
                let Data::Function(target) = &value.data else {
                    return None;
                };
                let function = self
                    .module
                    .linked_callables()
                    .find(|f| f.origin == target.origin)?;
                Some(Arc::new(instruction::CheckedChoice {
                    targets: vec![target.clone()],
                    output: function.summary.output.clone(),
                }))
            }
            _ => None,
        }
    }

    pub(super) fn signal(&self, value: &Expr) -> Signal {
        let many = |expressions: &[Expr]| {
            let mut result = Signal::constant();
            for item in expressions {
                result.combine(&self.signal(item));
            }
            result
        };
        let read = |name: &str| {
            if let Some(binding) = self.locals.bindings.get(name) {
                return (*binding.signal).clone();
            }
            if self.module.constants.contains_key(name) || self.module.callable(name).is_some() {
                Signal::constant()
            } else {
                Signal::default()
            }
        };
        match value {
            Expr::Name(name) | Expr::Cast(name, ..) => read(name),
            Expr::Empty(..)
            | Expr::Literal(..)
            | Expr::Key(_)
            | Expr::IndexLiteral(_)
            | Expr::Number(..)
            | Expr::Kind(..) => Signal::constant(),
            Expr::Tag { value, .. } => value
                .as_deref()
                .map_or_else(Signal::constant, |e| self.signal(e)),
            Expr::Negate(e, _) => self.signal(e),
            Expr::Binary(..) => {
                let mut result = Signal::constant();
                let mut left = value;
                while let Expr::Binary(a, _, b, _) = left {
                    result.combine(&self.signal(b));
                    left = a;
                }
                result.combine(&self.signal(left));
                result
            }
            Expr::Call(name, args, _, site) => {
                let Some(call) = site.get() else {
                    return Signal::default();
                };
                // Use the operation selected by the checker. A shadowing
                // function called length still uses its own summary.
                if matches!(&call.target, Dispatch::Length)
                    || matches!(&call.target, Dispatch::Catalog(op) if op.binding.name() == "sequence/length")
                {
                    return match call.signature.inputs.first().map(|p| &p.kind) {
                        Some(Kind::Matrix(_, axes))
                            if !axes.is_empty()
                                && axes.iter().all(|axis| matches!(axis, Size::Fixed(_))) =>
                        {
                            Signal::constant()
                        }
                        Some(Kind::ExactSet(..)) => Signal::constant(),
                        _ => many(args).project_unknown(),
                    };
                }
                match &call.target {
                    Dispatch::Linked(_) => {
                        let inputs = call
                            .order
                            .bind(args.iter().map(|arg| self.signal(arg)).collect());
                        call.summary.output.as_deref().map_or_else(
                            // An incomplete recursive edge has no proof. Only an
                            // independently admitted slot supplies a public guarantee.
                            Signal::default,
                            |output| output.substitute(&inputs),
                        )
                    }
                    Dispatch::Slot(_) => {
                        let known = self
                            .locals
                            .bindings
                            .get(name)
                            .and_then(|binding| binding.callback.as_deref())
                            .and_then(|choice| choice.output.as_deref());
                        let mut output = known.map_or_else(
                            || Signal::open(&call.signature),
                            |result| {
                                let inputs = call
                                    .order
                                    .bind(args.iter().map(|arg| self.signal(arg)).collect());
                                result.substitute(&inputs)
                            },
                        );
                        output.select(&read(name));
                        output
                    }
                    Dispatch::Machine | Dispatch::Fold(_) => Signal::default(),
                    _ => many(args),
                }
            }
            Expr::Match(_, _, site) => site
                .get()
                .map(|plan| (*plan.signal).clone())
                .unwrap_or_default(),
            Expr::Comprehension { checked, .. } => checked
                .get()
                .map(|plan| (*plan.signal).clone())
                .unwrap_or_default(),
            Expr::Tuple(values) => {
                Signal::aggregate(values.iter().map(|v| (String::new(), self.signal(v))))
            }
            Expr::Record(values) => Signal::aggregate(
                values
                    .iter()
                    .map(|(key, _, v)| (key.clone(), self.signal(v))),
            ),
            Expr::Field(base, keys, _) => {
                let mut result = self.signal(base);
                for key in keys {
                    result = result
                        .parts
                        .iter()
                        .find(|(name, _)| name == key)
                        .map(|p| p.1.clone())
                        .unwrap_or_else(|| result.project_unknown());
                }
                result
            }
            Expr::Index(base, index, site) => {
                let subject = self.signal(base);
                let mut result = site
                    .get()
                    .and_then(|selection| selection.tuple_ordinal)
                    .and_then(|n| n.checked_sub(1))
                    .and_then(|i| usize::try_from(i).ok())
                    .map_or_else(|| subject.project_unknown(), |i| subject.part(i));
                result.select(&self.signal(index));
                result
            }
            Expr::Axis(base, indices, _) => {
                let mut result = self.signal(base).project_unknown();
                for index in indices.iter().flatten() {
                    result.select(&self.signal(index));
                }
                result
            }
            Expr::Matrix(rows, _) | Expr::Table { rows, .. } => {
                let mut result = Signal::constant();
                for row in rows {
                    result.combine(&many(row));
                }
                result
            }
            Expr::Set(values, _) | Expr::Range(values, ..) => many(values),
            Expr::Map { entries, .. } => {
                let mut result = Signal::constant();
                for (key, v) in entries {
                    result.combine(&self.signal(key));
                    result.combine(&self.signal(v));
                }
                result
            }
            Expr::Port(path, site) => self
                .activation
                .as_ref()
                .filter(|_| {
                    site.get()
                        .is_some_and(|read| read.action == ProviderAction::Sample)
                })
                .and_then(|event| self.module.supplied_observation(event, path))
                .map(Signal::sample)
                .unwrap_or_default(),
            Expr::Pipe { checked, .. } => checked
                .get()
                .map(|repeat| (*repeat.signal).clone())
                .unwrap_or_default(),
            Expr::Fsm(..) | Expr::Lambda(..) => Signal::default(),
        }
    }
}

/// A static decision is tied to the source revision and argument before
/// reordering. It cannot be transplanted to another call or destination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Decision {
    pub source: Option<crate::SourceSemanticAnchor>,
    pub argument: Option<usize>,
    pub actual: Signal,
}
impl Decision {
    pub fn new(
        source: Option<&mech_syntax::document::SyntaxNode>,
        argument: Option<usize>,
        actual: Signal,
    ) -> Self {
        Self {
            source: source.map(crate::SourceSemanticAnchor::for_node),
            argument,
            actual,
        }
    }
    pub fn matches(
        &self,
        source: Option<&mech_syntax::document::SyntaxNode>,
        argument: Option<usize>,
        required: &Contract,
    ) -> bool {
        self.source == source.map(crate::SourceSemanticAnchor::for_node)
            && self.argument == argument
            && self.actual.valid_for(0)
            && self.actual.base.satisfies(required)
    }
}
