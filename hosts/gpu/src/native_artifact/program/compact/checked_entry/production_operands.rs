use crate::native_artifact::program::codegen::cfg_cleanup::{incoming_block_arguments, unsigned_minimum};
use cranelift_codegen::{
    flowgraph::ControlFlowGraph,
    ir::{self, InstructionData, Opcode, ValueDef},
};
use std::{
    cell::OnceCell,
    collections::{BTreeMap, BTreeSet},
};

/// The small operand vocabulary used by selected row operations. Unknown
/// expressions stay unknown, even when their instruction retains a marker.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Operand {
    Parameter(usize),
    Constant(i64),
    Read(u32),
    PacketWord(i32),
    CurrentWord(ir::Value),
    Result(u32, usize),
    StaticAddress(ir::GlobalValue),
    LocalAddress(ir::StackSlot, i32),
    LocalWord(ir::StackSlot, i32),
    Add(Box<Operand>, Box<Operand>),
    Difference(Box<Operand>, Box<Operand>),
    Minimum(Box<Operand>, Box<Operand>),
    Product(Box<Operand>, Box<Operand>),
    Bytes(Box<Operand>, u8),
    Mask(Box<Operand>, i64),
    ShiftRight(Box<Operand>, u8),
    ShiftLeft(Box<Operand>, Box<Operand>),
}

impl Operand {
    pub fn add(left: Self, right: Self) -> Self {
        match (&left, &right) {
            (Self::Constant(a), Self::Constant(z)) => Self::Constant(a.wrapping_add(*z)),
            (Self::Constant(0), _) => right,
            (_, Self::Constant(0)) => left,
            _ if left <= right => Self::Add(Box::new(left), Box::new(right)),
            _ => Self::Add(Box::new(right), Box::new(left)),
        }
    }

    pub fn selected(function: &ir::Function, value: ir::Value) -> Option<Self> {
        Self::selected_with(function, value, &BTreeMap::new())
    }

    pub fn selected_with(function: &ir::Function, value: ir::Value, roots: &BTreeMap<ir::Value, Self>) -> Option<Self> {
        let graph = OnceCell::new();
        Self::derive(function, &|| graph.get_or_init(|| ControlFlowGraph::with_function(function)), roots, value, 12)
    }

    // The graph belongs to the current, immutable function. Only its
    // topology is shared. Each query keeps its own roots and depth budget.
    pub(super) fn selected_in(
        function: &ir::Function, cfg: &ControlFlowGraph, value: ir::Value,
        roots: &BTreeMap<ir::Value, Self>,
    ) -> Option<Self> {
        if !cfg.is_valid() {
            return Self::selected_with(function, value, roots);
        }
        Self::derive(function, &|| cfg, roots, value, 12)
    }

    pub(super) fn selected_cached(
        function: &ir::Function, cfg: &OnceCell<ControlFlowGraph>, value: ir::Value,
    ) -> Option<Self> {
        Self::derive(function, &|| cfg.get_or_init(|| ControlFlowGraph::with_function(function)), &BTreeMap::new(), value, 12)
    }

    pub fn mask(value: Self, mask: i64) -> Self {
        match (value, mask) {
            (_, 0) => Self::Constant(0),
            (value, -1) => value,
            (Self::Constant(value), mask) => Self::Constant(value & mask),
            (Self::Mask(value, earlier), mask) => Self::mask(*value, earlier & mask),
            (value @ Self::ShiftRight(_, shift), mask)
                if (mask as u64 & (u64::MAX >> shift)) == u64::MAX >> shift => value,
            (value, mask) => Self::Mask(Box::new(value), mask),
        }
    }

    pub fn shift_right(value: Self, amount: i64) -> Self {
        let amount = (amount as u8) & 63;
        if amount == 0 {
            return value;
        }
        match value {
            Self::Constant(value) => Self::Constant((value as u64 >> amount) as i64),
            Self::Mask(value, mask) => {
                Self::mask(Self::shift_right(*value, i64::from(amount)), (mask as u64 >> amount) as i64)
            }
            Self::ShiftRight(value, earlier) => {
                let total = earlier + amount;
                if total < 64 { Self::ShiftRight(value, total) } else { Self::Constant(0) }
            }
            value => Self::ShiftRight(Box::new(value), amount),
        }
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

    pub fn shift_left(word: Self, amount: Self) -> Self {
        // CLIF shifts use the low bits of the count for the operand width.
        // Explicit I64 masks can therefore disappear during selection.
        match Self::mask(amount, 63) {
            Self::Constant(amount) => Self::product(word, Self::Constant(1_i64.wrapping_shl(amount as u32))),
            amount => Self::ShiftLeft(Box::new(word), Box::new(amount)),
        }
    }

    pub fn product(left: Self, right: Self) -> Self {
        match (left, right) {
            (Self::Constant(a), Self::Constant(z)) => Self::Constant(a.wrapping_mul(z)),
            (Self::Constant(0), _) | (_, Self::Constant(0)) => Self::Constant(0),
            (Self::Constant(1), value) | (value, Self::Constant(1)) => value,
            (Self::Constant(width @ (2 | 4 | 8)), value)
            | (value, Self::Constant(width @ (2 | 4 | 8))) => Self::Bytes(Box::new(value), width as u8),
            (left, right) if left <= right => Self::Product(Box::new(left), Box::new(right)),
            (left, right) => Self::Product(Box::new(right), Box::new(left)),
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

    fn derive<'g>(
        function: &ir::Function,
        cfg: &dyn Fn() -> &'g ControlFlowGraph,
        roots: &BTreeMap<ir::Value, Self>,
        value: ir::Value,
        remaining: u8,
    ) -> Option<Self> {
        let next = remaining.checked_sub(1)?;
        let value = function.dfg.resolve_aliases(value);
        if function.dfg.value_type(value) != ir::types::I64 {
            return None;
        }
        if let Some(origin) = roots.get(&value) {
            return Some(origin.clone());
        }
        let scalar = |value| Self::derive(function, cfg, roots, value, next);
        let (inst, index) = match function.dfg.value_def(value) {
            ValueDef::Param(block, index) if function.layout.entry_block() == Some(block) => {
                return Some(Self::Parameter(index));
            }
            ValueDef::Param(..) => return Self::invariant_parameter(function, cfg, roots, value, next),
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
            InstructionData::UnaryGlobalValue {
                opcode: Opcode::GlobalValue | Opcode::SymbolValue,
                global_value,
            } if matches!(
                function.global_values[global_value],
                ir::GlobalValueData::Symbol { tls: false, .. }
            ) => Self::StaticAddress(global_value),
            InstructionData::Load { offset, .. } => {
                let address = scalar(function.dfg.inst_args(inst)[0]);
                if super::production_marks::AllocationOwner::allocation_for_packet(mark).is_some() {
                    return Some(Self::Read(mark));
                }
                if let Some(lane) = super::production_marks::terminal_packet_lane(mark) {
                    let offset = match address? {
                        Self::Parameter(1) => i32::from(offset),
                        Self::Add(a, z) => match (*a, *z) {
                            (Self::Parameter(1), Self::Constant(delta))
                            | (Self::Constant(delta), Self::Parameter(1)) => {
                                i32::try_from(delta).ok()?.checked_add(offset.into())?
                            }
                            _ => return None,
                        },
                        _ => return None,
                    };
                    return (offset == lane * 8).then_some(Self::PacketWord(offset));
                }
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
            } => {
                if super::production_marks::AllocationOwner::allocation_for_packet(mark).is_some() {
                    Self::Read(mark)
                } else {
                    Self::LocalWord(stack_slot, offset.into())
                }
            }
            InstructionData::Binary {
                opcode: Opcode::Iadd | Opcode::UaddOverflow,
                args,
            } if index == 0 => Self::add(scalar(args[0])?, scalar(args[1])?),
            InstructionData::Binary {
                opcode: Opcode::Isub,
                args,
            } => Self::difference(scalar(args[0])?, scalar(args[1])?),
            InstructionData::Unary {
                opcode: Opcode::Ineg,
                arg,
            } => Self::difference(Self::Constant(0), scalar(arg)?),
            InstructionData::Binary {
                opcode: Opcode::Umin,
                args,
            } => Self::minimum(scalar(args[0])?, scalar(args[1])?),
            InstructionData::Binary {
                opcode: Opcode::Imul,
                args,
            } => Self::product(scalar(args[0])?, scalar(args[1])?),
            InstructionData::Ternary {
                opcode: Opcode::Select | Opcode::SelectSpectreGuard,
                args: [condition, yes, no],
            } => {
                // Selection can rematerialize the same opaque index on a
                // different edge. Its predicate and both ordered arms must
                // still be the identical SSA operands of a tracked root.
                for (&word, origin) in roots {
                    if *origin == Self::CurrentWord(word)
                        && let ValueDef::Result(other, 0) = function.dfg.value_def(word)
                        && function.dfg.insts[other] == function.dfg.insts[inst]
                    {
                        return Some(origin.clone());
                    }
                }
                let on_true = scalar(yes)?;
                let on_false = scalar(no)?;
                if on_true == on_false {
                    on_true
                } else if unsigned_minimum(function, condition, yes, no) == Some(true) {
                    Self::minimum(on_true, on_false)
                } else {
                    return None;
                }
            }
            InstructionData::BinaryImm64 {
                opcode: Opcode::IaddImm,
                arg,
                imm,
            } => Self::add(scalar(arg)?, Self::Constant(imm.bits())),
            InstructionData::BinaryImm64 {
                opcode: Opcode::IrsubImm,
                arg,
                imm,
            } => Self::difference(Self::Constant(imm.bits()), scalar(arg)?),
            InstructionData::BinaryImm64 {
                opcode: Opcode::ImulImm,
                arg,
                imm,
            } => Self::product(scalar(arg)?, Self::Constant(imm.bits())),
            InstructionData::Binary {
                opcode: Opcode::Band,
                args: [left, right],
            } => match (scalar(left)?, scalar(right)?) {
                (Self::Constant(mask), value) | (value, Self::Constant(mask)) => Self::mask(value, mask),
                _ => return None,
            },
            InstructionData::BinaryImm64 { opcode: Opcode::BandImm, arg, imm } => {
                Self::mask(scalar(arg)?, imm.bits())
            }
            InstructionData::Binary {
                opcode: Opcode::Ushr,
                args: [value, amount],
            } => {
                let Self::Constant(amount) = scalar(amount)? else { return None };
                Self::shift_right(scalar(value)?, amount)
            }
            InstructionData::BinaryImm64 {
                opcode: Opcode::UshrImm,
                arg,
                imm,
            } => Self::shift_right(scalar(arg)?, imm.bits()),
            InstructionData::Binary {
                opcode: Opcode::Ishl,
                args: [value, amount],
            } => Self::shift_left(scalar(value)?, scalar(amount)?),
            InstructionData::BinaryImm64 {
                opcode: Opcode::IshlImm,
                arg,
                imm,
            } => Self::shift_left(scalar(arg)?, Self::Constant(imm.bits())),
            _ => return None,
        })
    }

    fn invariant_parameter<'g>(
        function: &ir::Function,
        cfg: &dyn Fn() -> &'g ControlFlowGraph,
        roots: &BTreeMap<ir::Value, Self>,
        value: ir::Value,
        remaining: u8,
    ) -> Option<Self> {
        let graph = cfg();
        let mut pending = vec![value];
        let mut visited = BTreeSet::new();
        let mut uses = BTreeMap::<ir::Value, Vec<ir::Value>>::new();
        let mut seeds = Vec::new();
        let mut origin = None;
        while let Some(value) = pending.pop() {
            if !visited.insert(value) {
                continue;
            }
            if visited.len() > 256 {
                return None;
            }
            let current = if !roots.contains_key(&value)
                && let ValueDef::Param(block, index) = function.dfg.value_def(value)
                && Some(block) != function.layout.entry_block()
            {
                if let Some([a, b]) = branch_minimum(function, graph, block, index) {
                    let a = Self::derive(function, cfg, roots, a, remaining)?;
                    let b = Self::derive(function, cfg, roots, b, remaining)?;
                    Self::minimum(a, b)
                } else {
                    for (_, argument) in incoming_block_arguments(function, graph, block, index) {
                        let incoming = function.dfg.resolve_aliases(argument?);
                        uses.entry(incoming).or_default().push(value);
                        pending.push(incoming);
                    }
                    continue;
                }
            } else {
                Self::derive(function, cfg, roots, value, remaining)?
            };
            if origin.as_ref().is_some_and(|origin| origin != &current) {
                return None;
            }
            origin = Some(current);
            seeds.push(value);
        }
        let mut initialized = BTreeSet::new();
        while let Some(value) = seeds.pop() {
            if initialized.insert(value)
                && let Some(users) = uses.get(&value)
            {
                seeds.extend(users.iter().copied());
            }
        }
        // A cyclic transport with no certified incoming seed proves nothing.
        (initialized == visited).then_some(origin).flatten()
    }
}

/// Recover the exact minimum across the two arms of a selected SSA join.
fn branch_minimum(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    block: ir::Block,
    index: usize,
) -> Option<[ir::Value; 2]> {
    fn preceding_test(
        f: &ir::Function,
        cfg: &ControlFlowGraph,
        mut block: ir::Block,
    ) -> Option<(ir::Inst, ir::Value, bool)> {
        for _ in 0..24 {
            let mut edges = cfg.pred_iter(block);
            let edge = edges.next()?;
            if edges.next().is_some() || Some(block) == f.layout.entry_block() {
                return None;
            }
            match f.dfg.insts[edge.inst] {
                InstructionData::Brif { arg, blocks, .. } => {
                    let [yes, no] = blocks.map(|branch| branch.block(&f.dfg.value_lists));
                    return (yes != no).then_some((edge.inst, arg, block == yes));
                }
                InstructionData::Jump { .. } => block = edge.block,
                _ => return None,
            }
        }
        None
    }

    let mut predecessors = cfg.pred_iter(block);
    if let Some(edge) = predecessors.next()
        && predecessors.next().is_none()
        && let InstructionData::Brif { arg: condition, blocks: [yes, no], .. } = f.dfg.insts[edge.inst]
        && [yes, no].into_iter().all(|edge| edge.block(&f.dfg.value_lists) == block)
    {
        let [Some(ir::BlockArg::Value(yes)), Some(ir::BlockArg::Value(no))] =
            [yes, no].map(|edge| edge.args(&f.dfg.value_lists).nth(index))
        else { return None };
        return (unsigned_minimum(f, condition, yes, no) == Some(true)).then_some([yes, no]);
    }
    let mut inputs = incoming_block_arguments(f, cfg, block, index);
    let ((a, a_value), (b, b_value)) = (inputs.next()?, inputs.next()?);
    if inputs.next().is_some() || a == b {
        return None;
    }
    let [a_value, b_value] = [a_value?, b_value?];
    let (first, condition, direction) = preceding_test(f, cfg, a)?;
    let (second, _, opposite) = preceding_test(f, cfg, b)?;
    if first != second || direction == opposite {
        return None;
    }
    let (yes, no) = if direction { (a_value, b_value) } else { (b_value, a_value) };
    (unsigned_minimum(f, condition, yes, no) == Some(true)).then_some([yes, no])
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
    fn retained_constant_addition_preserves_the_exact_requested_count() {
        assert_eq!(Operand::add(Operand::Constant(1), Operand::Constant(255)), Operand::Constant(256));
        assert_eq!(Operand::add(Operand::Constant(-1), Operand::Constant(1)), Operand::Constant(0));
    }

    #[test]
    fn symbol_selection_preserves_the_exact_static_address() {
        let mut function = ir::Function::new();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut function, &mut frontend);
        let entry = b.create_block();
        b.switch_to_block(entry);
        let symbol = |name: &str, tls| ir::GlobalValueData::Symbol {
            name: ir::ExternalName::testcase(name),
            offset: 0.into(),
            colocated: true,
            tls,
        };
        let table = b.create_global_value(symbol("table", false));
        let other = b.create_global_value(symbol("other", false));
        let thread_local = b.create_global_value(symbol("thread_local", true));
        let before = b.ins().global_value(types::I64, table);
        let selected = b.ins().symbol_value(types::I64, table);
        let changed = b.ins().symbol_value(types::I64, other);
        let tls = b.ins().global_value(types::I64, thread_local);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        let expected = Some(Operand::StaticAddress(table));
        assert_eq!(Operand::selected(&function, before), expected);
        assert_eq!(Operand::selected(&function, selected), expected);
        assert_ne!(Operand::selected(&function, changed), expected);
        assert_eq!(Operand::selected(&function, tls), None);
    }

    #[test]
    fn a_branch_minimum_requires_the_same_compared_operands_and_both_arms() {
        use cranelift_codegen::ir::{condcodes::IntCC, types::I64};
        let mut f = ir::Function::new();
        f.signature.params.extend([AbiParam::new(I64); 3]);
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut f, &mut frontend);
        let [entry, yes, no, merge, forward] = core::array::from_fn(|_| b.create_block());
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        b.append_block_param(merge, I64);
        b.append_block_param(forward, I64);
        let [a, z, unrelated]: [_; 3] = b.block_params(entry).try_into().unwrap();
        let ordered = b.ins().icmp(IntCC::UnsignedLessThan, a, z);
        b.ins().brif(ordered, yes, &[], no, &[]);
        b.switch_to_block(yes);
        b.ins().jump(merge, &[a.into()]);
        b.switch_to_block(no);
        let alternative = b.ins().jump(merge, &[z.into()]);
        b.switch_to_block(merge);
        let min = b.block_params(merge)[0];
        b.ins().jump(forward, &[min.into()]);
        b.switch_to_block(forward);
        let count = b.block_params(forward)[0];
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        assert_eq!(Operand::selected(&f, count), Some(Operand::minimum(
            Operand::Parameter(0), Operand::Parameter(1),
        )));
        f.dfg.replace(alternative).jump(merge, &[unrelated.into()]);
        assert_eq!(Operand::selected(&f, count), None);
    }

    #[test]
    fn branch_minimum_binds_both_arguments_when_edges_share_a_destination() {
        use cranelift_codegen::ir::{condcodes::IntCC, types::I64};
        let mut f = ir::Function::new();
        f.signature.params.push(AbiParam::new(I64));
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut f, &mut frontend);
        let [entry, join] = core::array::from_fn(|_| b.create_block());
        b.switch_to_block(entry);
        b.append_block_params_for_function_params(entry);
        let word = b.block_params(entry)[0];
        let upper = b.ins().iconst(I64, 17);
        let compare = b.ins().icmp_imm(IntCC::UnsignedLessThan, word, 17);
        let wrong = b.ins().iconst(I64, 18);
        let bounded = b.append_block_param(join, I64);
        let branch = b.ins().brif(compare, join, &[word.into()], join, &[upper.into()]);
        b.switch_to_block(join);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();

        assert_eq!(Operand::selected(&f, bounded), Some(Operand::minimum(Operand::Parameter(0), Operand::Constant(17))));
        f.dfg.replace(branch).brif(compare, join, &[word.into()], join, &[wrong.into()]);
        assert!(Operand::selected(&f, bounded).is_none());
    }

    #[test]
    fn known_logical_shifts_preserve_the_exact_intersected_mask() {
        let source = Operand::Parameter(0);
        let shifted = Operand::shift_right(source.clone(), 32);
        let masked = Operand::mask(shifted, 0xffff_ffff);
        assert_eq!(Operand::shift_right(masked, 9), Operand::shift_right(source.clone(), 41));

        let narrow = Operand::shift_right(Operand::mask(source.clone(), 0xff00), 8);
        let shifted = Operand::shift_right(source, 8);
        assert_eq!(narrow, Operand::mask(shifted.clone(), 255));
        assert_ne!(narrow, Operand::mask(shifted, 254));
    }

    #[test]
    fn terminal_packet_reads_preserve_the_exact_lane_across_routes() {
        let mut function = ir::Function::new();
        function.signature.params = vec![AbiParam::new(types::I64); 2];
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut function, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let packet = b.block_params(entry)[1];
        let first = b.ins().load(types::I64, ir::MemFlags::new(), packet, 56);
        let span_row = b.ins().iadd_imm(packet, 48);
        let second = b.ins().load(types::I64, ir::MemFlags::new(), span_row, 8);
        let wrong = b.ins().load(types::I64, ir::MemFlags::new(), packet, 8);
        for (route, value) in [first, second, wrong].into_iter().enumerate() {
            let ValueDef::Result(inst, _) = b.func.dfg.value_def(value) else {
                unreachable!()
            };
            b.func
                .set_srcloc(inst, super::super::production_marks::terminal(route, 7));
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        assert_eq!(
            Operand::selected(&function, first),
            Some(Operand::PacketWord(56))
        );
        assert_eq!(
            Operand::selected(&function, second),
            Some(Operand::PacketWord(56))
        );
        assert_eq!(Operand::selected(&function, wrong), None);
    }

    #[test]
    fn a_carried_loan_requires_the_same_seed_on_every_edge() {
        for changed in [false, true] {
            let mut function = ir::Function::new();
            function.signature.params = vec![AbiParam::new(types::I64); 3];
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut function, &mut frontend);
            let entry = b.create_block();
            let header = b.create_block();
            let latch = b.create_block();
            let exit = b.create_block();
            b.append_block_params_for_function_params(entry);
            let current = b.append_block_param(header, types::I64);
            b.switch_to_block(entry);
            let actual = b.block_params(entry).to_vec();
            b.ins().jump(header, &[actual[0].into()]);
            b.switch_to_block(header);
            b.ins().brif(actual[2], latch, &[], exit, &[]);
            b.switch_to_block(latch);
            let incoming = if changed { actual[1] } else { current };
            b.ins().jump(header, &[incoming.into()]);
            b.switch_to_block(exit);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            assert_eq!(
                Operand::selected(&function, current),
                (!changed).then_some(Operand::Parameter(0)),
            );
        }
    }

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
