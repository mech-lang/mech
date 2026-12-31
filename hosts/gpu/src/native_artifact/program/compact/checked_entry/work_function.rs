//! Lower the validated length-only work formula to a pure scalar function.
//! A checked intermediate overflow must survive even when a later minimum
//! would mask its value. Zero is reserved for overflow since fixed work is
//! positive. No pointers, backing allocations or source bytes enter this ABI.
use super::{NativeCompileError, PreparedObject, invalid, resources};
use crate::native_artifact::{
    compiler::backend,
    program::compact_invocation::production_work::{Op, encoded_nodes},
};
use cranelift_codegen::ir::{AbiParam, InstBuilder, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Module};

pub(super) fn define(
    module: &mut PreparedObject,
    fixed: u64,
    records: &[u8],
    totals: &mut resources::Totals,
) -> Result<FuncId, NativeCompileError> {
    let (allowance, nodes) =
        encoded_nodes(records).ok_or_else(|| invalid("invalid compact work encoding"))?;
    let id = emit(module, fixed, &nodes)?;
    // Include actual selected code and stack in the same admission limits.
    // The evaluator and adapter execute sequentially. The evaluator already
    // has a per-node allowance in fixed work and must fit within it.
    let cost = module.resource_totals(id, &Default::default(), None, None)?;
    if cost.work > allowance {
        return Err(invalid("native work calculation exceeds its prepaid bound"));
    }
    totals.code = resources::add(totals.code, cost.code)?;
    totals.stack = totals.stack.max(cost.stack);
    Ok(id)
}

fn emit<M: Module>(
    module: &mut M,
    fixed: u64,
    nodes: &[(Op, u64, u64)],
) -> Result<FuncId, NativeCompileError> {
    let mut ctx = module.make_context();
    let sig = &mut ctx.func.signature;
    sig.params = vec![AbiParam::new(types::I64); 2];
    sig.returns.push(AbiParam::new(types::I64));
    let id = module.declare_anonymous_function(sig).map_err(backend)?;
    let mut fb = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut fb);
    let block = b.create_block();
    b.append_block_params_for_function_params(block);
    b.switch_to_block(block);
    b.seal_block(block);
    let lengths = [b.block_params(block)[0], b.block_params(block)[1]];
    let mut values = Vec::<Value>::with_capacity(nodes.len());
    let zero = b.ins().iconst(types::I64, 0);
    let mut failures = zero;
    for &(op, x, y) in nodes {
        let result = match op {
            Op::Constant => b.ins().iconst(types::I64, x as i64),
            Op::RowLength => lengths[x as usize],
            Op::Add => {
                let (sum, overflow) = b
                    .ins()
                    .uadd_overflow(values[x as usize], values[y as usize]);
                let carry = b.ins().uextend(types::I64, overflow);
                failures = b.ins().bor(failures, carry);
                sum
            }
            Op::Multiply => {
                let (a, c) = (values[x as usize], values[y as usize]);
                let high = b.ins().umulhi(a, c);
                failures = b.ins().bor(failures, high);
                b.ins().imul(a, c)
            }
            Op::Minimum => b.ins().umin(values[x as usize], values[y as usize]),
            Op::Maximum => b.ins().umax(values[x as usize], values[y as usize]),
            Op::FloorDivide => {
                let divisor = b.ins().iconst(types::I64, y as i64);
                b.ins().udiv(values[x as usize], divisor)
            }
            Op::SaturatingSubtract => {
                let a = values[x as usize];
                let floor = b.ins().iconst(types::I64, y as i64);
                let high = b.ins().umax(a, floor);
                b.ins().isub(high, floor)
            }
        };
        values.push(result);
    }
    let fixed = b.ins().iconst(types::I64, fixed as i64);
    let root = *values
        .last()
        .ok_or_else(|| invalid("empty compact work formula"))?;
    let (total, overflow) = b.ins().uadd_overflow(root, fixed);
    let prior = b.ins().icmp_imm(IntCC::NotEqual, failures, 0);
    let failed = b.ins().bor(prior, overflow);
    let result = b.ins().select(failed, zero, total);
    b.ins().return_(&[result]);
    b.finalize();
    module.define_function(id, &mut ctx).map_err(backend)?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_artifact::{
        CompactPortKind,
        codegen::compilation_inputs::CompilationInputs,
        program::{
            compact::profile_inputs::SelectedProfiles,
            compact_invocation::production_work::{WorkDag, evaluate_for_test},
        },
    };
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    fn calculation() -> (u64, Vec<u8>) {
        let mut dag = WorkDag::default();
        let a = dag.row_length(0, CompactPortKind::U8).unwrap();
        let b = dag.row_length(1, CompactPortKind::U8).unwrap();
        let floor = dag.with_constant(Op::FloorDivide, a, 13).unwrap();
        let fewer = dag.with_constant(Op::SaturatingSubtract, b, 7).unwrap();
        let product = dag.binary(Op::Multiply, a, fewer).unwrap();
        let masked = dag.binary(Op::Minimum, product, floor).unwrap();
        let larger = dag.binary(Op::Maximum, a, b).unwrap();
        let work = dag.binary(Op::Add, larger, masked).unwrap();
        dag.encode(work, 37, 2, true).unwrap()
    }

    #[test]
    fn native_work_matches_the_serialized_dag_even_when_a_minimum_masks_overflow() {
        let (fixed, records) = calculation();
        let (_, nodes) = encoded_nodes(&records).unwrap();
        let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
        let id = emit(&mut module, fixed, &nodes).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: emit defines a total two-word function with this exact signature.
        // The module remains alive for all calls.
        let run: extern "C" fn(u64, u64) -> u64 =
            unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        let lengths = [
            0,
            1,
            6,
            7,
            8,
            12,
            13,
            14,
            127,
            1951,
            1 << 31,
            1 << 34,
            u64::MAX / 2,
            u64::MAX,
        ];
        for a in lengths {
            for b in lengths {
                let expected = evaluate_for_test(fixed, &records, [a, b]);
                assert_eq!(run(a, b), expected.unwrap_or(0), "lengths {a}, {b}");
            }
        }
        assert_eq!(run(1 << 34, 1 << 34), 0);
    }

    #[test]
    fn checked_emission_counts_the_evaluator_and_rejects_malformed_operands() {
        let (fixed, mut records) = calculation();
        let inputs = CompilationInputs::capture(std::iter::empty());
        let (object, _) = crate::native_artifact::codegen::backend::baseline_object(
            "work_bound",
            &[
                ("opt_level", "speed"),
                ("is_pic", "true"),
                ("preserve_frame_pointers", "true"),
                ("unwind_info", "true"),
            ],
            &inputs,
        ).unwrap();
        let profiles = SelectedProfiles::new();
        let mut object = PreparedObject::new(object, &inputs, &profiles);
        object.enable_checked_resources();
        let mut totals = resources::Totals::default();
        define(&mut object, fixed, &records, &mut totals).unwrap();
        assert!(totals.code > 0);
        let end = records.len();
        records[end - 8..].copy_from_slice(&u64::MAX.to_le_bytes());
        assert!(encoded_nodes(&records).is_none());
        assert!(encoded_nodes(&[]).is_none());
    }
}
