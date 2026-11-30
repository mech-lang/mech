//! Strict ordered reductions shared by products and source-proved dot maps.
//! Streams are compiler SSA recipes, never runtime dispatch or storage. The
//! caller proves each reached load's full bounds and immutable loan lifetime.
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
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

/// Execute a bounded number of original ordered terms using the original
/// ordinal-times-signed-step addressing and the same four accumulators.
fn emit_short_terms(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    mut ordinal: Value,
    sums: &mut [Value],
    width: usize,
) -> Value {
    for _ in 0..width {
        let rhs = right.load(b, ordinal, true);
        for (stream, sum) in left.iter().zip(sums.iter_mut()) {
            let lhs = stream.load(b, ordinal, true);
            let product = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
            *sum = f64_arithmetic(b, NativeScalarOp::F64Add, *sum, product);
        }
        ordinal = b.ins().iadd_imm(ordinal, 1);
    }
    ordinal
}

fn short_state(remaining: Value, ordinal: Value, sums: &[Value]) -> Vec<BlockArg> {
    [remaining, ordinal]
        .into_iter()
        .chain(sums.iter().copied())
        .map(Into::into)
        .collect()
}

fn append_short_state(
    b: &mut FunctionBuilder<'_>,
    block: cranelift_codegen::ir::Block,
    kind: cranelift_codegen::ir::Type,
) {
    b.append_block_param(block, types::I64);
    b.append_block_param(block, types::I64);
    for _ in 0..4 {
        b.append_block_param(block, kind);
    }
}

/// For K<32, seven guarded four-term arms lead to a common two/one-term tail.
/// Each false edge carries current state to the tail, so different reached
/// arms supply real phi inputs. Larger reductions retain the original core.
pub(super) fn emit_short_guarded(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
) -> Vec<Value> {
    b.func.integer_operand_remat = true;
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
    let mut remaining = count;
    let mut ordinal = b.ins().iconst(types::I64, 0);
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(kind, zero);
    let mut sums = vec![zero; 4];
    let small_tail = b.create_block();
    append_short_state(b, small_tail, kind);
    for arm in 0..7 {
        let body = b.create_block();
        let enough = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 4);
        b.ins().brif(
            enough,
            body,
            &[],
            small_tail,
            &short_state(remaining, ordinal, &sums),
        );
        b.switch_to_block(body);
        ordinal = emit_short_terms(b, left, right, ordinal, &mut sums, 4);
        remaining = b.ins().iadd_imm(remaining, -4);
        if arm == 6 {
            b.ins()
                .jump(small_tail, &short_state(remaining, ordinal, &sums));
        } else {
            let next = b.create_block();
            b.ins().jump(next, &[]);
            b.switch_to_block(next);
        }
    }

    b.switch_to_block(small_tail);
    let state = b.block_params(small_tail).to_vec();
    remaining = state[0];
    ordinal = state[1];
    sums = state[2..].to_vec();
    for width in [2i64, 1] {
        let body = b.create_block();
        let next = b.create_block();
        append_short_state(b, next, kind);
        let enough = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, width);
        b.ins().brif(
            enough,
            body,
            &[],
            next,
            &short_state(remaining, ordinal, &sums),
        );
        b.switch_to_block(body);
        let mut reached_sums = sums.clone();
        let reached_ordinal =
            emit_short_terms(b, left, right, ordinal, &mut reached_sums, width as usize);
        let reached_remaining = b.ins().iadd_imm(remaining, -width);
        b.ins().jump(
            next,
            &short_state(reached_remaining, reached_ordinal, &reached_sums),
        );
        b.switch_to_block(next);
        let state = b.block_params(next).to_vec();
        remaining = state[0];
        ordinal = state[1];
        sums = state[2..].to_vec();
    }
    b.ins().jump(
        done,
        &sums.iter().copied().map(Into::into).collect::<Vec<_>>(),
    );
    b.switch_to_block(done);
    b.block_params(done).to_vec()
}

#[cfg(test)]
#[path = "numeric_dot_core_tests.rs"]
mod tests;
