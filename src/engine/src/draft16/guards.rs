//! Facts belong to one selected arm and to the observed version of a place.
//! Never treat a guard's current result as evidence in another specialization.
use super::module::Closed;
use super::*;
use mech_core::type_system::quantity::IntegerGuard;
use mech_core::{DimensionLifetime, type_system::turn::Evidence};

#[derive(Clone, Debug, Default)]
pub(crate) struct Facts {
    evidence: Evidence<Proof, String>,
    integers: BTreeMap<String, IntegerGuard>,
    intervals: BTreeMap<String, Arc<ReceiverSizes>>,
}

/// A later guard can prove a new fact about the index. It cannot
/// refresh an expired proof about a different value, such as its limit.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
enum Proof {
    Guard(String),
    Interval(String),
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
        } else if let Some(CheckedOperation::Comparison(_, plan)) =
            checked.get().and_then(|b| b.operation.as_ref())
        {
            for (subject, bound, on_left) in [(left, right, true), (right, left, false)] {
                if let Expr::Name(key) = subject.as_ref()
                    && bound.constant(self)
                    && let Some(fact) = plan.integer_guard(comparison, on_left)
                {
                    self.facts.record(key, fact)?;
                }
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

    pub fn checked_interval(&mut self, key: &str, plan: ReceiverSizes) -> Result<()> {
        if plan.checks.interval.is_some() {
            let uses = std::iter::once(key.to_owned())
                .chain(plan.sources.iter().map(|(name, _)| name.clone()));
            self.evidence.record(Proof::Interval(key.into()), uses)?;
            self.intervals.insert(key.into(), Arc::new(plan));
        }
        Ok(())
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
        let (Expr::Name(key), Kind::Numeric(source), Kind::Numeric(dest)) =
            (arg, kind, &target.storage)
        else {
            return false;
        };
        let Some(plan) = self.intervals.get(key) else {
            return false;
        };
        if source.unit != dest.unit || !self.evidence.holds(&Proof::Interval(key.clone())) {
            return false;
        }
        let same = |local: usize, param: usize| matches!((plan.sources.get(local), inputs.get(param)), (Some((bound,_)),Some(Expr::Name(name))) if bound == name);
        let Some(interval) = &plan.checks.interval else {
            return false;
        };
        target.bounds.iter().all(|(required, relation)| {
            let CheckedOperation::Comparison(op, _) = relation else {
                return false;
            };
            interval.bounds.iter().any(|(actual, test)| {
                matches!(test, CheckedOperation::Comparison(proven, _) if
                    (proven == op || (*proven == LessThan && *op == LessThanEqual))
                    && actual.same_witness(required, &same))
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
