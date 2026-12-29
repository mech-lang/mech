from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()


def replace(before, after):
    global source
    assert source.count(before) == 1, before
    source = source.replace(before, after)


replace("""fn packed_peak(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    scratch: Value,
    groups: u64,
    magnitude: i64,
    lane: Lane,
) -> Value {""", """#[derive(Clone, Copy)]
enum PackedRange {
    Nonnegative,
    Signed,
}

fn packed_peak(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    scratch: Value,
    groups: u64,
    magnitude: i64,
    lane: Lane,
    range: PackedRange,
) -> Value {""")
replace("""            // Saturation sends every out-of-width value to an endpoint.
            // Both endpoints exceed the admitted magnitude. Unsigned max
            // rejects the minimum signed value even after wrapping abs.
            let absolute = b.ins().iabs(packed);
            peaks[index] = b.ins().umax(peaks[index], absolute);""", """            // Both saturation endpoints fail the bound. An unsigned
            // peak also rejects any negative lane in the nonnegative scan.
            let value = match range {
                PackedRange::Nonnegative => packed,
                PackedRange::Signed => b.ins().iabs(packed),
            };
            peaks[index] = b.ins().umax(peaks[index], value);""")
replace("""    let peak = b.ins().umax(low, high);
    let bound = b.ins().iconst(ty.lane_type(), magnitude);""", """    let peak = b.ins().umax(low, high);
    exceeds_packed_peak(b, peak, magnitude, lane)
}

fn exceeds_packed_peak(
    b: &mut FunctionBuilder<'_>,
    peak: Value,
    magnitude: i64,
    lane: Lane,
) -> Value {
    let ty = lane.vector();
    let bound = b.ins().iconst(ty.lane_type(), magnitude);""")
replace("""fn scan(
    b: &mut FunctionBuilder<'_>,""", """// Saturation leaves every in-range word unchanged and sends all larger
// magnitudes to a value outside the bound. The narrow bank therefore
// suffices for an exact signed validation when the unsigned proof fails.
fn signed_peak_from_bank(
    b: &mut FunctionBuilder<'_>,
    bank: Value,
    groups: u64,
    magnitude: i64,
    lane: Lane,
) -> Value {
    debug_assert!(groups > 0);
    let ty = lane.vector();
    let zero = b.ins().iconst(ty.lane_type(), 0);
    let initial = b.ins().splat(ty, zero);
    let count = b.ins().iconst(types::I64, groups as i64);
    let body = b.create_block();
    let done = b.create_block();
    let cursor = b.append_block_param(body, types::I64);
    let remaining = b.append_block_param(body, types::I64);
    let mut peak = b.append_block_param(body, ty);
    b.ins().jump(body, &[bank.into(), count.into(), initial.into()]);
    b.switch_to_block(body);
    for offset in [0, 16, 32, 48] {
        let packed = b.ins().load(ty, MemFlags::new(), cursor, offset);
        let absolute = b.ins().iabs(packed);
        peak = b.ins().umax(peak, absolute);
    }
    let next = b.ins().iadd_imm(cursor, 64);
    let left = b.ins().iadd_imm(remaining, -1);
    b.ins().brif(left, body, &[next.into(), left.into(), peak.into()], done, &[]);
    b.switch_to_block(done);
    exceeds_packed_peak(b, peak, magnitude, lane)
}

fn scan_packed_range(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    bank: Value,
    groups: u64,
    magnitude: i64,
    lane: Lane,
) -> Value {
    use PackedRange::{Nonnegative, Signed};

    debug_assert!(groups >= 2);
    let first_miss = packed_peak(b, base, bank, 1, magnitude, lane, Nonnegative);
    let remaining = groups - 1;
    let next_source = b.ins().iadd_imm(base, (4 * lane.group() * 8) as i64);
    let next_pack = b.ins().iadd_imm(bank, 64);
    let signed = b.create_block();
    let fast = b.create_block();
    let validate = b.create_block();
    let done = b.create_block();
    let result = b.append_block_param(done, types::I8);
    b.ins().brif(first_miss, signed, &[], fast, &[]);

    b.switch_to_block(signed);
    // If the first block missed, use the signed pack for the rest.
    let first_bad = signed_peak_from_bank(b, bank, 1, magnitude, lane);
    let rest_bad = packed_peak(b, next_source, next_pack, remaining, magnitude, lane, Signed);
    let bad = b.ins().bor(first_bad, rest_bad);
    b.ins().jump(done, &[bad.into()]);

    b.switch_to_block(fast);
    let missed = packed_peak(b, next_source, next_pack, remaining, magnitude, lane, Nonnegative);
    let good = b.ins().iconst(types::I8, 0);
    b.ins().brif(missed, validate, &[], done, &[good.into()]);

    b.switch_to_block(validate);
    b.set_cold_block(validate);
    let bad = signed_peak_from_bank(b, next_pack, remaining, magnitude, lane);
    b.ins().jump(done, &[bad.into()]);
    b.switch_to_block(done);
    result
}

fn scan(
    b: &mut FunctionBuilder<'_>,""")
replace("""        let exceeded = packed_peak(b, base, destination, groups, magnitude, lane);""",
        """        let exceeded = scan_packed_range(b, base, destination, groups, magnitude, lane);""")
path.write_text(source)
