use cranelift_codegen::ir::{self, InstructionData, Opcode, ValueDef};

/// The small operand vocabulary used by selected row operations. Unknown
/// expressions stay unknown, even when their instruction retains a marker.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Operand {
    Parameter(usize),
    Constant(i64),
    Read(u32),
    Result(u32, usize),
    LocalAddress(ir::StackSlot, i32),
    LocalWord(ir::StackSlot, i32),
    Add(Box<Operand>, Box<Operand>),
    Difference(Box<Operand>, Box<Operand>),
    Minimum(Box<Operand>, Box<Operand>),
    Bytes(Box<Operand>, u8),
}

impl Operand {
    pub fn add(left: Self, right: Self) -> Self {
        match (&left, &right) {
            (Self::Constant(0), _) => right,
            (_, Self::Constant(0)) => left,
            _ if left <= right => Self::Add(Box::new(left), Box::new(right)),
            _ => Self::Add(Box::new(right), Box::new(left)),
        }
    }

    pub fn selected(function: &ir::Function, value: ir::Value) -> Option<Self> {
        Self::derive(function, value, 12)
    }

    pub fn difference(left: Self, right: Self) -> Self {
        if left == right {
            return Self::Constant(0);
        }
        match (&left, &right) {
            (_, Self::Constant(0)) => left,
            (Self::Constant(a), Self::Constant(b)) => Self::Constant(a.wrapping_sub(*b)),
            _ => Self::Difference(Box::new(left), Box::new(right)),
        }
    }

    pub fn minimum(left: Self, right: Self) -> Self {
        if left == right {
            return left;
        }
        match (&left, &right) {
            (Self::Constant(0), _) | (_, Self::Constant(0)) => Self::Constant(0),
            (Self::Constant(a), Self::Constant(b)) => {
                Self::Constant((*a as u64).min(*b as u64) as i64)
            }
            _ if left <= right => Self::Minimum(Box::new(left), Box::new(right)),
            _ => Self::Minimum(Box::new(right), Box::new(left)),
        }
    }

    fn bytes(elements: Self, width: u8) -> Option<Self> {
        if !matches!(width, 1 | 2 | 4 | 8) {
            return None;
        }
        Some(match elements {
            value if width == 1 => value,
            Self::Constant(value) => Self::Constant(value.checked_mul(i64::from(width))?),
            value => Self::Bytes(Box::new(value), width),
        })
    }

    fn derive(function: &ir::Function, value: ir::Value, remaining: u8) -> Option<Self> {
        let next = remaining.checked_sub(1)?;
        let value = function.dfg.resolve_aliases(value);
        if function.dfg.value_type(value) != ir::types::I64 {
            return None;
        }
        let scalar = |value| Self::derive(function, value, next);
        let (inst, index) = match function.dfg.value_def(value) {
            ValueDef::Param(block, index) if function.layout.entry_block() == Some(block) => {
                return Some(Self::Parameter(index));
            }
            ValueDef::Result(inst, index) => (inst, index),
            _ => return None,
        };
        let mark = function.srcloc(inst).bits();
        let production = mark & !super::provenance::SITE_MASK == super::production_marks::MASK;
        Some(match function.dfg.insts[inst] {
            InstructionData::UnaryImm {
                opcode: Opcode::Iconst,
                imm,
            } => Self::Constant(imm.bits()),
            InstructionData::Load { offset, .. } => {
                let address = scalar(function.dfg.inst_args(inst)[0]);
                match address {
                    Some(Self::LocalAddress(slot, base)) => {
                        Self::LocalWord(slot, base.checked_add(offset.into())?)
                    }
                    _ if production => Self::Read(mark),
                    _ => return None,
                }
            }
            InstructionData::Call { .. } if production => Self::Result(mark, index),
            InstructionData::StackLoad {
                opcode: Opcode::StackAddr,
                stack_slot,
                offset,
            } => Self::LocalAddress(stack_slot, offset.into()),
            InstructionData::StackLoad {
                opcode: Opcode::StackLoad,
                stack_slot,
                offset,
            } => Self::LocalWord(stack_slot, offset.into()),
            InstructionData::Binary {
                opcode: Opcode::Iadd | Opcode::UaddOverflow,
                args,
            } if index == 0 => Self::add(scalar(args[0])?, scalar(args[1])?),
            InstructionData::Binary {
                opcode: Opcode::Isub,
                args,
            } => Self::difference(scalar(args[0])?, scalar(args[1])?),
            InstructionData::Binary {
                opcode: Opcode::Umin,
                args,
            } => Self::minimum(scalar(args[0])?, scalar(args[1])?),
            InstructionData::BinaryImm64 {
                opcode: Opcode::IaddImm,
                arg,
                imm,
            } => Self::add(scalar(arg)?, Self::Constant(imm.bits())),
            InstructionData::BinaryImm64 {
                opcode: Opcode::ImulImm,
                arg,
                imm,
            } => Self::bytes(scalar(arg)?, u8::try_from(imm.bits()).ok()?)?,
            InstructionData::BinaryImm64 {
                opcode: Opcode::IshlImm,
                arg,
                imm,
            } => {
                let width = 1u8.checked_shl(u32::try_from(imm.bits()).ok()?)?;
                Self::bytes(scalar(arg)?, width)?
            }
            _ => return None,
        })
    }
}

/// The data pointers belong to the verified current source and result owners.
/// Indices and counts are in elements until the helper ABI is checked.
pub(super) struct CopySpan {
    pub source: Operand,
    pub start: Operand,
    pub destination: Operand,
    pub offset: Operand,
    pub elements: Operand,
    pub width: u8,
}

impl CopySpan {
    pub fn operands(self) -> Option<[Operand; 3]> {
        Some([
            Operand::add(self.destination, Operand::bytes(self.offset, self.width)?),
            Operand::add(self.source, Operand::bytes(self.start, self.width)?),
            Operand::bytes(self.elements, self.width)?,
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, types};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn clipped_copy_count_uses_the_same_source_length_as_its_start() {
        let mut function = ir::Function::new();
        function.signature.params = vec![AbiParam::new(types::I64); 4];
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut function, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [length, start, count, other_length] = b.block_params(entry) else {
            unreachable!()
        };
        let (length, start, count, other_length) = (*length, *start, *count, *other_length);
        let start = b.ins().umin(start, length);
        let remaining = b.ins().isub(length, start);
        let within_row = b.ins().umin(count, remaining);
        let other_remaining = b.ins().isub(other_length, start);
        let wrong_row = b.ins().umin(count, other_remaining);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        let expected = Operand::minimum(
            Operand::Parameter(2),
            Operand::difference(
                Operand::Parameter(0),
                Operand::minimum(Operand::Parameter(1), Operand::Parameter(0)),
            ),
        );
        assert_eq!(
            Operand::selected(&function, within_row),
            Some(expected.clone())
        );
        assert_ne!(Operand::selected(&function, wrong_row), Some(expected));
    }
}
