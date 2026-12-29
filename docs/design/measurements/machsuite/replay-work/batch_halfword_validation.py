from pathlib import Path


path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
text = path.read_text()


def replace_once(old, new):
    global text
    assert text.count(old) == 1, old
    text = text.replace(old, new, 1)


replace_once("    groups: u64,\n    magnitude: i64,\n    lane: Lane,", "    count: Value,\n    magnitude: i64,\n    lane: Lane,")
replace_once("debug_assert!(groups > 0 && (0..i64::from(i32::MAX)).contains(&magnitude));",
             "debug_assert!((0..i64::from(i32::MAX)).contains(&magnitude));")
replace_once("    let count = b.ins().iconst(types::I64, groups as i64);\n", "")
marker = "fn scan(\n"
replace_once(marker, """// Check four packed groups together. Until the check succeeds, the
// halfwords written within this batch are private and may be overwritten
// by the signed scan from the batch's first word.
fn checked_halfword_peak(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    scratch: Value,
    groups: Value,
    magnitude: i64,
) -> Value {
    use cranelift_codegen::ir::Endianness;

    let halfwords = types::I16X8;
    let little = MemFlags::new().with_endianness(Endianness::Little);
    let read = little.with_readonly();
    let zero = b.ins().iconst(types::I16, 0);
    let clear = b.ins().splat(halfwords, zero);
    let limit = b.ins().iconst(types::I16, magnitude);
    let limit = b.ins().splat(halfwords, limit);
    let batch_size = b.ins().iconst(types::I64, 4);
    let false_value = b.ins().iconst(types::I8, 0);

    let batch = b.create_block();
    let group = b.create_block();
    let check = b.create_block();
    let advance = b.create_block();
    let signed = b.create_block();
    b.set_cold_block(signed);
    let success = b.create_block();
    let done = b.create_block();
    let bad = b.append_block_param(done, types::I8);
    let [batch_src, batch_dst, remaining] =
        [(); 3].map(|_| b.append_block_param(batch, types::I64));
    let [src, dst, left] = [(); 3].map(|_| b.append_block_param(group, types::I64));
    let peak = b.append_block_param(group, halfwords);
    let upper = b.append_block_param(group, halfwords);

    b.ins().jump(batch, &[base.into(), scratch.into(), groups.into()]);
    b.switch_to_block(batch);
    let count = b.ins().umin(remaining, batch_size);
    b.ins().jump(group, &[
        batch_src.into(), batch_dst.into(), count.into(), clear.into(), clear.into(),
    ]);

    b.switch_to_block(group);
    let load = |b: &mut FunctionBuilder<'_>, index| {
        let (packed, h1, h2, h3) =
            b.ins().load_deinterleaved_i16x8(halfwords, read, src, index * 64);
        let upper = b.ins().bor(h1, h2);
        (packed, b.ins().bor(upper, h3))
    };
    let [(first, high_a), (second, high_b)] = [0, 1].map(|i| load(b, i));
    let lo = b.ins().bitcast(types::F64X2, little, first);
    let hi = b.ins().bitcast(types::F64X2, little, second);
    b.ins().store_f64x2_pair(MemFlags::new(), lo, hi, dst, 0);
    let [(third, high_c), (fourth, high_d)] = [2, 3].map(|i| load(b, i));
    let lo = b.ins().bitcast(types::F64X2, little, third);
    let hi = b.ins().bitcast(types::F64X2, little, fourth);
    b.ins().store_f64x2_pair(MemFlags::new(), lo, hi, dst, 32);

    let low_a = b.ins().umax(first, second);
    let low_b = b.ins().umax(third, fourth);
    let low = b.ins().umax(low_a, low_b);
    let peak = b.ins().umax(peak, low);
    let high_a = b.ins().bor(high_a, high_b);
    let high_c = b.ins().bor(high_c, high_d);
    let high = b.ins().bor(high_a, high_c);
    let upper = b.ins().bor(upper, high);

    let src = b.ins().iadd_imm(src, 32 * 8);
    let dst = b.ins().iadd_imm(dst, 32 * 2);
    let left = b.ins().iadd_imm(left, -1);
    let next = [src, dst, left, peak, upper].map(Into::into);
    b.ins().brif(left, group, &next, check, &[]);

    b.switch_to_block(check);
    // A zero upper field and a low halfword at most the exact limit
    // prove the original word is in the nonnegative admitted interval.
    let too_large = b.ins().icmp(IntCC::UnsignedGreaterThan, peak, limit);
    let invalid = b.ins().bor(upper, too_large);
    let invalid = b.ins().vany_true(invalid);
    b.ins().brif(invalid, signed, &[], advance, &[]);

    b.switch_to_block(advance);
    let remaining = b.ins().isub(remaining, count);
    b.ins().brif(remaining, batch, &[src.into(), dst.into(), remaining.into()], success, &[]);
    b.switch_to_block(success);
    b.ins().jump(done, &[false_value.into()]);
    b.switch_to_block(signed);
    let invalid = packed_peak(b, batch_src, batch_dst, b.block_params(batch)[2], magnitude, Lane::I16);
    b.ins().jump(done, &[invalid.into()]);
    b.switch_to_block(done);
    bad
}

""" + marker)
replace_once("""        let exceeded = packed_peak(b, base, destination, groups, magnitude, lane);""",
"""        let count = b.ins().iconst(types::I64, groups as i64);
        let exceeded = match lane {
            Lane::I16 if groups >= 4 => checked_halfword_peak(b, base, destination, count, magnitude),
            _ => packed_peak(b, base, destination, count, magnitude, lane),
        };""")
replace_once("        (true, 131, 19_000),", "        (true, 131, 19_000),\n        (true, 289, 19_000),")
replace_once("""                max + 1,
                i64::MAX,
            ] {
                let mut buffer: Vec<i64> = (0..count + 2).map(|i| (i % 3) as i64 - 1).collect();""",
"""                max + 1,
                1_i64 << 16,
                1_i64 << 32,
                1_i64 << 48,
                i64::MAX,
            ] {
                let mut buffer: Vec<i64> =
                    (0..count + 2).map(|i| ((i % 3) as i64).min(limit)).collect();""")
# Keep the original unprocessed count live for signed replay.
replace_once("""    let remaining = b.ins().isub(remaining, count);
    b.ins().brif(remaining, batch, &[src.into(), dst.into(), remaining.into()], success, &[]);""",
"""    let rest = b.ins().isub(remaining, count);
    b.ins().brif(rest, batch, &[src.into(), dst.into(), rest.into()], success, &[]);""")
replace_once("b.block_params(batch)[2], magnitude, Lane::I16", "remaining, magnitude, Lane::I16")
path.write_text(text)
