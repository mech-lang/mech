//! Emit the checked binary64 scale operation using integer registers only.
//! The resident kernel divides aligned u128 operands. Here the same exact
//! quotient is produced one bit at a time, without an external division ABI.
use super::{Block, FunctionBuilder, InstBuilder, IntCC, STATUS_ARITHMETIC, Value, guard, types};

/// Consume a bit of the product, keeping the remainder strictly below d.
/// The transient 65th bit always implies a subtraction.
fn digit(b: &mut FunctionBuilder<'_>, r: Value, bit: Value, d: Value) -> (Value, Value) {
    let (twice, carry) = b.ins().uadd_overflow(r, r);
    let next = b.ins().bor(twice, bit);
    let ge = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, next, d);
    let take = b.ins().bor(carry, ge);
    let diff = b.ins().isub(next, d);
    let rem = b.ins().select(take, diff, next);
    (b.ins().uextend(types::I64, take), rem)
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    x: Value,
    n: Value,
    d: Value,
    error: Block,
) -> Value {
    let exponent = b.ins().ushr_imm(x, 52);
    let exponent = b.ins().band_imm(exponent, 2047);
    let finite = b.ins().icmp_imm(IntCC::NotEqual, exponent, 2047);
    guard(b, finite, error, STATUS_ARITHMETIC);
    for term in [n, d] {
        let positive = b.ins().icmp_imm(IntCC::NotEqual, term, 0);
        guard(b, positive, error, STATUS_ARITHMETIC);
    }
    let zero = b.ins().iconst(types::I64, 0);
    let one = b.ins().iconst(types::I64, 1);
    let sign = b.ins().band_imm(x, i64::MIN);
    let fraction = b.ins().band_imm(x, (1_i64 << 52) - 1);
    let hidden = b.ins().iconst(types::I64, 1_i64 << 52);
    let leading = b.ins().select(exponent, hidden, zero);
    let mantissa = b.ins().bor(fraction, leading);
    // (mantissa << 11) * n is at most 128 bits, left aligned. Field
    // measures the current bit position in multiples of 2^-1074.
    let aligned = b.ins().ishl_imm(mantissa, 11);
    let high = b.ins().umulhi(aligned, n);
    let low = b.ins().imul(aligned, n);
    let first = b.ins().select(exponent, exponent, one);
    let field = b.ins().iadd_imm(first, 115);
    let step = b.create_block();
    let round = b.create_block();
    let [hi, lo, rem, acc, field_at_bit] = [(); 5].map(|_| b.append_block_param(step, types::I64));
    b.ins().jump(
        step,
        &[
            high.into(),
            low.into(),
            zero.into(),
            zero.into(),
            field.into(),
        ],
    );
    b.switch_to_block(step);
    let input = b.ins().ushr_imm(hi, 63);
    let (bit, remainder) = digit(b, rem, input, d);
    let upper = b.ins().ishl_imm(hi, 1);
    let carry = b.ins().ushr_imm(lo, 63);
    let upper = b.ins().bor(upper, carry);
    let lower = b.ins().ishl_imm(lo, 1);
    let shifted = b.ins().ishl_imm(acc, 1);
    let quotient = b.ins().bor(shifted, bit);
    let normal = b
        .ins()
        .icmp(IntCC::UnsignedGreaterThanOrEqual, quotient, hidden);
    let at_floor = b.ins().icmp_imm(IntCC::Equal, field_at_bit, 0);
    let done = b.ins().bor(normal, at_floor);
    let next = b.ins().iadd_imm(field_at_bit, -1);
    b.ins().brif(
        done,
        round,
        &[],
        step,
        &[
            upper.into(),
            lower.into(),
            remainder.into(),
            quotient.into(),
            next.into(),
        ],
    );
    b.switch_to_block(round);

    // Round to nearest, ties to even. Both unconsumed product bits and
    // the residual after the guard bit contribute to the sticky bit.
    let guard_bit = b.ins().ushr_imm(upper, 63);
    let (half, residual) = digit(b, remainder, guard_bit, d);
    let tail = b.ins().ishl_imm(upper, 1);
    let tail = b.ins().bor(tail, lower);
    let tail = b.ins().bor(tail, residual);
    let odd = b.ins().band_imm(quotient, 1);
    let sticky_or_odd = b.ins().bor(tail, odd);
    let increment = b.ins().select(sticky_or_odd, half, zero);
    let rounded = b.ins().iadd(quotient, increment);
    // Addition accounts for the implicit leading bit and rounding carry.
    let valid = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThan, field_at_bit, 2046);
    guard(b, valid, error, STATUS_ARITHMETIC);
    let base = b.ins().ishl_imm(field_at_bit, 52);
    let magnitude = b.ins().iadd(base, rounded);
    let valid = b.ins().icmp_imm(
        IntCC::UnsignedLessThan,
        magnitude,
        0x7ff0_0000_0000_0000_i64,
    );
    guard(b, valid, error, STATUS_ARITHMETIC);
    b.ins().bor(sign, magnitude)
}
