//! Facts belong to one selected arm and to the observed version of a place.
//! Never treat a guard's current result as evidence in another specialization.
use super::module::Closed;
use super::*;
use mech_core::type_system::quantity::IntegerGuard;
use mech_core::{DimensionLifetime, type_system::turn::Evidence};
use mech_syntax::document::CanonicalOperator as Op;
use std::borrow::Cow;

#[derive(Clone, Debug, Default)]
pub(crate) struct Facts {
    evidence: Evidence<Proof, String>,
    integers: BTreeMap<String, IntegerGuard>,
    intervals: BTreeMap<String, Arc<IntervalFact>>,
    comparisons: BTreeMap<String, Arc<IntervalFact>>,
    lengths: BTreeMap<String, Length>,
}

/// A later guard can prove a new fact about the index. It cannot
/// refresh an expired proof about a different value, such as its limit.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Proof {
    Guard(String),
    Interval(String),
    Comparison(String),
    Length(String),
}

/// A length is an axis witness only when every other axis is one.
/// Use the operation selected by resolution, including receiver projections
/// and renamed imports. A user function named "length" proves nothing.
#[derive(Clone, Debug)]
struct Length {
    source: String,
    axis: MatrixAxis,
    fixed: Option<u64>,
}

impl Length {
    fn measured(expr: &Expr) -> Option<Self> {
        let (key, site) = match expr {
            Expr::Project(name, _, site) => (name, site),
            Expr::Call(_, args, _, site) => {
                let [Expr::Name(key)] = args.as_slice() else {
                    return None;
                };
                (key, site)
            }
            _ => return None,
        };
        let call = site.get()?;
        match &call.target {
            Dispatch::Length => (),
            Dispatch::Catalog(op) if op.export.canonical_name == "sequence/length" => (),
            _ => return None,
        }
        let [Kind::Matrix(_, axes)] = call.inputs.as_slice() else {
            return None;
        };
        if axes.is_empty() {
            return None;
        }
        let mut varying = axes
            .iter()
            .enumerate()
            .filter(|(_, n)| **n != Size::Fixed(1));
        let axis = varying.next().map_or(axes.len() - 1, |(i, _)| i);
        if varying.next().is_some() {
            return None;
        }
        Some(Self {
            source: key.clone(),
            axis: MatrixAxis::new(&[], axis),
            fixed: match axes[axis] {
                Size::Fixed(n) => Some(n),
                _ => None,
            },
        })
    }
}

/// Place names are local to this frame. Keep the formal ordering of the
/// checked extent expressions. Unnamed actuals supply no reusable identity.
#[derive(Clone, Debug)]
struct IntervalFact {
    sources: Vec<Option<String>>,
    relations: Vec<(Extent, Op)>,
}

impl IntervalFact {
    fn from_plan(sources: Vec<Option<String>>, plan: &instruction::CheckedInterval) -> Self {
        let relations = plan
            .bounds
            .iter()
            .filter_map(|(extent, check)| match check {
                CheckedOperation::Comparison(op, _) => Some((extent.clone(), *op)),
                _ => None,
            })
            .collect();
        Self { sources, relations }
    }

    fn dependencies(&self) -> impl Iterator<Item = String> + '_ {
        // A copied index is independent of its old input value. Only
        // actuals named in the bounds can invalidate the interval.
        self.sources
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                self.relations
                    .iter()
                    .any(|(extent, _)| extent.depends_on(*i))
            })
            .filter_map(|(_, name)| name.clone())
    }
}

impl Frame<'_> {
    pub(super) fn enter_guard(&mut self, guard: &Expr) -> Result<()> {
        let Expr::Binary(left, comparison, right, checked) = guard else {
            return Ok(());
        };
        // Only the selected arm sees this evidence. Use the operands of
        // this specialization, never a previous turn's sample. No expression
        // is evaluated again to find a bound.
        if comparison == "=="
            && matches!(right.as_ref(),Expr::Number(zero,_) if zero.is_zero())
            && let Expr::Binary(value, op, divisor, _) = left.as_ref()
            && op == "%"
            && let Expr::Name(key) = value.as_ref()
            && let Expr::Number(number, _) = divisor.as_ref()
            && let Some(multiple) = number.as_u64()
            && multiple != 0
        {
            self.facts.record(key, IntegerGuard::MultipleOf(multiple))?;
        } else if let Some(CheckedOperation::Comparison(operator, plan)) =
            checked.get().and_then(|b| b.operation.as_ref())
        {
            for (subject, bound, on_left) in [(left, right, true), (right, left, false)] {
                let Expr::Name(key) = subject.as_ref() else {
                    continue;
                };
                if bound.constant(self)
                    && let Some(fact) = plan.integer_guard(comparison, on_left)
                {
                    self.facts.record(key, fact)?;
                    continue;
                }
                let subject_kind = if on_left {
                    plan.left.kind()
                } else {
                    plan.right.kind()
                };
                if !subject_kind.is_some_and(|k| k.repr.is_integer() && k.unit.is_scalar()) {
                    continue;
                }
                let length = match bound.as_ref() {
                    Expr::Name(measurement) => self.facts.length(measurement).cloned(),
                    expr => Length::measured(expr),
                };
                if let Some(Length { fixed: Some(n), .. }) = length {
                    let mut measured = plan.clone();
                    let position = if on_left {
                        &mut measured.right
                    } else {
                        &mut measured.left
                    };
                    *position = Number::from_integer(n, Repr::U64)?;
                    if let Some(fact) = measured.integer_guard(comparison, on_left) {
                        self.facts.record(key, fact)?;
                    }
                    continue;
                }
                let (source, extent) = if let Some(length) = length {
                    (length.source, Extent::InputAxis(0, length.axis))
                } else if let Expr::Name(name) = bound.as_ref()
                    && (if on_left {
                        plan.right.kind()
                    } else {
                        plan.left.kind()
                    })
                    .is_some_and(|k| k.repr == Repr::U64 && k.unit.is_scalar())
                {
                    (name.clone(), Extent::Scalar(0))
                } else {
                    continue;
                };
                let op = match (*operator, on_left) {
                    (Op::LessThan, true) | (Op::GreaterThan, false) => Op::LessThan,
                    (Op::LessThanEqual, true) | (Op::GreaterThanEqual, false) => Op::LessThanEqual,
                    (Op::GreaterThanEqual, true) | (Op::LessThanEqual, false) => {
                        Op::GreaterThanEqual
                    }
                    _ => continue,
                };
                self.facts.evidence.record(
                    Proof::Comparison(key.clone()),
                    [key.clone(), source.clone()],
                )?;
                self.facts.comparisons.insert(
                    key.clone(),
                    Arc::new(IntervalFact {
                        sources: vec![Some(source)],
                        relations: vec![(extent, op)],
                    }),
                );
            }
        }
        Ok(())
    }
}

impl Facts {
    pub fn update(&mut self, key: &str) {
        self.evidence.update(key.into(), DimensionLifetime::Turn);
    }

    fn record(&mut self, key: &str, fact: IntegerGuard) -> Result<()> {
        self.evidence
            .record(Proof::Guard(key.into()), [key.into()])?;
        self.integers.insert(key.into(), fact);
        Ok(())
    }

    fn insert(&mut self, key: &str, fact: IntervalFact) -> Result<()> {
        self.evidence.record(
            Proof::Interval(key.into()),
            std::iter::once(key.to_owned()).chain(fact.dependencies()),
        )?;
        self.intervals.insert(key.into(), Arc::new(fact));
        Ok(())
    }

    pub fn checked_interval(&mut self, key: &str, plan: &ReceiverSizes) -> Result<()> {
        if let Some(bounds) = &plan.checks.interval {
            let sources = plan
                .sources
                .iter()
                .map(|(name, _)| Some(name.clone()))
                .collect();
            self.insert(key, IntervalFact::from_plan(sources, bounds))?;
        }
        Ok(())
    }

    fn interval<'a>(&'a self, expr: &Expr) -> Option<Cow<'a, IntervalFact>> {
        match expr {
            Expr::Name(key) if self.evidence.holds(&Proof::Interval(key.clone())) => self
                .intervals
                .get(key)
                .map(|fact| Cow::Borrowed(fact.as_ref())),
            Expr::Call(_, args, _, site) => {
                let call = site.get()?;
                let bounds = call.sizes.returns.interval.as_deref()?;
                let sources = call.order.bind(
                    args.iter()
                        .map(|arg| match arg {
                            Expr::Name(key) => Some(key.clone()),
                            _ => None,
                        })
                        .collect(),
                );
                Some(Cow::Owned(IntervalFact::from_plan(sources, bounds)))
            }
            _ => None,
        }
    }

    fn length(&self, key: &str) -> Option<&Length> {
        self.lengths
            .get(key)
            .filter(|_| self.evidence.holds(&Proof::Length(key.into())))
    }

    pub fn fixed_size(&self, key: &str) -> Option<u64> {
        self.length(key)?.fixed
    }

    /// A copy can preserve a proved relationship, but a conversion may
    /// change the units or value. Keep the proof only for the same kind.
    pub fn derived(&mut self, key: &str, expr: &Expr, kind: &Kind) -> Result<()> {
        if !matches!(kind,Kind::Numeric(k) if k.repr.is_integer()) {
            return Ok(());
        }
        if matches!(kind,Kind::Numeric(k) if k.unit.is_scalar() && k.repr == Repr::U64) {
            let length = match expr {
                Expr::Name(name) => self.length(name).cloned(),
                _ => Length::measured(expr),
            };
            if let Some(len) = length {
                self.evidence
                    .record(Proof::Length(key.into()), [key.into(), len.source.clone()])?;
                self.lengths.insert(key.into(), len);
            }
        }
        if let Some(fact) = self.interval(expr) {
            self.insert(key, fact.into_owned())?;
        }
        Ok(())
    }

    fn same_place(&self, a: &str, x: Option<&MatrixAxis>, b: &str, y: Option<&MatrixAxis>) -> bool {
        if a == b && x == y {
            return true;
        }
        let resolve =
            |name: &str, axis: Option<&MatrixAxis>, other: &str, expected: Option<&MatrixAxis>| {
                axis.is_none()
                    && self
                        .length(name)
                        .is_some_and(|l| l.source == other && Some(&l.axis) == expected)
            };
        resolve(a, x, b, y) || resolve(b, y, a, x)
    }

    /// Match a callee's ordered input positions to the actual places in
    /// this frame. Independent rows with equal widths or matching binder
    /// names are not evidence. An exclusive upper bound implies an
    /// inclusive one at the same endpoint.
    pub fn admits_interval(
        &self,
        arg: &Expr,
        kind: &Kind,
        target: &instruction::CheckedInterval,
        inputs: &[&Expr],
    ) -> bool {
        use mech_syntax::document::CanonicalOperator::{LessThan, LessThanEqual};
        if target.bounds.is_empty() {
            return true;
        }
        let (Kind::Numeric(source), Kind::Numeric(dest)) = (kind, &target.storage) else {
            return false;
        };
        if source.unit != dest.unit {
            return false;
        }
        let interval = self.interval(arg);
        let comparison = match arg {
            Expr::Name(key) if self.evidence.holds(&Proof::Comparison(key.clone())) => {
                self.comparisons.get(key).map(Arc::as_ref)
            }
            _ => None,
        };
        target.bounds.iter().all(|(required, relation)| {
            let CheckedOperation::Comparison(op, _) = relation else {
                return false;
            };
            interval
                .as_deref()
                .into_iter()
                .chain(comparison)
                .any(|fact| {
                    let same = |local: usize,
                                x: Option<&MatrixAxis>,
                                param: usize,
                                y: Option<&MatrixAxis>| {
                        let Some(Some(bound)) = fact.sources.get(local) else {
                            return false;
                        };
                        let Some(Expr::Name(name)) = inputs.get(param) else {
                            return false;
                        };
                        self.same_place(bound, x, name, y)
                    };
                    fact.relations.iter().any(|(actual, proven)| {
                        (proven == op || (*proven == LessThan && *op == LessThanEqual))
                            && actual.same_witness(required, &same)
                    })
                })
        })
    }

    pub fn argument_site(&self, expr: &Expr, source: &Kind, dest: &Kind) -> Destination {
        if let (Expr::Name(key), Kind::Numeric(a), Kind::Numeric(b)) = (expr, source, dest)
            && let Some(fact) = self.integers.get(key)
            && self.evidence.holds(&Proof::Guard(key.clone()))
            && fact.proves_argument(a, b)
        {
            // Discharge the static obligation only. The actual magnitude
            // still passes through the checked receiver before entry.
            Destination::Assignment
        } else {
            Destination::Argument
        }
    }
}
