//! Strict ordered reductions shared by products and source-proved dot maps.
//! Streams are compiler SSA recipes, never runtime dispatch or storage. The
//! caller proves each reached load's full bounds and immutable loan lifetime.
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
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

/// A bounded 16/8/4/2/1 ladder for the existing four-row, two-column
/// product tile. This is emission-only: current K selects a straight-line
/// path, while larger reductions retain the unchanged ordinary core.
/// Each reached term reads the original right stream, then each left stream,
/// and updates the same four accumulators in the original order. Stream loads
/// use the original ordinal-times-step address rule and current sealed loan.
pub(super) fn emit_short_guarded(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
) -> Vec<Value> {
    assert_eq!(left.len(), 4);
    assert!(right.vector && left.iter().all(|stream| !stream.vector));
    let kind = types::F64.by(2).unwrap();
    let short = b.create_block();
    let ordinary = b.create_block();
    let done = b.create_block();
    for _ in 0..4 {
        b.append_block_param(done, kind);
    }
    let fits = b.ins().icmp_imm(IntCC::UnsignedLessThan, count, 32);
    b.ins().brif(fits, short, &[], ordinary, &[]);

    b.switch_to_block(ordinary);
    let original = emit(b, left, right, count, true);
    b.ins().jump(
        done,
        &original.iter().copied().map(Into::into).collect::<Vec<_>>(),
    );

    b.switch_to_block(short);
    let remaining = b.declare_var(types::I64);
    b.def_var(remaining, count);
    let ordinal = b.declare_var(types::I64);
    let first = b.ins().iconst(types::I64, 0);
    b.def_var(ordinal, first);
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(kind, zero);
    let sums = (0..4)
        .map(|_| {
            let sum = b.declare_var(kind);
            b.def_var(sum, zero);
            sum
        })
        .collect::<Vec<_>>();
    for width in [16i64, 8, 4, 2, 1] {
        let body = b.create_block();
        let next = b.create_block();
        let rest = b.use_var(remaining);
        let enough = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, rest, width);
        b.ins().brif(enough, body, &[], next, &[]);
        b.switch_to_block(body);
        for _ in 0..width {
            let at = b.use_var(ordinal);
            let rhs = right.load(b, at, true);
            for (&stream, &sum) in left.iter().zip(&sums) {
                let lhs = stream.load(b, at, true);
                let product = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
                let prior = b.use_var(sum);
                let value = f64_arithmetic(b, NativeScalarOp::F64Add, prior, product);
                b.def_var(sum, value);
            }
            let next_ordinal = b.ins().iadd_imm(at, 1);
            b.def_var(ordinal, next_ordinal);
        }
        let rest = b.use_var(remaining);
        let rest = b.ins().iadd_imm(rest, -width);
        b.def_var(remaining, rest);
        b.ins().jump(next, &[]);
        b.switch_to_block(next);
    }
    let result = sums.iter().map(|&sum| b.use_var(sum)).collect::<Vec<_>>();
    b.ins().jump(
        done,
        &result.iter().copied().map(Into::into).collect::<Vec<_>>(),
    );
    b.switch_to_block(done);
    b.block_params(done).to_vec()
}

#[cfg(test)]
#[path = "numeric_dot_core_tests.rs"]
mod tests;
