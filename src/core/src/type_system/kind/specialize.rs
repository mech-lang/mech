//! Simultaneous, role-aware substitution for declarations and calls.

use super::{Access, Kind, Param, Signature, Size, size};
use crate::type_system::quantity::{Bounds, NumericKind, Repr, Unit};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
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
            Kind::Function(sig) => Kind::Function(self.signature(sig)?),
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

    fn signature(&self, sig: &Signature) -> Result<Signature, String> {
        Ok(Signature {
            inputs: sig
                .inputs
                .iter()
                .map(|p| {
                    Ok(Param {
                        kind: self.apply(&p.kind)?,
                        name: p.name.clone(),
                        consume: p.consume,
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
        declared.visit_matrix_pairs(actual, |_, axes, extents| {
            for (axis, extent) in axes.iter().zip(extents) {
                if let (Size::Bind(name) | Size::Name(name), Size::Any) = (axis, extent) {
                    self.sizes.entry(name.clone()).or_insert(Size::Any);
                }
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
            | (Kind::Set(p), Kind::Set(a)) => self.collect(p, a, equations)?,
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

    /// Pair each directly observable matrix with its counterpart in a concrete
    /// kind. Tuple positions are zero based here, even for a single member.
    /// Optional and opaque payloads are not unconditional size witnesses.
    pub fn visit_matrix_pairs<'a>(
        &'a self,
        other: &Self,
        mut visit: impl FnMut(&[usize], &'a [Size], &[Size]),
    ) {
        fn walk<'a>(
            formal: &'a Kind,
            concrete: &Kind,
            path: &mut Vec<usize>,
            visit: &mut impl FnMut(&[usize], &'a [Size], &[Size]),
        ) {
            match (formal, concrete) {
                (Kind::Matrix(_, axes), Kind::Matrix(_, observed)) => visit(path, axes, observed),
                (Kind::Tuple(fields), Kind::Tuple(values)) => {
                    for (i, (field, value)) in fields.iter().zip(values).enumerate() {
                        path.push(i);
                        walk(field, value, path, visit);
                        path.pop();
                    }
                }
                _ => {}
            }
        }
        walk(self, other, &mut Vec::new(), &mut visit);
    }

    pub(super) fn visit_sizes(&self, visit: &mut impl FnMut(&str, bool)) {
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
            (Self::Option(a), Self::Option(b)) | (Self::Set(a), Self::Set(b)) => a.accepts(b),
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

impl Signature {
    /// Check that all shape references have a size-valued input or exactly
    /// one declaration. Return binders are inaccessible to input positions.
    pub fn validate(&self) -> Result<(), String> {
        let mut names = BTreeSet::new();
        let mut bound = BTreeSet::new();
        let mut refs = BTreeSet::new();
        let mut error = None;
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
        for positions in [
            self.inputs.iter().map(|p| &p.kind).collect::<Vec<_>>(),
            vec![self.result.as_ref()],
        ] {
            for kind in positions {
                kind.visit_sizes(&mut |n, binder| {
                    if binder && (names.contains(n) || !bound.insert(n.to_owned())) {
                        error = Some(format!("duplicate size binder '{n}'"));
                    }
                    refs.insert(n.to_owned());
                });
            }
            if let Some(reason) = error {
                return Err(reason);
            }
            if let Some(name) = refs.difference(&bound).next() {
                return Err(format!("missing or wrong-role size '{name}'"));
            }
        }
        Ok(())
    }

    /// Recursion fixes only the type and unit substitutions. A new
    /// invocation can provide different witnesses for the size variables.
    pub fn specialization_arguments(&self, actual: &Signature) -> Result<Vec<Kind>, String> {
        let mut evidence = Substitution::default();
        for (formal, actual) in self.inputs.iter().zip(&actual.inputs) {
            evidence.collect(&formal.kind, &actual.kind, &mut vec![])?;
        }
        Ok(evidence
            .kinds
            .into_values()
            .chain(evidence.units.into_values().map(Kind::Unit))
            .collect())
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
        if self.inputs.len() != actual.inputs.len() {
            return false;
        }
        let (Ok(slot), Ok(candidate)) = (self.renamed(), actual.renamed()) else {
            return false;
        };
        let limit_fits = slot
            .open_write_bound()
            .is_none_or(|limit| candidate.open_write_bound().is_some_and(|n| n <= limit));
        limit_fits
            && slot
                .inputs
                .iter()
                .zip(&candidate.inputs)
                .all(|(s, c)| s.consume == c.consume && c.kind.accepts(&s.kind))
            && slot.result.accepts(&candidate.result)
    }
}
