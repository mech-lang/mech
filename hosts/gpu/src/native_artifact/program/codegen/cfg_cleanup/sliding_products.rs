//! Four overlapping 32-bit windows of one SSA word. Only replace the
//! truncated product bits, never the source load, bounds or table updates.
use super::word_ranges::literal;
use cranelift_codegen::{
    Context,
    cursor::{Cursor, FuncCursor},
    ir::{
        ConstantData, Endianness, Function, Inst, InstBuilder, InstructionData as Data, MemFlags,
        Opcode as Op, Value, ValueDef, types,
    },
};
use std::collections::BTreeMap;

#[cfg(all(test, feature = "jit", target_arch = "aarch64"))]
#[path = "sliding_product_tests.rs"]
mod tests;

#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Products {
    source: Value,
    mask: u32,
    multiplier: u32,
    shift: u8,
}

fn definition(f: &Function, value: Value) -> Option<Data> {
    let value = f.dfg.resolve_aliases(value);
    if f.dfg.value_type(value) != types::I64 {
        return None;
    }
    let ValueDef::Result(inst, 0) = f.dfg.value_def(value) else {
        return None;
    };
    Some(f.dfg.insts[inst].clone())
}

fn shift(f: &Function, data: Data) -> Option<(Value, u64)> {
    match data {
        Data::BinaryImm64 {
            opcode: Op::UshrImm,
            arg,
            imm,
        } => Some((arg, imm.bits() as u64)),
        Data::Binary {
            opcode: Op::Ushr,
            args: [word, amount],
        } => {
            let amount = match definition(f, amount)? {
                Data::BinaryImm64 {
                    opcode: Op::BandImm,
                    arg,
                    imm,
                } if imm.bits() == 63 => {
                    let n = match definition(f, arg)? {
                        Data::Binary {
                            opcode: Op::Isub,
                            args: [a, b],
                        } => literal(f, a)?.wrapping_sub(literal(f, b)?),
                        _ => literal(f, arg)?,
                    };
                    n & 63
                }
                _ => literal(f, amount)?,
            };
            Some((word, amount))
        }
        _ => None,
    }
}

fn masked(f: &Function, data: Data) -> Option<(Value, u64)> {
    match data {
        Data::Binary {
            opcode: Op::Band,
            args: [arg, bits],
        } => Some((arg, literal(f, bits)?)),
        Data::BinaryImm64 {
            opcode: Op::BandImm,
            arg,
            imm,
        } => Some((arg, imm.bits() as u64)),
        _ => None,
    }
}

fn lane(f: &Function, inst: Inst) -> Option<(Products, usize)> {
    let data = &f.dfg.insts[inst];
    if !matches!(
        data.opcode(),
        Op::Band | Op::BandImm | Op::Ushr | Op::UshrImm
    ) || f.dfg.value_type(f.dfg.first_result(inst)) != types::I64
    {
        return None;
    }
    // Both forms select just bits [n,32) of the product. High input bits
    // cannot affect that interval, even when the original multiply wraps.
    let (product, n) = if let Some((v, bits)) = masked(f, data.clone()) {
        let (product, n) = shift(f, definition(f, v)?)?;
        if n >= 32 || bits != (u32::MAX >> n) as u64 {
            return None;
        }
        (product, n)
    } else {
        let (v, n) = shift(f, data.clone())?;
        let (product, bits) = masked(f, definition(f, v)?)?;
        if n >= 32 || bits != u64::from(u32::MAX) {
            return None;
        }
        (product, n)
    };
    let Data::Binary {
        opcode: Op::Imul,
        args: [mut input, factor],
    } = definition(f, product)?
    else {
        return None;
    };
    let multiplier = literal(f, factor)? as u32;
    let mut mask = u32::MAX;
    // A narrow key can have a source mask followed by a word conversion.
    for _ in 0..2 {
        let Some((before, bits)) = definition(f, input).and_then(|d| masked(f, d)) else {
            break;
        };
        mask &= bits as u32;
        input = before;
    }
    let (source, offset) = definition(f, input)
        .and_then(|d| shift(f, d))
        .unwrap_or((input, 0));
    if !matches!(offset, 0 | 8 | 16 | 24) {
        return None;
    }
    let source = f.dfg.resolve_aliases(source);
    Some((
        Products {
            source,
            mask,
            multiplier,
            shift: n as u8,
        },
        offset as usize / 8,
    ))
}

fn emit(f: &mut Function, p: Products, lanes: [Inst; 4]) {
    let little = MemFlags::new().with_endianness(Endianness::Little);
    let indices = f.dfg.constants.insert(ConstantData::from(vec![
        0, 1, 2, 3, 1, 2, 3, 4, 2, 3, 4, 5, 3, 4, 5, 6,
    ]));
    let mut c = FuncCursor::new(f).at_inst(lanes[0]);
    let full = c.ins().scalar_to_vector(types::I64X2, p.source);
    let bytes = c.ins().bitcast(types::I8X16, little, full);
    let indices = c.ins().vconst(types::I8X16, indices);
    let windows = c.ins().swizzle(bytes, indices);
    let mut words = c.ins().bitcast(types::I32X4, little, windows);
    if p.mask != u32::MAX {
        let mask = c.ins().iconst(types::I32, i64::from(p.mask));
        let masks = c.ins().splat(types::I32X4, mask);
        words = c.ins().band(words, masks);
    }
    let factor = c.ins().iconst(types::I32, i64::from(p.multiplier));
    let factors = c.ins().splat(types::I32X4, factor);
    let product = c.ins().imul(words, factors);
    let answers = c.ins().ushr_imm(product, i64::from(p.shift));
    // Extract at the original scalar use, keeping intermediate products
    // intact for any other consumers. No memory effect is moved.
    for (i, inst) in lanes.into_iter().enumerate() {
        c.goto_inst(inst);
        let word = c.ins().extractlane(answers, i as u8);
        c.func.dfg.replace(inst).uextend(types::I64, word);
    }
}

pub(in crate::native_artifact) fn fold(context: &mut Context) -> usize {
    let f = &context.func;
    let mut groups = BTreeMap::<Products, [Option<Inst>; 4]>::new();
    for block in f.layout.blocks() {
        for inst in f.layout.block_insts(block) {
            if let Some((key, i)) = lane(f, inst) {
                groups.entry(key).or_default()[i].get_or_insert(inst);
            }
        }
    }
    groups.retain(|_, lanes| lanes.iter().all(Option::is_some));
    if groups.is_empty() {
        return 0;
    }
    context.flowgraph();
    let mut count = 0;
    for (key, group) in groups {
        let lanes = group.map(Option::unwrap);
        if lanes[1..].iter().all(|&inst| {
            context
                .domtree
                .dominates(lanes[0], inst, &context.func.layout)
        }) {
            emit(&mut context.func, key, lanes);
            count += 1;
        }
    }
    count
}
