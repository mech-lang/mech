//! Facts belong to one selected arm and to the observed version of a place.
//! Never treat a guard's current result as evidence in another specialization.
use super::module::Closed;
use super::*;
use mech_core::type_system::quantity::IntegerGuard;
use mech_core::{DimensionLifetime, type_system::turn::Evidence};

#[derive(Clone, Debug, Default)]
pub(crate) struct Facts {
    evidence: Evidence<String, String>,
    integers: BTreeMap<String, IntegerGuard>,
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
        self.evidence.record(key.into(), [key.into()])?;
        self.integers.insert(key.into(), fact);
        Ok(())
    }

    pub fn argument_site(&self, expr: &Expr, source: &Kind, dest: &Kind) -> Destination {
        if let (Expr::Name(key), Kind::Numeric(a), Kind::Numeric(b)) = (expr, source, dest)
            && let Some(fact) = self.integers.get(key)
            && self.evidence.holds(key)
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
