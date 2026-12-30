//! Simultaneous, role-aware substitution for declarations and calls.

use super::{Access, Kind, Param, Signature, Size, size};
use crate::type_system::quantity::{Bounds, NumericKind, Repr, Unit};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default)]
pub(super) struct Substitution {
    pub kinds: BTreeMap<String, Kind>,
    pub sizes: BTreeMap<String, Size>,
    units: BTreeMap<String, Unit>,
}

impl Substitution {
    pub fn apply(&self, kind: &Kind) -> Result<Kind, String> {
        let boxed = |k: &Kind| self.apply(k).map(Box::new);
        let many = |ks: &[Kind]| {
            ks.iter()
                .map(|k| self.apply(k))
                .collect::<Result<Vec<_>, String>>()
        };
        let axes = |shape: &[Size]| {
            shape
                .iter()
                .map(|s| s.substitute(&self.sizes, false))
                .collect::<Result<Vec<_>, String>>()
        };
        let fields = |ks: &[(String, Kind)]| {
            ks.iter()
                .map(|(name, k)| Ok((name.clone(), self.apply(k)?)))
                .collect::<Result<_, String>>()
        };
        Ok(match kind {
            Kind::Parameter(name) => self.kinds.get(name).unwrap_or(kind).clone(),
            Kind::QuantityParameter {
                unit,
                repr,
                parameters,
            } => {
                let mut expression = unit.clone();
                let mut unbound = vec![];
                for (name, dim) in parameters {
                    if let Some(actual) = self.units.get(name) {
                        expression = expression.substitute(&format!("*{name}"), actual)?;
                    } else {
                        unbound.push((name.clone(), dim.clone()));
                    }
                }
                if unbound.is_empty() {
                    Kind::Numeric(NumericKind::new(*repr, expression)?)
                } else {
                    Kind::QuantityParameter {
                        unit: expression,
                        repr: *repr,
                        parameters: unbound,
                    }
                }
            }
            Kind::Refinement(base, lo, hi, closed) => self.apply(base)?.interval(
                lo.substitute(&self.sizes, true)?,
                hi.substitute(&self.sizes, true)?,
                *closed,
            )?,
            Kind::Matrix(k, shape) => Kind::Matrix(boxed(k)?, axes(shape)?),
            Kind::Map(k, v) => Kind::Map(boxed(k)?, boxed(v)?),
            Kind::Set(k) => Kind::Set(boxed(k)?),
            Kind::ExactSet(k, n) => Kind::ExactSet(boxed(k)?, *n),
            Kind::Option(k) => Kind::Option(boxed(k)?),
            Kind::Meta(k) => Kind::Meta(boxed(k)?),
            Kind::Tuple(fields) => Kind::Tuple(many(fields)?),
            Kind::Record(columns) => Kind::Record(fields(columns)?),
            Kind::Table(columns, rows) => {
                Kind::Table(fields(columns)?, rows.substitute(&self.sizes, false)?)
            }
            Kind::Nominal {
                origin,
                args,
                sizes,
                repr,
                affine,
            } => Kind::Nominal {
                origin: origin.clone(),
                args: many(args)?,
                sizes: axes(sizes)?,
                repr: boxed(repr)?,
                affine: *affine,
            },
            Kind::Function(sig) => Kind::Function(self.nested_signature(sig)?),
            Kind::Context(accesses) => Kind::Context(
                accesses
                    .iter()
                    .map(|access| {
                        Ok(Access {
                            operation: access.operation.clone(),
                            path: access.path.clone(),
                            payload: access.payload.as_ref().map(|k| self.apply(k)).transpose()?,
                        })
                    })
                    .collect::<Result<_, String>>()?,
            ),
            _ => kind.clone(),
        })
    }

    /// Entering a callback is different from specializing that callback
    /// itself. Retain bindings supplied by the enclosing declaration only
    /// for names that the inner signature does not bind.
    fn nested_signature(&self, sig: &Signature) -> Result<Signature, String> {
        if self.sizes.is_empty() {
            return self.signature(sig);
        }
        let mut inner = std::borrow::Cow::Borrowed(self);
        let mut shadow = |name: &str| {
            if inner.sizes.contains_key(name) {
                inner.to_mut().sizes.remove(name);
            }
        };
        for input in &sig.inputs {
            if let Some(name) = &input.name {
                shadow(name);
            }
        }
        for kind in sig
            .inputs
            .iter()
            .map(|p| &p.kind)
            .chain([sig.result.as_ref()])
        {
            kind.visit_sizes(&mut |name, binder| {
                if binder {
                    shadow(name);
                }
            });
        }
        inner.signature(sig)
    }

    fn signature(&self, sig: &Signature) -> Result<Signature, String> {
        Ok(Signature {
            guarantees: sig.guarantees.clone(),
            inputs: sig
                .inputs
                .iter()
                .map(|p| {
                    Ok(Param {
                        kind: self.apply(&p.kind)?,
                        name: p.name.clone(),
                        consume: p.consume,
                        temporal: p.temporal.clone(),
                    })
                })
                .collect::<Result<_, String>>()?,
            result: Box::new(self.apply(&sig.result)?),
            writes: sig.writes,
        })
    }

    /// Only observable axes are witnesses. Keep each open dimension live
    /// for the call's equality checks. Never infer one from a missing payload.
    fn observe_axes(&mut self, declared: &Kind, actual: &Kind) {
        declared.visit_extent_pairs(actual, |_, _, axis, extent| {
            if let (Size::Bind(name) | Size::Name(name), Size::Any) = (axis, extent) {
                self.sizes.entry(name.clone()).or_insert(Size::Any);
            }
        });
    }

    /// Collect kind and size evidence. Conversion admissibility is checked by
    /// the caller after all signature variables have been specialized.
    fn collect(
        &mut self,
        pattern: &Kind,
        actual: &Kind,
        equations: &mut Vec<(Size, Size)>,
    ) -> Result<(), String> {
        match (pattern, actual) {
            (Kind::Parameter(name), _)
                if !matches!(actual, Kind::Any) && !actual.has_parameters() =>
            {
                if let Some(preceding) = self.kinds.insert(name.clone(), actual.clone())
                    && preceding != *actual
                {
                    return Err(format!("conflicting kind arguments for '{name}'"));
                }
            }
            (
                Kind::QuantityParameter {
                    unit, parameters, ..
                },
                Kind::Numeric(n),
            ) => {
                for (name, dimension) in parameters {
                    if unit == &Unit::base(&format!("*{name}")) {
                        if !n.unit.same_dimension(dimension) {
                            return Err(format!("wrong dimension for unit parameter '{name}'"));
                        }
                        self.units
                            .entry(name.clone())
                            .or_insert_with(|| n.unit.clone());
                    }
                }
            }
            (Kind::Matrix(p, axes), Kind::Matrix(a, witnesses)) => {
                collect_axes(axes, witnesses, equations)?;
                self.collect(p, a, equations)?;
            }
            (
                Kind::Nominal {
                    origin: p,
                    args: ps,
                    sizes: axes,
                    ..
                },
                Kind::Nominal {
                    origin: a,
                    args: args_a,
                    sizes: witnesses,
                    ..
                },
            ) => {
                if p != a {
                    return Err(format!("expected {p}, found {a}"));
                }
                collect_axes(axes, witnesses, equations)?;
                for (p, a) in ps.iter().zip(args_a) {
                    self.collect(p, a, equations)?;
                }
            }
            (Kind::Option(p), Kind::Option(a))
            | (Kind::Meta(p), Kind::Meta(a))
            | (Kind::Set(p), Kind::Set(a) | Kind::ExactSet(a, _))
            | (Kind::ExactSet(p, _), Kind::ExactSet(a, _)) => self.collect(p, a, equations)?,
            (Kind::Map(k, v), Kind::Map(a, b)) => {
                self.collect(k, a, equations)?;
                self.collect(v, b, equations)?;
            }
            (Kind::Tuple(ps), Kind::Tuple(args)) => {
                for (p, a) in ps.iter().zip(args) {
                    self.collect(p, a, equations)?;
                }
            }
            (Kind::Table(ps, n), Kind::Table(args, m)) => {
                equations.push((n.clone(), m.clone()));
                for ((_, p), (_, a)) in ps.iter().zip(args) {
                    self.collect(p, a, equations)?;
                }
            }
            (Kind::Record(ps), Kind::Record(args)) => {
                for ((_, p), (_, a)) in ps.iter().zip(args) {
                    self.collect(p, a, equations)?;
                }
            }
            (Kind::Function(p), Kind::Function(a)) => {
                let concrete;
                let candidate = if actual.has_parameters() {
                    let inputs = p
                        .inputs
                        .iter()
                        .map(|arg| self.apply(&arg.kind))
                        .collect::<Result<Vec<_>, _>>()?;
                    concrete = a.specialize(&inputs, &BTreeMap::new())?;
                    &concrete
                } else {
                    a
                };
                for (p, a) in p.inputs.iter().zip(&candidate.inputs) {
                    self.collect(&p.kind, &a.kind, equations)?;
                }
                self.collect(&p.result, &candidate.result, equations)?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn collect_axes(
    axes: &[Size],
    witnesses: &[Size],
    out: &mut Vec<(Size, Size)>,
) -> Result<(), String> {
    if axes.is_empty() {
        return Ok(());
    }
    if witnesses.len() != axes.len() {
        return Err("matrix or nominal size arity mismatch".into());
    }
    out.extend(axes.iter().cloned().zip(witnesses.iter().cloned()));
    Ok(())
}

impl Kind {
    /// Resolve a declared interval in a lexical environment. Keep static
    /// endpoints on the storage kind. A live endpoint is additionally
    /// required at this receiver, even for an otherwise constant operand.
    pub fn interval_receiver(
        &self,
        known: impl Fn(&str) -> Option<u64>,
        mut require: impl FnMut(&Size, &'static str) -> Result<(), String>,
    ) -> Result<Self, String> {
        let Self::Refinement(base, lower, upper, closed) = self else {
            return Ok(self.clone());
        };
        let Self::Numeric(kind) = base.as_ref() else {
            return Err("unspecialized interval representation".into());
        };
        let lower = lower.fold_known(&known)?;
        let upper = upper.fold_known(&known)?;
        let domain = kind.bounds().ok_or("an interval needs an integer domain")?;
        // Intersect known limits via the ordinary interval constructor. An
        // absent bound here means that the runtime comparison supplies it.
        let lo = if lower.value().is_some() {
            lower
        } else {
            require(&lower, ">=")?;
            Size::Integer(domain.lo)
        };
        let (hi, closed) = if upper.value().is_some() {
            (upper, *closed)
        } else {
            require(&upper, if *closed { "<=" } else { "<" })?;
            (Size::Integer(domain.hi), true)
        };
        (**base).clone().interval(lo, hi, closed)
    }

    pub(super) fn interval(self, lo: Size, hi: Size, closed: bool) -> Result<Self, String> {
        match self {
            Self::Numeric(mut n) if n.repr.is_integer() => {
                if let (Some(a), Some(b)) = (lo.value(), hi.value()) {
                    let bounds = Bounds::new(a, if closed { b } else { b - 1 });
                    n.interval = Some(n.bounds().unwrap().intersect(&bounds));
                    Ok(Kind::Numeric(n))
                } else {
                    Ok(Self::Refinement(Box::new(Self::Numeric(n)), lo, hi, closed))
                }
            }
            Self::Parameter(_) | Self::QuantityParameter { .. } => {
                Ok(Self::Refinement(Box::new(self), lo, hi, closed))
            }
            _ => Err("an interval requires an integer representation".into()),
        }
    }

    /// Visit the axes that can witness sizes for a call. A tuple member
    /// has a projection path. A nominal wrapper has no extra physical slot,
    /// but exposes only its own size arguments. A missing optional payload
    /// cannot witness a size.
    pub fn visit_extent_pairs<'a>(
        &'a self,
        other: &Self,
        mut visit: impl FnMut(&[usize], usize, &'a Size, &Size),
    ) {
        fn walk<'a>(
            formal: &'a Kind,
            concrete: &Kind,
            path: &mut Vec<usize>,
            public: Option<(&[Size], &[Size])>,
            visit: &mut impl FnMut(&[usize], usize, &'a Size, &Size),
        ) {
            match (formal, concrete) {
                (Kind::Matrix(_, axes), Kind::Matrix(_, observed)) => {
                    for (axis, (a, b)) in axes.iter().zip(observed).enumerate() {
                        if public
                            .is_none_or(|(xs, ys)| xs.iter().zip(ys).any(|pair| pair == (a, b)))
                        {
                            visit(path, axis, a, b);
                        }
                    }
                }
                (Kind::Tuple(fields), Kind::Tuple(values)) => {
                    for (i, (field, value)) in fields.iter().zip(values).enumerate() {
                        path.push(i);
                        walk(field, value, path, public, visit);
                        path.pop();
                    }
                }
                (
                    Kind::Nominal {
                        origin: a,
                        sizes: xs,
                        repr: x,
                        ..
                    },
                    Kind::Nominal {
                        origin: b,
                        sizes: ys,
                        repr: y,
                        ..
                    },
                ) if a == b && !xs.is_empty() && public.is_none() => {
                    walk(x, y, path, Some((xs, ys)), visit);
                }
                _ => {}
            }
        }
        walk(self, other, &mut Vec::new(), None, &mut visit);
    }

    /// A checked size equality may relate two instances of one nominal
    /// family. It never changes the family's type arguments or grants an
    /// inspection right. Every differing parameter must have physical
    /// evidence. A phantom parameter cannot be checked by measuring storage.
    pub fn can_check_nominal_sizes(&self, other: &Self) -> bool {
        let (
            Self::Nominal {
                origin: a,
                args: x,
                sizes: xs,
                affine: p,
                ..
            },
            Self::Nominal {
                origin: b,
                args: y,
                sizes: ys,
                affine: q,
                ..
            },
        ) = (self, other)
        else {
            return false;
        };
        if xs == ys || a != b || x != y || p != q || xs.len() != ys.len() {
            return false;
        }
        for (expected, actual) in xs.iter().zip(ys) {
            if expected == actual {
                continue;
            }
            if matches!((expected, actual), (Size::Fixed(_), Size::Fixed(_))) {
                return false;
            }
            let mut observable = false;
            self.visit_extent_pairs(other, |_, _, left, right| {
                observable |= (left, right) == (expected, actual);
            });
            if !observable {
                return false;
            }
        }
        true
    }

    /// Report the witnesses that a lexical annotation needs before it
    /// can be considered a closed initializer.
    pub fn visit_sizes(&self, visit: &mut impl FnMut(&str, bool)) {
        self.visit(false, &mut |k| {
            match k {
                Kind::Table(_, rows) => rows.visit(visit),
                Kind::Matrix(_, axes) => {
                    for s in axes {
                        s.visit(visit);
                    }
                }
                Kind::Refinement(_, lo, hi, _) => {
                    lo.visit(visit);
                    hi.visit(visit);
                }
                Kind::Nominal { sizes, .. } => {
                    for s in sizes {
                        s.visit(visit);
                    }
                }
                _ => {}
            }
            false
        });
    }

    /// Check a destination after its enclosing result has supplied the
    /// dimensions. Only direct size substitutions can change. This check
    /// supplies no evidence to the caller and permits no conversions.
    pub fn matches_size_specialization(&self, resolved: &Kind) -> bool {
        if self == resolved {
            return true;
        }
        let mut axes = Vec::new();
        if Substitution::default()
            .collect(self, resolved, &mut axes)
            .is_err()
        {
            return false;
        }
        let mut sizes = Substitution::default();
        for (axis, extent) in axes {
            if let Size::Bind(name) | Size::Name(name) = axis {
                sizes.sizes.insert(name, extent);
            }
        }
        sizes.apply(self).is_ok_and(|kind| kind == *resolved)
    }

    /// Structural substitution only; numeric representation changes and
    /// scale conversions are checked separately at their receiving boundary.
    pub fn accepts(&self, actual: &Kind) -> bool {
        match (self, actual) {
            (Self::Any, _) => true,
            (Self::Numeric(target), Self::Numeric(value)) => {
                target.unit == value.unit
                    && target.repr == value.repr
                    && match (target.bounds(), value.bounds()) {
                        (Some(a), Some(b)) => b.is_subset_of(&a),
                        (None, None) => true,
                        _ => false,
                    }
            }
            (Self::Numeric(_), Self::Refinement(base, ..)) => self.accepts(base),
            (Self::Matrix(target, axes), Self::Matrix(source, actual)) => {
                target.accepts(source)
                    && (axes.is_empty()
                        || axes.len() == actual.len()
                            && axes
                                .iter()
                                .zip(actual)
                                .all(|(x, y)| matches!(x, Size::Any) || x == y))
            }
            (Self::Option(a), Self::Option(b))
            | (Self::Set(a), Self::Set(b) | Self::ExactSet(b, _)) => a.accepts(b),
            (Self::ExactSet(a, n), Self::ExactSet(b, m)) => n == m && a.accepts(b),
            (Self::Map(k, v), Self::Map(a, b)) => k.accepts(a) && v.accepts(b),
            (Self::Tuple(a), Self::Tuple(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.accepts(y))
            }
            (Self::Table(_, n), Self::Table(_, m)) if !matches!(n, Size::Any) && n != m => false,
            (Self::Table(a, _), Self::Table(b, _)) | (Self::Record(a), Self::Record(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b)
                        .all(|((k, x), (l, y))| k == l && x.accepts(y))
            }
            (Self::Context(expected), Self::Context(supplied)) => expected
                .iter()
                .all(|access| supplied.iter().any(|a| a.covers(access))),
            (Self::Function(target), Self::Function(candidate)) => target.accepts(candidate),
            _ => self == actual,
        }
    }
}

/// A signature owns its labels and binders. Only free size references can
/// refer to the enclosing declaration. In particular a callback's fresh
/// output cannot witness a sibling parameter's width.
impl Kind {
    pub(super) fn validate_callbacks(&self, visible: &BTreeSet<String>) -> Result<(), String> {
        let mut result = Ok(());
        self.visit(false, &mut |kind| {
            if let Self::Function(sig) = kind {
                result = sig.validate_in(visible);
            }
            result.is_err()
        });
        result
    }

    /// Collect all witnesses at a single boundary before checking references.
    /// No lookup falls back to a caller's environment after serialization.
    pub(super) fn validate_sizes(
        positions: &[&Kind],
        names: &BTreeSet<String>,
        bound: &mut BTreeSet<String>,
        enclosing: &BTreeSet<String>,
    ) -> Result<(), String> {
        let mut refs = BTreeSet::new();
        let mut duplicate = None;
        for kind in positions {
            kind.visit_sizes(&mut |n, binder| {
                if binder && (names.contains(n) || !bound.insert(n.to_owned())) {
                    duplicate = Some(n.to_owned());
                }
                refs.insert(n.to_owned());
            });
        }
        if let Some(name) = duplicate {
            return Err(format!("duplicate size binder '{name}'"));
        }
        let mut inherited;
        let visible = if enclosing.is_empty() {
            &*bound
        } else {
            inherited = bound.clone();
            inherited.extend(enclosing.difference(names).cloned());
            &inherited
        };
        if let Some(name) = refs.difference(visible).next() {
            return Err(format!("missing or wrong-role size '{name}'"));
        }
        for kind in positions {
            kind.validate_callbacks(visible)?;
        }
        Ok(())
    }
}

impl Signature {
    /// Check that all shape references have a size-valued input or exactly
    /// one declaration. Return binders are inaccessible to input positions.
    pub fn validate(&self) -> Result<(), String> {
        self.validate_in(&BTreeSet::new())
    }

    fn validate_in(&self, enclosing: &BTreeSet<String>) -> Result<(), String> {
        if self.guarantees.len() > 1
            && !matches!(&*self.result, Kind::Tuple(items) if items.len()==self.guarantees.len())
        {
            return Err("temporal result arity mismatch".into());
        }
        for contract in self
            .inputs
            .iter()
            .map(|p| &p.temporal)
            .chain(&self.guarantees)
        {
            contract.validate()?;
        }
        let mut names = BTreeSet::new();
        let mut bound = BTreeSet::new();
        for param in &self.inputs {
            if let Some(name) = &param.name {
                if !names.insert(name.clone()) {
                    return Err(format!("duplicate parameter '{name}'"));
                }
                if matches!(&param.kind,Kind::Numeric(n) if n.repr==Repr::U64 && n.unit.is_scalar())
                {
                    bound.insert(name.clone());
                }
            }
        }
        let mut type_parameters = BTreeSet::new();
        for param in &self.inputs {
            param.kind.any_kind(&mut |kind| {
                match kind {
                    Kind::Parameter(name) => {
                        type_parameters.insert(name.clone());
                    }
                    Kind::QuantityParameter { parameters, .. } => {
                        type_parameters.extend(parameters.iter().map(|(name, _)| name.clone()))
                    }
                    _ => {}
                }
                false
            });
        }
        if let Some(name) = type_parameters.intersection(&names).next() {
            return Err(format!(
                "'{name}' cannot bind both a value and a kind or unit"
            ));
        }
        names.extend(type_parameters);
        let inputs = self.inputs.iter().map(|p| &p.kind).collect::<Vec<_>>();
        Kind::validate_sizes(&inputs, &names, &mut bound, enclosing)?;
        Kind::validate_sizes(&[&self.result], &names, &mut bound, enclosing)
    }

    /// The recursive frame shares the kind and unit substitutions across
    /// visits. Size equations belong to the individual call and must not turn
    /// the first invocation's witnesses into constants in the body.
    pub fn recursive_signature(&self, actual: &Signature) -> Result<Self, String> {
        if self.inputs.len() != actual.inputs.len() {
            return Err("recursive signature arity mismatch".into());
        }
        let mut evidence = Substitution::default();
        for (formal, actual) in self.inputs.iter().zip(&actual.inputs) {
            evidence.collect(&formal.kind, &actual.kind, &mut vec![])?;
        }
        evidence.signature(self)
    }

    fn collect_scalar_sizes(
        &self,
        evidence: &mut Substitution,
        lookup: impl Fn(&str) -> Option<u64>,
    ) {
        for param in &self.inputs {
            if let Some(name) = &param.name
                && matches!(&param.kind, Kind::Numeric(n) if n.repr == Repr::U64 && n.unit.is_scalar())
            {
                let witness = lookup(name).map_or_else(|| Size::Name(name.clone()), Size::Fixed);
                evidence.sizes.insert(name.clone(), witness);
            }
        }
    }

    fn check_size_bounds(
        &self,
        equations: &[(Size, Size)],
        actual: &[Kind],
        solved: &Substitution,
    ) -> Result<(), String> {
        for (term, witness) in equations {
            let Size::Fixed(width) = witness else {
                continue;
            };
            if matches!(term, Size::Fixed(_) | Size::Any) {
                continue;
            }
            term.require_possible_width(*width, |name| {
                // Only the formal is in this scope. Never bind a symbol
                // inside the caller's witness by its spelling here.
                if let Some((i, param)) = self
                    .inputs
                    .iter()
                    .enumerate()
                    .find(|(_, p)| p.name.as_deref() == Some(name))
                    && let Kind::Numeric(n) = &param.kind
                    && n.repr == Repr::U64
                    && n.unit.is_scalar()
                {
                    let declared = n.bounds()?;
                    return Some(match actual.get(i) {
                        Some(Kind::Numeric(k)) if k.unit.is_scalar() && k.repr.is_integer() => {
                            declared.intersect(&k.bounds()?)
                        }
                        _ => declared,
                    });
                }
                match solved.sizes.get(name)? {
                    Size::Fixed(n) => Some(Bounds::new(*n, *n)),
                    _ => None,
                }
            })?;
        }
        Ok(())
    }

    pub fn specialize(
        &self,
        actual: &[Kind],
        sizes: &BTreeMap<String, u64>,
    ) -> Result<Self, String> {
        if self.inputs.len() != actual.len() {
            return Err(format!(
                "expected {} arguments, found {}",
                self.inputs.len(),
                actual.len()
            ));
        }
        let mut evidence = Substitution::default();
        let mut equations = vec![];
        self.collect_scalar_sizes(&mut evidence, |name| sizes.get(name).copied());
        // Typed non-callback arguments can specialize a callback independently
        // of argument ordering, as in map(same, xs).
        for callbacks in [false, true] {
            for (param, actual) in self.inputs.iter().zip(actual) {
                if matches!(param.kind, Kind::Function(_)) == callbacks {
                    evidence.collect(&param.kind, actual, &mut equations)?;
                }
            }
        }
        for (param, input) in self.inputs.iter().zip(actual) {
            evidence.observe_axes(&param.kind, input);
        }
        size::solve(&equations, &mut evidence.sizes)?;
        self.check_size_bounds(&equations, actual, &evidence)?;
        let specialized = evidence.signature(self)?;
        if specialized.inputs.iter().any(|p| p.kind.has_parameters())
            || specialized.result.has_parameters()
        {
            return Err("missing a kind or unit witness at specialization".into());
        }
        Ok(specialized)
    }

    /// Bind existential axes afresh from the selected return value.
    pub fn result_for(&self, actual: &Kind) -> Result<Kind, String> {
        let mut evidence = Substitution::default();
        let mut equations = vec![];
        // Inputs are already witnessed in this invocation. Only output
        // binders may be inferred here. Keep symbolic operands in compound
        // results so the call plan checks them against the selected axes.
        self.collect_scalar_sizes(&mut evidence, |_| None);
        for param in &self.inputs {
            param.kind.visit_sizes(&mut |name, _| {
                evidence
                    .sizes
                    .insert(name.to_owned(), Size::Name(name.to_owned()));
            });
        }
        evidence.collect(&self.result, actual, &mut equations)?;
        evidence.observe_axes(&self.result, actual);
        size::solve(&equations, &mut evidence.sizes)?;
        self.check_size_bounds(&equations, &[], &evidence)?;
        let mut missing = None;
        self.result.visit_sizes(&mut |n, binder| {
            if binder && !evidence.sizes.contains_key(n) {
                missing = Some(n.to_owned())
            }
        });
        if let Some(name) = missing {
            return Err(format!("unobservable result size '{name}'"));
        }
        evidence.apply(&self.result)
    }

    fn renamed(&self) -> Result<Self, String> {
        let mut bindings = Substitution::default();
        for (i, param) in self.inputs.iter().enumerate() {
            if let Some(name) = &param.name {
                bindings
                    .sizes
                    .insert(name.clone(), Size::Name(format!("#{i}")));
            }
        }
        let mut binder_index = 0;
        for kind in self
            .inputs
            .iter()
            .map(|p| &p.kind)
            .chain([self.result.as_ref()])
        {
            kind.visit_sizes(&mut |name, binder| {
                if binder {
                    bindings
                        .sizes
                        .insert(name.into(), Size::Name(format!("*{binder_index}")));
                    binder_index += 1;
                }
            });
        }
        bindings.signature(self)
    }

    /// The absence of a writable input makes an open contract write-free.
    /// Each nested callback contributes its *own* advertised limit, including
    /// an explicit zero over an otherwise writable interface.
    pub fn open_write_bound(&self) -> Option<u64> {
        let may_write = self.inputs.iter().any(|parameter| match &parameter.kind {
            Kind::Context(view) => view.iter().any(|a| a.operation != ":read"),
            Kind::Function(callback) => callback.open_write_bound() != Some(0),
            _ => false,
        });
        if may_write { self.writes } else { Some(0) }
    }

    pub fn accepts(&self, actual: &Signature) -> bool {
        let (Ok(slot), Ok(candidate)) = (self.renamed(), actual.renamed()) else {
            return false;
        };
        if slot
            .inputs
            .iter()
            .zip(&candidate.inputs)
            .any(|(s, c)| !s.temporal.implies(&c.temporal))
            || !slot.guarantees.is_empty()
                && (slot.guarantees.len() != candidate.guarantees.len()
                    || slot
                        .guarantees
                        .iter()
                        .zip(&candidate.guarantees)
                        .any(|(s, c)| !c.implies(s)))
        {
            return false;
        }
        super::super::callback_accepts(
            slot.inputs.iter().map(|p| (&p.kind, p.consume)),
            candidate.inputs.iter().map(|p| (&p.kind, p.consume)),
            &slot.result,
            &candidate.result,
            slot.open_write_bound(),
            candidate.open_write_bound(),
            Kind::accepts,
        )
    }
}
