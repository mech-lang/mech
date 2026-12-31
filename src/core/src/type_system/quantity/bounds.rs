use super::*;

/// Inclusive mathematical bounds. Empty intervals have no inhabitants.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Bounds {
    pub lo: BigInt,
    pub hi: BigInt,
}

/// What the caller proved about one live integer on a selected control path.
/// This evidence never changes the storage kind or the domain required for
/// lossless parameter passage.
#[derive(Clone, Debug)]
pub enum IntegerGuard {
    MultipleOf(u64),
    Interval(Bounds),
}

impl IntegerGuard {
    /// Retain the ordinary call planner, including representation containment.
    /// Only integrality or a narrower input interval can come from the guard.
    pub fn proves_argument(&self, from: &NumericKind, to: &NumericKind) -> bool {
        let Some(domain) = from.bounds() else {
            return false;
        };
        if !to.repr.is_integer() {
            return false;
        }
        let mut source = from.clone();
        let mut multiple = None;
        match self {
            Self::Interval(range) => source.interval = Some(domain.intersect(range)),
            Self::MultipleOf(0) => return false,
            Self::MultipleOf(n) => multiple = Some(*n),
        }
        Number::unknown(source)
            .convert_with_multiple(to, Destination::Argument, multiple)
            .is_ok()
    }
}

impl ResolvedBinary<Option<bool>> {
    /// Intersect the integer operand's domain with the true branch of the
    /// checked comparison. The threshold is an exact represented quantity,
    /// even for a floating operand or a different scale. Strict comparison
    /// excludes the boundary only when that boundary is itself integral.
    pub fn integer_guard(&self, op: &str, subject_on_left: bool) -> Option<IntegerGuard> {
        let (subject, threshold) = if subject_on_left {
            (&self.left, &self.right)
        } else {
            (&self.right, &self.left)
        };
        let kind = subject.kind()?;
        let mut range = kind.bounds()?;
        let limit = threshold.as_rational()? * threshold.kind()?.unit.scale() / kind.unit.scale();
        let floor = limit.floor().to_integer();
        let ceil = limit.ceil().to_integer();
        match (op, subject_on_left) {
            ("<", true) | (">", false) => range.hi = range.hi.min(ceil - 1),
            ("<=" | "≤", true) | (">=" | "≥", false) => range.hi = range.hi.min(floor),
            (">", true) | ("<", false) => range.lo = range.lo.max(floor + 1),
            (">=" | "≥", true) | ("<=" | "≤", false) => range.lo = range.lo.max(ceil),
            ("==" | "=", _) => range = range.intersect(&Bounds::new(ceil, floor)),
            ("!=" | "≠", _) if floor == ceil && range.lo == floor => range.lo += 1,
            ("!=" | "≠", _) if floor == ceil && range.hi == floor => range.hi -= 1,
            _ => return None,
        }
        (!range.is_empty()).then_some(IntegerGuard::Interval(range))
    }
}

impl Bounds {
    /// A schema can use an exclusive upper endpoint. Arithmetic always
    /// uses inclusive mathematical bounds, including at the limits of i128.
    pub fn from_interval(interval: crate::IntegerInterval) -> Self {
        use crate::IntegerInterval::*;
        let (mut bounds, closed) = match interval {
            Signed {
                lower,
                upper,
                upper_inclusive,
                ..
            } => (Self::new(lower, upper), upper_inclusive),
            Unsigned {
                lower,
                upper,
                upper_inclusive,
                ..
            } => (Self::new(lower, upper), upper_inclusive),
        };
        if !closed {
            bounds.hi -= 1;
        }
        bounds
    }

    pub fn as_interval(&self, base: &crate::SchemaBody) -> Option<crate::IntegerInterval> {
        use crate::{IntegerInterval, SchemaBody};
        let interval = match *base {
            SchemaBody::SignedInteger(width) => IntegerInterval::Signed {
                width,
                lower: self.lo.to_i128()?,
                upper: self.hi.to_i128()?,
                upper_inclusive: true,
            },
            SchemaBody::UnsignedInteger(width) => IntegerInterval::Unsigned {
                width,
                lower: self.lo.to_u128()?,
                upper: self.hi.to_u128()?,
                upper_inclusive: true,
            },
            _ => return None,
        };
        interval.is_valid().then_some(interval)
    }

    pub fn new(lo: impl Into<BigInt>, hi: impl Into<BigInt>) -> Self {
        Self {
            lo: lo.into(),
            hi: hi.into(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.lo > self.hi
    }
    pub fn contains(&self, value: &BigInt) -> bool {
        &self.lo <= value && value <= &self.hi
    }
    pub fn is_subset_of(&self, other: &Self) -> bool {
        self.is_empty() || (other.lo <= self.lo && self.hi <= other.hi)
    }
    pub fn intersect(&self, other: &Self) -> Self {
        Self::new(
            core::cmp::max(&self.lo, &other.lo).clone(),
            core::cmp::min(&self.hi, &other.hi).clone(),
        )
    }
    pub fn negate(&self) -> Self {
        Self::new(-&self.hi, -&self.lo)
    }

    pub(super) fn checked(&self, repr: Repr) -> Result<Self, String> {
        let domain = repr.domain().ok_or("integer representation required")?;
        let valid = self.intersect(&domain);
        if valid.is_empty() {
            return Err(format!("no valid result in {}", repr.name()));
        }
        Ok(valid)
    }

    /// Endpoints are computed before intersecting with the representation's
    /// domain so bounds calculations cannot introduce machine overflow.
    pub fn binary(&self, op: &str, rhs: &Self, repr: Repr) -> Result<Self, String> {
        if self.is_empty() || rhs.is_empty() {
            return Err("empty operand interval".into());
        }
        let (a, b, c, d) = (&self.lo, &self.hi, &rhs.lo, &rhs.hi);
        if matches!(op, "/" | "%") {
            if c.is_zero() && d.is_zero() {
                return Err("division by zero".into());
            }
            // A singleton dividend and divisors in -1..=0 leave no
            // alternative to the one nonzero division pair.
            if a == b && d <= &BigInt::zero() {
                repr.check_division_pair(a, c)?;
            }
        }
        let result = match op {
            "+" => Self::new(a + c, b + d),
            "-" => Self::new(a - d, b - c),
            "*" => {
                let mut products = [a * c, a * d, b * c, b * d];
                products.sort();
                let [lo, _, _, hi] = products;
                Self::new(lo, hi)
            }
            "/" => {
                // Split at zero. Within each part extremal quotients occur
                // at the corners, with integer division toward zero.
                let mut divisors = vec![c.clone(), d.clone()];
                for value in [BigInt::from(-1), BigInt::one()] {
                    if rhs.contains(&value) {
                        divisors.push(value);
                    }
                }
                let mut quotients = divisors
                    .iter()
                    .filter(|n| !n.is_zero())
                    .flat_map(|n| [a / n, b / n]);
                let first = quotients.next().ok_or("division by zero")?;
                quotients.fold(Self::new(first.clone(), first), |bounds, v| {
                    Self::new(bounds.lo.min(v.clone()), bounds.hi.max(v))
                })
            }
            "%" => {
                let m: BigInt = c.abs().max(d.abs()) - 1;
                Self::new(
                    a.clone().min(BigInt::zero()).max(-&m),
                    b.clone().max(BigInt::zero()).min(m),
                )
            }
            _ => return Err(format!("unsupported integer operation {op}")),
        };
        result.checked(repr)
    }
}

impl Repr {
    /// Remainder has the same signed overflow case as division even
    /// though the mathematical remainder itself would fit.
    pub(super) fn check_division_pair(self, x: &BigInt, y: &BigInt) -> Result<(), String> {
        if x.is_negative() && y == &BigInt::from(-1) && self.domain().is_some_and(|d| *x == d.lo) {
            return Err(format!("signed {} division overflow", self.name()));
        }
        Ok(())
    }
}
