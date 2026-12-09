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
