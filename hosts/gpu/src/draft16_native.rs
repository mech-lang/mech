//! Cranelift kernels for Draft 16. The frontend owns operand promotion,
//! scaling and destination conversions. Each entry computes one rounded
//! operation per lane. Checked kernels stop at the first invalid lane.
//! IEEE kernels propagate non-finite intermediates to explicit graph guards.

use crate::batched::{emit_float_binary, lower_is_finite};
use cranelift_codegen::ir::{
    AbiParam, InstBuilder, MemFlags, Type, UserFuncName,
    condcodes::{FloatCC, IntCC},
    types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};
use mech_compute::BinaryOperation;
use mech_engine::draft16::{FloatOp, FloatOutput, FloatSlice, NumericBackend};
use std::{cell::RefCell, collections::HashMap, hint::black_box};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum FloatPolicy {
    Checked,
    Ieee,
}

/// The code cache distinguishes policy, primitive, precision and optimization
/// level. Scalar calls use one lane. Live extents never enter the cache key.
pub struct NativeBackend {
    single: Cache<f32>,
    double: Cache<f64>,
}

impl NativeBackend {
    pub fn new() -> Result<Self, String> {
        if !cfg!(all(
            target_pointer_width = "64",
            any(target_arch = "aarch64", target_arch = "x86_64")
        )) {
            return Err("unsupported Cranelift floating-point host".into());
        }
        Ok(Self {
            single: Cache::default(),
            double: Cache::default(),
        })
    }
}

impl NumericBackend for NativeBackend {
    fn name(&self) -> &'static str {
        "native"
    }

    fn execute(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
    ) -> Result<Option<FloatOutput>, String> {
        self.execute_at(op, left, right, optimized, 0)
    }

    fn execute_at(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
        lane_offset: usize,
    ) -> Result<Option<FloatOutput>, String> {
        Ok(Some(match (left, right) {
            (FloatSlice::F32(a), FloatSlice::F32(b)) => FloatOutput::F32(self.single.run(
                op,
                a,
                b,
                optimized,
                FloatPolicy::Checked,
                lane_offset,
            )?),
            (FloatSlice::F64(a), FloatSlice::F64(b)) => FloatOutput::F64(self.double.run(
                op,
                a,
                b,
                optimized,
                FloatPolicy::Checked,
                lane_offset,
            )?),
            _ => return Err("native operands must have the same floating width".into()),
        }))
    }

    fn execute_ieee(
        &self,
        op: FloatOp,
        left: FloatSlice<'_>,
        right: FloatSlice<'_>,
        optimized: bool,
    ) -> Result<Option<FloatOutput>, String> {
        let (FloatSlice::F64(a), FloatSlice::F64(b)) = (left, right) else {
            return Err("native IEEE intermediates require f64 operands".into());
        };
        Ok(Some(FloatOutput::F64(self.double.run(
            op,
            a,
            b,
            optimized,
            FloatPolicy::Ieee,
            0,
        )?)))
    }
}

// Only these two internal implementations may select the machine load,
// arithmetic and store width for a typed slice.
trait Lane: Copy + Default + PartialEq {
    const TY: Type;
    fn supports_rounding() -> bool;
}

macro_rules! lane {
    ($float:ty, $ty:expr) => {
        impl Lane for $float {
            const TY: Type = $ty;

            fn supports_rounding() -> bool {
                // The floating environment is thread-local and can change
                // between turns. A pair of halfway cases distinguishes the
                // required rounding from directed rounding and flush-to-zero.
                let half = black_box(0.5 as $float);
                (black_box(Self::from_bits(1)) * half).to_bits() == 0
                    && (black_box(Self::from_bits(3)) * half).to_bits() == 2
            }
        }
    };
}
lane!(f32, types::F32);
lane!(f64, types::F64);

type Entry<T> = unsafe extern "C" fn(*const T, *const T, *mut T, usize) -> usize;

struct Kernel<T> {
    _code: Code,
    entry: Entry<T>,
}

struct Code(Option<JITModule>);

impl Drop for Code {
    fn drop(&mut self) {
        if let Some(module) = self.0.take() {
            // SAFETY: The entry pointer never escapes the cache. All calls
            // hold a borrow of the cache until the generated code returns.
            unsafe { module.free_memory() }
        }
    }
}

#[derive(Default)]
struct Cache<T>(RefCell<HashMap<(FloatOp, bool, FloatPolicy), Kernel<T>>>);

impl<T: Lane> Cache<T> {
    fn run(
        &self,
        op: FloatOp,
        left: &[T],
        right: &[T],
        optimized: bool,
        policy: FloatPolicy,
        lane_offset: usize,
    ) -> Result<Vec<T>, String> {
        if left.len() != right.len() {
            return Err("native operands must have equal extents".into());
        }
        mech_engine::resident::admit_float_lanes::<T>(left.len())?;
        let mut result = Vec::<T>::new();
        if left.is_empty() {
            return Ok(result);
        }
        if !T::supports_rounding() {
            return Err(
                "native execution requires gradual underflow and nearest-even rounding".into(),
            );
        }
        result
            .try_reserve_exact(left.len())
            .map_err(|e| format!("native result allocation failed: {e}"))?;
        let mut cache = self.0.borrow_mut();
        let kernel = match cache.entry((op, optimized, policy)) {
            std::collections::hash_map::Entry::Occupied(k) => k.into_mut(),
            std::collections::hash_map::Entry::Vacant(k) => {
                k.insert(Kernel::compile(op, optimized, policy)?)
            }
        };
        // SAFETY: The code uses T::TY for every memory operation. Both inputs
        // have exactly n elements and the private result has room for n.
        // Every generated access is guarded by index < n.
        let written = unsafe {
            (kernel.entry)(
                left.as_ptr(),
                right.as_ptr(),
                result.as_mut_ptr(),
                left.len(),
            )
        };
        if written != left.len() {
            let reason = if op == FloatOp::Div && right[written] == T::default() {
                "division by zero"
            } else {
                "non-finite floating value"
            };
            let element = lane_offset
                .checked_add(written + 1)
                .ok_or("native element index overflow")?;
            return Err(format!("{reason} at element {element}"));
        }
        // SAFETY: Only the loop's success exit returns n. It stores exactly
        // one T for each of the n lanes before advancing the index.
        unsafe { result.set_len(written) };
        Ok(result)
    }
}

impl<T: Lane> Kernel<T> {
    fn compile(op: FloatOp, optimized: bool, policy: FloatPolicy) -> Result<Self, String> {
        let level = if optimized { "speed" } else { "none" };
        let jit = JITBuilder::with_flags(&[("opt_level", level)], default_libcall_names())
            .map_err(|e| e.to_string())?;
        let mut code = Code(Some(JITModule::new(jit)));
        let module = code.0.as_mut().unwrap();
        let ptr = module.target_config().pointer_type();
        let mut signature = module.make_signature();
        signature.params.extend([AbiParam::new(ptr); 4]);
        signature.returns.push(AbiParam::new(ptr));
        let name = match policy {
            FloatPolicy::Checked => "mech_checked_float",
            FloatPolicy::Ieee => "mech_ieee_float",
        };
        let id = module
            .declare_function(name, Linkage::Local, &signature)
            .map_err(|e| e.to_string())?;
        let mut context = module.make_context();
        context.func.signature = signature;
        context.func.name = UserFuncName::user(0, id.as_u32());
        let mut builder_context = FunctionBuilderContext::new();
        emit_loop(
            FunctionBuilder::new(&mut context.func, &mut builder_context),
            ptr,
            T::TY,
            op,
            policy,
        );
        module
            .define_function(id, &mut context)
            .map_err(|e| e.to_string())?;
        module.finalize_definitions().map_err(|e| e.to_string())?;
        // SAFETY: The declared system ABI takes three pointers and one
        // pointer-sized length and returns a pointer-sized count.
        let entry = unsafe {
            std::mem::transmute::<*const u8, Entry<T>>(module.get_finalized_function(id))
        };
        Ok(Self { _code: code, entry })
    }
}

fn emit_loop(mut b: FunctionBuilder<'_>, ptr: Type, ty: Type, op: FloatOp, policy: FloatPolicy) {
    let operation = match op {
        FloatOp::Add => BinaryOperation::Add,
        FloatOp::Sub => BinaryOperation::Subtract,
        FloatOp::Mul => BinaryOperation::Multiply,
        FloatOp::Div => BinaryOperation::Divide,
    };
    let entry = b.create_block();
    let header = b.create_block();
    let read = b.create_block();
    let exit = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.append_block_param(header, ptr);
    b.switch_to_block(entry);
    let [left, right, out, n] = b.block_params(entry) else {
        unreachable!()
    };
    let (left, right, out, n) = (*left, *right, *out, *n);
    let zero = b.ins().iconst(ptr, 0);
    b.ins().jump(header, &[zero.into()]);

    b.switch_to_block(header);
    let index = b.block_params(header)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, index, n);
    b.ins().brif(more, read, &[], exit, &[]);

    b.switch_to_block(read);
    let offset = b.ins().imul_imm(index, i64::from(ty.bytes()));
    let lhs = b.ins().iadd(left, offset);
    let rhs = b.ins().iadd(right, offset);
    let flags = MemFlags::trusted();
    let x = b.ins().load(ty, flags, lhs, 0);
    let y = b.ins().load(ty, flags, rhs, 0);
    if policy == FloatPolicy::Checked {
        let compute = b.create_block();
        let finite_x = lower_is_finite(&mut b, x);
        let finite_y = lower_is_finite(&mut b, y);
        let mut valid = b.ins().band(finite_x, finite_y);
        if op == FloatOp::Div {
            let zero = if ty == types::F32 {
                b.ins().f32const(0.0)
            } else {
                b.ins().f64const(0.0)
            };
            let nonzero = b.ins().fcmp(FloatCC::NotEqual, y, zero);
            valid = b.ins().band(valid, nonzero);
        }
        b.ins().brif(valid, compute, &[], exit, &[]);

        b.switch_to_block(compute);
    }
    let value = emit_float_binary(&mut b, operation, x, y);
    if policy == FloatPolicy::Checked {
        let store = b.create_block();
        let finite = lower_is_finite(&mut b, value);
        b.ins().brif(finite, store, &[], exit, &[]);
        b.switch_to_block(store);
    }
    let dst = b.ins().iadd(out, offset);
    b.ins().store(flags, value, dst, 0);
    let next = b.ins().iadd_imm(index, 1);
    b.ins().jump(header, &[next.into()]);

    b.switch_to_block(exit);
    b.ins().return_(&[index]);
    b.seal_all_blocks();
    b.finalize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ieee_intermediates_and_checked_calls_use_distinct_kernels() {
        let native = NativeBackend::new().unwrap();
        for optimized in [false, true] {
            let divide = |checked| {
                let x = FloatSlice::F64(&[1., 1., 0., f64::MAX, -1.]);
                let y = FloatSlice::F64(&[f64::INFINITY, -0., 0., 0.5, f64::INFINITY]);
                if checked {
                    native.execute(FloatOp::Div, x, y, optimized)
                } else {
                    native.execute_ieee(FloatOp::Div, x, y, optimized)
                }
            };
            for _ in 0..2 {
                let Some(FloatOutput::F64(values)) = divide(false).unwrap() else {
                    panic!("native IEEE f64 division declined");
                };
                assert_eq!(values[0].to_bits(), 0);
                assert_eq!(values[1], f64::NEG_INFINITY);
                assert!(values[2].is_nan());
                assert_eq!(values[3], f64::INFINITY);
                assert_eq!(values[4].to_bits(), (-0.0_f64).to_bits());
                assert!(divide(true).unwrap_err().contains("element 1"));
            }
            assert!(
                native
                    .execute_ieee(
                        FloatOp::Mul,
                        FloatSlice::F64(&[]),
                        FloatSlice::F64(&[2.]),
                        optimized
                    )
                    .is_err()
            );
        }
        assert_eq!(native.double.0.borrow().len(), 4);
    }

    #[test]
    fn cranelift_preserves_both_binary_widths_and_all_primitive_boundaries() {
        let native = NativeBackend::new().unwrap();
        macro_rules! exercise {
            ($t:ty, $variant:ident, $cache:ident) => {{
                let tiny = <$t>::from_bits(1);
                for optimized in [false, true] {
                    let run = |op, x: &[$t], y: &[$t]| {
                        let output = native.execute(
                            op,
                            FloatSlice::$variant(x),
                            FloatSlice::$variant(y),
                            optimized,
                        )?;
                        let Some(FloatOutput::$variant(xs)) = output else {
                            panic!("wrong representation or declined")
                        };
                        Ok::<_, String>(xs.into_iter().map(<$t>::to_bits).collect::<Vec<_>>())
                    };
                    let zeros = run(FloatOp::Add, &[-0.0, 0.0, -1.0], &[-0.0, -0.0, 1.0]).unwrap();
                    assert_eq!(zeros, [(-0.0 as $t).to_bits(), 0, 0]);
                    assert_eq!(
                        run(FloatOp::Sub, &[tiny], &[2.0 * tiny]).unwrap(),
                        [(-tiny).to_bits()]
                    );
                    assert_eq!(
                        run(FloatOp::Mul, &[-0.0, 0.5], &[-2.0, 2.0]).unwrap(),
                        [0, (1.0 as $t).to_bits()]
                    );
                    assert_eq!(
                        run(
                            FloatOp::Div,
                            &[tiny, -tiny, 3.0 * tiny, <$t>::MIN_POSITIVE],
                            &[2.0; 4]
                        )
                        .unwrap(),
                        [
                            0,
                            (-0.0 as $t).to_bits(),
                            2,
                            <$t>::MIN_POSITIVE.to_bits() / 2
                        ]
                    );
                    assert_eq!(
                        run(FloatOp::Div, &[6.0], &[2.0]).unwrap(),
                        [(3.0 as $t).to_bits()]
                    );
                    let fault = run(FloatOp::Div, &[6.0, 1.0, 2.0], &[2.0, -0.0, 0.0]).unwrap_err();
                    assert!(fault.contains("division by zero at element 2"), "{fault}");
                    let shifted = native
                        .execute_at(
                            FloatOp::Div,
                            FloatSlice::$variant(&[6.0, 1.0]),
                            FloatSlice::$variant(&[2.0, -0.0]),
                            optimized,
                            4,
                        )
                        .unwrap_err();
                    assert_eq!(shifted, "division by zero at element 6");
                    assert!(
                        run(FloatOp::Mul, &[1.0, <$t>::MAX], &[2.0, 2.0])
                            .unwrap_err()
                            .contains("element 2")
                    );
                    let first = run(FloatOp::Div, &[<$t>::MAX, 1.0], &[0.5, 0.0]).unwrap_err();
                    assert!(first.contains("element 1"), "{first}");
                    assert!(run(FloatOp::Div, &[1.0], &[<$t>::INFINITY]).is_err());
                    assert!(run(FloatOp::Sub, &[<$t>::NAN], &[2.0]).is_err());
                    assert!(run(FloatOp::Add, &[], &[]).unwrap().is_empty());
                    assert!(run(FloatOp::Add, &[1.0], &[]).is_err());
                }
                // The same code handles variable extents and survives failed calls.
                assert_eq!(native.$cache.0.borrow().len(), 8);
            }};
        }
        exercise!(f32, F32, single);
        exercise!(f64, F64, double);
        assert!(
            native
                .execute(
                    FloatOp::Add,
                    FloatSlice::F32(&[1.0]),
                    FloatSlice::F64(&[1.0]),
                    true
                )
                .is_err()
        );
    }
}
