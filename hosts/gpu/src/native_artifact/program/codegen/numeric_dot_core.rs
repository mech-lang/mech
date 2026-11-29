//! Strict ordered reductions shared by products and source-proved dot maps.
//! Streams are compiler SSA recipes, never runtime dispatch or storage. The
//! caller proves each reached load's full bounds and immutable loan lifetime.
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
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
    /// Emission hint only: the packed path still checks the actual signed step.
    pub reverse: bool,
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
/// One reached right load serves up to four independent left-row sums. Output
/// SIMD lanes remain separate outputs. Scalar-output unit streams may instead
/// multiply two independent terms together, then add each product to the same
/// original accumulator in order. No partial/horizontal sums or FMA.
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
    vector: bool,
) -> Vec<Value> {
    emit_impl(
        b,
        left,
        right,
        count,
        vector,
        #[cfg(test)]
        None,
    )
}
fn emit_impl(
    b: &mut FunctionBuilder<'_>,
    left: &[Stream],
    right: Stream,
    count: Value,
    vector: bool,
    #[cfg(test)] pair_visits: Option<cranelift_frontend::Variable>,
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
    if !vector {
        let entry = b.create_block();
        let pair_head = b.create_block();
        let pair_body = b.create_block();
        let mut eligible = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 2);
        for stream in left.iter().chain(core::iter::once(&right)) {
            let unit = b.ins().icmp_imm(
                IntCC::Equal,
                stream.step,
                if stream.reverse { -8 } else { 8 },
            );
            eligible = b.ins().band(eligible, unit);
        }
        b.ins().brif(eligible, entry, &[], head, &[]);
        b.switch_to_block(entry);
        // Each reverse pair starts at its second (lower-addressed) original
        // term. This adjustment runs once, never in the paired term body.
        let pointers = left
            .iter()
            .chain(core::iter::once(&right))
            .map(|stream| {
                let pointer = if stream.reverse {
                    b.ins().iadd_imm(stream.pointer, -8)
                } else {
                    stream.pointer
                };
                let variable = b.declare_var(types::I64);
                b.def_var(variable, pointer);
                variable
            })
            .collect::<Vec<_>>();
        b.ins().jump(pair_head, &[]);
        b.switch_to_block(pair_head);
        let at = b.use_var(cursor);
        let remaining = b.ins().isub(count, at);
        let pair = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
        b.ins().brif(pair, pair_body, &[], head, &[]);
        b.switch_to_block(pair_body);
        let pointer = b.use_var(pointers[left.len()]);
        let rhs = pair_load(b, pointer, right.reverse);
        for ((&stream, &pointer), &sum) in left.iter().zip(&pointers).zip(&sums) {
            let pointer = b.use_var(pointer);
            let lhs = pair_load(b, pointer, stream.reverse);
            let terms = f64_arithmetic(b, NativeScalarOp::F64Mul, lhs, rhs);
            let first = b.ins().extractlane(terms, 0);
            let second = b.ins().extractlane(terms, 1);
            let prior = b.use_var(sum);
            let first = f64_arithmetic(b, NativeScalarOp::F64Add, prior, first);
            let next = f64_arithmetic(b, NativeScalarOp::F64Add, first, second);
            b.def_var(sum, next);
        }
        for (&pointer, stream) in pointers
            .iter()
            .zip(left.iter().chain(core::iter::once(&right)))
        {
            let prior = b.use_var(pointer);
            let next = b
                .ins()
                .iadd_imm(prior, if stream.reverse { -16 } else { 16 });
            b.def_var(pointer, next);
        }
        #[cfg(test)]
        if let Some(visits) = pair_visits {
            let prior = b.use_var(visits);
            let next = b.ins().iadd_imm(prior, 1);
            b.def_var(visits, next);
        }
        let next = b.ins().iadd_imm(at, 2);
        b.def_var(cursor, next);
        b.ins().jump(pair_head, &[]);
    } else {
        b.ins().jump(head, &[]);
    }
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

fn pair_load(b: &mut FunctionBuilder<'_>, pointer: Value, reverse: bool) -> Value {
    let kind = types::F64.by(2).unwrap();
    let value = b.ins().load(kind, MemFlags::new(), pointer, 0);
    if !reverse {
        return value;
    }
    // A contiguous 8-byte rotation admits AArch64 EXT. Explicit bitcast
    // endianness preserves whole F64 lane bits, including NaN payloads.
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let bytes = b.ins().bitcast(types::I8X16, flags, value);
    let mask = b
        .func
        .dfg
        .immediates
        .push(ConstantData::from((8u8..24).collect::<Vec<_>>()));
    let bytes = b.ins().shuffle(bytes, bytes, mask);
    b.ins().bitcast(kind, flags, bytes)
}

#[cfg(test)]
#[path = "numeric_dot_core_tests.rs"]
mod tests;
