"""Apply the checked contiguous-lane pack experiment to the existing compact emitter."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()


def replace(old, new):
    global source
    assert source.count(old) == 1, old
    source = source.replace(old, new)


replace(
    "    AbiParam, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,",
    "    AbiParam, ConstantData, Endianness, InstBuilder, MemFlags, StackSlotData, StackSlotKind,\n"
    "    Value, condcodes::IntCC, types,",
)

replace("fn packed_peak(\n", """#[derive(Clone, Copy)]
enum PackCheck {
    Signed(Lane),
    NonnegativeHalfwords,
}

// Separate the low 32 and then the low 16 bits of eight consecutive
// words. These shuffles and the raw-word check have independent consumers.
fn pack_nonnegative_halfwords(
    b: &mut FunctionBuilder<'_>,
    src: Value,
    at: i32,
    prior: Value,
) -> (Value, Value) {
    let bits = MemFlags::new().with_endianness(Endianness::Little);
    let read = MemFlags::new().with_readonly();
    let (p, q) = b.ins().load_f64x2_pair(types::F64X2, read, src, at);
    let (r, s) = b.ins().load_f64x2_pair(types::F64X2, read, src, at + 32);
    let [p, q, r, s] = [p, q, r, s].map(|v| b.ins().bitcast(types::I8X16, bits, v));
    let low_words = b.func.dfg.immediates.push(ConstantData::from(
        &[0, 1, 2, 3, 8, 9, 10, 11, 16, 17, 18, 19, 24, 25, 26, 27][..],
    ));
    let low_halves = b.func.dfg.immediates.push(ConstantData::from(
        &[0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 20, 21, 24, 25, 28, 29][..],
    ));
    let a = b.ins().shuffle(p, q, low_words);
    let c = b.ins().shuffle(r, s, low_words);
    let packed = b.ins().shuffle(a, c, low_halves);
    let a = b.ins().bor(p, q);
    let c = b.ins().bor(r, s);
    let words = b.ins().bor(a, c);
    let peak = b.ins().bor(prior, words);
    (b.ins().bitcast(types::F64X2, bits, packed), peak)
}

fn packed_peak(
""")

replace("""    groups: u64,
    magnitude: i64,
    lane: Lane,
) -> Value {
    use cranelift_codegen::ir::Endianness;

    debug_assert!(groups > 0 && (0..i64::from(i32::MAX)).contains(&magnitude));
    let flags = MemFlags::new().with_readonly();
    let lanes = MemFlags::new().with_endianness(Endianness::Little);
    let ty = lane.vector();
    let zero = b.ins().iconst(ty.lane_type(), 0);
    let initial = b.ins().splat(ty, zero);
    let count = b.ins().iconst(types::I64, groups as i64);""", """    count: Value,
    magnitude: i64,
    check: PackCheck,
) -> Value {
    debug_assert!((0..i64::from(i32::MAX)).contains(&magnitude));
    let flags = MemFlags::new().with_readonly();
    let lanes = MemFlags::new().with_endianness(Endianness::Little);
    let (lane, ty) = match check {
        PackCheck::Signed(lane) => (lane, lane.vector()),
        PackCheck::NonnegativeHalfwords => (Lane::I16, types::I8X16),
    };
    let zero = b.ins().iconst(ty.lane_type(), 0);
    let initial = b.ins().splat(ty, zero);""")

replace("""    // Unsigned maxima are exact and associative. Keep one carry per
    // packed vector so the next group does not wait on all four updates.""", """    // Keep one independent range summary per packed vector.""")
replace("""        let [first, second] = [2 * pair, 2 * pair + 1].map(|index| {
            let mut four""", """        let [first, second] = [2 * pair, 2 * pair + 1].map(|index| {
            if matches!(check, PackCheck::NonnegativeHalfwords) {
                let (packed, peak) =
                    pack_nonnegative_halfwords(b, src, (index * 64) as i32, peaks[index]);
                peaks[index] = peak;
                return packed;
            }
            let mut four""")
replace("""    let low = b.ins().umax(peaks[0], peaks[1]);
    let high = b.ins().umax(peaks[2], peaks[3]);
    let peak = b.ins().umax(low, high);
    let bound = b.ins().iconst(ty.lane_type(), magnitude);""", """    let (ty, peak) = match check {
        PackCheck::Signed(_) => {
            let low = b.ins().umax(peaks[0], peaks[1]);
            let high = b.ins().umax(peaks[2], peaks[3]);
            (ty, b.ins().umax(low, high))
        }
        PackCheck::NonnegativeHalfwords => {
            // Every original unsigned word is at most the union of its bits.
            // A negative word or a discarded upper bit exceeds this cap.
            let low = b.ins().bor(peaks[0], peaks[1]);
            let high = b.ins().bor(peaks[2], peaks[3]);
            let peak = b.ins().bor(low, high);
            let ty = types::I64X2;
            (ty, b.ins().bitcast(ty, lanes, peak))
        }
    };
    let bound = b.ins().iconst(ty.lane_type(), magnitude);""")

replace("fn scan(\n", """fn pack_halfwords(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    scratch: Value,
    groups: Value,
    magnitude: i64,
) -> Value {
    let probe = b.create_block();
    let advance = b.create_block();
    let signed = b.create_block();
    let success = b.create_block();
    let done = b.create_block();
    b.set_cold_block(signed);
    let [src, dst, remaining, count] =
        [(); 4].map(|_| b.append_block_param(probe, types::I64));
    let bad = b.append_block_param(done, types::I8);

    // Check the first group separately to avoid repacking the full span
    // when signed data appears early. The rest needs one range check.
    let first = b.ins().iconst(types::I64, 1);
    b.ins()
        .jump(probe, &[base.into(), scratch.into(), groups.into(), first.into()]);
    b.switch_to_block(probe);
    let rejected = packed_peak(b, src, dst, count, magnitude, PackCheck::NonnegativeHalfwords);
    b.ins().brif(rejected, signed, &[], advance, &[]);

    b.switch_to_block(advance);
    let rest = b.ins().isub(remaining, count);
    let read = b.ins().ishl_imm(count, 8);
    let written = b.ins().ishl_imm(count, 6);
    let next = b.ins().iadd(src, read);
    let after = b.ins().iadd(dst, written);
    b.ins()
        .brif(rest, probe, &[next.into(), after.into(), rest.into(), rest.into()], success, &[]);
    b.switch_to_block(success);
    let valid = b.ins().iconst(types::I8, 0);
    b.ins().jump(done, &[valid.into()]);

    // Speculative halfwords are private. Rewrite from the first word
    // of the unadmitted span before any numerical use of this bank.
    b.switch_to_block(signed);
    let rejected = packed_peak(b, src, dst, remaining, magnitude, PackCheck::Signed(Lane::I16));
    b.ins().jump(done, &[rejected.into()]);
    b.switch_to_block(done);
    bad
}

fn scan(
""")

replace("""        let exceeded = packed_peak(b, base, destination, groups, magnitude, lane);""", """        let count = b.ins().iconst(types::I64, groups as i64);
        let exceeded = if lane == Lane::I16 && groups >= 4 {
            pack_halfwords(b, base, destination, count, magnitude)
        } else {
            packed_peak(b, base, destination, count, magnitude, PackCheck::Signed(lane))
        };""")
replace("""        (true, 131, 19_000),""", """        (true, 131, 19_000),
        (true, 289, 19_000),""")
replace("""                max + 1,
                i64::MAX,
            ] {
                let mut buffer: Vec<i64> = (0..count + 2).map(|i| (i % 3) as i64 - 1).collect();""", """                max + 1,
                1_i64 << 32,
                1_i64 << 48,
                i64::MAX,
            ] {
                let mut buffer: Vec<i64> = (0..count + 2)
                    .map(|i| if lane == Lane::I16 && count >= 128 {
                        ((i % 3) as i64).min(limit)
                    } else {
                        (i % 3) as i64 - 1
                    })
                    .collect();""")
path.write_text(source)
