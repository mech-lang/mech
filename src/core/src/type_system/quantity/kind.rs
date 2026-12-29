use super::*;
use crate::BuiltinScalarKind;
use crate::type_system::conversion::{
    implicit_scalar_allowed, integer_description, promoted_scalar,
};
#[cfg(feature = "no_std")]
use alloc::sync::Arc;
#[cfg(not(feature = "no_std"))]
use std::sync::Arc;

// Keep the exact complex representation out of the stable
// BuiltinScalarKind wire ordinals. All other names come from that registry.
macro_rules! representations {
    ($($kind:ident),+) => {
        #[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
        pub enum Repr { $($kind,)+ Cr64 }

        impl Repr {
            pub fn builtin(self) -> Option<BuiltinScalarKind> {
                match self {
                    $(Self::$kind => Some(BuiltinScalarKind::$kind),)+
                    Self::Cr64 => None,
                }
            }

            pub fn from_builtin(kind: BuiltinScalarKind) -> Option<Self> {
                match kind {
                    $(BuiltinScalarKind::$kind => Some(Self::$kind),)+
                    _ => None,
                }
            }

            pub fn parse(name: &str) -> Option<Self> {
                [$(Self::$kind,)+ Self::Cr64].into_iter().find(|r| r.name() == name)
            }
        }
    };
}
representations!(
    U8, U16, U32, U64, U128, I8, I16, I32, I64, I128, F32, F64, R64, C32, C64
);

impl Repr {
    pub fn name(self) -> &'static str {
        self.builtin()
            .map_or("cr64", BuiltinScalarKind::canonical_name)
    }

    pub fn component(self) -> Self {
        match self {
            Self::C32 => Self::F32,
            Self::C64 => Self::F64,
            Self::Cr64 => Self::R64,
            _ => self,
        }
    }

    pub fn is_complex(self) -> bool {
        self.component() != self
    }

    pub fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }

    pub fn is_integer(self) -> bool {
        self.integer().is_some()
    }

    fn integer(self) -> Option<(bool, u16)> {
        self.builtin().and_then(integer_description)
    }

    pub fn domain(self) -> Option<Bounds> {
        let (signed, width) = self.integer()?;
        let limit = BigInt::one() << (width - u16::from(signed));
        Some(Bounds::new(
            if signed { -&limit } else { BigInt::zero() },
            limit - 1,
        ))
    }

    /// Implicit calls require containment of the entire source domain,
    /// independently of the source value, scale, or interval.
    pub fn lossless_to(self, target: Self) -> bool {
        if self.is_complex() && !target.is_complex() {
            return false;
        }
        match (self.component().builtin(), target.component().builtin()) {
            (Some(a), Some(b)) => implicit_scalar_allowed(a, b),
            _ => false,
        }
    }

    pub fn promote(self, other: Self) -> Result<Self, BinaryError> {
        use Repr::*;
        let (a, b) = (self.component(), other.component());
        let result = a
            .builtin()
            .zip(b.builtin())
            .and_then(|(a, b)| promoted_scalar(a, b))
            .and_then(Self::from_builtin)
            .ok_or(BinaryError::NoPromotion {
                left: self,
                right: other,
            })?;
        if self.is_complex() || other.is_complex() {
            match result {
                R64 => Ok(Cr64),
                F32 => Ok(C32),
                F64 => Ok(C64),
                _ => Err("unsupported complex component".into()),
            }
        } else {
            Ok(result)
        }
    }
}

/// Dimensions use declaration identities, not the possibly renamed tokens at
/// the call site. A missing exponent means zero. Residual scale is kept until
/// the complete unit or value operation is known.
#[cfg_attr(feature = "serde", derive(Serialize))]
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Unit {
    // The empty map is represented without an allocation, even on first
    // use. Cloning a measured lane shares its immutable dimension table.
    #[cfg_attr(feature = "serde", serde(serialize_with = "serialize_dimensions"))]
    dimensions: Option<Arc<BTreeMap<String, i32>>>,
    scale: BigRational,
}

static NO_DIMENSIONS: BTreeMap<String, i32> = BTreeMap::new();

impl fmt::Debug for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Unit")
            .field("dimensions", self.dimensions())
            .field("scale", &self.scale)
            .finish()
    }
}

#[cfg(feature = "serde")]
fn serialize_dimensions<S: serde::Serializer>(
    dimensions: &Option<Arc<BTreeMap<String, i32>>>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serde::Serialize::serialize(dimensions.as_deref().unwrap_or(&NO_DIMENSIONS), serializer)
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Unit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            dimensions: BTreeMap<String, i32>,
            scale: BigRational,
        }
        let Wire { dimensions, scale } = Wire::deserialize(deserializer)?;
        if dimensions
            .iter()
            .any(|(name, &n)| name.is_empty() || name.contains(char::is_whitespace) || n == 0)
            || !scale.numer().is_positive()
            || !scale.denom().is_positive()
        {
            return Err(serde::de::Error::custom("invalid unit dimensions or scale"));
        }
        Ok(Self::from_parts(dimensions, scale.reduced()))
    }
}

impl Unit {
    fn from_parts(dimensions: BTreeMap<String, i32>, scale: BigRational) -> Self {
        Self {
            dimensions: (!dimensions.is_empty()).then(|| Arc::new(dimensions)),
            scale,
        }
    }

    pub fn one() -> Self {
        Self {
            dimensions: None,
            scale: BigRational::ONE,
        }
    }

    pub fn base(dimension: &str) -> Self {
        Self::from_parts(BTreeMap::from([(dimension.into(), 1)]), BigRational::ONE)
    }

    pub fn builtin(name: &str) -> Option<Self> {
        let (dimension, n, d) = match name {
            "1" => return Some(Self::one()),
            "m/s" => return Self::builtin("m")?.quotient(&Self::builtin("s")?).ok(),
            "m/s^2" => {
                return Self::builtin("m")?
                    .quotient(&Self::builtin("s")?.power(2).ok()?)
                    .ok();
            }
            "km/h" => return Self::builtin("km")?.quotient(&Self::builtin("h")?).ok(),
            "Hz" => return Self::builtin("s")?.power(-1).ok(),
            "N" => return Self::builtin("kg")?.product(&Self::builtin("m/s^2")?).ok(),
            "J" => return Self::builtin("N")?.product(&Self::builtin("m")?).ok(),
            "W" => return Self::builtin("J")?.quotient(&Self::builtin("s")?).ok(),
            "V" => return Self::builtin("W")?.quotient(&Self::builtin("A")?).ok(),
            "Ohm" | "Ω" => return Self::builtin("V")?.quotient(&Self::builtin("A")?).ok(),
            "m" => ("length", 1, 1),
            "mm" => ("length", 1, 1000),
            "cm" => ("length", 1, 100),
            "km" => ("length", 1000, 1),
            "in" => ("length", 127, 5000),
            "ft" => ("length", 381, 1250),
            "s" => ("time", 1, 1),
            "ms" => ("time", 1, 1000),
            "min" => ("time", 60, 1),
            "h" => ("time", 3600, 1),
            "kg" => ("mass", 1, 1),
            "g" => ("mass", 1, 1000),
            "K" => ("temperature", 1, 1),
            "A" => ("current", 1, 1),
            "mol" => ("amount", 1, 1),
            "cd" => ("luminous-intensity", 1, 1),
            _ => return None,
        };
        Some(Self {
            scale: BigRational::new(n.into(), d.into()),
            ..Self::base(dimension)
        })
    }

    pub fn scaled(&self, factor: &str) -> Result<Self, String> {
        let value = Real::parse(factor)?.exact;
        if !value.is_positive() {
            return Err("unit scale must be a positive rational".into());
        }
        Ok(Self {
            dimensions: self.dimensions.clone(),
            scale: &self.scale * value,
        })
    }

    pub fn dimensions(&self) -> &BTreeMap<String, i32> {
        self.dimensions.as_deref().unwrap_or(&NO_DIMENSIONS)
    }
    pub fn scale(&self) -> &BigRational {
        &self.scale
    }
    pub fn same_dimension(&self, rhs: &Self) -> bool {
        self.dimensions == rhs.dimensions
    }
    pub fn is_dimensionless(&self) -> bool {
        self.dimensions.is_none()
    }
    pub fn is_scalar(&self) -> bool {
        self.is_dimensionless() && self.scale.is_one()
    }
    pub fn reference(&self) -> Self {
        Self {
            dimensions: self.dimensions.clone(),
            scale: BigRational::ONE,
        }
    }

    fn combine(&self, rhs: &Self, divide: bool) -> Result<Self, String> {
        if rhs.is_scalar() {
            return Ok(self.clone());
        }
        if divide && self == rhs {
            return Ok(Self::one());
        }
        if !divide && self.is_scalar() {
            return Ok(rhs.clone());
        }
        let mut result = self.clone();
        if let Some(changes) = &rhs.dimensions {
            let dimensions = Arc::make_mut(result.dimensions.get_or_insert_with(Arc::default));
            for (key, n) in changes.iter() {
                let prior = dimensions.get(key).copied().unwrap_or(0);
                let next = if divide {
                    prior.checked_sub(*n)
                } else {
                    prior.checked_add(*n)
                }
                .ok_or("unit exponent overflow")?;
                if next == 0 {
                    dimensions.remove(key);
                } else {
                    dimensions.insert(key.clone(), next);
                }
            }
            if dimensions.is_empty() {
                result.dimensions = None;
            }
        }
        if !rhs.scale.is_one() {
            result.scale = if divide {
                &self.scale / &rhs.scale
            } else {
                &self.scale * &rhs.scale
            };
        }
        Ok(result)
    }

    pub fn product(&self, rhs: &Self) -> Result<Self, String> {
        self.combine(rhs, false)
    }
    pub fn quotient(&self, rhs: &Self) -> Result<Self, String> {
        self.combine(rhs, true)
    }

    pub fn power(&self, exponent: i32) -> Result<Self, String> {
        if exponent == 0 {
            return Ok(Self::one());
        }
        if exponent == 1 {
            return Ok(self.clone());
        }
        let dimensions = self
            .dimensions()
            .iter()
            .map(|(d, n)| {
                Ok((
                    d.clone(),
                    n.checked_mul(exponent).ok_or("unit exponent overflow")?,
                ))
            })
            .collect::<Result<_, String>>()?;
        Ok(Self::from_parts(
            dimensions,
            checked_power(&self.scale, exponent)?,
        ))
    }

    pub fn substitute(&self, symbol: &str, unit: &Unit) -> Result<Self, String> {
        let mut result = self.clone();
        if let Some(dimensions) = &mut result.dimensions
            && let Some(&n) = dimensions.get(symbol)
        {
            if dimensions.len() == 1 {
                result.dimensions = None;
            } else {
                Arc::make_mut(dimensions).remove(symbol);
            }
            result = result.product(&unit.power(n)?)?;
        }
        Ok(result)
    }
}

#[cfg_attr(feature = "serde", derive(Serialize))]
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct NumericKind {
    pub repr: Repr,
    pub unit: Unit,
    pub interval: Option<Bounds>,
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for NumericKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            repr: Repr,
            unit: Unit,
            interval: Option<Bounds>,
        }
        let Wire {
            repr,
            unit,
            interval,
        } = Wire::deserialize(deserializer)?;
        let kind = Self {
            repr,
            unit,
            interval,
        };
        kind.validate().map_err(serde::de::Error::custom)?;
        Ok(kind)
    }
}

impl NumericKind {
    /// A comparison requires a lossless common representation. It never
    /// converts either represented magnitude to the other unit.
    pub fn comparison_repr(&self, other: &Self) -> Result<Repr, BinaryError> {
        let repr = self.repr.promote(other.repr)?;
        if !self.unit.same_dimension(&other.unit) {
            return Err("cannot compare different dimensions".into());
        }
        Ok(repr)
    }

    pub fn new(repr: Repr, unit: Unit) -> Result<Self, String> {
        let result = Self {
            repr,
            unit,
            interval: None,
        };
        result.validate()?;
        Ok(result)
    }

    pub fn scalar(repr: Repr) -> Self {
        Self {
            repr,
            unit: Unit::one(),
            interval: None,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.unit.is_dimensionless() && !self.unit.is_scalar() {
            return Err("a dimensionless scale requires a magnitude".into());
        }
        if self.interval.is_some() && !self.repr.is_integer() {
            return Err("only integers admit intervals".into());
        }
        Ok(())
    }

    pub fn bounds(&self) -> Option<Bounds> {
        let domain = self.repr.domain()?;
        Some(match &self.interval {
            None => domain,
            Some(interval) => domain.intersect(interval),
        })
    }
}
