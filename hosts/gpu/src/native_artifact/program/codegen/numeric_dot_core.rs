//! Strict ordered reductions shared by products and source-proved dot maps.
//! Streams are compiler SSA recipes, never runtime dispatch or storage. The
//! caller proves each reached load's full bounds and immutable loan lifetime.
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    InstBuilder, InstructionData, MemFlags, Opcode, Value, ValueDef, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;

#[derive(Clone, Copy)]
pub(super) struct Stream {
    pub pointer: Value,
    /// Signed byte step between consecutive original reduction terms.
    pub step: Value,
    /// Adjacent independent output columns are contiguous at this input.
    pub vector: bool,
}
impl Stream {
    fn load(self, b: &mut FunctionBuilder<'_>, at: Value, vector: bool) -> Value {
        let offset = b.ins().imul(at, self.step);
        let pointer = b.ins().iadd(self.pointer, offset);
        let packed = vector && self.vector;
        let kind = if packed {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        let value = b.ins().load(kind, MemFlags::new(), pointer, 0);
        if vector && !packed {
            b.ins().splat(types::F64.by(2).unwrap(), value)
        } else {
            value
        }
    }
}
/// Expand only a bounded actual literal. The caller retains its source guard.
/// The per-expansion budget counts each ordinal, address/load/splat, and FP op.
pub(super) fn emit_literal_or_loop(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
    vector: bool,
    options: (bool, bool),
) -> Vec<Value> {
    let count = b.func.dfg.resolve_aliases(count);
    let literal = match b.func.dfg.value_def(count) {
        ValueDef::Result(inst, 0) if b.func.dfg.value_type(count) == types::I64 => {
            match b.func.dfg.insts[inst] {
                InstructionData::UnaryImm {
                    opcode: Opcode::Iconst,
                    imm,
                    ..
                } => Some(imm.bits() as u64),
                _ => None,
            }
        }
        _ => None,
    };
    let right_cost = 3 + u64::from(vector && !right.vector);
    let left_cost: u64 = left
        .iter()
        .map(|stream| 5 + u64::from(vector && !stream.vector))
        .sum();
    let cost = literal
        .and_then(|n| n.checked_mul(1 + right_cost + left_cost))
        .and_then(|n| n.checked_add(1 + u64::from(vector)));
    if !options.0 || !literal.is_some_and(|n| n <= 32) || !cost.is_some_and(|n| n <= 384) {
        return emit(b, left, right, count, vector);
    }
    assert!((1..=4).contains(&left.len()));
    let zero = b.ins().f64const(0.0);
    let identity = if vector {
        b.ins().splat(types::F64.by(2).unwrap(), zero)
    } else {
        zero
    };
    let mut sums = vec![identity; left.len()];
    for ordinal in 0..literal.unwrap() {
        let at = b.ins().iconst(types::I64, ordinal as i64);
        let rhs = right.load(b, at, vector);
        for (stream, sum) in left.iter().zip(&mut sums) {
            let lhs = stream.load(b, at, vector);
            let term = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
            let next = f64_arithmetic(b, NativeScalarOp::F64Add, *sum, term);
            if options.1 {
                for result in [term, next] {
                    let inst = b.func.dfg.value_def(result).unwrap_inst();
                    b.func.eager_f64_insts.push(inst);
                }
            }
            *sum = next;
        }
    }
    sums
}

/// One reached right load serves up to four independent left-row sums. SIMD
/// lanes represent separate outputs. Every output keeps original +0, term
/// order, separate rounded multiply and add; no partial or horizontal sums.
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
    vector: bool,
) -> Vec<Value> {
    assert!((1..=4).contains(&left.len()));
    let kind = if vector {
        types::F64.by(2).unwrap()
    } else {
        types::F64
    };
    let cursor = b.declare_var(types::I64);
    let sums = (0..left.len())
        .map(|_| b.declare_var(kind))
        .collect::<Vec<_>>();
    let zero = b.ins().iconst(types::I64, 0);
    let identity = b.ins().f64const(0.0);
    let identity = if vector {
        b.ins().splat(kind, identity)
    } else {
        identity
    };
    b.def_var(cursor, zero);
    for &sum in &sums {
        b.def_var(sum, identity);
    }
    let head = b.create_block();
    let body = b.create_block();
    let done = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let at = b.use_var(cursor);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
    b.ins().brif(more, body, &[], done, &[]);
    b.switch_to_block(body);
    let rhs = right.load(b, at, vector);
    for (&stream, &sum) in left.iter().zip(&sums) {
        let lhs = stream.load(b, at, vector);
        let term = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
        let prior = b.use_var(sum);
        let next = f64_arithmetic(b, NativeScalarOp::F64Add, prior, term);
        b.def_var(sum, next);
    }
    let next = b.ins().iadd_imm(at, 1);
    b.def_var(cursor, next);
    b.ins().jump(head, &[]);
    b.switch_to_block(done);
    sums.into_iter().map(|sum| b.use_var(sum)).collect()
}

#[cfg(test)]
#[path = "numeric_dot_core_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "numeric_literal_dot_tests.rs"]
mod numeric_literal_dot_tests;
