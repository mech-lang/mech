use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Evaluation {
    Checked,
    IeeeIntermediates,
    Backend,
}

/// Promotion fails for the complete pair of representations, regardless
/// of their current values. Keep the operand order for source diagnostics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BinaryError {
    NoPromotion { left: Repr, right: Repr },
    Invalid(String),
}

impl From<&str> for BinaryError {
    fn from(message: &str) -> Self {
        Self::Invalid(message.into())
    }
}

impl From<String> for BinaryError {
    fn from(message: String) -> Self {
        Self::Invalid(message)
    }
}

impl fmt::Display for BinaryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPromotion { left, right } => write!(
                f,
                "no lossless promotion for {} and {}",
                left.name(),
                right.name()
            ),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl core::error::Error for BinaryError {}

impl From<BinaryError> for String {
    fn from(error: BinaryError) -> Self {
        match error {
            BinaryError::Invalid(message) => message,
            _ => error.to_string(),
        }
    }
}

/// An operation is offloadable only after literal typing, promotion and
/// conversion to the arithmetic unit. Exact cancellation stays indivisible.
pub enum BinaryPlan {
    Evaluated(Number),
    Float {
        kind: NumericKind,
        left: f64,
        right: f64,
    },
}

/// Work on a represented magnitude before the primitive operates. Scaling
/// converts directly to the arithmetic unit and representation. Promotion
/// changes only the representation and must preserve the input unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandStep {
    Keep,
    Promote(Repr),
    Scale,
    /// A scalar integer whose value determines the result unit. Keep its
    /// edge in the original representation, independent of the base.
    FixedExponent(i32),
}

impl OperandStep {
    fn required(op: &str, kind: &NumericKind, result: &NumericKind, cancel_scale: bool) -> Self {
        if matches!(op, "+" | "-" | "%") && kind.unit != result.unit {
            Self::Scale
        } else if cancel_scale
            || (op == "/" && result.repr == Repr::R64)
            || kind.repr == result.repr
        {
            // Exact ratios and scaled products consume the represented inputs.
            Self::Keep
        } else {
            Self::Promote(result.repr)
        }
    }

    /// Target at the operand boundary. A pure promotion keeps the input
    /// scale, even if the subsequent product cancels that dimension.
    pub fn target(self, source: &NumericKind, result: &NumericKind) -> Result<NumericKind, String> {
        match self {
            Self::Keep | Self::FixedExponent(_) => Ok(source.clone()),
            Self::Promote(repr) => NumericKind::new(repr, source.unit.clone()),
            Self::Scale => Ok(result.clone()),
        }
    }
}

/// Semantic decisions that must survive lowering. The left and right
/// magnitudes have their own rounding points. A residual scale belongs
/// to the *operation*, before its result is rounded or checked for fit.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedBinary<T> {
    pub left: Number,
    pub right: Number,
    pub steps: [OperandStep; 2],
    pub residual: Unit,
    pub result: T,
}

impl<T> ResolvedBinary<T> {
    fn map<U>(self, f: impl FnOnce(T) -> U) -> ResolvedBinary<U> {
        ResolvedBinary {
            left: self.left,
            right: self.right,
            steps: self.steps,
            residual: self.residual,
            result: f(self.result),
        }
    }
}

// These operations combine integer magnitudes with an exact ratio and
// check the reduced result. Neither input has to fit r64 on its own.
fn exact_integer_ratio(op: &str, a: &NumericKind, b: &NumericKind, cancelled: bool) -> bool {
    a.repr.is_integer()
        && b.repr.is_integer()
        && (cancelled
            || match op {
                "+" | "-" => a.unit != b.unit,
                "/" => !a.unit.is_scalar() || !b.unit.is_scalar(),
                _ => false,
            })
}

impl ResolvedBinary<Number> {
    /// Check the connections between an occurrence's resolved ports. This
    /// uses only the recorded representations and units, never magnitudes,
    /// promotion search, the enclosing context or an overload table.
    pub fn validate_ports(&self, op: &str) -> Result<(), String> {
        let a = self.left.kind().ok_or("unresolved left operand")?;
        let b = self.right.kind().ok_or("unresolved right operand")?;
        let result = self.result.kind().ok_or("unresolved arithmetic result")?;
        if let [OperandStep::Keep, OperandStep::FixedExponent(n)] = self.steps {
            if op != "^"
                || !self.residual.is_scalar()
                || self.right.fixed_exponent()? != n
                || *result != a.raised(n)?
            {
                return Err("inconsistent fixed power".into());
            }
            return Ok(());
        }
        let unit = match op {
            "^" if a.unit.is_scalar() && b.unit.is_scalar() => Unit::one(),
            "+" | "-"
                if a.unit.same_dimension(&result.unit) && b.unit.same_dimension(&result.unit) =>
            {
                result.unit.clone()
            }
            "%" if a.unit == b.unit => a.unit.clone(),
            "*" => a.unit.product(&b.unit)?,
            "/" => a.unit.quotient(&b.unit)?,
            _ => return Err("incompatible arithmetic ports".into()),
        };
        let cancelled = unit.is_dimensionless() && !unit.is_scalar();
        if !(if cancelled {
            result.unit.is_scalar() && self.residual == unit
        } else {
            self.residual.is_scalar() && result.unit == unit
        }) {
            return Err("incorrect residual scale".into());
        }
        if self.steps != [a, b].map(|kind| OperandStep::required(op, kind, result, cancelled)) {
            return Err("inconsistent operand conversion".into());
        }
        // A step can agree with a forged result kind and still narrow an
        // operand. Check the recorded ports even for Scale and Keep.
        let valid = if exact_integer_ratio(op, a, b, cancelled) {
            result.repr == Repr::R64
        } else {
            a.repr.lossless_to(result.repr) && b.repr.lossless_to(result.repr)
        };
        if !valid {
            return Err("incompatible arithmetic representations".into());
        }
        Ok(())
    }
}

impl Repr {
    fn raised(self, n: i32) -> Self {
        if n < 0 && self.is_integer() {
            Repr::R64
        } else {
            self
        }
    }
}

impl NumericKind {
    /// A unary minus preserves representation and unit. For integers the
    /// successful result domain excludes overflow of the signed minimum.
    pub fn negated(&self) -> Result<Self, String> {
        let mut kind = self.clone();
        if let Some(bounds) = kind.bounds() {
            if kind.repr.domain().is_some_and(|d| d.lo.is_zero()) {
                return Err("cannot negate an unsigned integer".into());
            }
            kind.interval = Some(bounds.negate().checked(kind.repr)?);
        }
        Ok(kind)
    }

    fn raised(&self, n: i32) -> Result<Self, String> {
        NumericKind::new(self.repr.raised(n), self.unit.power(n)?)
    }
}

impl Number {
    pub fn negate(&self) -> Result<Self, String> {
        let value = self.value.as_ref().map(|v| match &self.form {
            Form::Literal {
                default: Repr::C64, ..
            } => Magnitude {
                // An imaginary-only spelling still has an implicit +0.
                re: if v.re == Real::default() {
                    Real::default()
                } else {
                    v.re.negate()
                },
                im: v.im.negate(),
            },
            Form::Literal { .. } => Magnitude::real(v.re.negate()),
            Form::Typed(_) => v.negate(),
        });
        let Some(kind) = self.kind() else {
            return Ok(Self {
                form: self.form.clone(),
                value,
            });
        };
        Self::checked(kind.negated()?, value)
    }

    /// Resolve open peers before promotion. Only untyped zero can inherit a
    /// peer unit, and only when the operation demands matching dimensions.
    pub fn operands(
        &self,
        rhs: &Self,
        expected: Option<&NumericKind>,
        op: &str,
    ) -> Result<(Self, Self), String> {
        let matching = !matches!(op, "*" | "/");
        // An integer spelling may take its open peer's default without
        // first becoming a fixed i64 (which would preclude f64 promotion).
        let common = match (&self.form, &rhs.form) {
            (Form::Literal { default: a, .. }, Form::Literal { default: b, .. }) => {
                match (*a, *b) {
                    (Repr::I64, Repr::I64) => None,
                    (Repr::I64, r) | (r, Repr::I64) => Some(NumericKind::scalar(r)),
                    _ => None,
                }
            }
            _ => None,
        };
        let hint = self.kind().or(rhs.kind()).or(expected).or(common.as_ref());
        let resolve = |x: &Self, other: &Self| {
            // Resolve the two scales before converting either open float.
            // Comparisons instead round each literal in its own unit.
            if matches!(op, "+" | "-")
                && x.is_open()
                && let (Some(unit), Some(peer)) = (x.unit(), other.unit())
                && unit != peer
                && unit.same_dimension(peer)
            {
                let mut kind = x.resolved_kind(hint)?;
                if kind.repr.component().is_float() {
                    kind.unit = expected
                        .filter(|k| k.unit.same_dimension(unit))
                        .map_or_else(|| unit.reference(), |k| k.unit.clone());
                    return x.convert(&kind, Destination::Operand);
                }
            }
            let mut n = x.resolve(hint)?;
            if matching
                && x.unit().is_none()
                && x.is_zero()
                && let Some(unit) = other.unit()
                && let Form::Typed(kind) = &mut n.form
            {
                kind.unit = unit.clone();
            }
            Ok::<_, String>(n)
        };
        match (resolve(self, rhs), resolve(rhs, self)) {
            (Ok(a), Ok(b)) => Ok((a, b)),
            _ if self.is_open() && rhs.is_open() && expected.is_some() => {
                self.operands(rhs, None, op)
            }
            (Err(e), _) | (_, Err(e)) => Err(e),
        }
    }

    /// A canonical dimensional key without a storage-width limit. Comparison
    /// and hashing use exact represented components in reference units.
    pub fn comparison_key(&self) -> Option<(Unit, BigRational, BigRational)> {
        let unit = &self.kind()?.unit;
        let [real, imaginary] = self.exact_components(unit.scale())?;
        Some((unit.reference(), real, imaginary))
    }

    fn exact_components(&self, factor: &BigRational) -> Option<[BigRational; 2]> {
        let value = self.value.as_ref()?.scale(factor);
        Some([value.re.exact, value.im.exact])
    }

    /// The same reduced components after lowering the unit to a ratio.
    /// No target representation or intermediate float enters equality.
    pub fn represented_key(&self, (n, d): (u64, u64)) -> Option<[BigRational; 2]> {
        if n == 0 || d == 0 {
            return None;
        }
        self.exact_components(&BigRational::new(n.into(), d.into()))
    }

    pub fn compare(&self, op: &str, rhs: &Self) -> Result<Option<bool>, String> {
        Ok(self.resolve_comparison(op, rhs)?.result)
    }

    pub fn resolve_comparison(
        &self,
        op: &str,
        rhs: &Self,
    ) -> Result<ResolvedBinary<Option<bool>>, BinaryError> {
        let (left, right) = self.operands(rhs, None, op)?;
        let (a, b) = (left.kind().unwrap(), right.kind().unwrap());
        let repr = a.comparison_repr(b)?;
        if repr.is_complex() && !matches!(op, "==" | "=" | "!=" | "≠") {
            return Err("complex values admit equality only".into());
        }
        if !matches!(
            op,
            "==" | "=" | "!=" | "≠" | "<" | "<=" | "≤" | ">" | ">=" | "≥"
        ) {
            return Err(format!("unknown comparison {op}").into());
        }
        let result = left
            .comparison_key()
            .zip(right.comparison_key())
            .map(|(x, y)| match op {
                "=" | "==" => x == y,
                "!=" | "≠" => x != y,
                "<" => x < y,
                "<=" | "≤" => x <= y,
                ">" => x > y,
                ">=" | "≥" => x >= y,
                _ => unreachable!(),
            });
        Ok(ResolvedBinary {
            left,
            right,
            // Comparison uses exact represented magnitudes.
            steps: [OperandStep::Keep; 2],
            residual: Unit::one(),
            result,
        })
    }

    /// Supply expected only at a directly receiving boundary, never to a
    /// nested sum, call argument, subject or guard.
    pub fn binary(
        &self,
        op: &str,
        rhs: &Self,
        expected: Option<&NumericKind>,
    ) -> Result<Self, String> {
        Ok(self.resolve_binary(op, rhs, expected)?.result)
    }

    /// Resolve the operands and result together for a binary arithmetic edge.
    /// Exponentiation has a distinct fixed exponent contract.
    pub fn resolve_binary(
        &self,
        op: &str,
        rhs: &Self,
        expected: Option<&NumericKind>,
    ) -> Result<ResolvedBinary<Number>, BinaryError> {
        self.resolve_binary_with_intermediates(op, rhs, expected, false)
    }

    /// Keep an exceptional binary64 intermediate in the executable graph.
    /// Literals, conversions and stored constants retain the finite domain.
    pub fn resolve_binary_with_intermediates(
        &self,
        op: &str,
        rhs: &Self,
        expected: Option<&NumericKind>,
        ieee: bool,
    ) -> Result<ResolvedBinary<Number>, BinaryError> {
        let evaluation = if ieee {
            Evaluation::IeeeIntermediates
        } else {
            Evaluation::Checked
        };
        Ok(self
            .plan_binary(op, rhs, expected, evaluation)?
            .map(|plan| match plan {
                BinaryPlan::Evaluated(value) => value,
                BinaryPlan::Float { .. } => unreachable!("no backend requested"),
            }))
    }

    /// Specialize integer multiplication by one unit, in either order.
    /// Both operands must already be concrete. The equal representations
    /// preclude promotion, and the scalar operand cannot cancel a scale.
    /// A unit factor with no refinement contributes [1, 1] to multiplication,
    /// so the product has exactly the scalar operand's inferred bounds.
    pub fn unit_product(&self, rhs: &Self) -> Option<Self> {
        let (a, b) = (self.kind()?, rhs.kind()?);
        if a.repr != b.repr || !a.repr.is_integer() {
            return None;
        }
        let (scalar, factor, dimension) = if a.unit.is_scalar() {
            (self, rhs, b)
        } else if b.unit.is_scalar() {
            (rhs, self, a)
        } else {
            return None;
        };
        if !scalar.is_known()
            || dimension.unit.is_dimensionless()
            || dimension.interval.is_some()
            || factor.as_u64() != Some(1)
        {
            return None;
        }
        let mut kind = dimension.clone();
        kind.interval = scalar.operand_bounds();
        Some(Self {
            form: Form::Typed(kind),
            value: scalar.value.clone(),
        })
    }

    /// Prepare one primitive. The result kind remains authoritative when
    /// converting the returned physical lane back to a checked value.
    pub fn prepare_binary(
        &self,
        op: &str,
        rhs: &Self,
        expected: Option<&NumericKind>,
    ) -> Result<BinaryPlan, String> {
        Ok(self
            .plan_binary(op, rhs, expected, Evaluation::Backend)?
            .result)
    }

    pub fn from_float_lane(kind: NumericKind, lane: f64) -> Result<Self, String> {
        if !kind.repr.is_float() || (kind.repr == Repr::F32 && f64::from(lane as f32) != lane) {
            return Err("invalid represented floating lane".into());
        }
        Self::checked(kind, Some(Magnitude::real(Real::from_float(lane)?)))
    }

    fn plan_binary(
        &self,
        op: &str,
        rhs: &Self,
        expected: Option<&NumericKind>,
        evaluation: Evaluation,
    ) -> Result<ResolvedBinary<BinaryPlan>, BinaryError> {
        if op == "^" {
            return self.plan_power(rhs, expected);
        }
        let (left, right) = self.operands(rhs, expected, op)?;
        let (a, b) = (left.kind().unwrap(), right.kind().unwrap());
        if op == "%" {
            let compatible = super::super::scheme::MODULUS_DOMAINS
                .into_iter()
                .any(|domain| {
                    [a, b].iter().all(|kind| {
                        kind.repr
                            .builtin()
                            .is_some_and(|repr| repr.satisfies(domain))
                    })
                });
            if !compatible {
                return Err("remainder requires two integers or two floating operands".into());
            }
            if a.unit != b.unit {
                return Err("remainder requires matching units at the same scale".into());
            }
        }
        let promoted = a.repr.promote(b.repr)?;
        let unit = match op {
            "+" | "-" | "%" => {
                if !a.unit.same_dimension(&b.unit) {
                    return Err("arithmetic requires matching dimensions".into());
                }
                Ok(if a.unit == b.unit {
                    a.unit.clone()
                } else {
                    expected
                        .filter(|k| k.unit.same_dimension(&a.unit))
                        .map(|k| k.unit.clone())
                        .unwrap_or_else(|| a.unit.reference())
                })
            }
            "*" => a.unit.product(&b.unit),
            "/" => a.unit.quotient(&b.unit),
            _ => return Err(format!("unknown numeric operation {op}").into()),
        };
        // A dimensioned f64 can use the same arithmetic as a scalar. A
        // residual scale (e.g. m / cm) requires a checked conversion.
        let cancel_scale = unit
            .as_ref()
            .is_ok_and(|u| u.is_dimensionless() && !u.is_scalar());
        let ieee = evaluation == Evaluation::IeeeIntermediates
            && promoted == Repr::F64
            && matches!(op, "+" | "-" | "*" | "/")
            && !cancel_scale;
        if !ieee && matches!(op, "/" | "%") {
            if right.is_zero() || b.bounds().is_some_and(|r| r.lo.is_zero() && r.hi.is_zero()) {
                return Err("division by zero".into());
            }
        }
        let unit = unit?;
        let repr = if exact_integer_ratio(op, a, b, cancel_scale) {
            Repr::R64
        } else {
            promoted
        };
        let mut result = NumericKind::new(
            repr,
            if cancel_scale {
                Unit::one()
            } else {
                unit.clone()
            },
        )?;
        if repr.is_integer() {
            let x = left.operand_bounds().unwrap();
            let y = right.operand_bounds().unwrap();
            result.interval = Some(x.binary(op, &y, repr)?);
        }

        let steps = [a, b].map(|kind| OperandStep::required(op, kind, &result, cancel_scale));
        let operand = |source: &Self,
                       kind: &NumericKind,
                       step: OperandStep|
         -> Result<Option<Magnitude>, String> {
            let Some(v) = &source.value else {
                return Ok(None);
            };
            if step == OperandStep::Scale {
                let scaled = v.scale(&(kind.unit.scale() / unit.scale()));
                if repr.component().is_float() {
                    return Ok(Some(scaled.convert(&result)?));
                }
                Ok(Some(scaled))
            } else {
                Ok(Some(v.clone()))
            }
        };
        let value = match (operand(&left, a, steps[0])?, operand(&right, b, steps[1])?) {
            (Some(_), Some(_)) if ieee && op == "/" && right.is_zero() => None,
            (Some(x), Some(y)) => {
                if evaluation == Evaluation::Backend && repr.is_float() && !cancel_scale {
                    return Ok(ResolvedBinary {
                        left,
                        right,
                        steps,
                        residual: Unit::one(),
                        result: BinaryPlan::Float {
                            kind: result,
                            left: x.re.as_float().ok_or("nonfinite left operand")?,
                            right: y.re.as_float().ok_or("nonfinite right operand")?,
                        },
                    });
                }
                let z = x.arithmetic(op, &y, repr)?;
                if ieee && z.re.as_float().is_none() {
                    None
                } else if cancel_scale {
                    Some(z.scale(unit.scale()))
                } else {
                    Some(z)
                }
            }
            _ => None,
        };
        Ok(ResolvedBinary {
            left,
            right,
            steps,
            residual: if cancel_scale { unit } else { Unit::one() },
            result: BinaryPlan::Evaluated(Self::checked(result, value)?),
        })
    }

    fn fixed_exponent(&self) -> Result<i32, String> {
        if !self
            .kind()
            .is_some_and(|k| k.unit.is_scalar() && k.repr.is_integer())
        {
            return Err("an integer exponent is required".into());
        }
        self.as_integer()
            .and_then(ToPrimitive::to_i32)
            .ok_or_else(|| "a fixed integer exponent is required".into())
    }

    fn plan_power(
        &self,
        rhs: &Self,
        expected: Option<&NumericKind>,
    ) -> Result<ResolvedBinary<BinaryPlan>, BinaryError> {
        if rhs.unit().is_some_and(|unit| !unit.is_scalar()) {
            return Err("an integer exponent is required".into());
        }
        let integer = match &rhs.form {
            Form::Literal { default, .. } => !default.is_complex() && rhs.as_integer().is_some(),
            Form::Typed(kind) => kind.repr.is_integer() && rhs.is_known(),
        };
        if integer || self.unit().is_some_and(|unit| !unit.is_scalar()) {
            // The exponent is a size-like operand. Neither operand sets the
            // other's representation. Check the power before any final store.
            let right = rhs.resolve(Some(&NumericKind::scalar(Repr::I64)))?;
            let n = right.fixed_exponent()?;
            let left = self.resolve(expected)?;
            let kind = left.kind().unwrap().raised(n)?;
            let catalog = kind.unit.is_scalar()
                && left.kind().unwrap().unit.is_scalar()
                && kind.repr.is_float()
                && rhs.is_open();
            let result = left.power_magnitude(n, kind)?;
            // An open exponent of a plain float may stay on the catalog
            // operation. Preserve closed-mask evaluation and native kernels,
            // but never silently round an exponent (even/odd affects sign).
            if catalog {
                let right = rhs.resolve(result.kind())?;
                if right.as_integer() == rhs.as_integer() {
                    return Ok(ResolvedBinary {
                        left,
                        right,
                        steps: [OperandStep::Keep; 2],
                        residual: Unit::one(),
                        result: BinaryPlan::Evaluated(result),
                    });
                }
            }
            return Ok(ResolvedBinary {
                left,
                right,
                steps: [OperandStep::Keep, OperandStep::FixedExponent(n)],
                residual: Unit::one(),
                result: BinaryPlan::Evaluated(result),
            });
        }

        // Dimensionless powers with a live or nonintegral exponent retain
        // math/pow's domain. Do not manufacture integer evidence by rounding
        // the exponent. The catalog primitive evaluates and checks the result.
        let (left, right) = self.operands(rhs, expected, "^")?;
        let (a, b) = (left.kind().unwrap(), right.kind().unwrap());
        let result = NumericKind::scalar(a.repr.promote(b.repr)?);
        let steps = [a, b].map(|k| OperandStep::required("^", k, &result, false));
        Ok(ResolvedBinary {
            left,
            right,
            steps,
            residual: Unit::one(),
            result: BinaryPlan::Evaluated(Self::unknown(result)),
        })
    }

    fn power_magnitude(&self, n: i32, kind: NumericKind) -> Result<Self, String> {
        let value = self
            .value
            .as_ref()
            .map(|v| v.power(n, kind.repr))
            .transpose()?;
        Self::checked(kind, value)
    }

    /// Apply an integer power to a represented lane. Unit exponents and
    /// scales have already been raised by the compiler.
    pub fn represented_power(&self, n: i32, repr: Repr) -> Result<Self, String> {
        let base = self.kind().ok_or("unresolved power base")?;
        if base.repr.raised(n) != repr || !self.is_known() {
            return Err("invalid power output representation".into());
        }
        self.power_magnitude(n, NumericKind::scalar(repr))
    }

    /// Execute already resolved operands. The only scale here is the
    /// residual ratio after unit cancellation, applied before rounding.
    /// No literal resolution, promotion or call checking occurs at runtime.
    pub fn represented_binary(
        &self,
        op: &str,
        rhs: &Self,
        repr: Repr,
        ratio: (u64, u64),
    ) -> Result<Self, String> {
        let a = self.value.as_ref().ok_or("missing left magnitude")?;
        let b = rhs.value.as_ref().ok_or("missing right magnitude")?;
        Self::finish_magnitude(a.arithmetic(op, b, repr)?, repr, ratio)
    }

    pub fn represented_scale(&self, repr: Repr, ratio: (u64, u64)) -> Result<Self, String> {
        Self::finish_magnitude(self.value.clone().ok_or("missing magnitude")?, repr, ratio)
    }

    fn finish_magnitude(value: Magnitude, repr: Repr, (n, d): (u64, u64)) -> Result<Self, String> {
        if n == 0 || d == 0 {
            return Err("expected a positive unit scale".into());
        }
        let scaled = if n == d {
            value
        } else {
            value.scale(&BigRational::new(n.into(), d.into()))
        };
        Self::checked(NumericKind::scalar(repr), Some(scaled))
    }

    /// Compare both represented components without a scaling round trip.
    pub fn represented_equal(&self, rhs: &Self, (n, d): (u64, u64)) -> Option<bool> {
        let [real, imaginary] = self.represented_key((n, d))?;
        let b = rhs.value.as_ref()?;
        Some(real == b.re.exact && imaginary == b.im.exact)
    }

    pub fn complex(real: &Self, imaginary: &Self, dest: &NumericKind) -> Result<Self, String> {
        if !dest.repr.is_complex() {
            return Err("expected a complex destination".into());
        }
        let component = NumericKind::new(dest.repr.component(), dest.unit.clone())?;
        let re = real.convert(&component, Destination::Initializer)?;
        let im = imaginary.convert(&component, Destination::Initializer)?;
        let value = re
            .value
            .zip(im.value)
            .map(|(r, i)| Magnitude { re: r.re, im: i.re });
        Self::checked(dest.clone(), value)
    }

    fn component(&self, imaginary: bool) -> Result<Self, String> {
        let kind = self.kind().ok_or("expected a typed number")?;
        let result = NumericKind::new(kind.repr.component(), kind.unit.clone())?;
        let value = self.value.as_ref().map(|v| {
            Magnitude::real(if imaginary {
                v.im.clone()
            } else {
                v.re.clone()
            })
        });
        Self::checked(result, value)
    }

    pub fn real(&self) -> Result<Self, String> {
        self.component(false)
    }
    pub fn imag(&self) -> Result<Self, String> {
        self.component(true)
    }

    pub fn conj(&self) -> Result<Self, String> {
        let kind = self.kind().ok_or("expected a typed number")?;
        let value = self.value.as_ref().map(|v| Magnitude {
            re: v.re.clone(),
            im: v.im.negate(),
        });
        Self::checked(kind.clone(), value)
    }

    pub fn abs2(&self) -> Result<Self, String> {
        let kind = self.kind().ok_or("abs2 requires a typed number")?;
        let result = NumericKind::new(kind.repr.component(), kind.unit.power(2)?)?;
        let value = self
            .value
            .as_ref()
            .map(|v| {
                let square = |part: &Real| {
                    let x = part.multiply(part);
                    if result.repr.is_float() {
                        x.convert(result.repr)
                    } else {
                        Ok(x)
                    }
                };
                Ok::<_, String>(Magnitude::real(square(&v.re)?.add(&square(&v.im)?)))
            })
            .transpose()?;
        Self::checked(result, value)
    }
}
