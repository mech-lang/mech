//! Direct resident calls for already resolved Draft 16 arithmetic. The checker
//! owns promotion, scaling and shape equality. At this boundary both operands
//! have the same element order, so a dense zip needs no matrix transpose.

use super::{
    SemanticArithmetic, add, divide, multiply, numeric_add, numeric_arithmetic, numeric_divide,
    numeric_multiply, numeric_subtract, subtract,
};
use crate::draft16::{FloatOp, FloatOutput, FloatSlice, NumericBackend};
use crate::resident::budget;
use mech_core::{
    BoundResidentKernel, MemoryObjectOwner, PortDirection, ResidentKernelError,
    ResidentKernelInputs, ResidentValueMut, ResidentValueRef, ResourceDemand, WorkDemand,
    snapshot::{F32Bits, F64Bits, ValueDataDraft},
};

/// Only the operation code is cached. The shape, policy and values come from
/// this invocation, including when a turn retries with a different width.
#[derive(Debug)]
pub struct ResidentBackend {
    add: BoundResidentKernel,
    sub: BoundResidentKernel,
    mul: BoundResidentKernel,
    div: BoundResidentKernel,
}

impl Default for ResidentBackend {
    fn default() -> Self {
        Self {
            add: BoundResidentKernel::new(add, Box::new([])),
            sub: BoundResidentKernel::new(subtract, Box::new([])),
            mul: BoundResidentKernel::new(multiply, Box::new([])),
            div: BoundResidentKernel::new(divide, Box::new([])),
        }
    }
}

struct Pair<'a>([&'a [f64]; 2]);
impl ResidentKernelInputs for Pair<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn get(&self, i: usize) -> Option<ResidentValueRef<'_>> {
        self.0.get(i).copied().map(ResidentValueRef::F64)
    }
}

fn arithmetic(op: FloatOp) -> SemanticArithmetic {
    match op {
        FloatOp::Add => SemanticArithmetic::Add,
        FloatOp::Sub => SemanticArithmetic::Subtract,
        FloatOp::Mul => SemanticArithmetic::Multiply,
        FloatOp::Div => SemanticArithmetic::Divide,
    }
}

/// The borrowed vectors have already been admitted by the caller. Account for
/// the private candidate and one invocation of the arithmetic leaf per lane.
pub fn admit_float_lanes<T>(len: usize) -> Result<(), String> {
    admit_float_buffers::<T>(len, 0)
}

pub(super) fn admit_float_buffers<T>(len: usize, temporary: u64) -> Result<(), String> {
    let cells = u64::try_from(len).map_err(|_| "resident element count overflow")?;
    let bytes = cells
        .checked_mul(size_of::<T>() as u64)
        .ok_or("resident byte count overflow")?;
    let demand = ResourceDemand {
        output_elements: cells,
        persistent_bytes: bytes,
        turn_peak_bytes: bytes
            .checked_mul(temporary)
            .ok_or("resident scratch size overflow")?,
        transaction_peak_bytes: bytes,
        retained_nodes: u64::from(len != 0),
        work: WorkDemand {
            compute: cells,
            ..Default::default()
        },
        ..Default::default()
    };
    let target = budget::resident_target().map_err(|e| format!("resident target: {e:?}"))?;
    if let Some(violation) = mech_core::first_call_memory_budget_violation(
        MemoryObjectOwner::DirectCallPort {
            call: 0,
            direction: PortDirection::Output,
            port: 0,
        },
        demand,
        bytes,
        0,
        target.limits,
    ) {
        return Err(format!(
            "resident arithmetic: {:?}",
            budget::resource_budget_error(&violation)
        ));
    }
    budget::observe_control_work(demand).map_err(|e| format!("resident arithmetic: {e:?}"))
}

fn run_lanes<T: Copy + Default + PartialEq>(
    op: FloatOp,
    left: &[T],
    right: &[T],
    finite: Option<fn(T) -> bool>,
    run: impl FnOnce(&[T], &[T], &mut [T]) -> Result<(), ResidentKernelError>,
) -> Result<Vec<T>, String> {
    if left.len() != right.len() {
        return Err("resident shape mismatch".into());
    }
    admit_float_lanes::<T>(left.len())?;
    if let Some(finite) = finite
        && left.iter().chain(right).any(|&x| !finite(x))
    {
        return Err("non-finite floating input".into());
    }
    // Execute the prefix before a zero divisor. Its first overflow takes
    // precedence and the candidate cannot escape on either error.
    let n = if finite.is_some() && op == FloatOp::Div {
        right
            .iter()
            .position(|&x| x == T::default())
            .unwrap_or(right.len())
    } else {
        right.len()
    };
    let mut result = Vec::new();
    if n != 0 {
        result
            .try_reserve_exact(n)
            .map_err(|_| "resident allocation failed")?;
        result.resize(n, T::default());
        run(&left[..n], &right[..n], &mut result)
            .map_err(|e| format!("resident arithmetic: {e:?}"))?;
        if let Some(finite) = finite
            && result.iter().any(|&x| !finite(x))
        {
            return Err("floating overflow".into());
        }
    }
    if n != right.len() {
        return Err("division by zero".into());
    }
    Ok(result)
}

// F32 uses the canonical snapshot arithmetic leaves. Only scalar drafts
// exist here, so ordinary and specialized calls use the same storage budget.
fn f32_zip(
    left: &[f32],
    right: &[f32],
    output: &mut [f32],
    apply: impl Fn(ValueDataDraft, ValueDataDraft) -> Result<ValueDataDraft, ResidentKernelError>,
) -> Result<(), ResidentKernelError> {
    let cell = |x| ValueDataDraft::F32(F32Bits::from_f32(x));
    for ((&a, &b), out) in left.iter().zip(right).zip(output) {
        let ValueDataDraft::F32(v) = apply(cell(a), cell(b))? else {
            return Err(ResidentKernelError::InvalidOutput);
        };
        *out = v.to_f32();
    }
    Ok(())
}

pub(super) fn ieee_lane(op: FloatOp, x: f64, y: f64) -> Result<f64, ResidentKernelError> {
    let cell = |x| ValueDataDraft::F64(F64Bits::from_f64(x));
    let ValueDataDraft::F64(v) = numeric_arithmetic(arithmetic(op), cell(x), cell(y))? else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    Ok(v.to_f64())
}

impl ResidentBackend {
    fn execute_f64(
        &self,
        op: FloatOp,
        left: &[f64],
        right: &[f64],
        optimized: bool,
        finite: Option<fn(f64) -> bool>,
    ) -> Result<FloatOutput, String> {
        let values = run_lanes(op, left, right, finite, |a, b, out| {
            if optimized {
                let kernel = match op {
                    FloatOp::Add => &self.add,
                    FloatOp::Sub => &self.sub,
                    FloatOp::Mul => &self.mul,
                    FloatOp::Div => &self.div,
                };
                return kernel
                    .execute(&Pair([a, b]), ResidentValueMut::F64(out))
                    .map(drop);
            }
            for ((&x, &y), dst) in a.iter().zip(b).zip(out) {
                *dst = ieee_lane(op, x, y)?;
            }
            Ok(())
        })?;
        Ok(FloatOutput::F64(values))
    }
}

impl NumericBackend for ResidentBackend {
    fn name(&self) -> &'static str {
        "resident"
    }

    fn execute(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
    ) -> Result<Option<FloatOutput>, String> {
        let output = match (left, right) {
            (FloatSlice::F32(a), FloatSlice::F32(b)) => {
                FloatOutput::F32(run_lanes(op, a, b, Some(f32::is_finite), |a, b, out| {
                    if !optimized {
                        let kind = arithmetic(op);
                        return f32_zip(a, b, out, |x, y| numeric_arithmetic(kind, x, y));
                    }
                    // Select the monomorphic operation once for the row.
                    match op {
                        FloatOp::Add => f32_zip(a, b, out, numeric_add),
                        FloatOp::Sub => f32_zip(a, b, out, numeric_subtract),
                        FloatOp::Mul => f32_zip(a, b, out, numeric_multiply),
                        FloatOp::Div => f32_zip(a, b, out, numeric_divide),
                    }
                })?)
            }
            (FloatSlice::F64(a), FloatSlice::F64(b)) => {
                self.execute_f64(op, a, b, optimized, Some(f64::is_finite))?
            }
            _ => return Err("resident operands must use the same floating representation".into()),
        };
        Ok(Some(output))
    }

    fn execute_ieee(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
    ) -> Result<Option<FloatOutput>, String> {
        let (FloatSlice::F64(a), FloatSlice::F64(b)) = (left, right) else {
            return Err("resident IEEE intermediates require f64 operands".into());
        };
        self.execute_f64(op, a, b, optimized, None).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draft16::{Host, Module, Program, State};
    use crate::resident::ResidentExecutionLimits;

    #[test]
    fn dispatches_resolved_matrix_and_scalar_operations_with_both_policies() {
        let source = r#"
~row<[m_f32]:1,3> := [1 2 3]
twice := row * 2
~half<m_f64> := 0.5
foot<ft_f64> := 1
d<cm_f64> := half + foot
"#;
        let mut program = Program::default();
        program
            .link(Module::compile("main", source, &[]).unwrap())
            .unwrap();
        program.set_backend(ResidentBackend::default());
        for optimized in [false, true] {
            let mut state = State::default();
            program.set_optimized(optimized);
            program
                .run("main", &mut Host::default(), &mut state)
                .unwrap();
            let stats = program.execution_stats();
            assert_eq!(stats.dispatched_kernels, 2);
            assert_eq!(stats.dispatched_lanes, 4);
            let row = state.get("twice").unwrap().items().unwrap();
            assert_eq!(
                row.iter()
                    .map(|x| x.number().unwrap().as_f64().unwrap())
                    .collect::<Vec<_>>(),
                [2.0, 4.0, 6.0]
            );
            let scalar = state.get("d").unwrap().number().unwrap().as_f64().unwrap();
            assert_eq!(scalar.to_bits(), 0x40541eb851eb851f);
        }
    }

    #[test]
    fn ieee_boundaries_and_ordered_failures() {
        let backend = ResidentBackend::default();
        for optimized in [false, true] {
            macro_rules! check {
                ($t:ty,$kind:ident,$negative:expr) => {{
                    let input = [
                        <$t>::MIN_POSITIVE,
                        <$t>::from_bits(1),
                        -<$t>::from_bits(1),
                        <$t>::from_bits(3),
                        -0.0,
                    ];
                    let result = backend
                        .execute(
                            FloatOp::Div,
                            FloatSlice::$kind(&input),
                            FloatSlice::$kind(&[2.0; 5]),
                            optimized,
                        )
                        .unwrap()
                        .unwrap();
                    let FloatOutput::$kind(out) = result else {
                        panic!("wrong precision")
                    };
                    assert_eq!(
                        out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                        [<$t>::MIN_POSITIVE.to_bits() / 2, 0, $negative, 2, $negative]
                    );
                    for zero in [0.0, -0.0] {
                        let division = |denoms: &[$t]| {
                            backend.execute(
                                FloatOp::Div,
                                FloatSlice::$kind(&[<$t>::MAX, 1.0]),
                                FloatSlice::$kind(denoms),
                                optimized,
                            )
                        };
                        assert_eq!(division(&[0.5, zero]).unwrap_err(), "floating overflow");
                        assert_eq!(division(&[1.0, zero]).unwrap_err(), "division by zero");
                    }
                    assert!(
                        backend
                            .execute(
                                FloatOp::Add,
                                FloatSlice::$kind(&[<$t>::NAN]),
                                FloatSlice::$kind(&[1.0]),
                                optimized
                            )
                            .is_err()
                    );
                    assert!(
                        backend
                            .execute(
                                FloatOp::Sub,
                                FloatSlice::$kind(&[1.0]),
                                FloatSlice::$kind(&[1.0, 2.0]),
                                optimized
                            )
                            .is_err()
                    );
                    assert_eq!(
                        backend
                            .execute(
                                FloatOp::Add,
                                FloatSlice::$kind(&[]),
                                FloatSlice::$kind(&[]),
                                optimized
                            )
                            .unwrap(),
                        Some(FloatOutput::$kind(vec![]))
                    );
                }};
            }
            check!(f32, F32, 1u32 << 31);
            check!(f64, F64, 1u64 << 63);
        }
    }

    #[test]
    fn checks_resident_budget_again_on_each_dispatch() {
        let backend = ResidentBackend::default();
        for optimized in [false, true] {
            let multiply = || {
                backend.execute(
                    FloatOp::Mul,
                    FloatSlice::F64(&[1., 2.]),
                    FloatSlice::F64(&[2., 3.]),
                    optimized,
                )
            };
            let limit = ResidentExecutionLimits {
                output_bytes: 15,
                ..ResidentExecutionLimits::DEFAULT
            };
            assert!(limit.with(multiply).is_err());
            assert_eq!(multiply().unwrap(), Some(FloatOutput::F64(vec![2., 6.])));
        }
    }
}
