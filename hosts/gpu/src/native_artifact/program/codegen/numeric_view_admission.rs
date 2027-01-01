//! Admission of fixed F64 views at a native call boundary.

use cranelift_codegen::ir::{InstBuilder, Value, condcodes::IntCC};
use cranelift_frontend::FunctionBuilder;

// A non-null base whose end does not wrap maps to a single interval.
pub(in crate::native_artifact::program) fn span_fits(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    bytes: u64,
) -> Value {
    let before = b.ins().iadd_imm(base, -1);
    b.ins().icmp_imm(
        IntCC::UnsignedLessThanOrEqual,
        before,
        (u64::MAX - bytes - 1) as i64,
    )
}

pub(in crate::native_artifact::program) fn shape_difference(
    b: &mut FunctionBuilder<'_>,
    actual: [Value; 3],
    expected: [u64; 3],
) -> Value {
    let [count, rows, columns] =
        core::array::from_fn(|i| b.ins().bxor_imm(actual[i], expected[i] as i64));
    let difference = b.ins().bor(count, rows);
    b.ins().bor(difference, columns)
}

pub(in crate::native_artifact::program) fn exact_f64_view(
    b: &mut FunctionBuilder<'_>,
    [base, count, capacity, rows, columns]: [Value; 5],
    [cells, height, width]: [u64; 3],
    require_alignment: bool,
) -> Value {
    let mut delta = shape_difference(b, [count, rows, columns], [cells, height, width]);
    if require_alignment {
        let low = b.ins().band_imm(base, 7);
        delta = b.ins().bor(delta, low);
    }
    let exact = b.ins().icmp_imm(IntCC::Equal, delta, 0);
    let enough = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, capacity, cells as i64);
    let span = span_fits(b, base, cells * 8);
    let geometry = b.ins().band(exact, enough);
    b.ins().band(geometry, span)
}
