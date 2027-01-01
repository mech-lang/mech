//! Form a low-bit mask from its complementary high bits. AArch64 can
//! consume that complement directly with BIC in comparisons of word prefixes.
//!
//! For a power-of-two step S < 64 and a multiple D of S, d = D modulo
//! 64 belongs to [0, 64-S]. Thus ((64-S)-D) modulo 64 is exactly
//! 64-S-d. Shifting all ones right by that amount leaves S+d low bits.
//! Shifting (-1 << S) left by D and inverting leaves those same bits,
//! including the case where the low bits occupy the entire word.
use super::word_ranges::literal;
use cranelift_codegen::{
    cursor::{Cursor, FuncCursor},
    ir::{
        Function, Inst, InstBuilder, InstructionData as Data, Opcode as Op, Value, ValueDef, types,
    },
};

#[cfg(all(test, feature = "jit", target_arch = "aarch64"))]
#[path = "prefix_mask_tests.rs"]
mod tests;

fn definition(f: &Function, value: Value) -> Option<&Data> {
    let ValueDef::Result(inst, 0) = f.dfg.value_def(f.dfg.resolve_aliases(value)) else {
        return None;
    };
    Some(&f.dfg.insts[inst])
}

// Integer shifts of an I64 use the low six count bits. Strip only the
// corresponding wrapping-shift normalization, without editing its users.
fn count(f: &Function, value: Value) -> Value {
    match definition(f, value) {
        Some(Data::BinaryImm64 {
            opcode: Op::BandImm,
            arg,
            imm,
        }) if imm.bits() == 63 => *arg,
        _ => value,
    }
}

fn prefix(f: &Function, inst: Inst) -> Option<(Value, u32)> {
    let Data::Binary {
        opcode: Op::Ushr,
        args: [ones, distance],
    } = f.dfg.insts[inst]
    else {
        return None;
    };
    if f.dfg.value_type(ones) != types::I64 || literal(f, ones)? != u64::MAX {
        return None;
    }
    let Data::Binary {
        opcode: Op::Isub,
        args: [top, offset],
    } = *definition(f, count(f, distance))?
    else {
        return None;
    };
    if f.dfg.value_type(offset) != types::I64 {
        return None;
    }
    let offset = count(f, offset);
    let log = match *definition(f, offset)? {
        Data::Binary {
            opcode: Op::Ishl,
            args: [_, amount],
        } => literal(f, count(f, amount))? & 63,
        Data::BinaryImm64 {
            opcode: Op::IshlImm,
            imm,
            ..
        } => imm.bits() as u64 & 63,
        _ => return None,
    };
    if log >= 6 || literal(f, top)? != 64 - (1_u64 << log) {
        return None;
    }
    Some((offset, 1_u32 << log))
}

pub(in crate::native_artifact) fn fold(f: &mut Function) -> usize {
    let mut masks = Vec::new();
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            if let Some((offset, step)) = prefix(f, inst) {
                masks.push((inst, offset, step));
            }
        }
    }
    for &(inst, offset, step) in &masks {
        let mut c = FuncCursor::new(f).at_inst(inst);
        let high = c.ins().iconst(types::I64, -1_i64 << step);
        let discard = c.ins().ishl(high, offset);
        c.func.dfg.replace(inst).bnot(discard);
    }
    masks.len()
}
