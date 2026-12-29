//! Scoped execution policy for ordinary resident f64 arithmetic. Graph edges,
//! guards, state publication and provider actions stay with the resident plan.
//! Each elementwise operation selects its own checked or IEEE entry point.

use super::{
    BoundResidentKernel, IeeeIntermediates, ResidentKernelError, SemanticArithmetic,
    draft16::{admit_float_buffers, ieee_lane},
};
use crate::draft16::{FloatOp, FloatOutput, FloatSlice, Number, NumericBackend};
use std::{cell::Cell, rc::Rc};

/// Work since construction or the last reset. An aborted turn retains its
/// prefix of attempted graph operations and successfully completed kernels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphNumericStats {
    /// Attempted operations in add, subtract, multiply, divide order.
    pub calls: [usize; 4],
    pub dispatched_kernels: usize,
    pub dispatched_lanes: usize,
    pub host_lanes: usize,
    /// One invocation per lane, or one invocation per homogeneous batch.
    pub binary_plans: usize,
    pub hoisted_lanes: usize,
    pub device_readbacks: usize,
    pub device_dispatch_time: core::time::Duration,
    pub device_readback_time: core::time::Duration,
}

/// Explicit policy for a synchronous resident run. The policy holds no inputs,
/// output slots or graph state. No policy is active by default. Nested scopes
/// restore the previous one even if an executor unwinds.
#[derive(Clone)]
pub struct GraphNumericBackend(Rc<Policy>);

struct Policy {
    backend: Option<Box<dyn NumericBackend>>,
    optimized: bool,
    lanes: bool,
    stats: Cell<GraphNumericStats>,
    device_start: Cell<(usize, core::time::Duration, core::time::Duration)>,
    error: Cell<Option<String>>,
}

thread_local! {
    static CURRENT: Cell<Option<GraphNumericBackend>> = const { Cell::new(None) };
}

struct Restore(Option<GraphNumericBackend>);

impl Drop for Restore {
    fn drop(&mut self) {
        CURRENT.set(self.0.take());
    }
}

impl GraphNumericBackend {
    /// With no device executor use the corresponding host scalar primitive.
    /// Kernel specialization and batching are independent switches.
    pub fn new(backend: Option<Box<dyn NumericBackend>>, optimized: bool, lanes: bool) -> Self {
        Self(Rc::new(Policy {
            backend,
            optimized,
            lanes,
            device_start: Cell::default(),
            stats: Cell::default(),
            error: Cell::default(),
        }))
    }

    pub fn with<T>(&self, run: impl FnOnce() -> T) -> T {
        let _restore = Restore(CURRENT.replace(Some(self.clone())));
        run()
    }

    pub fn name(&self) -> &'static str {
        self.0.backend.as_ref().map_or("interpreter", |b| b.name())
    }

    pub fn stats(&self) -> GraphNumericStats {
        let mut stats = self.0.stats.get();
        if let Some(device) = &self.0.backend {
            let (count, dispatch, read) = device.device_work();
            let start = self.0.device_start.get();
            stats.device_readbacks = count - start.0;
            stats.device_dispatch_time = dispatch - start.1;
            stats.device_readback_time = read - start.2;
        }
        stats
    }

    pub fn reset_stats(&self) {
        if let Some(device) = &self.0.backend {
            self.0.device_start.set(device.device_work());
        }
        self.0.stats.set(GraphNumericStats::default());
    }

    pub fn take_error(&self) -> Option<String> {
        self.0.error.take()
    }

    fn record(&self, update: impl FnOnce(&mut GraphNumericStats)) {
        let mut stats = self.0.stats.get();
        update(&mut stats);
        self.0.stats.set(stats);
    }

    fn fail(&self, message: impl Into<String>) -> ResidentKernelError {
        self.0.error.set(Some(message.into()));
        ResidentKernelError::Arithmetic
    }

    fn batch(
        &self,
        op: FloatOp,
        ieee: bool,
        left: &[f64],
        right: &[f64],
        lane_offset: usize,
    ) -> Result<Vec<f64>, ResidentKernelError> {
        self.record(|s| {
            s.binary_plans += 1;
            s.hoisted_lanes += left.len() - 1;
        });
        if !ieee && left.iter().chain(right).any(|v| !v.is_finite()) {
            return Err(self.fail("non-finite floating input"));
        }
        if let Some(backend) = &self.0.backend {
            let (a, b) = (FloatSlice::F64(left), FloatSlice::F64(right));
            let result = if ieee {
                backend.execute_ieee(op, a, b, self.0.optimized)
            } else {
                backend.execute_at(op, a, b, self.0.optimized, lane_offset)
            }
            .map_err(|message| self.fail(message))?;
            let Some(FloatOutput::F64(values)) = result else {
                return Err(self.fail("selected executor did not implement this f64 primitive"));
            };
            if values.len() != left.len() {
                return Err(self.fail("executor returned the wrong number of lanes"));
            }
            if !ieee {
                for (y, value) in right.iter().zip(&values) {
                    if op == FloatOp::Div && *y == 0.0 {
                        return Err(self.fail("division by zero"));
                    }
                    if !value.is_finite() {
                        return Err(self.fail("floating overflow"));
                    }
                }
            }
            self.record(|s| {
                s.dispatched_kernels += 1;
                s.dispatched_lanes += values.len();
            });
            Ok(values)
        } else if ieee {
            let mut values = buffer(left.len())?;
            for (&x, &y) in left.iter().zip(right) {
                values.push(ieee_lane(op, x, y)?);
            }
            self.record(|s| s.host_lanes += values.len());
            Ok(values)
        } else {
            let symbol = match op {
                FloatOp::Add => "+",
                FloatOp::Sub => "-",
                FloatOp::Mul => "*",
                FloatOp::Div => "/",
            };
            let mut values = buffer(left.len())?;
            for (&x, &y) in left.iter().zip(right) {
                let interpret = || Number::from_f64(x)?.binary(symbol, &Number::from_f64(y)?, None);
                let value = interpret().map_err(|message| self.fail(message))?;
                values.push(
                    value
                        .as_f64()
                        .ok_or_else(|| self.fail("missing interpreted lane"))?,
                );
                self.record(|s| s.host_lanes += 1);
            }
            Ok(values)
        }
    }
}

fn buffer(len: usize) -> Result<Vec<f64>, ResidentKernelError> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(len)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    Ok(values)
}

/// Called only after the resident binder and geometry checks established a
/// homogeneous output. Gather in the resident leaf's own order. The caller
/// installs the candidate only after every batch succeeds.
pub(super) fn dispatch(
    kernel: &BoundResidentKernel,
    arithmetic: SemanticArithmetic,
    len: usize,
    pair: impl Fn(usize) -> Result<(f64, f64), ResidentKernelError>,
) -> Result<Option<Vec<f64>>, ResidentKernelError> {
    let Some(policy) = CURRENT.take() else {
        return Ok(None);
    };
    // Leaf implementations can themselves use a resident primitive.
    // Suspend dispatch for that invocation to prevent recursive offload.
    let restore = Restore(Some(policy));
    let policy = restore.0.as_ref().unwrap();
    let ieee = kernel.retained_state::<IeeeIntermediates>().is_some();
    let op = match arithmetic {
        SemanticArithmetic::Add => FloatOp::Add,
        SemanticArithmetic::Subtract => FloatOp::Sub,
        SemanticArithmetic::Multiply => FloatOp::Mul,
        SemanticArithmetic::Divide => FloatOp::Div,
        _ => return Ok(None),
    };
    policy.record(|s| s.calls[arithmetic as usize] += 1);
    if len == 0 {
        return Ok(Some(Vec::new()));
    }
    // Both operand banks, the executor result and an unbatched accumulator.
    // Use the same conservative admission for either optimization setting.
    admit_float_buffers::<f64>(len, 4).map_err(|message| policy.fail(message))?;
    if !policy.0.lanes && len > 1 {
        let mut output = buffer(len)?;
        for index in 0..len {
            let (x, y) = pair(index)?;
            output.push(policy.batch(op, ieee, &[x], &[y], index)?[0]);
        }
        return Ok(Some(output));
    }
    if len == 1 {
        let (x, y) = pair(0)?;
        return policy.batch(op, ieee, &[x], &[y], 0).map(Some);
    }
    let mut left = buffer(len)?;
    let mut right = buffer(len)?;
    for index in 0..len {
        let (x, y) = pair(index)?;
        left.push(x);
        right.push(y);
    }
    policy.batch(op, ieee, &left, &right, 0).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resident::ResidentExecutionLimits;

    struct RefusingDevice;

    impl NumericBackend for RefusingDevice {
        fn name(&self) -> &'static str {
            "refusing"
        }

        fn execute(
            &self,
            _: FloatOp,
            _: FloatSlice<'_>,
            _: FloatSlice<'_>,
            _: bool,
        ) -> Result<Option<FloatOutput>, String> {
            Ok(None)
        }
    }

    #[test]
    fn graph_numeric_rejects_unadmitted_or_unsupported_work_without_fallback() {
        let graph = GraphNumericBackend::new(Some(Box::new(RefusingDevice)), true, true);
        let add = BoundResidentKernel::new(super::super::add, Box::new([]));
        graph.with(|| {
            let zero_scratch = ResidentExecutionLimits {
                temporary_bytes: 0,
                ..ResidentExecutionLimits::DEFAULT
            };
            zero_scratch.with(|| {
                assert!(
                    dispatch(&add, SemanticArithmetic::Add, 3, |_| panic!(
                        "read before admission"
                    ))
                    .is_err()
                );
                assert_eq!(graph.stats().binary_plans, 0);
                assert!(graph.take_error().unwrap().contains("TemporaryBytes"));
            });
            assert!(dispatch(&add, SemanticArithmetic::Add, 3, |_| Ok((1., 2.))).is_err());
            assert!(graph.take_error().unwrap().contains("did not implement"));
            let ieee = add.with_retained_state(std::sync::Arc::new(IeeeIntermediates));
            assert!(
                dispatch(&ieee, SemanticArithmetic::Add, 1, |_| Ok((
                    f64::INFINITY,
                    2.
                )))
                .is_err()
            );
            assert!(
                graph
                    .take_error()
                    .unwrap()
                    .contains("refusing does not support IEEE")
            );
            assert_eq!(graph.stats().host_lanes, 0);
            assert_eq!(graph.stats().dispatched_kernels, 0);
        });
    }
}
