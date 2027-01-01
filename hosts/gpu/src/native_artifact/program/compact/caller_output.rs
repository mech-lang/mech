//! Admission for the compact caller-output packet and destination ABI.
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

pub(super) const SYMBOL: &str = "mech_compact_f64_group_into_v1";

pub(super) fn signature(ordinary: &Signature) -> Signature {
    let mut signature = ordinary.clone();
    signature.params = vec![AbiParam::new(types::I64); 3];
    signature
}

pub(super) fn extent_guard(
    b: &mut FunctionBuilder<'_>,
    data: Value,
    cells: Value,
    expected: u64,
) -> (Value, Value) {
    let capacity = b.ins().icmp_imm(IntCC::Equal, cells, expected as i64);
    let present = b.ins().icmp_imm(IntCC::NotEqual, data, 0);
    let low = b.ins().band_imm(data, 7);
    let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
    let good = b.ins().band(capacity, present);
    let good = b.ins().band(good, aligned);
    let bytes = b.ins().iconst(types::I64, (expected * 8) as i64);
    let (end, overflow) = b.ins().uadd_overflow(data, bytes);
    let in_range = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    (end, b.ins().band(good, in_range))
}

// The caller's unpublished destination must also be separate from the
// descriptor words, whose span is independent of the source array spans.
pub(super) fn packet_disjoint(
    b: &mut FunctionBuilder<'_>,
    data: Value,
    end: Value,
    packet: Value,
    words: usize,
) -> Value {
    let size = b.ins().iconst(types::I64, (words * 8) as i64);
    let (limit, overflow) = b.ins().uadd_overflow(packet, size);
    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    let separate = disjoint(b, data, end, packet, limit);
    b.ins().band(valid, separate)
}

pub(super) fn disjoint(
    b: &mut FunctionBuilder<'_>,
    first: Value,
    first_end: Value,
    second: Value,
    second_end: Value,
) -> Value {
    let left = b
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, first_end, second);
    let right = b
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, second_end, first);
    b.ins().bor(left, right)
}

/// The nonempty spans have checked ends and a representable sum of lengths.
/// The wrapping distance from the second end to the first base is in
/// [0, 2^64 - first_bytes - second_bytes] exactly when they are disjoint.
pub(super) fn fixed_spans_disjoint(
    b: &mut FunctionBuilder<'_>,
    first: Value,
    first_bytes: u64,
    second: Value,
    second_bytes: u64,
) -> Value {
    let second_end = b.ins().iadd_imm(second, second_bytes as i64);
    let distance = b.ins().isub(first, second_end);
    let limit = 0u64.wrapping_sub(first_bytes + second_bytes);
    b.ins()
        .icmp_imm(IntCC::UnsignedLessThanOrEqual, distance, limit as i64)
}
