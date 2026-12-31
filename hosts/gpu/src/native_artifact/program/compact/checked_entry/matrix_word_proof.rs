//! Check the selected packed-matrix helper against its caller's bounded view.
use super::{Operand, Operands, branch, linear_address, producer};
use cranelift_codegen::flowgraph::ControlFlowGraph;
use cranelift_codegen::ir::{
    self, AbiParam, InstructionData, MemFlags, Opcode, condcodes::IntCC, types,
};
use std::collections::BTreeMap;

/// The paired caller proves the current view and a width of 2, 4 or 8.
/// A verified helper reads exactly two bytes per visit and exits after
/// width / 2 visits. Its instruction bound includes all emitted blocks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program::compact) struct MatrixWordWork {
    pub instruction_bound: u64,
    pub maximum_pair_visits: u64,
}

pub(in crate::native_artifact::program::compact) fn verify_matrix_word(
    f: &ir::Function, width: u8,
) -> Option<MatrixWordWork> {
    if !matches!(width, 2 | 4 | 8)
        || f.signature.params.as_slice() != [AbiParam::new(types::I64); 5]
        || f.signature.returns.as_slice() != [AbiParam::new(types::I64)]
        || !f.sized_stack_slots.is_empty()
        || !f.dynamic_stack_slots.is_empty()
    {
        return None;
    }
    let mut blocks = f.layout.blocks();
    let (Some(entry), Some(read), Some(done), None) =
        (blocks.next(), blocks.next(), blocks.next(), blocks.next())
    else { return None };
    let &[pointer, ordinal, rows, columns, width_parameter] = f.dfg.block_params(entry) else {
        return None;
    };
    let &[address, remaining, shift, accumulated] = f.dfg.block_params(read) else {
        return None;
    };
    let seed = f.layout.last_inst(entry)?;
    let InstructionData::Jump { destination, .. } = f.dfg.insts[seed] else { return None };
    if destination.block(&f.dfg.value_lists) != read {
        return None;
    }
    let [first_address, first_remaining, first_shift, first_word] = args(f, destination)?;
    let [actual_rows, row] = noncommutative(f, first_remaining, Opcode::Isub)?;
    let [row_position, consumed] = noncommutative(f, row, Opcode::Isub)?;
    let column = other_operand(f, consumed, Opcode::Imul, rows)?;
    let [numerator, denominator] = noncommutative(f, column, Opcode::Udiv)?;
    if !same(f, rows, actual_rows) || !same(f, ordinal, row_position)
        || !same(f, ordinal, numerator) || !same(f, rows, denominator)
    {
        return None;
    }
    let cfg = ControlFlowGraph::with_function(f);
    let mut operands = Operands { f, cfg: &cfg, roots: BTreeMap::new() };
    let pointer = operands.root(pointer)?;
    let rows = operands.root(rows)?;
    let columns = operands.root(columns)?;
    let width_word = operands.root(width_parameter)?;
    let row = operands.root(row)?;
    let column_word = operands.root(column)?;
    operands.root(address)?;
    let remaining_word = operands.root(remaining)?;
    let shift_word = operands.root(shift)?;
    let zero = Operand::Constant(0);
    let byte = Operand::Constant(1);
    let two = Operand::Constant(2);
    let shift_limit = Operand::product(width_word, Operand::Constant(8));
    let expected_start = Operand::add(pointer, Operand::add(Operand::product(row, columns.clone()), column_word));
    if !matches_word(&operands, first_address, expected_start)
        || operands.selected(first_shift)? != zero
        || operands.selected(first_word)? != zero
    {
        return None;
    }
    let latch = f.layout.last_inst(read)?;
    let (complete, [finished, repeated]) = branch(f, latch)?;
    if finished != done || repeated != read {
        return None;
    }
    let InstructionData::Brif { blocks: arms, .. } = f.dfg.insts[latch] else { return None };
    let [next_address, next_rows, next_shift, word] = args(f, arms[1])?;
    let (cond, lhs, rhs) = operands.compare(complete)?;
    let advanced_shift = Operand::add(shift_word, Operand::Constant(16));
    if cond != IntCC::Equal
        || !([lhs.clone(), rhs.clone()] == [advanced_shift.clone(), shift_limit.clone()]
            || [rhs, lhs] == [advanced_shift.clone(), shift_limit])
        || !matches_word(&operands, next_shift, advanced_shift)
    {
        return None;
    }

    let part = other_operand(f, word, Opcode::Bor, accumulated)?;
    let [packed, pack_shift] = noncommutative(f, part, Opcode::Ishl)?;
    if !same(f, pack_shift, shift) {
        return None;
    }
    let [one, two_bytes] = noncommutative(f, packed, Opcode::Bor)?;
    let (first_load, second_load) = match (byte_load(f, one), byte_load(f, two_bytes)) {
        (Some(first), None) => (first, byte_load(f, shifted_byte(f, two_bytes)?)?),
        (None, Some(first)) => (first, byte_load(f, shifted_byte(f, one)?)?),
        _ => return None,
    };
    let first = f.dfg.inst_args(first_load)[0];
    let second = f.dfg.inst_args(second_load)[0];
    if !same(f, first, address)
        || f.layout.inst_block(first_load) != Some(read)
        || f.layout.inst_block(second_load) != Some(read)
    {
        return None;
    }

    let length = Operand::product(rows.clone(), columns.clone());
    let wrap = Operand::difference(byte.clone(), length);
    let pair = Operand::product(columns.clone(), two.clone());
    let one_step = other_operand(f, second, Opcode::Iadd, address)?;
    let pair_step = other_operand(f, next_address, Opcode::Iadd, address)?;
    // The one-extra-byte step crosses a column precisely at one row left.
    // The two-byte step crosses it precisely at one or two rows left.
    checked_select(
        &operands, one_step, IntCC::Equal, &remaining_word, &byte,
        Operand::add(columns.clone(), wrap.clone()), columns,
    )?;
    let crossed = checked_select(
        &operands, pair_step, IntCC::UnsignedLessThanOrEqual, &remaining_word, &two,
        Operand::add(pair.clone(), wrap), pair,
    )?;
    let (next_rows_value, negative_two) = split_add(f, next_rows)?;
    if negative_two != -2 {
        return None;
    }
    let rebase = other_operand(f, next_rows_value, Opcode::Iadd, remaining)?;
    if !same(
        f,
        checked_select(
            &operands, rebase, IntCC::UnsignedLessThanOrEqual, &remaining_word, &two, rows, zero,
        )?,
        crossed,
    )
    {
        return None;
    }

    let ret = f.layout.last_inst(done)?;
    let &[result] = f.dfg.inst_args(ret) else { return None };
    let published = match f.dfg.block_params(done) {
        [] => result,
        &[param] if same(f, param, result) => args::<1>(f, arms[0])?[0],
        _ => return None,
    };
    if f.dfg.insts[ret].opcode() != Opcode::Return || !same(f, published, word) {
        return None;
    }

    // Every machine-visible primitive outside the four verified operations
    // must be pure. Other loads, traps, calls and side effects are refused.
    let divide = producer(f, column)?;
    for (block, allowed) in [
        (entry, [Some(divide), Some(seed), None]),
        (read, [Some(first_load), Some(second_load), Some(latch)]),
        (done, [Some(ret), None, None]),
    ] {
        for inst in f.layout.block_insts(block) {
            let op = f.dfg.insts[inst].opcode();
            if !allowed.contains(&Some(inst))
                && (op.can_load() || op.can_store() || op.can_trap()
                    || op.other_side_effects() || op.is_branch() || op.is_return() || op.is_call())
            {
                return None;
            }
        }
    }
    let maximum_pair_visits = u64::from(width / 2);
    let one_time = f.layout.block_insts(entry).count() + f.layout.block_insts(done).count();
    let repeat = f.layout.block_insts(read).count();
    Some(MatrixWordWork {
        instruction_bound: u64::try_from(one_time).ok()?.checked_add(
            u64::try_from(repeat).ok()?.checked_mul(maximum_pair_visits)?,
        )?,
        maximum_pair_visits,
    })
}

fn matches_word(operands: &Operands<'_>, value: ir::Value, expected: Operand) -> bool {
    operands.selected(value).is_some_and(|actual| linear_address(actual) == linear_address(expected))
}

fn same(f: &ir::Function, a: ir::Value, b: ir::Value) -> bool {
    f.dfg.resolve_aliases(a) == f.dfg.resolve_aliases(b)
}

fn args<const N: usize>(f: &ir::Function, call: ir::BlockCall) -> Option<[ir::Value; N]> {
    call.args(&f.dfg.value_lists).map(|word| word.as_value()).collect::<Option<Vec<_>>>()?
        .try_into().ok()
}

fn noncommutative(f: &ir::Function, value: ir::Value, opcode: Opcode) -> Option<[ir::Value; 2]> {
    let InstructionData::Binary { opcode: op, args } = f.dfg.insts[producer(f, value)?] else { return None };
    (op == opcode).then_some(args)
}

fn other_operand(f: &ir::Function, value: ir::Value, opcode: Opcode, fixed: ir::Value) -> Option<ir::Value> {
    let [a, b] = noncommutative(f, value, opcode)?;
    if same(f, a, fixed) { Some(b) } else if same(f, b, fixed) { Some(a) } else { None }
}

fn constant(f: &ir::Function, value: ir::Value) -> Option<i64> {
    let InstructionData::UnaryImm { opcode: Opcode::Iconst, imm } = f.dfg.insts[producer(f, value)?] else {
        return None;
    };
    Some(imm.bits())
}

fn split_add(f: &ir::Function, value: ir::Value) -> Option<(ir::Value, i64)> {
    match f.dfg.insts[producer(f, value)?] {
        InstructionData::BinaryImm64 { opcode: Opcode::IaddImm, arg, imm } => Some((arg, imm.bits())),
        InstructionData::Binary { opcode: Opcode::Iadd, args: [a, b] } => {
            constant(f, b).map(|value| (a, value)).or_else(|| constant(f, a).map(|value| (b, value)))
        }
        _ => None,
    }
}

fn shifted_byte(f: &ir::Function, value: ir::Value) -> Option<ir::Value> {
    match f.dfg.insts[producer(f, value)?] {
        InstructionData::BinaryImm64 { opcode: Opcode::IshlImm, arg, imm } if imm.bits() == 8 => Some(arg),
        InstructionData::Binary { opcode: Opcode::Ishl, args: [arg, shift] } if constant(f, shift) == Some(8) => Some(arg),
        _ => None,
    }
}

fn byte_load(f: &ir::Function, value: ir::Value) -> Option<ir::Inst> {
    let load = producer(f, value)?;
    let InstructionData::Load { opcode: Opcode::Uload8, flags, offset, .. } =
        f.dfg.insts[load]
    else { return None };
    (flags == MemFlags::new() && i32::from(offset) == 0 && f.dfg.ctrl_typevar(load) == types::I64)
        .then_some(load)
}

fn checked_select(
    operands: &Operands<'_>,
    value: ir::Value,
    test: IntCC,
    lower: &Operand,
    upper: &Operand,
    yes: Operand,
    no: Operand,
) -> Option<ir::Value> {
    let f = operands.f;
    let InstructionData::Ternary { opcode: Opcode::Select, args: [condition, selected, other] } =
        f.dfg.insts[producer(f, value)?]
    else { return None };
    let (condition_test, left, right) = operands.compare(condition)?;
    (condition_test == test && &left == lower && &right == upper
        && matches_word(operands, selected, yes) && matches_word(operands, other, no))
        .then_some(condition)
}
