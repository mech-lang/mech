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
        let pointer = self.address_at(b, at);
        self.load_at(b, pointer, vector)
    }
    fn address_at(self, b: &mut FunctionBuilder<'_>, at: Value) -> Value {
        let offset = b.ins().imul(at, self.step);
        b.ins().iadd(self.pointer, offset)
    }
    fn load_at(self, b: &mut FunctionBuilder<'_>, pointer: Value, vector: bool) -> Value {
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
/// A product tile has one common reduction position across adjacent rows.
/// Comprehension reductions may instead supply unrelated signed streams.
enum LeftStreams<'a> {
    Independent(&'a [Stream]),
    Rows {
        first: Stream,
        pitch: Value,
        count: usize,
    },
}
impl LeftStreams<'_> {
    fn count(&self) -> usize {
        match self {
            Self::Independent(streams) => streams.len(),
            Self::Rows { count, .. } => *count,
        }
    }
    fn load_each(
        self,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        vector: bool,
        mut term: impl FnMut(&mut FunctionBuilder<'_>, usize, Value),
    ) {
        match self {
            Self::Independent(streams) => {
                for (index, &stream) in streams.iter().enumerate() {
                    let value = stream.load(b, at, vector);
                    term(b, index, value);
                }
            }
            Self::Rows {
                first,
                pitch,
                count,
            } => {
                let mut pointer = first.address_at(b, at);
                for index in 0..count {
                    if index > 0 {
                        pointer = b.ins().iadd(pointer, pitch);
                    }
                    let value = first.load_at(b, pointer, vector);
                    term(b, index, value);
                }
            }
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
    emit_inner(
        b,
        LeftStreams::Independent(left),
        right,
        count,
        vector,
        None,
    )
    .0
}
pub(super) fn emit_rows(
    b: &mut FunctionBuilder<'_>,
    first: Stream,
    row_pitch: Value,
    rows: usize,
    right: Stream,
    count: Value,
    vector: bool,
) -> Vec<Value> {
    let left = LeftStreams::Rows {
        first,
        pitch: row_pitch,
        count: rows,
    };
    emit_inner(b, left, right, count, vector, None).0
}
pub(super) fn emit_recorded(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
    vector: bool,
    maximum: u64,
) -> (Vec<Value>, Vec<super::numeric_transaction::LoopBound>) {
    emit_inner(
        b,
        LeftStreams::Independent(left),
        right,
        count,
        vector,
        Some(maximum),
    )
}
fn emit_inner(
    b: &mut FunctionBuilder<'_>,
    left: LeftStreams<'_>,
    right: Stream,
    count: Value,
    vector: bool,
    maximum: Option<u64>,
) -> (Vec<Value>, Vec<super::numeric_transaction::LoopBound>) {
    assert!((1..=4).contains(&left.count()));
    let kind = if vector {
        types::F64.by(2).unwrap()
    } else {
        types::F64
    };
    let cursor = b.declare_var(types::I64);
    let sums = (0..left.count())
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
    left.load_each(b, at, vector, |b, index, lhs| {
        let sum = sums[index];
        let term = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
        let prior = b.use_var(sum);
        let next = f64_arithmetic(b, NativeScalarOp::F64Add, prior, term);
        b.def_var(sum, next);
    });
    let next = b.ins().iadd_imm(at, 1);
    b.def_var(cursor, next);
    b.ins().jump(head, &[]);
    b.switch_to_block(done);
    let sums = sums.into_iter().map(|sum| b.use_var(sum)).collect();
    let loops = maximum
        .map(|maximum| super::numeric_transaction::LoopBound {
            header: head,
            latches: std::collections::BTreeSet::from([body]),
            maximum,
        })
        .into_iter()
        .collect();
    (sums, loops)
}

/// Traverse the common reduction dimension once for a bounded output tile.
/// Each accumulator keeps the original order and holds one scalar or pair.
pub(super) fn emit_register_tile(
    b: &mut FunctionBuilder<'_>,
    left: Stream,
    row_pitch: Value,
    height: usize,
    right: Stream,
    packs: usize,
    count: Value,
) -> Vec<Value> {
    debug_assert!((1..=4).contains(&height));
    debug_assert!(packs == 1 || (packs == 2 && right.vector));
    let vector = right.vector;
    let kind = if vector { types::F64X2 } else { types::F64 };
    let zero = b.ins().f64const(0.0);
    let identity = if vector {
        b.ins().splat(kind, zero)
    } else {
        zero
    };
    let body = b.create_block();
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(body, types::I64);
    }
    for _ in 0..height * packs {
        b.append_block_param(body, kind);
        b.append_block_param(done, kind);
    }
    let initial = vec![identity.into(); height * packs];
    let mut first = vec![left.pointer.into(), right.pointer.into(), count.into()];
    first.extend_from_slice(&initial);
    b.ins().brif(count, body, &first, done, &initial);
    b.switch_to_block(body);
    let params = b.block_params(body).to_vec();
    let [lhs, rhs, remaining] = [params[0], params[1], params[2]];
    let mut left_row = lhs;
    let factors = (0..height)
        .map(|row| {
            if row > 0 {
                left_row = b.ins().iadd(left_row, row_pitch);
            }
            left.load_at(b, left_row, vector)
        })
        .collect::<Vec<_>>();
    let mut sums = Vec::with_capacity(height * packs);
    for (pack, group) in params[3..].chunks_exact(height).enumerate() {
        let right_at = b.ins().iadd_imm(rhs, 16 * pack as i64);
        let right_term = right.load_at(b, right_at, vector);
        for (&left_term, &sum) in factors.iter().zip(group) {
            let term = f64_arithmetic(b, NativeScalarOp::F64Mul, left_term, right_term);
            let sum = f64_arithmetic(b, NativeScalarOp::F64Add, sum, term);
            sums.push(sum.into());
        }
    }
    let next = b.ins().iadd_imm(remaining, -1);
    let lhs = b.ins().iadd(lhs, left.step);
    let rhs = b.ins().iadd(rhs, right.step);
    let mut update = vec![lhs.into(), rhs.into(), next.into()];
    update.extend_from_slice(&sums);
    b.ins().brif(next, body, &update, done, &sums);
    b.switch_to_block(done);
    b.block_params(done).to_vec()
}

#[cfg(test)]
#[path = "numeric_dot_core_tests.rs"]
mod tests;
