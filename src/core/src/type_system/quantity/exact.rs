use super::*;

// Bound the allocation requested by a compact exponent before constructing
// an arbitrary-precision power. Exceeding this compiler resource budget must
// fail explicitly, never trigger fallback to a floating approximation.
const MAX_POWER_BITS: u64 = 1 << 24;

pub(super) fn checked_power(value: &BigRational, exponent: i32) -> Result<BigRational, String> {
    if value.is_zero() && exponent < 0 {
        return Err("negative power of zero".into());
    }
    let bits = value.numer().bits().max(value.denom().bits());
    if bits > 1 && bits.saturating_mul(u64::from(exponent.unsigned_abs())) > MAX_POWER_BITS {
        return Err("exact power exceeds compiler resource limit".into());
    }
    Ok(value.pow(exponent))
}

/// The exact value at the last required rounding point. An explicit sign
/// distinguishes floating zeroes, including underflow of a negative value.
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Real {
    pub exact: BigRational,
    pub negative_zero: bool,
}

impl Real {
    pub fn new(exact: BigRational, negative: bool) -> Self {
        Self {
            negative_zero: negative && exact.is_zero(),
            exact,
        }
    }

    pub fn from_float(value: f64) -> Result<Self, String> {
        let exact = BigRational::from_float(value).ok_or("non-finite floating input")?;
        Ok(Self::new(exact, value.is_sign_negative()))
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let negative = text.starts_with('-');
        let unsigned = text.strip_prefix(['-', '+']).unwrap_or(text);
        let (radix, digits) = match unsigned.get(..2) {
            Some("0d" | "0D") => (10, &unsigned[2..]),
            Some("0x" | "0X") => (16, &unsigned[2..]),
            Some("0o" | "0O") => (8, &unsigned[2..]),
            Some("0b" | "0B") => (2, &unsigned[2..]),
            _ => (10, unsigned),
        };
        for (i, _) in digits.match_indices('_') {
            if !digits[..i].ends_with(|c: char| c.is_digit(radix))
                || !digits[i + 1..].starts_with(|c: char| c.is_digit(radix))
            {
                return Err("a numeric separator must be between digits".into());
            }
        }
        let digits = digits.replace('_', "");
        let parse = |s: &str| {
            if !s.is_empty() && s.chars().all(|c| c.is_digit(radix)) {
                if let Some(n) = BigInt::parse_bytes(s.as_bytes(), radix) {
                    return Ok(n);
                }
            }
            Err(format!("invalid number {text}"))
        };
        let magnitude = if radix != 10 {
            BigRational::from_integer(parse(&digits)?)
        } else if let Some((n, d)) = digits.split_once('/') {
            let denominator = parse(d)?;
            if denominator.is_zero() {
                return Err("zero rational denominator".into());
            }
            BigRational::new(parse(n)?, denominator)
        } else {
            let (mantissa, exponent) = match digits.split_once(['e', 'E']) {
                None => (digits.as_str(), 0),
                Some((m, e)) => (m, e.parse::<i32>().map_err(|_| "invalid decimal exponent")?),
            };
            let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
            let value = parse(&format!("{whole}{fraction}"))?;
            let exponent = exponent
                .checked_sub(i32::try_from(fraction.len()).map_err(|_| "decimal too long")?)
                .ok_or("decimal exponent overflow")?;
            BigRational::from_integer(value)
                * checked_power(&BigRational::from_integer(10.into()), exponent)?
        };
        Ok(Self::new(
            if negative { -magnitude } else { magnitude },
            negative,
        ))
    }

    fn negative(&self) -> bool {
        self.negative_zero || self.exact.is_negative()
    }

    pub fn scale(&self, scale: &BigRational) -> Self {
        Self::new(&self.exact * scale, self.negative_zero)
    }

    pub fn as_float(&self) -> Option<f64> {
        if self.negative_zero {
            return Some(-0.0);
        }
        self.exact.to_f64().filter(|v| v.is_finite())
    }

    pub fn convert(&self, repr: Repr) -> Result<Self, String> {
        let value = match repr {
            Repr::F32 => self.round_binary(24, 127)?,
            Repr::F64 => self.round_binary(53, 1023)?,
            Repr::R64 => {
                if self.exact.numer().to_i64().is_none() || self.exact.denom().to_i64().is_none() {
                    return Err("reduced rational exceeds r64".into());
                }
                self.exact.clone()
            }
            _ => {
                let domain = repr.domain().ok_or("real component required")?;
                if !self.exact.is_integer() {
                    return Err(format!(
                        "fractional result cannot be stored as {}",
                        repr.name()
                    ));
                }
                if !domain.contains(self.exact.numer()) {
                    return Err(format!("integer overflow for {}", repr.name()));
                }
                self.exact.clone()
            }
        };
        Ok(Self::new(value, repr.is_float() && self.negative()))
    }

    /// Quantize directly on the destination lattice. Computing binary32
    /// through binary64 would double-round values just above a halfway point.
    fn round_binary(&self, precision: i64, max_exponent: i64) -> Result<BigRational, String> {
        if self.exact.is_zero() {
            return Ok(BigRational::zero());
        }
        let mut n = self.exact.numer().abs();
        let mut d = self.exact.denom().clone();
        let mut exponent = n.bits() as i64 - d.bits() as i64;
        let min_exponent = 1 - max_exponent;
        if exponent > max_exponent + 1 {
            return Err("floating overflow".into());
        }
        if exponent < min_exponent - precision {
            return Ok(BigRational::zero());
        }
        if (exponent >= 0 && n < (&d << exponent as usize))
            || (exponent < 0 && (&n << (-exponent) as usize) < d)
        {
            exponent -= 1;
        }
        let step = exponent.max(min_exponent) - (precision - 1);
        if step < 0 {
            n <<= (-step) as usize;
        } else {
            d <<= step as usize;
        }
        let mut q = &n / &d;
        let twice_remainder = (n % &d) << 1usize;
        if twice_remainder > d || (twice_remainder == d && q.bit(0)) {
            q += 1;
        }
        if q.bits() as i64 - 1 + step > max_exponent {
            return Err("floating overflow".into());
        }
        if self.negative() {
            q = -q;
        }
        if step < 0 {
            Ok(BigRational::new(q, BigInt::one() << (-step) as usize))
        } else {
            Ok(BigRational::from_integer(q << step as usize))
        }
    }

    pub fn negate(&self) -> Self {
        Self::new(-&self.exact, !self.negative_zero)
    }

    pub fn add(&self, rhs: &Self) -> Self {
        Self::new(
            &self.exact + &rhs.exact,
            self.negative_zero && rhs.negative_zero,
        )
    }

    pub fn multiply(&self, rhs: &Self) -> Self {
        Self::new(&self.exact * &rhs.exact, self.negative() ^ rhs.negative())
    }

    pub fn divide(&self, rhs: &Self) -> Result<Self, String> {
        if rhs.exact.is_zero() {
            return Err("division by zero".into());
        }
        Ok(Self::new(
            &self.exact / &rhs.exact,
            self.negative() ^ rhs.negative(),
        ))
    }

    pub fn power(&self, exponent: i32) -> Result<Self, String> {
        Ok(Self::new(
            checked_power(&self.exact, exponent)?,
            self.negative_zero && exponent % 2 != 0,
        ))
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Magnitude {
    pub re: Real,
    pub im: Real,
}

impl Magnitude {
    pub fn real(re: Real) -> Self {
        Self {
            re,
            im: Real::default(),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.re.exact.is_zero() && self.im.exact.is_zero()
    }

    pub fn scale(&self, factor: &BigRational) -> Self {
        Self {
            re: self.re.scale(factor),
            im: self.im.scale(factor),
        }
    }

    pub fn convert(&self, kind: &NumericKind) -> Result<Self, String> {
        let component = kind.repr.component();
        let re = self.re.convert(component)?;
        if let Some(interval) = &kind.interval {
            if !interval.contains(re.exact.numer()) {
                return Err(format!(
                    "value outside interval {}..={}",
                    interval.lo, interval.hi
                ));
            }
        }
        let im = if kind.repr.is_complex() {
            self.im.convert(component)?
        } else if self.im.exact.is_zero() {
            Real::default()
        } else {
            return Err("cannot discard a nonzero imaginary part".into());
        };
        Ok(Self { re, im })
    }

    pub fn negate(&self) -> Self {
        Self {
            re: self.re.negate(),
            im: self.im.negate(),
        }
    }

    pub fn power(&self, exponent: i32, repr: Repr) -> Result<Self, String> {
        if !repr.is_complex() {
            return self.re.power(exponent).map(Self::real);
        }
        let one = Self::real(Real::new(BigRational::one(), false));
        if exponent == 0 {
            return Ok(one);
        }
        let kind = NumericKind::scalar(repr);
        let mut base = if exponent < 0 {
            one.arithmetic("/", self, repr)?.convert(&kind)?
        } else {
            self.clone()
        };
        let mut result: Option<Self> = None;
        let mut n = exponent.unsigned_abs();
        loop {
            if n & 1 != 0 {
                result = Some(match result {
                    None => base.clone(),
                    Some(previous) => previous.arithmetic("*", &base, repr)?.convert(&kind)?,
                });
            }
            n >>= 1;
            if n == 0 {
                return Ok(result.unwrap());
            }
            base = base.arithmetic("*", &base, repr)?.convert(&kind)?;
        }
    }

    pub fn arithmetic(&self, op: &str, rhs: &Self, repr: Repr) -> Result<Self, String> {
        let (a, b, c, d) = (&self.re, &self.im, &rhs.re, &rhs.im);
        if matches!(op, "/" | "%")
            && repr.is_integer()
            && a.exact.is_integer()
            && c.exact.is_integer()
        {
            repr.check_division_pair(a.exact.numer(), c.exact.numer())?;
        }
        let primitive = |x: Real| {
            if repr.component().is_float() {
                x.convert(repr.component())
            } else {
                Ok(x)
            }
        };
        Ok(match op {
            "+" => Self {
                re: a.add(c),
                im: b.add(d),
            },
            "-" => Self {
                re: a.add(&c.negate()),
                im: b.add(&d.negate()),
            },
            "*" if !repr.is_complex() => Self::real(a.multiply(c)),
            "/" if !repr.is_complex() => {
                let quotient = a.divide(c)?;
                if repr.is_integer() {
                    Self::real(Real::new(quotient.exact.trunc(), false))
                } else {
                    Self::real(quotient)
                }
            }
            "%" if repr.is_integer() || repr.is_float() => {
                if c.exact.is_zero() {
                    return Err("remainder by zero".into());
                }
                // Remainder uses a quotient truncated toward zero. The exact
                // result has no zero sign, so retain the represented dividend's.
                Self::real(Real::new(
                    &a.exact % &c.exact,
                    repr.is_float() && a.negative(),
                ))
            }
            "*" => Self {
                re: primitive(a.multiply(c))?.add(&primitive(b.multiply(d))?.negate()),
                im: primitive(a.multiply(d))?.add(&primitive(b.multiply(c))?),
            },
            "/" => {
                let divisor = primitive(primitive(c.multiply(c))?.add(&primitive(d.multiply(d))?))?;
                Self {
                    re: primitive(primitive(a.multiply(c))?.add(&primitive(b.multiply(d))?))?
                        .divide(&divisor)?,
                    im: primitive(
                        primitive(b.multiply(c))?.add(&primitive(a.multiply(d))?.negate()),
                    )?
                    .divide(&divisor)?,
                }
            }
            _ => return Err(format!("unsupported numeric operation {op}")),
        })
    }
}
