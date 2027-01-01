//! Select unsigned bit-field insertions and extractions.
use super::{
    I32, I64, ImmLogic, ImmShift, Inst, InstOutput, InstructionData, Lower, MInst, Opcode,
    OperandSize, ValueRegs,
};
use crate::ir::{DataFlowGraph, Type, Value};
use crate::isa::Aarch64FieldPlacement;
use crate::isa::aarch64::inst::ALUOp;
use crate::machinst::lower::InputSourceInst;

fn constant(dfg: &DataFlowGraph, value: Value) -> Option<u64> {
    let value = dfg.resolve_aliases(value);
    let inst = dfg.value_def(value).inst()?;
    match dfg.insts[inst] {
        InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } => Some(imm.bits() as u64),
        _ => None,
    }
}

fn masked(dfg: &DataFlowGraph, value: Value, ty: Type) -> Option<(Value, u64)> {
    let value = dfg.resolve_aliases(value);
    if dfg.value_type(value) != ty {
        return None;
    }
    let inst = dfg.value_def(value).inst()?;
    let (arg, mask) = match dfg.insts[inst] {
        InstructionData::BinaryImm64 {
            opcode: Opcode::BandImm,
            arg,
            imm,
        } => (arg, imm.bits() as u64),
        InstructionData::Binary {
            opcode: Opcode::Band,
            args: [a, b],
        } => {
            if let Some(mask) = constant(dfg, b) {
                (a, mask)
            } else {
                (b, constant(dfg, a)?)
            }
        }
        _ => return None,
    };
    Some((arg, mask & (u64::MAX >> (64 - ty.bits()))))
}

fn shift_operand(
    dfg: &DataFlowGraph,
    value: Value,
    ty: Type,
    immediate: Opcode,
    binary: Opcode,
) -> Option<(Value, u8)> {
    let value = dfg.resolve_aliases(value);
    if dfg.value_type(value) != ty {
        return None;
    }
    let inst = dfg.value_def(value).inst()?;
    let (arg, count) = match dfg.insts[inst] {
        InstructionData::BinaryImm64 { opcode, arg, imm } if opcode == immediate => {
            (arg, imm.bits() as u64)
        }
        InstructionData::Binary {
            opcode,
            args: [arg, count],
        } if opcode == binary => (arg, constant(dfg, count)?),
        _ => return None,
    };
    Some((arg, (count & u64::from(ty.bits() - 1)) as u8))
}

fn shifted(dfg: &DataFlowGraph, value: Value, ty: Type) -> Option<(Value, u8)> {
    shift_operand(dfg, value, ty, Opcode::UshrImm, Opcode::Ushr)
}

fn unsigned_bits(dfg: &DataFlowGraph, value: Value, ty: Type) -> Option<u32> {
    let value = dfg.resolve_aliases(value);
    if dfg.value_type(value) != ty {
        return None;
    }
    let inst = dfg.value_def(value).inst()?;
    if let InstructionData::Unary {
        opcode: Opcode::Uextend,
        arg,
    } = dfg.insts[inst]
    {
        // This is a semantic bound on the wide value, not an assumption
        // about dirty physical bits of the original narrow register.
        return Some(dfg.value_type(arg).bits());
    }
    let word_mask = u64::MAX >> (64 - ty.bits());
    if let Some(value) = constant(dfg, value) {
        return Some(64 - (value & word_mask).leading_zeros());
    }
    masked(dfg, value, ty).map(|(_, mask)| 64 - mask.leading_zeros())
}

fn lower_extract(lower: &mut Lower<MInst>, inst: Inst) -> Option<InstOutput> {
    let dfg = lower.dfg();
    let value = *dfg.inst_results(inst).first()?;
    let ty = dfg.value_type(value);
    if !matches!(ty, I32 | I64) {
        return None;
    }
    let (shift, mask) = masked(dfg, value, ty)?;
    let (source, lsb) = shifted(dfg, shift, ty)?;
    if lsb == 0 || mask == 0 || mask & mask.wrapping_add(1) != 0 {
        return None;
    }
    let width = mask.trailing_ones();
    if width >= ty.bits() - u32::from(lsb) {
        // The shift already fills all the remaining bits with zero.
        return None;
    }
    let rn = lower.put_value_in_regs(source).only_reg()?;
    let rd = lower.alloc_tmp(ty).only_reg()?;
    lower.emit(MInst::Ubfx {
        size: OperandSize::from_ty(ty),
        rd,
        rn,
        lsb,
        width: width as u8,
    });
    Some(smallvec::smallvec![ValueRegs::one(rd.to_reg())])
}

fn lower_placement(
    lower: &mut Lower<MInst>,
    inst: Inst,
    mode: Aarch64FieldPlacement,
) -> Option<InstOutput> {
    let dfg = lower.dfg();
    let value = *dfg.inst_results(inst).first()?;
    let ty = dfg.value_type(value);
    if !matches!(ty, I32 | I64) {
        return None;
    }
    let (masked_value, lsb) = shift_operand(dfg, value, ty, Opcode::IshlImm, Opcode::Ishl)?;
    if mode == Aarch64FieldPlacement::SingleUse
        && !matches!(
            lower.get_value_as_source_or_const(masked_value).inst,
            InputSourceInst::UniqueUse(_, 0)
        )
    {
        return None;
    }
    let (source, mask) = masked(dfg, masked_value, ty)?;
    if lsb == 0 || mask == 0 || mask & mask.wrapping_add(1) != 0 {
        return None;
    }
    let width = mask.trailing_ones();
    if width >= ty.bits() - u32::from(lsb) {
        // The left shift already discards every bit above the mask.
        return None;
    }
    let rn = lower.put_value_in_regs(source).only_reg()?;
    let rd = lower.alloc_tmp(ty).only_reg()?;
    lower.emit(MInst::Ubfiz {
        size: OperandSize::from_ty(ty),
        rd,
        rn,
        lsb,
        width: width as u8,
    });
    Some(smallvec::smallvec![ValueRegs::one(rd.to_reg())])
}

pub(super) fn lower(
    lower: &mut Lower<MInst>,
    inst: Inst,
    options: &crate::isa::Aarch64CompilationOptions,
) -> Option<InstOutput> {
    use crate::isa::Aarch64MaskedFields::{Off, Wide, WideCopy};
    if options.extract_masked_fields
        && let Some(result) = lower_extract(lower, inst)
    {
        return Some(result);
    }
    if options.place_masked_fields != Aarch64FieldPlacement::Off
        && let Some(result) = lower_placement(lower, inst, options.place_masked_fields)
    {
        return Some(result);
    }
    let dfg = lower.dfg();
    let InstructionData::Binary {
        opcode: Opcode::Bor | Opcode::Bxor,
        args,
    } = dfg.insts[inst]
    else {
        return None;
    };
    let ty = lower.output_ty(inst, 0);
    if !matches!(ty, I32 | I64) {
        return None;
    }
    let mode = options.masked_fields;
    if mode == Off {
        return None;
    }
    let tie = mode == Wide;
    let wide = tie || mode == WideCopy;
    // Fixed-size, read-only preflight. The original producers retain any
    // independent uses; loads, stores, guards and arithmetic are never moved.
    let mut plan = None;
    for (base, field) in [(args[0], args[1]), (args[1], args[0])] {
        let Some((base, base_mask)) = masked(dfg, base, ty) else {
            continue;
        };
        let Some((field, field_mask)) = masked(dfg, field, ty) else {
            continue;
        };
        if field_mask == 0 || base_mask & field_mask != 0 {
            continue;
        }
        let lsb = field_mask.trailing_zeros();
        let width = (field_mask >> lsb).trailing_ones();
        if (field_mask >> lsb) != u64::MAX >> (64 - width) {
            continue;
        }
        let Some((field, shift)) = shifted(dfg, field, ty) else {
            continue;
        };
        // Shift counts in CLIF wrap modulo the operand width, but adding
        // the destination field offset must not wrap. Out-of-range combined
        // shifts keep their original lowering, including its zero fill.
        let shift = u32::from(shift) + lsb;
        if shift >= ty.bits() {
            continue;
        }
        let Some(mask) = ImmLogic::maybe_from_u64(base_mask, ty) else {
            continue;
        };
        let widen = wide
            && lsb > 0
            && base_mask == (1u64 << lsb) - 1
            && unsigned_bits(dfg, field, ty).is_some_and(|bits| bits <= shift + width);
        plan = Some((
            base,
            field,
            mask,
            shift as u8,
            lsb as u8,
            width as u8,
            widen,
        ));
        break;
    }
    let (base, field, mask, shift, lsb, width, widen) = plan?;
    let base = lower.put_value_in_regs(base).only_reg()?;
    let field = lower.put_value_in_regs(field).only_reg()?;
    let size = OperandSize::from_ty(ty);
    if widen {
        let shifted = lower.alloc_tmp(ty).only_reg()?;
        lower.emit(MInst::AluRRImmShift {
            alu_op: ALUOp::Lsr,
            size,
            rd: shifted,
            rn: field,
            immshift: ImmShift::maybe_from_u64(u64::from(shift)).unwrap(),
        });
        let old = if base.is_real() || !tie {
            // A fixed physical source, including XZR, cannot be tied to a
            // newly allocated destination. Give it an ordinary virtual copy.
            let old = lower.alloc_tmp(ty).only_reg()?;
            lower.emit(MInst::Mov {
                size: OperandSize::Size64,
                rd: old,
                rm: base,
            });
            old.to_reg()
        } else {
            // reg_reuse_def ties the destination to this use. Regalloc
            // inserts a copy when the input remains live; a dead input can
            // be overwritten directly without an emitted self-copy.
            base
        };
        let rd = lower.alloc_tmp(ty).only_reg()?;
        // Every bit above the low base field is overwritten. The semantic
        // source bound proves that insertion beyond the original field only
        // writes zeros. Tied allocation preserves shared/physical inputs.
        lower.emit(MInst::Bfi {
            size,
            rd,
            old,
            rn: shifted.to_reg(),
            lsb,
            width: ty.bits() as u8 - lsb,
        });
        return Some(smallvec::smallvec![ValueRegs::one(rd.to_reg())]);
    }
    let old = lower.alloc_tmp(ty).only_reg()?;
    lower.emit(MInst::AluRRImmLogic {
        alu_op: ALUOp::And,
        size,
        rd: old,
        rn: base,
        imml: mask,
    });
    let field = if shift == 0 {
        field
    } else {
        let shifted = lower.alloc_tmp(ty).only_reg()?;
        lower.emit(MInst::AluRRImmShift {
            alu_op: ALUOp::Lsr,
            size,
            rd: shifted,
            rn: field,
            immshift: ImmShift::maybe_from_u64(u64::from(shift)).unwrap(),
        });
        shifted.to_reg()
    };
    let rd = lower.alloc_tmp(ty).only_reg()?;
    // BFI reads both inputs before writing the tied destination. The AND
    // clears every inserted bit; disjointness makes both OR and XOR exact.
    // Size32 also discards dirty physical bits above an I32 input.
    lower.emit(MInst::Bfi {
        size,
        rd,
        old: old.to_reg(),
        rn: field,
        lsb,
        width,
    });
    Some(smallvec::smallvec![ValueRegs::one(rd.to_reg())])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Context;
    use crate::cursor::{Cursor, FuncCursor};
    use crate::ir::{AbiParam, Function, InstBuilder, Signature, UserFuncName};
    use crate::isa::{self, Aarch64CompilationOptions, Aarch64MaskedFields};
    use crate::settings::{self, Configurable};

    #[derive(Clone, Copy)]
    enum Selection {
        Extract(bool),
        Place {
            mode: Aarch64FieldPlacement,
            shared_mask: bool,
        },
    }

    fn contains_field(
        ty: Type,
        shift: i64,
        mask: i64,
        selection: Selection,
        encoding: (u32, u32),
    ) -> bool {
        let mut flags = settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = isa::lookup_by_name("aarch64")
            .unwrap()
            .finish_with_aarch64_compilation_options(
                settings::Flags::new(flags),
                Aarch64CompilationOptions {
                    masked_fields: Aarch64MaskedFields::Wide,
                    extract_masked_fields: matches!(selection, Selection::Extract(true)),
                    place_masked_fields: match selection {
                        Selection::Place { mode, .. } => mode,
                        Selection::Extract(_) => Aarch64FieldPlacement::Off,
                    },
                    ..Default::default()
                },
            )
            .unwrap();
        let mut sig = Signature::new(isa.default_call_conv());
        sig.params.push(AbiParam::new(ty));
        sig.returns.push(AbiParam::new(ty));
        let shared_mask = matches!(
            selection,
            Selection::Place {
                shared_mask: true,
                ..
            }
        );
        if shared_mask {
            sig.returns.push(AbiParam::new(ty));
        }

        let mut function = Function::with_name_signature(UserFuncName::default(), sig);
        let entry = function.dfg.make_block();
        function.layout.append_block(entry);
        let input = function.dfg.append_block_param(entry, ty);
        let mut cursor = FuncCursor::new(&mut function).at_bottom(entry);
        match selection {
            Selection::Extract(_) => {
                let shifted = cursor.ins().ushr_imm(input, shift);
                let result = cursor.ins().band_imm(shifted, mask);
                cursor.ins().return_(&[result]);
            }
            Selection::Place { shared_mask, .. } => {
                let masked = cursor.ins().band_imm(input, mask);
                let result = cursor.ins().ishl_imm(masked, shift);
                if shared_mask {
                    cursor.ins().return_(&[result, masked]);
                } else {
                    cursor.ins().return_(&[result]);
                }
            }
        }

        let mut context = Context::for_function(function);
        let compiled = context
            .compile(isa.as_ref(), &mut Default::default())
            .unwrap();
        let (rotate, end) = encoding;
        let opcode = if ty == I32 { 0x5300_0000 } else { 0xd340_0000 };
        let expected = opcode | rotate << 16 | end << 10;
        compiled.buffer.data().chunks_exact(4).any(|bytes| {
            let word = u32::from_le_bytes(bytes.try_into().unwrap());
            word & !0x3ff == expected
        })
    }

    #[test]
    fn unsigned_bit_field_selection_respects_width_and_opt_in() {
        for (ty, shift, mask, field) in [
            (I32, 7, 127, (7, 13)),
            (I32, 39, 127, (7, 13)),
            (I64, -32, 511, (32, 40)),
        ] {
            assert!(contains_field(
                ty,
                shift,
                mask,
                Selection::Extract(true),
                field
            ));
            assert!(!contains_field(
                ty,
                shift,
                mask,
                Selection::Extract(false),
                field
            ));
        }
        assert!(!contains_field(I64, 7, 5, Selection::Extract(true), (7, 9)));
    }

    #[test]
    fn unsigned_bit_field_placement_wraps_shifts_and_respects_opt_in() {
        use Aarch64FieldPlacement::{AllUses, Off, SingleUse};
        let select = |mode| Selection::Place {
            mode,
            shared_mask: false,
        };
        for (ty, shift, mask, encoding) in [
            (I32, 33, 127, (31, 6)),
            (I64, 1, 32767, (63, 14)),
            (I64, 2, 32767, (62, 14)),
        ] {
            assert!(contains_field(ty, shift, mask, select(AllUses), encoding));
            assert!(contains_field(ty, shift, mask, select(SingleUse), encoding));
            assert!(!contains_field(ty, shift, mask, select(Off), encoding));
        }
        assert!(!contains_field(I64, 7, 5, select(AllUses), (57, 2)));
    }

    #[test]
    fn single_use_bit_field_placement_preserves_a_shared_mask() {
        for (mode, expected) in [
            (Aarch64FieldPlacement::AllUses, true),
            (Aarch64FieldPlacement::SingleUse, false),
        ] {
            let selection = Selection::Place {
                mode,
                shared_mask: true,
            };
            assert_eq!(contains_field(I64, 2, 32767, selection, (62, 14)), expected);
        }
    }
}
