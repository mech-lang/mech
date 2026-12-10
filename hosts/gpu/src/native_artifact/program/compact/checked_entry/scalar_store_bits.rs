//! Compare selected low bits when narrowing moves inside byte expressions.
use super::Operand;
use cranelift_codegen::ir::{Function, InstructionData, Opcode, Value, ValueDef};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum Logic {
    And,
    Or,
    Xor,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Bit {
    Constant(bool),
    Word(Value, u8),
    Not(Box<Bit>),
    Combine(Logic, Box<Bit>, Box<Bit>),
    VariableShift { left: bool, width: u8, output: u8, input: Vec<Bit>, count: Vec<Bit> },
}

impl Bit {
    fn inverted(self) -> Self {
        match self {
            Self::Constant(value) => Self::Constant(!value),
            Self::Not(value) => *value,
            value => Self::Not(Box::new(value)),
        }
    }

    fn combine(op: Logic, a: Self, b: Self) -> Self {
        let (low, high) = if a <= b { (a, b) } else { (b, a) };
        match (&low, op) {
            (Self::Constant(false), Logic::And) => low,
            (Self::Constant(true), Logic::Or) => low,
            (Self::Constant(false), Logic::Or | Logic::Xor)
            | (Self::Constant(true), Logic::And) => high,
            (Self::Constant(true), Logic::Xor) => high.inverted(),
            _ if low == high && op == Logic::Xor => Self::Constant(false),
            _ if low == high => low,
            _ => Self::Combine(op, Box::new(low), Box::new(high)),
        }
    }
}

/// Relate the current count to its exact bit expressions. A selected test
/// may read the same field through a widened mask instead of the count SSA.
pub(super) struct CountBits(BTreeMap<Bit, bool>);

impl CountBits {
    pub(super) fn from_count(f: &Function, count: Value, assigned: u64) -> Option<Self> {
        let ty = f.dfg.value_type(count);
        if !ty.is_int() || ty.bits() > 64 {
            return None;
        }
        let mut known = BTreeMap::new();
        for index in 0..u8::try_from(ty.bits()).ok()? {
            let Some(expression) = bit(f, &BTreeMap::new(), count, index, &mut 256) else { continue };
            let value = assigned >> index & 1 != 0;
            if matches!(expression, Bit::Constant(expected) if expected != value)
                || known.insert(expression, value).is_some_and(|prior| prior != value)
            {
                return None;
            }
        }
        Some(Self(known))
    }

    pub(super) fn integer(&self, f: &Function, word: Value) -> Option<u64> {
        let ty = f.dfg.value_type(word);
        if !ty.is_int() || ty.bits() > 64 {
            return None;
        }
        let mut result = 0;
        for index in 0..u8::try_from(ty.bits()).ok()? {
            let expression = bit(f, &BTreeMap::new(), word, index, &mut 256)?;
            result |= u64::from(self.value(&expression)?) << index;
        }
        Some(result)
    }

    fn value(&self, bit: &Bit) -> Option<bool> {
        if let Some(&value) = self.0.get(bit) {
            return Some(value);
        }
        match bit {
            Bit::Constant(value) => Some(*value),
            Bit::Not(bit) => Some(!self.value(bit)?),
            Bit::Combine(Logic::And, a, b) => match (self.value(a), self.value(b)) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(a), Some(b)) => Some(a && b),
                _ => None,
            },
            Bit::Combine(Logic::Or, a, b) => match (self.value(a), self.value(b)) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(a), Some(b)) => Some(a || b),
                _ => None,
            },
            Bit::Combine(Logic::Xor, a, b) => Some(self.value(a)? ^ self.value(b)?),
            _ => None,
        }
    }
}

pub(super) fn equal(
    f: &Function,
    roots: &BTreeMap<Value, Operand>,
    actual: Value,
    word: Value,
    offset: u8,
    width: u8,
) -> bool {
    let same = |index| {
        let mut actual_budget = 256;
        let mut expected_budget = 256;
        let actual = bit(f, roots, actual, index, &mut actual_budget);
        actual.is_some() && actual == bit(f, roots, word, offset + index, &mut expected_budget)
    };
    (0..width).all(same)
}

fn bit(
    f: &Function,
    roots: &BTreeMap<Value, Operand>,
    value: Value,
    index: u8,
    budget: &mut u16,
) -> Option<Bit> {
    *budget = budget.checked_sub(1)?;
    let value = f.dfg.try_resolve_aliases(value)?;
    let ty = f.dfg.value_type(value);
    if !ty.is_int() || ty.bits() > 64 {
        return None;
    }
    let width = ty.bits() as u8;
    if index >= width {
        return Some(Bit::Constant(false));
    }
    if let Some(Operand::Constant(literal)) = roots.get(&value) {
        return Some(immediate(*literal, index));
    }
    let ValueDef::Result(inst, 0) = f.dfg.value_def(value) else {
        return Some(Bit::Word(value, index));
    };
    let shift = |op, word, amount: i64, budget: &mut u16| {
        let amount = (amount as u8) & (width - 1);
        let shifted = match op {
            Opcode::Ishl | Opcode::IshlImm => index.checked_sub(amount),
            _ => index.checked_add(amount).filter(|&bit| bit < width),
        };
        match shifted {
            Some(bit_index) => bit(f, roots, word, bit_index, budget),
            None => Some(Bit::Constant(false)),
        }
    };
    let logic = |op| match op {
        Opcode::Band | Opcode::BandImm => Some(Logic::And),
        Opcode::Bor | Opcode::BorImm => Some(Logic::Or),
        Opcode::Bxor | Opcode::BxorImm => Some(Logic::Xor),
        _ => None,
    };
    match f.dfg.insts[inst] {
        InstructionData::UnaryImm { opcode: Opcode::Iconst, imm } => {
            Some(immediate(imm.bits(), index))
        }
        InstructionData::Unary { opcode: Opcode::Ireduce | Opcode::Uextend, arg } => {
            bit(f, roots, arg, index, budget)
        }
        InstructionData::Unary { opcode: Opcode::Bnot, arg } => {
            Some(bit(f, roots, arg, index, budget)?.inverted())
        }
        InstructionData::Binary { opcode, args: [lhs, rhs] } if logic(opcode).is_some() => {
            let a = bit(f, roots, lhs, index, budget)?;
            let b = bit(f, roots, rhs, index, budget)?;
            Some(Bit::combine(logic(opcode)?, a, b))
        }
        InstructionData::BinaryImm64 { opcode, arg, imm } if logic(opcode).is_some() => {
            let a = bit(f, roots, arg, index, budget)?;
            Some(Bit::combine(logic(opcode)?, a, immediate(imm.bits(), index)))
        }
        InstructionData::BinaryImm64 { opcode: opcode @ (Opcode::IshlImm | Opcode::UshrImm), arg, imm } => {
            shift(opcode, arg, imm.bits(), budget)
        }
        InstructionData::Binary { opcode: opcode @ (Opcode::Ishl | Opcode::Ushr), args: [word, amount] } => {
            if let Some(amount) = super::exact_integer(f, amount) {
                return shift(opcode, word, amount as i64, budget);
            }
            let count = (0..width.trailing_zeros() as u8)
                .map(|index| bit(f, roots, amount, index, budget))
                .collect::<Option<Vec<_>>>()?;
            let left = opcode == Opcode::Ishl;
            let bits = if left { 0..index + 1 } else { index..width };
            let input = bits.map(|index| bit(f, roots, word, index, budget))
                .collect::<Option<Vec<_>>>()?;
            Some(Bit::VariableShift { left, width, output: index, input, count })
        }
        _ => Some(Bit::Word(value, index)),
    }
}

fn immediate(literal: i64, index: u8) -> Bit {
    Bit::Constant((literal as u64 >> index) & 1 != 0)
}
