//! Static facts introduced by a successful guard. Facts never survive a
//! replacement of their subject or escape to a sibling match arm.
use super::*;
use mech_core::type_system::quantity::{BigInt, BigRational};
use mech_core::{DimensionLifetime, type_system::turn::Evidence};

#[derive(Clone, Debug, Default)]
pub(crate) struct Facts {
    evidence: Evidence<(String, u64), String>,
    divisors: BTreeMap<String, u64>,
}

impl Facts {
    pub fn update(&mut self, key: &str) {
        self.evidence.update(key.into(), DimensionLifetime::Turn);
    }
    pub fn enter(&mut self, guard: &Expr) -> Result<()> {
        // The guard has already been type checked (including equal scales
        // for remainder). Inspect its syntax without evaluating it again.
        if let Expr::Binary(left, comparison, right, _) = guard
            && comparison == "=="
            && matches!(right.as_ref(),Expr::Number(zero,_) if zero.is_zero())
            && let Expr::Binary(value, op, divisor, _) = left.as_ref()
            && op == "%"
            && let Expr::Name(key) = value.as_ref()
            && let Expr::Number(number, _) = divisor.as_ref()
            && let Some(multiple) = number.as_u64()
            && multiple != 0
        {
            self.evidence
                .record((key.clone(), multiple), [key.clone()])?;
            self.divisors.insert(key.clone(), multiple);
        }
        Ok(())
    }
    pub fn argument_site(&self, expr: &Expr, source: &Kind, dest: &Kind) -> Destination {
        if self.proves_scale(expr, source, dest) {
            // Only the static obligation is discharged. The resulting edge
            // still checks the actual magnitude at the call boundary.
            Destination::Assignment
        } else {
            Destination::Argument
        }
    }

    fn proves_scale(&self, expr: &Expr, source: &Kind, dest: &Kind) -> bool {
        let (Expr::Name(key), Kind::Numeric(a), Kind::Numeric(b)) = (expr, source, dest) else {
            return false;
        };
        let Some(&multiple) = self.divisors.get(key) else {
            return false;
        };
        if !self.evidence.holds(&(key.clone(), multiple))
            || !a.unit.same_dimension(&b.unit)
            || !a.repr.lossless_to(b.repr)
            || !a.repr.is_integer()
            || !b.repr.is_integer()
        {
            return false;
        }
        let ratio = a.unit.scale() / b.unit.scale();
        if BigInt::from(multiple) % ratio.denom() != BigInt::from(0) {
            return false;
        }
        let (Some(before), Some(after)) = (a.bounds(), b.bounds()) else {
            return false;
        };
        let scale = |n| BigRational::from_integer(n) * &ratio;
        after.contains(&scale(before.lo).ceil().to_integer())
            && after.contains(&scale(before.hi).floor().to_integer())
    }
}
