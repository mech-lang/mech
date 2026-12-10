//! Bind a certified unsigned element read to its selected address and bound.

use super::{
    invalid, production_entry::RowVersion, production_operands::Operand, production_values::Words,
};
use crate::native_artifact::{
    NativeCompileError,
    program::{codegen::cfg_cleanup::incoming_block_arguments, compact::recipes::Recipe},
};
use cranelift_codegen::{
    Context,
    dominator_tree::DominatorTree,
    flowgraph::ControlFlowGraph,
    ir::{self, InstructionData, Opcode, ValueDef, condcodes::IntCC, types},
};
use mech_engine::native_artifact::NativeMatchValue;
use std::collections::BTreeMap;

#[path = "production_packed_reads.rs"]
mod packed;
pub(in crate::native_artifact::program::compact) use packed::{
    MatrixAlternative, ObservedPackRead, PackAccess, PackOperands, PackReadAnchor, SourcePack,
};

#[path = "matrix_word_proof.rs"]
mod matrix_word;
pub(in crate::native_artifact::program::compact) use matrix_word::{
    MatrixWordWork, verify_matrix_word,
};

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) struct SourceRead {
    pub site: u32,
    pub scope: Option<u32>,
    pub(super) row: RowVersion,
    pub(super) selector: RowVersion,
    pub output: NativeMatchValue,
    pub width: u8,
    /// The source layout has a fixed unit dimension.
    pub linear: bool,
}

impl SourceRead {
    pub(in crate::native_artifact::program::compact) fn verify_recipe(
        self,
        actions: &[Recipe],
    ) -> Result<(), NativeCompileError> {
        if self.row.at != self.site
            || self.selector.at != self.site
            || !matches!(self.width, 1 | 2 | 4 | 8)
            || !matches!(actions.get(self.site as usize), Some(Recipe::Read { source, index, output })
                if (*source, *index, *output) == (self.row.value, self.selector.value, self.output))
        {
            return Err(invalid(
                "prepared read changed its certified row, selector, result or width",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct ReadOperands {
    pub data: ir::Value,
    pub selector: ir::Value,
    pub length: ir::Value,
    pub rows: ir::Value,
    pub columns: ir::Value,
    pub physical: ir::Value,
}

impl ReadOperands {
    fn words(self) -> [ir::Value; 6] {
        [
            self.data,
            self.selector,
            self.length,
            self.rows,
            self.columns,
            self.physical,
        ]
    }

    fn from_words([data, selector, length, rows, columns, physical]: [ir::Value; 6]) -> Self {
        Self {
            data,
            selector,
            length,
            rows,
            columns,
            physical,
        }
    }
}

#[derive(Clone, Copy)]
struct Access {
    source: SourceRead,
    marker: ir::SourceLoc,
    load: ir::Inst,
    guard: ir::Inst,
}

#[derive(Clone, Copy)]
struct Guard {
    inst: ir::Inst,
    condition: ir::Value,
}

pub(in crate::native_artifact::program::compact) struct ReadAnchor {
    access: Access,
    operands: ReadOperands,
}

impl ReadAnchor {
    pub fn capture(
        source: SourceRead,
        marker: ir::SourceLoc,
        load: ir::Inst,
        guard: ir::Inst,
        operands: ReadOperands,
    ) -> Self {
        Self {
            access: Access {
                source,
                marker,
                load,
                guard,
            },
            operands,
        }
    }

    pub fn inst(&self) -> ir::Inst {
        self.access.load
    }

    pub fn is_replaced_by(
        &self,
        f: &ir::Function,
        control: &ReadControl,
        replacement: SourceRead,
    ) -> bool {
        let source = self.access.source;
        source.site == replacement.site
            && source.scope == replacement.scope
            && source.row == replacement.row
            && source.selector == replacement.selector
            && source.output == replacement.output
            && source.width == replacement.width
            && f.layout.inst_block(self.access.load)
                .is_none_or(|block| !control.dom.is_reachable(block))
    }

    pub fn before_compaction(
        self,
        function: &ir::Function,
    ) -> Result<CompactedRead, NativeCompileError> {
        if function.layout.inst_block(self.access.load).is_none() {
            return Err(invalid("removed indexed read lacks a selected replacement witness"));
        }
        let operands = Words::before_compaction(function, self.operands.words())
            .ok_or_else(|| invalid("read has an unsupported current word definition"))?;
        Ok(CompactedRead {
            access: self.access,
            operands,
        })
    }
}

pub(in crate::native_artifact::program::compact) struct CompactedRead {
    access: Access,
    operands: Words<6>,
}

pub(in crate::native_artifact::program::compact) struct ReadControl {
    cfg: ControlFlowGraph,
    dom: DominatorTree,
}

impl ReadControl {
    pub fn new(function: &ir::Function) -> Self {
        let cfg = ControlFlowGraph::with_function(function);
        let dom = DominatorTree::with_function(function, &cfg);
        Self { cfg, dom }
    }
}

impl CompactedRead {
    pub fn observe(
        self,
        context: &mut Context,
        control: &ReadControl,
    ) -> Result<ObservedRead, NativeCompileError> {
        let words = self
            .operands
            .after_compaction(&context.func)
            .ok_or_else(|| invalid("value compaction lost a certified read operand"))?;
        let f = &context.func;
        let (address, guard) =
            verify(f, control, self.access, ReadOperands::from_words(words))
                .ok_or_else(|| {
                    eprintln!(
                        "compact-stage: lowered read at {} does not bind {words:?}: {} with {}",
                        self.access.source.site, f.dfg.display_inst(self.access.load),
                        f.dfg.display_inst(self.access.guard)
                    );
                    invalid("lowered read changed its address, width or bound")
                })?;
        let address_use = context.observe_operand(self.access.load, 0, address);
        let bound_use = guard.map(|guard| {
            (guard.inst, context.observe_operand(guard.inst, 0, guard.condition))
        });
        let operands = words.map(|value| context.observe_value(value));
        Ok(ObservedRead {
            access: self.access,
            address_use,
            bound_use,
            operands,
        })
    }
}

pub(in crate::native_artifact::program::compact) struct ObservedRead {
    access: Access,
    address_use: usize,
    bound_use: Option<(ir::Inst, usize)>,
    operands: [usize; 6],
}

impl ObservedRead {
    pub fn marker(&self) -> u32 {
        self.access.marker.bits()
    }

    pub fn bind(&self, context: &Context, control: &ReadControl, load: ir::Inst) -> Option<SourceRead> {
        if load != self.access.load {
            return None;
        }
        let f = &context.func;
        let [
            Some(data),
            Some(selector),
            Some(length),
            Some(rows),
            Some(columns),
            Some(physical),
        ] = self.operands.map(|index| context.observed_value(index))
        else {
            return None;
        };
        let (address, guard) = verify(
            f,
            control,
            self.access,
            ReadOperands {
                data,
                selector,
                length,
                rows,
                columns,
                physical,
            },
        )?;
        if let (Some((recorded, observed)), Some(selected)) = (self.bound_use, guard)
            && recorded == selected.inst
            && context.observed_value(observed) != f.dfg.try_resolve_aliases(selected.condition)
        {
            return None;
        }
        (context.observed_value(self.address_use) == f.dfg.try_resolve_aliases(address))
            .then_some(self.access.source)
    }
}

fn verify(
    f: &ir::Function,
    control: &ReadControl,
    access: Access,
    words: ReadOperands,
) -> Option<(ir::Value, Option<Guard>)> {
    let load_block = f.layout.inst_block(access.load)?;
    if !control.dom.is_reachable(load_block) || f.srcloc(access.load) != access.marker {
        return None;
    }
    let InstructionData::Load {
        opcode,
        offset,
        flags,
        ..
    } = f.dfg.insts[access.load]
    else {
        return None;
    };
    let width = match opcode {
        Opcode::Uload8 => 1,
        Opcode::Uload16 => 2,
        Opcode::Uload32 => 4,
        Opcode::Load => 8,
        _ => return None,
    };
    if width != access.source.width
        || flags != ir::MemFlags::new()
        || f.dfg.ctrl_typevar(access.load) != types::I64
    {
        return None;
    }
    let &[address] = f.dfg.inst_args(access.load) else {
        return None;
    };
    let mut operands = Operands {
        f,
        roots: BTreeMap::new(),
    };
    let data = operands.root(words.data)?;
    let length = operands.root(words.length)?;
    let rows = operands.root(words.rows)?;
    let columns = operands.root(words.columns)?;
    let selector = operands.affine_word(words.selector, 12)?;
    let zero_based = Operand::add(selector, Operand::Constant(-1));

    let cfg = &control.cfg;
    let runtime_unit = rows == Operand::Constant(1) || columns == Operand::Constant(1);
    let contiguous = || operands.selected(words.physical)
        .is_some_and(|word| equivalent(&word, &zero_based));
    let physical = if access.source.linear || runtime_unit && contiguous() {
        if !contiguous() {
            return None;
        }
        zero_based.clone()
    } else {
        verify_matrix_index(
            &mut operands,
            cfg,
            words.physical,
            zero_based.clone(),
            rows,
            columns,
        )?
    };
    let bytes = Operand::product(physical, Operand::Constant(i64::from(width)));
    let expected = Operand::add(data, bytes);
    let actual = Operand::add(
        operands.selected(address)?,
        Operand::Constant(i64::from(i32::from(offset))),
    );
    if linear_address(actual) != linear_address(expected) {
        return None;
    }

    let guard = proves_bound(&operands, control, access.guard, access.load, &zero_based, &length);
    if let Some(guard) = guard {
        return Some((address, Some(guard)));
    }

    // A compile-time initialized length is the current row's length operand
    // captured alongside the data pointer, rather than a capacity or the
    // extent of another allocation. Both arithmetic operands remain checked.
    if let (Operand::Constant(index), Operand::Constant(length)) = (&zero_based, &length)
        && (*index as u64) < (*length as u64)
        && (*length as u64).checked_mul(u64::from(width)).is_some()
    {
        return Some((address, None));
    }

    // Rerun the bound proof on the retained edge if selection removed
    // the read's first guard after normalizing its one-based selector.
    let mut block = load_block;
    loop {
        let mut incoming = cfg.pred_iter(block);
        if let Some(edge) = incoming.next()
            && incoming.next().is_none()
            && let Some(guard) =
                proves_bound(&operands, control, edge.inst, access.load, &zero_based, &length)
        {
            return Some((address, Some(guard)));
        }
        block = control.dom.idom(block)?;
    }
}

fn proves_bound(
    operands: &Operands<'_>,
    control: &ReadControl,
    candidate: ir::Inst,
    load: ir::Inst,
    index: &Operand,
    length: &Operand,
) -> Option<Guard> {
    let f = operands.f;
    let (condition, destinations) = branch(f, candidate)?;
    let (test, lhs, rhs) = operands.compare(condition)?;
    let success = match test {
        IntCC::UnsignedLessThan if equivalent(&lhs, index) && &rhs == length => 0,
        IntCC::UnsignedGreaterThanOrEqual if equivalent(&lhs, index) && &rhs == length => 1,
        IntCC::UnsignedGreaterThan if &lhs == length && equivalent(&rhs, index) => 0,
        IntCC::UnsignedLessThanOrEqual if &lhs == length && equivalent(&rhs, index) => 1,
        _ => return None,
    };
    let good = destinations[success];
    (good != destinations[1 - success]
        && only_predecessor(&control.cfg, good, candidate)
        && f.layout.entry_block() != Some(good)
        && control.dom.dominates(good, load, &f.layout))
    .then_some(Guard { inst: candidate, condition })
}

fn equivalent(a: &Operand, b: &Operand) -> bool {
    a == b || linear_address(a.clone()) == linear_address(b.clone())
}

/// Selection may distribute a fixed element width over the one-based bias,
/// or use repeated additions for a scale. Compare those same address terms.
fn linear_address(operand: Operand) -> (i64, BTreeMap<Operand, i64>) {
    fn collect(
        operand: Operand,
        scale: i64,
        constant: &mut i64,
        terms: &mut BTreeMap<Operand, i64>,
    ) {
        match operand {
            Operand::Constant(value) => {
                *constant = constant.wrapping_add(value.wrapping_mul(scale))
            }
            Operand::Add(a, b) => {
                collect(*a, scale, constant, terms);
                collect(*b, scale, constant, terms);
            }
            Operand::Difference(a, b) => {
                collect(*a, scale, constant, terms);
                collect(*b, scale.wrapping_neg(), constant, terms);
            }
            Operand::Bytes(value, width) => {
                collect(
                    *value,
                    scale.wrapping_mul(i64::from(width)),
                    constant,
                    terms,
                );
            }
            term => {
                let coefficient = terms.entry(term).or_default();
                *coefficient = coefficient.wrapping_add(scale);
            }
        }
    }
    let mut constant = 0;
    let mut terms = BTreeMap::new();
    collect(operand, 1, &mut constant, &mut terms);
    terms.retain(|_, scale| *scale != 0);
    (constant, terms)
}

struct Operands<'a> {
    f: &'a ir::Function,
    roots: BTreeMap<ir::Value, Operand>,
}

impl Operands<'_> {
    fn root(&mut self, value: ir::Value) -> Option<Operand> {
        let value = self.f.dfg.try_resolve_aliases(value)?;
        let operand = match Operand::selected(self.f, value) {
            Some(literal @ Operand::Constant(_)) => literal,
            _ => Operand::CurrentWord(value),
        };
        self.roots.insert(value, operand.clone());
        Some(operand)
    }

    fn affine_word(&mut self, base: ir::Value, depth: u8) -> Option<Operand> {
        let f = self.f;
        let base = f.dfg.try_resolve_aliases(base)?;
        if f.dfg.value_type(base) != types::I64 {
            return None;
        }
        if let Some(root) = self.roots.get(&base) {
            return Some(root.clone());
        }
        let Some(remaining) = depth.checked_sub(1) else {
            return self.root(base);
        };
        // Keep opaque inputs as current SSA words. Following only modular word
        // addition and subtraction permits the selector to cancel a rebased
        // offset and reuse the proven ordinal without substituting another row.
        let word = match producer(f, base).map(|inst| f.dfg.insts[inst]) {
            Some(InstructionData::Binary { opcode: Opcode::Iadd, args: [a, b] }) => {
                Operand::add(self.affine_word(a, remaining)?, self.affine_word(b, remaining)?)
            }
            Some(InstructionData::Binary { opcode: Opcode::Isub, args: [a, b] }) => {
                Operand::difference(self.affine_word(a, remaining)?, self.affine_word(b, remaining)?)
            }
            Some(InstructionData::BinaryImm64 { opcode: Opcode::IaddImm, arg, imm }) => {
                Operand::add(self.affine_word(arg, remaining)?, Operand::Constant(imm.bits()))
            }
            _ => return self.root(base),
        };
        self.roots.insert(base, word.clone());
        Some(word)
    }

    fn selected(&self, value: ir::Value) -> Option<Operand> {
        Operand::selected_with(self.f, value, &self.roots)
    }

    fn compare(&self, condition: ir::Value) -> Option<(IntCC, Operand, Operand)> {
        let inst = producer(self.f, condition)?;
        match self.f.dfg.insts[inst] {
            InstructionData::IntCompare {
                opcode: Opcode::Icmp,
                cond,
                args: [a, b],
            } => Some((cond, self.selected(a)?, self.selected(b)?)),
            InstructionData::IntCompareImm {
                opcode: Opcode::IcmpImm,
                cond,
                arg,
                imm,
            } => Some((cond, self.selected(arg)?, Operand::Constant(imm.bits()))),
            _ => None,
        }
    }

    fn unit(&self, comparison: ir::Value) -> Option<Operand> {
        let (test, left, right) = self.compare(comparison)?;
        if test != IntCC::Equal {
            return None;
        }
        match (left, right) {
            (Operand::Constant(1), value) | (value, Operand::Constant(1)) => Some(value),
            _ => None,
        }
    }
}

fn verify_matrix_index(
    operands: &mut Operands<'_>,
    cfg: &ControlFlowGraph,
    physical: ir::Value,
    zero_based: Operand,
    rows: Operand,
    columns: Operand,
) -> Option<Operand> {
    let f = operands.f;
    let physical = f.dfg.try_resolve_aliases(physical)?;
    let ValueDef::Param(join, lane) = f.dfg.value_def(physical) else {
        return None;
    };
    let incoming = incoming_block_arguments(f, cfg, join, lane).collect::<Vec<_>>();
    let [(first, first_arg), (second, second_arg)] = incoming.as_slice() else {
        return None;
    };
    let [first_arg, second_arg] = [(*first_arg)?, (*second_arg)?];
    let current_index = |value| operands.selected(value).is_some_and(|word| equivalent(&word, &zero_based));
    let (fast, slow, translated) = match (current_index(first_arg), current_index(second_arg)) {
        (true, false) => (first, second, second_arg),
        (false, true) => (second, first, first_arg),
        _ => return None,
    };
    let fast_tail = f.layout.last_inst(*fast)?;
    let slow_tail = f.layout.last_inst(*slow)?;
    let (condition, [unit, general]) = branch(f, fast_tail)?;
    if unit != join
        || general != *slow
        || unit == general
        || !only_predecessor(cfg, general, fast_tail)
        || f.dfg.insts[slow_tail].opcode() != Opcode::Jump
    {
        return None;
    }
    let InstructionData::Binary {
        opcode: Opcode::Bor,
        args: [left, right],
    } = f.dfg.insts[producer(f, condition)?]
    else {
        return None;
    };
    let pair = [operands.unit(left)?, operands.unit(right)?];
    if pair != [rows.clone(), columns.clone()] && pair != [columns.clone(), rows.clone()] {
        return None;
    }

    // The general edge computes column + (ordinal - column * rows) * columns.
    let InstructionData::Binary {
        opcode: Opcode::Iadd,
        args,
    } = f.dfg.insts[producer(f, translated)?]
    else {
        return None;
    };
    let (column, ordinal) = args.into_iter().find_map(|value| {
        let InstructionData::Binary { opcode: Opcode::Udiv, args: [n, d] } =
            f.dfg.insts[producer(f, value)?] else { return None };
        (current_index(n) && operands.selected(d) == Some(rows.clone())).then_some((value, n))
    })?;
    let ordinal = operands.selected(ordinal)?;
    let column = operands.root(column)?;
    let row = Operand::difference(ordinal, Operand::product(column.clone(), rows));
    let expected = Operand::add(column, Operand::product(row, columns));
    if !equivalent(&operands.selected(translated)?, &expected) {
        return None;
    }
    operands.root(physical)
}

fn producer(f: &ir::Function, value: ir::Value) -> Option<ir::Inst> {
    match f.dfg.value_def(f.dfg.try_resolve_aliases(value)?) {
        ValueDef::Result(inst, 0) => Some(inst),
        _ => None,
    }
}

fn branch(f: &ir::Function, inst: ir::Inst) -> Option<(ir::Value, [ir::Block; 2])> {
    f.layout.inst_block(inst)?;
    let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[inst] else {
        return None;
    };
    Some((arg, blocks.map(|call| call.block(&f.dfg.value_lists))))
}

fn only_predecessor(cfg: &ControlFlowGraph, block: ir::Block, from: ir::Inst) -> bool {
    let mut predecessors = cfg.pred_iter(block);
    predecessors.next().is_some_and(|edge| edge.inst == from) && predecessors.next().is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{
        ir::{AbiParam, InstBuilder, MemFlags},
        settings::{Configurable, Flags},
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[derive(Clone, Copy)]
    enum Change {
        None,
        Row,
        Selector,
        BoundLength,
        Width,
        LostBound,
        MatrixColumns,
        MatrixSplit,
        UnitRows,
        Static(i64, i64),
        Reused,
    }

    fn value(ordinal: u32) -> NativeMatchValue {
        use serde::de::value::{Error, U32Deserializer};
        // SAFETY: The test ordinals remain local coordinates of this synthetic recipe.
        unsafe {
            NativeMatchValue::from_build_owned_image_reader(U32Deserializer::<Error>::new(ordinal))
        }
        .unwrap()
    }

    fn source(width: u8, linear: bool) -> SourceRead {
        SourceRead {
            site: 0,
            scope: Some(7),
            row: RowVersion {
                value: value(10),
                at: 0,
            },
            selector: RowVersion {
                value: value(11),
                at: 0,
            },
            output: value(12),
            width,
            linear,
        }
    }

    fn fixture(
        linear: bool,
        width: u8,
        change: Change,
        cc: cranelift_codegen::isa::CallConv,
    ) -> (Context, ReadAnchor, ir::Block) {
        let proof = source(width, linear);
        let marker = ir::SourceLoc::new(0xc040_0027);
        let mut context = Context::new();
        context.func.signature.call_conv = cc;
        context.func.signature.params = vec![AbiParam::new(types::I64); 8];
        context.func.signature.returns = vec![AbiParam::new(types::I64)];
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        let good = b.create_block();
        let bad = b.create_block();
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let [
            data,
            other_data,
            selector,
            other_selector,
            length,
            other_length,
            rows,
            columns,
        ] = b.block_params(entry).try_into().unwrap();
        let rows = if matches!(change, Change::UnitRows) {
            b.ins().iconst(types::I64, 1)
        } else {
            rows
        };
        let (selector, length) = match change {
            Change::Static(ordinal, initialized) => (
                b.ins().iconst(types::I64, ordinal),
                b.ins().iconst(types::I64, initialized),
            ),
            Change::Reused => {
                let checked = b.create_block();
                let earlier = b.ins().icmp(IntCC::UnsignedLessThan, selector, length);
                b.ins().brif(earlier, checked, &[], bad, &[]);
                b.switch_to_block(checked);
                (b.ins().iadd_imm(selector, 1), length)
            }
            _ => (selector, length),
        };
        let index = b.ins().iadd_imm(selector, -1);
        let limit = if matches!(change, Change::BoundLength) {
            other_length
        } else {
            length
        };
        let valid = b.ins().icmp(IntCC::UnsignedLessThan, index, limit);
        let guard = if matches!(change, Change::LostBound) {
            b.ins().jump(good, &[])
        } else {
            b.ins().brif(valid, good, &[], bad, &[])
        };
        b.switch_to_block(good);
        let address_index = if matches!(change, Change::Selector) {
            b.ins().iadd_imm(other_selector, -1)
        } else {
            index
        };
        let physical = if linear {
            address_index
        } else {
            let general = b.create_block();
            let selected = b.create_block();
            b.append_block_param(selected, types::I64);
            let one_row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
            let column_test = if matches!(change, Change::MatrixSplit) {
                rows
            } else {
                columns
            };
            let one_column = b.ins().icmp_imm(IntCC::Equal, column_test, 1);
            let contiguous = b.ins().bor(one_row, one_column);
            b.ins()
                .brif(contiguous, selected, &[address_index.into()], general, &[]);
            b.switch_to_block(general);
            let column = b.ins().udiv(address_index, rows);
            let consumed = b.ins().imul(column, rows);
            let row = b.ins().isub(address_index, consumed);
            let row_stride = if matches!(change, Change::MatrixColumns) {
                rows
            } else {
                columns
            };
            let row = b.ins().imul(row, row_stride);
            let translated = b.ins().iadd(row, column);
            b.ins().jump(selected, &[translated.into()]);
            b.switch_to_block(selected);
            b.block_params(selected)[0]
        };
        let selected_base = if matches!(change, Change::Row) {
            other_data
        } else {
            data
        };
        let bytes = b.ins().imul_imm(physical, i64::from(width));
        let address = b.ins().iadd(selected_base, bytes);
        b.set_srcloc(marker);
        let loaded = match if matches!(change, Change::Width) {
            2
        } else {
            width
        } {
            1 => b.ins().uload8(types::I64, MemFlags::new(), address, 0),
            2 => b.ins().uload16(types::I64, MemFlags::new(), address, 0),
            4 => b.ins().uload32(MemFlags::new(), address, 0),
            8 => b.ins().load(types::I64, MemFlags::new(), address, 0),
            _ => unreachable!(),
        };
        let ValueDef::Result(load, 0) = b.func.dfg.value_def(loaded) else {
            unreachable!()
        };
        b.ins().return_(&[loaded]);
        b.switch_to_block(bad);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero]);
        b.seal_all_blocks();
        b.finalize();
        let anchor = ReadAnchor::capture(
            proof,
            marker,
            load,
            guard,
            ReadOperands {
                data,
                selector,
                length,
                rows,
                columns,
                physical,
            },
        );
        (context, anchor, entry)
    }

    fn observe(
        mut context: Context,
        anchor: ReadAnchor,
    ) -> Result<(Context, ObservedRead), NativeCompileError> {
        let compacted = anchor.before_compaction(&context.func)?;
        context.func.dfg.compact_values();
        let control = ReadControl::new(&context.func);
        let witness = compacted.observe(&mut context, &control)?;
        Ok((context, witness))
    }

    #[test]
    fn recipe_binds_the_exact_current_source_values() {
        let proof = source(4, true);
        let action = Recipe::Read {
            source: proof.row.value,
            index: proof.selector.value,
            output: proof.output,
        };
        assert!(proof.verify_recipe(&[action]).is_ok());
        let wrong = Recipe::Read {
            source: proof.selector.value,
            index: proof.row.value,
            output: proof.output,
        };
        assert!(proof.verify_recipe(&[wrong]).is_err());
    }

    #[test]
    fn read_refuses_swapped_operands_width_and_lost_bound() {
        for change in [
            Change::Row,
            Change::Selector,
            Change::BoundLength,
            Change::Width,
            Change::LostBound,
        ] {
            let (context, anchor, _) =
                fixture(true, 4, change, cranelift_codegen::isa::CallConv::SystemV);
            assert!(observe(context, anchor).is_err());
        }
        for change in [Change::MatrixColumns, Change::MatrixSplit] {
            let (context, anchor, _) =
                fixture(false, 1, change, cranelift_codegen::isa::CallConv::SystemV);
            assert!(observe(context, anchor).is_err());
        }
    }

    #[test]
    fn read_and_bound_survive_compaction_and_ordinary_optimization() {
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(Flags::new(flags))
            .unwrap();
        for (linear, width) in [(true, 1), (true, 2), (true, 4), (true, 8), (false, 1)] {
            let (context, anchor, entry) =
                fixture(linear, width, Change::None, isa.default_call_conv());
            let (context, witness) = observe(context, anchor).unwrap();
            assert!(witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_some());
            let mut context = context.clone_for_recompile();
            context
                .optimize(isa.as_ref(), &mut Default::default())
                .unwrap();
            assert!(
                witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_some(),
                "width {width}, linear {linear}: {}",
                context.func.display(),
            );
            let wrong = context.func.dfg.block_params(entry)[1];
            context.func.dfg.inst_args_mut(witness.access.load)[0] = wrong;
            assert!(witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_none());
        }
    }
    #[test]
    fn runtime_unit_rows_accept_the_emitter_matrix_split() {
        let (context, anchor, _) = fixture(
            false, 1, Change::UnitRows, cranelift_codegen::isa::CallConv::SystemV,
        );
        let (context, witness) = observe(context, anchor).unwrap();
        let control = ReadControl::new(&context.func);
        assert!(witness.bind(&context, &control, witness.access.load).is_some());
    }

    #[test]
    fn selected_operand_mutations_fail_even_at_the_same_read_site() {
        let (context, anchor, entry) = fixture(
            true,
            4,
            Change::None,
            cranelift_codegen::isa::CallConv::SystemV,
        );
        let (context, witness) = observe(context, anchor).unwrap();
        let load = witness.access.load;
        let guard = witness.access.guard;

        let mut wrong_row = context.clone_for_recompile();
        let f = &mut wrong_row.func;
        let data = f.dfg.block_params(entry)[0];
        let replacement = f.dfg.block_params(entry)[1];
        let address = producer(f, f.dfg.inst_args(load)[0]).unwrap();
        let operand = f
            .dfg
            .inst_args_mut(address)
            .iter_mut()
            .find(|word| **word == data)
            .unwrap();
        *operand = replacement;
        assert!(witness.bind(&wrong_row, &ReadControl::new(&wrong_row.func), load).is_none());

        let mut wrong_selector = context.clone_for_recompile();
        let f = &mut wrong_selector.func;
        let other_selector = f.dfg.block_params(entry)[3];
        let (condition, _) = branch(f, guard).unwrap();
        let compare = producer(f, condition).unwrap();
        f.dfg.inst_args_mut(compare)[0] = other_selector;
        assert!(witness.bind(&wrong_selector, &ReadControl::new(&wrong_selector.func), load).is_none());

        let mut wrong_width = context.clone_for_recompile();
        let f = &mut wrong_width.func;
        let address = f.dfg.inst_args(load)[0];
        f.dfg
            .replace(load)
            .uload16(types::I64, MemFlags::new(), address, 0);
        assert!(witness.bind(&wrong_width, &ReadControl::new(&wrong_width.func), load).is_none());

        let mut lost_bound = context;
        let f = &mut lost_bound.func;
        let (_, [good, _]) = branch(f, guard).unwrap();
        f.dfg.replace(guard).jump(good, &[]);
        assert!(witness.bind(&lost_bound, &ReadControl::new(&lost_bound.func), load).is_none());
    }

    #[test]
    fn elided_static_bound_keeps_the_current_row_and_address_displacement() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(true, 4, Change::Static(2, 7), cc);
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let load = witness.access.load;
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_some());

        let mut stale_row = context.clone_for_recompile();
        let f = &mut stale_row.func;
        let wrong = f.dfg.block_params(entry)[1];
        let addr = producer(f, f.dfg.inst_args(load)[0]).unwrap();
        let right = f.dfg.block_params(entry)[0];
        let data = f.dfg.inst_args_mut(addr).iter_mut().find(|operand| **operand == right).unwrap();
        *data = wrong;
        assert!(witness.bind(&stale_row, &ReadControl::new(&stale_row.func), load).is_none());

        let address = context.func.dfg.inst_args(load)[0];
        context.func.dfg.replace(load).uload32(MemFlags::new(), address, 4);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_none());

        for selector in [0, 8] {
            let (context, anchor, _) = fixture(true, 4, Change::Static(selector, 7), cc);
            let (mut context, witness) = observe(context, anchor).unwrap();
            let guard = witness.access.guard;
            let (_, [good, _]) = branch(&context.func, guard).unwrap();
            context.func.dfg.replace(guard).jump(good, &[]);
            assert!(
                witness.bind(&context, &ReadControl::new(&context.func), witness.access.load).is_none(),
            );
        }
    }

    #[test]
    fn matrix_read_rechecks_both_paths_with_the_rewritten_one_based_selector() {
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        let (context, anchor, entry) = fixture(false, 1, Change::Reused, isa.default_call_conv());
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
        let load = witness.access.load;
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_some());

        let f = &mut context.func;
        let earlier = f.layout.last_inst(entry).unwrap();
        let (condition, _) = branch(f, earlier).unwrap();
        let compare = producer(f, condition).unwrap();
        let stale_length = f.dfg.block_params(entry)[5];
        f.dfg.inst_args_mut(compare)[1] = stale_length;
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_none());
    }

    #[test]
    fn reused_bound_requires_the_exact_selector_and_current_initialized_length() {
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let (context, anchor, entry) = fixture(true, 4, Change::Reused, cc);
        let (mut context, witness) = observe(context, anchor).unwrap();
        let guard = witness.access.guard;
        let load = witness.access.load;
        let earlier = context.func.layout.last_inst(entry).unwrap();
        let (_, [good, _]) = branch(&context.func, guard).unwrap();
        context.func.dfg.replace(guard).jump(good, &[]);
        assert!(witness.bind(&context, &ReadControl::new(&context.func), load).is_some());

        for (operand, wrong_word) in [(0, 3), (1, 5)] {
            let mut changed = context.clone_for_recompile();
            let f = &mut changed.func;
            let wrong = f.dfg.block_params(entry)[wrong_word];
            let (condition, _) = branch(f, earlier).unwrap();
            let compare = producer(f, condition).unwrap();
            f.dfg.inst_args_mut(compare)[operand] = wrong;
            assert!(witness.bind(&changed, &ReadControl::new(&changed.func), load).is_none());
        }
    }
}
