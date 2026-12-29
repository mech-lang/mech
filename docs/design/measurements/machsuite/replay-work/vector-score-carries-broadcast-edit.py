"""Use the existing AArch64 lane-broadcast shuffle for the carried score."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/packed_score_row.rs")
code = path.read_text()
old = """// Insert the last one or two lanes of the first pack before the second.
// The little-endian offsets form one AArch64 EXT.
fn prepend(b: &mut FunctionBuilder<'_>, first: Value, rest: Value, lanes: u8) -> Value {
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let bytes: [u8; 16] = std::array::from_fn(|at| 16 - 4 * lanes + at as u8);"""
new = """fn shuffle_words(b: &mut FunctionBuilder<'_>, first: Value, rest: Value, bytes: [u8; 16]) -> Value {
    let flags = MemFlags::new().with_endianness(Endianness::Little);"""
assert code.count(old) == 1
code = code.replace(old, new)
old = """impl Kernel {"""
new = """// Insert the last one or two lanes of the first pack before the second.
fn prepend(b: &mut FunctionBuilder<'_>, first: Value, rest: Value, lanes: u8) -> Value {
    let mask = std::array::from_fn(|at| 16 - 4 * lanes + at as u8);
    shuffle_words(b, first, rest, mask)
}

impl Kernel {"""
assert code.count(old) == 1
code = code.replace(old, new)
old = """        let carried_left = b.ins().extractlane(prior_left, (LANES - 1) as u8);
        let left = b.ins().splat(types::I32X4, carried_left);"""
new = """        // Broadcast the final score directly within the vector bank.
        let last_lane = std::array::from_fn(|byte| 12 + (byte % 4) as u8);
        let left = shuffle_words(b, prior_left, prior_left, last_lane);"""
assert code.count(old) == 1
code = code.replace(old, new)
old = "let left_candidates = prepend(b, left, maxima, 1);"
assert code.count(old) == 1
code = code.replace(old, "let left_candidates = prepend(b, prior_left, maxima, 1);")
path.write_text(code)
