//! Draft 16 quantities. The same operations type-check live inputs (unknown
//! magnitudes) and evaluate known values without erasing a conversion point.
//! Exact intermediates are shared by folding and the checked scalar kernels.

#[cfg(feature = "no_std")]
use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
};
use core::fmt;
pub use num_bigint::BigInt;
pub use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
#[cfg(not(feature = "no_std"))]
use std::collections::BTreeMap;

mod bounds;
mod exact;
mod kind;
mod operations;
pub use bounds::{Bounds, IntegerGuard};
use exact::{Magnitude, Real, checked_power};
pub use kind::{NumericKind, Repr, Unit};
pub use operations::{BinaryError, BinaryPlan, OperandStep, ResolvedBinary};

/// The two independent expectation channels of §1.5. Compound applies only
/// to the outer operation; nested operands start with Operand.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Destination {
    Initializer,
    Return,
    Column,
    Assignment,
    Compound,
    Argument,
    Operand,
}

impl Destination {
    pub fn literal_unit(self) -> bool {
        matches!(self, Self::Initializer | Self::Return | Self::Column)
    }
    pub fn arithmetic_unit(self) -> bool {
        self.literal_unit() || matches!(self, Self::Assignment | Self::Compound)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Eq, PartialEq)]
enum Form {
    Literal { unit: Option<Unit>, default: Repr },
    Typed(NumericKind),
}

/// A literal stays open through its direct receiving conversion. A typed
/// number stores the actual represented value, even for a binary float.
/// Structural equality includes the type. Use compare for Mech equality.
#[cfg_attr(feature = "serde", derive(Serialize))]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Number {
    form: Form,
    value: Option<Magnitude>,
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Number {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            form: Form,
            value: Option<Magnitude>,
        }
        let Wire { form, mut value } = Wire::deserialize(deserializer)?;
        if let Some(v) = &mut value {
            for part in [&mut v.re, &mut v.im] {
                if !part.exact.denom().is_positive() {
                    return Err(D::Error::custom("nonpositive numeric denominator"));
                }
                part.exact = part.exact.reduced();
                if part.negative_zero && !part.exact.is_zero() {
                    return Err(D::Error::custom("invalid sign of zero"));
                }
            }
        }
        match (&form, &value) {
            (Form::Literal { unit, default }, Some(v))
                if (matches!(default, Repr::F64 | Repr::I64 | Repr::R64)
                    && v.im == Real::default())
                    || *default == Repr::C64 =>
            {
                if *default == Repr::I64 && !v.re.exact.is_integer() {
                    return Err(D::Error::custom("fractional integer spelling"));
                }
                if let Some(u) = unit {
                    if !matches!(default, Repr::F64 | Repr::C64) {
                        return Err(D::Error::custom("invalid open quantity representation"));
                    }
                    NumericKind::new(*default, u.clone()).map_err(D::Error::custom)?;
                }
            }
            (Form::Typed(kind), Some(v)) => {
                if v.convert(kind).map_err(D::Error::custom)? != *v {
                    return Err(D::Error::custom("inexact represented number"));
                }
            }
            (Form::Typed(_), None) => {}
            _ => return Err(D::Error::custom("invalid numeric literal")),
        }
        Ok(Self { form, value })
    }
}

impl Number {
    pub fn literal(text: &str, unit: Option<Unit>) -> Result<Self, String> {
        let components = crate::type_system::conversion::complex_literal_parts(text);
        let magnitude = if let Some((real, imaginary)) = components {
            Magnitude {
                re: Real::parse(real)?,
                im: Real::parse(imaginary)?,
            }
        } else {
            Magnitude::real(Real::parse(text)?)
        };
        if let Some(unit) = &unit {
            NumericKind::new(Repr::F64, unit.clone())?;
        }
        let default = if components.is_some() {
            Repr::C64
        } else if unit.is_some() {
            Repr::F64
        } else if text.contains('/') {
            Repr::R64
        } else if text.contains(['.', 'e', 'E'])
            && !matches!(
                text.trim_start_matches(['-', '+']).get(..2),
                Some("0x" | "0X")
            )
        {
            Repr::F64
        } else {
            Repr::I64
        };
        Ok(Self {
            form: Form::Literal { unit, default },
            value: Some(magnitude),
        })
    }

    pub fn unknown(kind: NumericKind) -> Self {
        Self {
            form: Form::Typed(kind),
            value: None,
        }
    }

    /// Import an exact integer fact from a checked constant or operation.
    pub fn from_integer(value: impl Into<BigInt>, repr: Repr) -> Result<Self, String> {
        if !repr.is_integer() {
            return Err("integer evidence requires an integer representation".into());
        }
        Self::checked(
            NumericKind::scalar(repr),
            Some(Magnitude::real(Real::new(
                BigRational::from_integer(value.into()),
                false,
            ))),
        )
    }

    /// Lift a validated native sensor word without formatting and reparsing.
    pub fn from_u16(value: u16) -> Self {
        Self {
            form: Form::Typed(NumericKind::scalar(Repr::U16)),
            value: Some(Magnitude::real(Real::new(
                BigRational::from_integer(value.into()),
                false,
            ))),
        }
    }

    pub fn from_rational(numerator: i64, denominator: u64) -> Result<Self, String> {
        if denominator == 0 {
            return Err("zero rational denominator".into());
        }
        Self::checked(
            NumericKind::scalar(Repr::R64),
            Some(Magnitude::real(Real::new(
                BigRational::new(numerator.into(), denominator.into()),
                false,
            ))),
        )
    }

    pub fn from_f64(value: f64) -> Result<Self, String> {
        Self::checked(
            NumericKind::scalar(Repr::F64),
            Some(Magnitude::real(Real::from_float(value)?)),
        )
    }

    pub fn from_f32(value: f32) -> Result<Self, String> {
        Self::checked(
            NumericKind::scalar(Repr::F32),
            Some(Magnitude::real(Real::from_float(f64::from(value))?)),
        )
    }

    fn checked(kind: NumericKind, value: Option<Magnitude>) -> Result<Self, String> {
        kind.validate()?;
        let value = value.map(|v| v.convert(&kind)).transpose()?;
        Ok(Self {
            form: Form::Typed(kind),
            value,
        })
    }

    pub fn kind(&self) -> Option<&NumericKind> {
        match &self.form {
            Form::Literal { .. } => None,
            Form::Typed(kind) => Some(kind),
        }
    }

    pub fn unit(&self) -> Option<&Unit> {
        match &self.form {
            Form::Literal { unit, .. } => unit.as_ref(),
            Form::Typed(kind) => Some(&kind.unit),
        }
    }

    pub fn is_open(&self) -> bool {
        self.kind().is_none()
    }
    /// Integer spelling is stronger evidence than a whole-valued float.
    pub fn is_open_integer_literal(&self) -> bool {
        matches!(
            self.form,
            Form::Literal {
                unit: None,
                default: Repr::I64
            }
        )
    }
    pub fn is_known(&self) -> bool {
        self.value.is_some()
    }
    pub fn is_zero(&self) -> bool {
        self.value.as_ref().is_some_and(Magnitude::is_zero)
    }

    /// Exact stored magnitude in the number’s own unit, for real values.
    pub fn as_rational(&self) -> Option<&BigRational> {
        Some(&self.as_real()?.exact)
    }

    fn as_real(&self) -> Option<&Real> {
        self.value
            .as_ref()
            .filter(|v| v.im.exact.is_zero())
            .map(|v| &v.re)
    }

    pub fn as_integer(&self) -> Option<&BigInt> {
        let n = &self.as_real()?.exact;
        n.is_integer().then_some(n.numer())
    }
    pub fn as_u64(&self) -> Option<u64> {
        self.as_integer()?.to_u64()
    }
    pub fn as_i64(&self) -> Option<i64> {
        self.as_integer()?.to_i64()
    }
    pub fn as_f64(&self) -> Option<f64> {
        self.as_real()?.as_float()
    }

    /// Select the representation without materializing an open magnitude.
    /// Scaling into an arithmetic unit or parameter can bring it into range.
    pub fn resolved_kind(&self, expected: Option<&NumericKind>) -> Result<NumericKind, String> {
        let Form::Literal { unit, default } = &self.form else {
            return Ok(self.kind().unwrap().clone());
        };
        let repr = match (default, expected.map(|k| k.repr)) {
            (Repr::C64, Some(Repr::F32)) => Repr::C32,
            (Repr::C64, Some(Repr::R64)) => Repr::Cr64,
            (Repr::C64, Some(r)) if !r.is_complex() => Repr::C64,
            // I64 records an integer spelling. Without a peer or an
            // expected representation, Platform defaults digits to f64.
            (Repr::I64, None) => Repr::F64,
            (_, hint) => hint.unwrap_or(*default),
        };
        NumericKind::new(repr, unit.clone().unwrap_or_else(Unit::one))
    }

    /// Fix only the representation of an open operand. A destination does
    /// not supply units to operands. Conversion at a store uses convert.
    pub fn resolve(&self, expected: Option<&NumericKind>) -> Result<Self, String> {
        if !self.is_open() {
            return Ok(self.clone());
        }
        Self::checked(self.resolved_kind(expected)?, self.value.clone())
    }

    /// Keep the represented magnitude for evaluation but use the declared
    /// integer domain for interval arithmetic on a non-literal operand.
    /// Applied to a temporary operand, never to a stored binding.
    pub fn with_storage_bounds(mut self) -> Self {
        if let Form::Typed(kind) = &mut self.form
            && kind.interval.is_none()
            && self.value.is_some()
        {
            kind.interval = kind.repr.domain();
        }
        self
    }

    /// A known operand contributes a singleton to arithmetic. This evidence
    /// belongs to the current version, never to future writes to the binding.
    pub fn operand_bounds(&self) -> Option<Bounds> {
        let kind = self.kind()?;
        if kind.repr.is_integer()
            && kind.interval.is_none()
            && let Some(n) = self.as_integer()
        {
            return Some(Bounds::new(n.clone(), n.clone()));
        }
        kind.bounds()
    }

    /// A typed call first checks representation containment. The exact
    /// scale ratio is applied once, then the destination conversion rounds
    /// or checks fit. Literal arguments have no earlier rounding point.
    pub fn convert(&self, dest: &NumericKind, site: Destination) -> Result<Self, String> {
        self.convert_with_multiple(dest, site, None)
    }

    fn convert_with_multiple(
        &self,
        dest: &NumericKind,
        site: Destination,
        multiple: Option<u64>,
    ) -> Result<Self, String> {
        dest.validate()?;
        if dest.bounds().is_some_and(|b| b.is_empty()) {
            return Err("empty destination interval".into());
        }
        if let Some(kind) = self.kind() {
            kind.validate()?;
            if site == Destination::Argument && !kind.repr.lossless_to(dest.repr) {
                return Err(format!(
                    "{} cannot be passed losslessly to {}",
                    kind.repr.name(),
                    dest.repr.name()
                ));
            }
            if self.value.is_none() && kind.repr.is_complex() && !dest.repr.is_complex() {
                return Err("missing proof of zero imaginary part".into());
            }
        }
        let source_unit = match self.unit() {
            Some(unit) => unit,
            None if site.literal_unit() || self.is_zero() || dest.unit.is_scalar() => &dest.unit,
            None => return Err("nonzero literal requires a unit suffix".into()),
        };
        if !source_unit.same_dimension(&dest.unit) {
            return Err("incompatible dimensions".into());
        }
        let ratio = source_unit.scale() / dest.unit.scale();
        if let Some(value) = &self.value {
            return Self::checked(dest.clone(), Some(value.scale(&ratio)));
        }
        let kind = self.kind().ok_or("literal has no value")?;
        Self::check_live_conversion(kind, dest, &ratio, site, multiple)?;
        Ok(Self::unknown(dest.clone()))
    }

    fn check_live_conversion(
        source: &NumericKind,
        dest: &NumericKind,
        ratio: &BigRational,
        site: Destination,
        multiple: Option<u64>,
    ) -> Result<(), String> {
        let implicit = site == Destination::Argument;
        let required = "unproved scaling or refinement. Use a checked binding before the call";
        let bounds = source.bounds();
        if bounds.as_ref().is_some_and(Bounds::is_empty) {
            return Err("empty source interval".into());
        }
        if let Some(range) = dest.bounds() {
            if let Some(bounds) = &bounds {
                // In lowest terms p/q maps x to a whole y exactly when
                // x = k*q and y = k*p. A mere intersection of scaled
                // intervals would miss gaps in this lattice.
                let multiples = |range: &Bounds, factor: &BigInt| {
                    Bounds::new(
                        BigRational::new(range.lo.clone(), factor.clone())
                            .ceil()
                            .to_integer(),
                        BigRational::new(range.hi.clone(), factor.clone())
                            .floor()
                            .to_integer(),
                    )
                };
                let inputs = multiples(bounds, ratio.denom());
                let outputs = multiples(&range, ratio.numer());
                if inputs.intersect(&outputs).is_empty() {
                    return Err("no scaled integer in the destination interval".into());
                }
                // A successful remainder check can prove the lattice
                // membership. It cannot remove the separate range check.
                let whole = ratio.is_integer()
                    || bounds.lo == bounds.hi
                    || multiple.is_some_and(|n| (BigInt::from(n) % ratio.denom()).is_zero());
                if implicit && (!inputs.is_subset_of(&outputs) || !whole) {
                    return Err(required.into());
                }
            } else if implicit {
                return Err(required.into());
            }
        } else if implicit && dest.repr.component() == Repr::R64 && !ratio.is_one() {
            let Some(bounds) = bounds else {
                return Err(required.into());
            };
            let reduced_fits = if bounds.lo == bounds.hi {
                let scaled = BigRational::from_integer(bounds.lo) * ratio;
                scaled.numer().to_i64().is_some() && scaled.denom().to_i64().is_some()
            } else {
                (bounds.lo * ratio.numer()).to_i64().is_some()
                    && (bounds.hi * ratio.numer()).to_i64().is_some()
                    && ratio.denom().to_i64().is_some()
            };
            if !reduced_fits {
                return Err(required.into());
            }
        }
        Ok(())
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(value) = &self.value else {
            return f.write_str("<live>");
        };
        let repr = self.kind().map(|k| k.repr.component());
        let component = |x: &Real| match (repr, x.as_float()) {
            (Some(Repr::F32), Some(n)) => (n as f32).to_string(),
            (Some(Repr::F64), Some(n)) => n.to_string(),
            _ => x.exact.to_string(),
        };
        f.write_str(&component(&value.re))?;
        if self.kind().is_some_and(|k| k.repr.is_complex())
            || matches!(
                self.form,
                Form::Literal {
                    default: Repr::C64,
                    ..
                }
            )
        {
            let im = component(&value.im);
            write!(f, "{}{}i", if im.starts_with('-') { "" } else { "+" }, im)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
