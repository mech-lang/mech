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

    /// Execute a checked slice of a larger operation. The offset counts
    /// preceding lanes so element diagnostics survive a change in batch size.
    /// Backends without lane diagnostics can use the ordinary entry point.
    fn execute_at(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
        _lane_offset: usize,
    ) -> Result<Option<FloatOutput>, String> {
        self.execute(op, left, right, optimized)
    }

    /// One IEEE operation per lane, including infinities, NaNs and signed
    /// zero. Only explicit IEEE graph nodes request this entry point. A
    /// checked device must decline instead of substituting its own policy.
    fn execute_ieee(
        &self,
        _op: FloatOp,
        _left: FloatSlice<'_>,
        _right: FloatSlice<'_>,
        _optimized: bool,
    ) -> Result<Option<FloatOutput>, String> {
        Err(format!(
            "{} does not support IEEE floating-point intermediates",
            self.name()
        ))
    }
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

use crate::source_semantics::MatrixLanes;

type Broadcast = (MatrixLanes, MatrixLanes, MatrixLanes);

/// The verifier checks the very same relation used for specialization.
/// A live, non-singleton axis still needs the physical kernel's shape check.
pub(super) fn matrix_axes(
    left: &Kind,
    right: &Kind,
) -> super::Result<(Option<Vec<Size>>, Option<Broadcast>)> {
    let lanes = |axes: &[Size]| match axes {
        [Size::Fixed(rows), Size::Fixed(cols)] => Some(MatrixLanes {
            rows: *rows,
            cols: *cols,
        }),
        _ => None,
    };
    match (left, right) {
        (Kind::Matrix(_, a), Kind::Matrix(_, b)) => {
            if let (Some(l), Some(r)) = (lanes(a), lanes(b)) {
                let out = l.broadcast(r).ok_or("different matrix shapes")?;
                return Ok((
                    Some(vec![Size::Fixed(out.rows), Size::Fixed(out.cols)]),
                    (l != r).then_some((l, r, out)),
                ));
            }
            if a.is_empty() || b.is_empty() {
                return Ok((Some(Vec::new()), None));
            }
            if a.len() != b.len() {
                return Err("different matrix shapes".into());
            }
            let fixed = |s: &Size| match s {
                Size::Fixed(n) => Some(*n),
                _ => None,
            };
            let mut axes = Vec::with_capacity(a.len());
            for (x, y) in a.iter().zip(b) {
                axes.push(match MatrixLanes::broadcast_axis(fixed(x), fixed(y))? {
                    Some(n) => Size::Fixed(n),
                    None if fixed(x) == Some(1) => y.clone(),
                    None if fixed(y) == Some(1) => x.clone(),
                    None => Size::Any,
                });
            }
            Ok((Some(axes), None))
        }
        (Kind::Matrix(_, axes), _) | (_, Kind::Matrix(_, axes)) => Ok((Some(axes.clone()), None)),
        _ => Ok((None, None)),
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
        sources: Option<[&super::Expr; 2]>,
    ) -> super::CheckResult<Value> {
        let operand = |v: &Value| match &v.kind {
            Kind::Matrix(k, _) => Ok(Value::unknown(k)),
            kind if super::eval::direct_comparison(kind, op).is_some() => Ok(v.clone()),
            _ if v.number().is_some() => Ok(v.clone()),
            _ => Err("expected a numeric scalar or matrix"),
        };
        let (a, b) = (operand(x)?, operand(y)?);
        let (axes, broadcast) = matrix_axes(&x.kind, &y.kind)
            .map_err(|reason| super::CheckError::new("source-semantics/shape-mismatch", reason))?;
        let axes = axes.ok_or("expected a matrix operand")?;
        if broadcast.is_none()
            && matches!(
                (&x.kind, &y.kind),
                (Kind::Matrix(_, a), Kind::Matrix(_, b))
                    if a != b || !a.iter().all(|axis| matches!(axis, Size::Fixed(_)))
            )
        {
            self.flow.may_fail = true;
        }
        let target = match dest {
            Some(Kind::Matrix(element, _)) => Some(element.as_ref()),
            _ => None,
        };
        let element = self
            .binary_with_plan(&a, op, &b, target, record, sources)?
            .kind;
        let kind = Kind::Matrix(Box::new(element), axes);
        // Dense string comparisons need resident scan admission before
        // their result may justify a mask population.
        if self.checking() && a.kind == Kind::String {
            return Ok(Value::unknown(&kind));
        }
        if (matches!(x.kind, Kind::Matrix(..)) && x.items().is_none())
            || (matches!(y.kind, Kind::Matrix(..)) && y.items().is_none())
        {
            return Ok(Value::unknown(&kind));
        }
        let n = if let Some((left, right, result)) = broadcast {
            if left.count() != x.items().map(<[_]>::len)
                || right.count() != y.items().map(<[_]>::len)
            {
                return Err("inconsistent matrix storage".into());
            }
            let count = result.count().ok_or("matrix extent overflow")?;
            // A tiny pair of vectors can produce an enormous outer product.
            // Keep the operation and its checks in the graph in that case.
            if self.checking() && count > 4096 {
                return Ok(Value::unknown(&kind));
            }
            count
        } else {
            let count = x
                .items()
                .or_else(|| y.items())
                .ok_or("missing matrix elements")?
                .len();
            if y.items().is_some_and(|ys| ys.len() != count) {
                return Err("different matrix lengths".into());
            }
            count
        };
        let pair = |i: usize| {
            let (l, r) =
                broadcast.map_or((i, i), |(a, b, out)| (a.offset(out, i), b.offset(out, i)));
            (
                x.items().map_or(x, |xs| &xs[l]),
                y.items().map_or(y, |ys| &ys[r]),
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
