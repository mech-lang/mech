//! Backends receive homogeneous, resolved operands after admission and
//! scaling. No backend can select a representation, unit or rounding site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloatOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Clone, Copy, Debug)]
pub enum FloatSlice<'a> {
    F32(&'a [f32]),
    F64(&'a [f64]),
}

#[derive(Debug, PartialEq)]
pub enum FloatOutput {
    F32(Vec<f32>),
    F64(Vec<f64>),
}

/// Execute exactly one primitive on equally shaped vectors. Return None
/// only if the backend cannot implement the operation with Mech semantics.
/// Errors after admission abort the turn, including device failures.
pub trait NumericBackend {
    fn name(&self) -> &'static str;
    /// Cumulative completed device readbacks and host wall times for
    /// dispatch and readback. Synchronous CPU kernels have no device.
    fn device_work(&self) -> (usize, core::time::Duration, core::time::Duration) {
        Default::default()
    }
    fn execute(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
    ) -> Result<Option<FloatOutput>, String>;
}

use super::{Data, Frame, Kind, Size, Value};
#[cfg(test)]
use mech_core::type_system::quantity::BinaryPlan;

/// Independent type-directed choices. These affect execution only, after
/// checking. They do not alter backend selection or the kernel policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Optimizations {
    /// Reuse checked values of closed, immutable initializers at activation.
    pub folding: bool,
    /// Multiplying a stored integer scalar by one unit of the same
    /// representation preserves its magnitude and interval.
    pub tagging: bool,
    /// A guarded comprehension appends at most once per source element.
    pub capacity: bool,
    /// Retained numeric matrices can share immutable snapshots.
    pub history: bool,
    /// A verified finite write bound can size the intent queue.
    pub staging: bool,
    /// A homogeneous row can share a resolved arithmetic plan.
    pub lanes: bool,
}

impl Optimizations {
    pub const ALL: Self = Self {
        folding: true,
        tagging: true,
        capacity: true,
        history: true,
        staging: true,
        lanes: true,
    };
    pub const NONE: Self = Self {
        folding: false,
        tagging: false,
        capacity: false,
        history: false,
        staging: false,
        lanes: false,
    };
}

impl Default for Optimizations {
    fn default() -> Self {
        Self::ALL
    }
}

#[cfg(test)]
/// The first lane's plan is valid for every subsequent lane only when
/// every varying input is already stored in the result representation
/// and unit. Check the actual shape and lanes again on every invocation.
fn share_float_plan(x: &Value, op: &str, y: &Value, output: &Kind, n: usize) -> bool {
    let Kind::Matrix(element, axes) = output else {
        return false;
    };
    let Kind::Numeric(result) = &**element else {
        return false;
    };
    let extent = axes.iter().try_fold(1usize, |size, axis| {
        let Size::Fixed(width) = axis else {
            return None;
        };
        size.checked_mul(usize::try_from(*width).ok()?)
    });
    if n < 2 || extent != Some(n) || !result.repr.is_float() || result.interval.is_some() {
        return false;
    }
    let matrix = |v: &Value| {
        &v.kind == output
            && v.items().is_some_and(|items| {
                items.len() == n
                    && items.iter().all(|item| {
                        item.number()
                            .is_some_and(|a| a.kind() == Some(result) && a.is_known())
                    })
            })
    };
    let scalar = |v: &Value| {
        v.number().is_some_and(|a| {
            a.unit().is_none_or(|u| u.is_scalar())
                && a.kind()
                    .is_none_or(|k| k.repr == result.repr && k.interval.is_none())
        })
    };
    match op {
        "+" | "-" => &y.kind == output && matrix(x) && matrix(y),
        "*" => (scalar(x) && matrix(y)) || (scalar(y) && matrix(x)),
        _ => false,
    }
}

impl Frame<'_> {
    pub(super) fn matrix_binary(
        &mut self,
        x: &Value,
        op: &str,
        y: &Value,
        dest: Option<&Kind>,
        record: Option<&mut Option<super::CheckedOperation>>,
    ) -> super::Result<Value> {
        let matrix = |v: &Value| match &v.kind {
            Kind::Matrix(k, axes) => Some((Value::unknown(k), axes.clone())),
            _ => None,
        };
        let (a, b, axes) = match (matrix(x), matrix(y)) {
            (Some((a, axes)), Some((b, other))) => {
                if !axes.is_empty()
                    && !other.is_empty()
                    && (axes.len() != other.len()
                        || axes
                            .iter()
                            .zip(&other)
                            .any(|(a, b)| matches!((a,b),(Size::Fixed(m),Size::Fixed(n)) if m!=n)))
                {
                    return Err("different matrix shapes".into());
                }
                if axes != other {
                    self.flow.may_fail = true;
                }
                (a, b, axes)
            }
            (Some((a, axes)), None) if y.number().is_some() => (a, y.clone(), axes),
            (None, Some((b, axes))) if x.number().is_some() => (x.clone(), b, axes),
            _ => return Err("expected a numeric scalar or matrix".into()),
        };
        let target = match dest {
            Some(Kind::Matrix(element, _)) => Some(element.as_ref()),
            _ => None,
        };
        let element = self.binary_with_plan(&a, op, &b, target, record)?.kind;
        let kind = Kind::Matrix(Box::new(element), axes);
        if (matches!(x.kind, Kind::Matrix(..)) && x.items().is_none())
            || (matches!(y.kind, Kind::Matrix(..)) && y.items().is_none())
        {
            return Ok(Value::unknown(&kind));
        }
        let n = x
            .items()
            .or_else(|| y.items())
            .ok_or("missing matrix elements")?
            .len();
        if y.items().is_some_and(|xs| xs.len() != n) {
            return Err("different matrix lengths".into());
        }
        let pair = |i: usize| {
            (
                x.items().map_or(x, |xs| &xs[i]),
                y.items().map_or(y, |ys| &ys[i]),
            )
        };
        #[cfg(test)]
        if let Some(program) = self.program
            && program.backend.is_some()
            && matches!(op, "+" | "-" | "*" | "/")
            && let Kind::Matrix(k, _) = &kind
            && let Kind::Numeric(result) = &**k
            && result.repr.is_float()
            && n != 0
        {
            // All lanes are already evaluated, with no effects interleaved.
            // Batch only independent operations at this one rounding point.
            let mut left = Vec::with_capacity(n);
            let mut right = Vec::with_capacity(n);
            let shared = program.optimizations.lanes && share_float_plan(x, op, y, &kind, n);
            let mut plans = 0;
            let mut hoisted = 0;
            for i in 0..n {
                let (u, v) = pair(i);
                let (Some(u), Some(v)) = (u.number(), v.number()) else {
                    return Err("invalid numeric matrix".into());
                };
                if shared && i != 0 {
                    // Preserve the scalar conversion from lane zero, including
                    // an open literal's rounding. The primitive still executes
                    // in the ordinary checked kernel for every lane.
                    let l = if x.items().is_some() {
                        u.as_f64()
                    } else {
                        Some(left[0])
                    };
                    let r = if y.items().is_some() {
                        v.as_f64()
                    } else {
                        Some(right[0])
                    };
                    if let (Some(l), Some(r)) = (l, r) {
                        left.push(l);
                        right.push(r);
                        hoisted += 1;
                        continue;
                    }
                }
                // A later lane's failed preparation must not overtake an
                // earlier arithmetic failure. Retry preparation in source order
                // before any kernel has run.
                plans += 1;
                let Ok(BinaryPlan::Float {
                    kind,
                    left: l,
                    right: r,
                }) = u.prepare_binary(op, v, target.and_then(super::eval::numeric))
                else {
                    break;
                };
                if kind != *result {
                    break;
                }
                left.push(l);
                right.push(r);
            }
            program.record(|s| {
                s.binary_plans += plans;
                s.hoisted_lanes += hoisted;
            });
            if left.len() == n
                && let Some(out) = program.dispatch(op, result, &left, &right, self.optimized)?
            {
                return Ok(Value {
                    kind,
                    data: Data::Items(out),
                });
            }
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(n)
            .map_err(|e| format!("matrix result allocation failed: {e}"))?;
        for i in 0..n {
            let (u, v) = pair(i);
            values.push(self.binary(u, op, v, target)?);
        }
        Ok(Value {
            kind,
            data: Data::Items(values),
        })
    }
}
