//! Verify the selected alternatives of one confined source word pack.
use super::{
    IndexFormula, Operand, Operands, ReadControl, SourceRead, Words, branch, invalid, linear_address,
    only_predecessor, producer,
};
use crate::native_artifact::{
    NativeCompileError,
    program::codegen::{cfg_cleanup::incoming_block_arguments, numeric_read_packs::Pack},
};
use cranelift_codegen::{
    Context,
    ir::{
        self, Endianness, InstructionData, MemFlags, Opcode, ValueDef,
        condcodes::{CondCode, IntCC},
        types,
    },
};
use std::collections::BTreeMap;

/// Source members and their original scalar recipes remain distinguishable
/// from the single chosen wide read and its optional matrix call.
#[derive(Debug)]
pub(in crate::native_artifact::program::compact) struct SourcePack {
    pub first: u32,
    pub next: u32,
    pub scope: Option<u32>,
    pub members: Vec<SourceRead>,
    width: u8,
    offset: u64,
}

impl SourcePack {
    pub fn from_pack(
        pack: &Pack,
        source_read: impl Fn(usize) -> Option<SourceRead>,
    ) -> Result<Option<Self>, NativeCompileError> {
        let members: Vec<_> = pack
            .sites()
            .filter_map(|site| source_read(site).map(|read| (site, read)))
            .collect();
        let Some((_, head)) = members.first() else {
            return Ok(None);
        };
        let scope = head.scope;
        if !matches!(pack.width, 2 | 4 | 8)
            || members.len() != usize::from(pack.width)
            || pack.offset.checked_add(u64::from(pack.width) - 1) != Some(pack.end)
            || pack.offset == 0
            || members.iter().any(|&(site, read)| {
                read.site as usize != site
                    || read.scope != scope
                    || read.row.value != pack.source
                    || read.site != read.row.at
                    || read.site != read.selector.at
                    || read.width != 1
            })
        {
            eprintln!("compact-stage: word pack {} (width {}, offset {}) has source read members {:?}",
                pack.first, pack.width, pack.offset,
                members.iter().map(|&(site, read)| (site, read.scope, read.row.value)).collect::<Vec<_>>());
            return Err(invalid(
                "selected word pack lost its current source read members or window",
            ));
        }
        Ok(Some(Self {
            first: u32::try_from(pack.first)
                .map_err(|_| invalid("word pack entry exceeds source sites"))?,
            next: pack.next,
            scope,
            members: members.into_iter().map(|(_, read)| read).collect(),
            width: pack.width,
            offset: pack.offset,
        }))
    }
}

pub(in crate::native_artifact::program::compact) struct PackReadAnchor {
    pub source: SourcePack,
    pub access: PackAccess,
    pub words: PackOperands,
    pub scalar_fallback: bool,
}

pub(in crate::native_artifact::program::compact) struct CompactedPackRead {
    source: SourcePack,
    access: PackAccess,
    words: Words<6>,
}

impl PackReadAnchor {
    pub fn before_compaction(
        self,
        f: &ir::Function,
    ) -> Result<CompactedPackRead, NativeCompileError> {
        if self.source.width != self.access.width || self.source.offset != self.access.offset {
            return Err(invalid(
                "selected word pack changed its certified width or first offset",
            ));
        }
        let PackOperands {
            data,
            length,
            base,
            rows,
            columns,
        } = self.words;
        let alternate = self.access.matrix.map_or(data, |matrix| matrix.result);
        let words = Words::before_compaction(f, [data, length, base, rows, columns, alternate])
            .ok_or_else(|| invalid("word pack lost one of its current row or result words"))?;
        Ok(CompactedPackRead {
            source: self.source,
            access: self.access,
            words,
        })
    }
}

pub(in crate::native_artifact::program::compact) struct ObservedPackRead {
    pub source: SourcePack,
    pub access: PackAccess,
    words: [usize; 6],
    index: IndexFormula,
    address_use: usize,
    displacement: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::native_artifact::program::compact) enum PackElimination {
    Unreachable,
    Forwarded,
}

impl CompactedPackRead {
    pub fn observe(
        mut self,
        context: &mut Context,
        control: &ReadControl,
    ) -> Result<ObservedPackRead, NativeCompileError> {
        let words = self
            .words
            .after_compaction(&context.func)
            .ok_or_else(|| invalid("value compaction lost a word pack observation"))?;
        let operands = pack_operands(&mut self.access, words);
        let base = self.access
            .bind(&context.func, control, operands, None)
            .map_err(invalid)?;
        let index = IndexFormula::observe(context, self.access.load, base)
            .ok_or_else(|| invalid("word pack could not retain its checked base"))?;
        let (address, displacement) = self.access.load_address(&context.func).map_err(invalid)?;
        context.observe_pruning(self.access.load);
        context.observe_load_forwarding(self.access.load);
        let address_use = context.observe_operand(self.access.load, 0, address);
        let words = words.map(|value| context.observe_scoped_value(self.access.load, value));
        if let Some(matrix) = self.access.matrix {
            context.observe_pruning(matrix.call);
        }
        Ok(ObservedPackRead {
            source: self.source,
            access: self.access,
            words,
            index,
            address_use,
            displacement,
        })
    }
}

impl ObservedPackRead {
    /// An omitted pack must account for both of its physical alternatives.
    /// Only the original, verified load can use the alias analysis witness.
    pub fn elimination(&self, context: &Context, marker: u32) -> Option<PackElimination> {
        let f = &context.func;
        let load = self.access.load;
        if f.srcloc(load).bits() != marker
            || self.access.matrix.is_some_and(|arm| {
                f.srcloc(arm.call).bits() != marker || !context.was_pruned_unreachable(arm.call)
            })
        {
            return None;
        }
        if context.was_pruned_unreachable(load) {
            return Some(PackElimination::Unreachable);
        }
        if !context.was_load_forwarded(load) {
            return None;
        }
        let (address, displacement) = self.access.load_address(f).ok()?;
        let expected = context.observed_value(self.address_use)?;
        (displacement == self.displacement && f.dfg.try_resolve_aliases(address) == Some(expected))
            .then_some(PackElimination::Forwarded)
    }

    pub fn bind(&self, context: &Context, control: &ReadControl) -> Option<PackAccess> {
        let mut access = self.access;
        let [
            Some(data),
            Some(length),
            Some(base),
            Some(rows),
            Some(columns),
            Some(result),
        ] = self
            .words
            .map(|observation| context.observed_value(observation))
        else {
            return None;
        };
        if let Some(matrix) = access.matrix
            && context.was_pruned_unreachable(matrix.call)
        {
            let unit = |word| Operand::selected(&context.func, word) == Some(Operand::Constant(1));
            if !unit(rows) && !unit(columns) {
                return None;
            }
            access.matrix = None;
        }
        let operands = pack_operands(&mut access, [data, length, base, rows, columns, result]);
        // Code selection may rematerialize the address in each successor.
        // Recheck it against the exact current row and bounded ordinal.
        if let Err(reason) = access.bind(&context.func, control, operands, Some((context, &self.index))) {
            eprintln!(
                "compact-stage: packed read at source site {}: {reason} (load {}, block {:?}, pruned {}, forwarded {}, matrix {:?})",
                self.source.first, access.load, context.func.layout.inst_block(access.load),
                context.was_pruned_unreachable(access.load), context.was_load_forwarded(access.load),
                self.access.matrix.map(|arm| (arm.call, context.was_pruned_unreachable(arm.call))),
            );
            return None;
        }
        Some(access)
    }
}

fn pack_operands(
    access: &mut PackAccess,
    [data, length, base, rows, columns, result]: [ir::Value; 6],
) -> PackOperands {
    if let Some(matrix) = &mut access.matrix {
        matrix.result = result;
    }
    PackOperands {
        data,
        length,
        base,
        rows,
        columns,
    }
}

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) struct PackOperands {
    pub data: ir::Value,
    pub length: ir::Value,
    pub base: ir::Value,
    pub rows: ir::Value,
    pub columns: ir::Value,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) struct MatrixAlternative {
    pub branch: ir::Inst,
    pub call: ir::Inst,
    pub target: u32,
    pub result: ir::Value,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) struct PackAccess {
    pub width: u8,
    pub linear: bool,
    pub offset: u64,
    pub load: ir::Inst,
    pub matrix: Option<MatrixAlternative>,
}

impl PackAccess {
    fn load_address(&self, f: &ir::Function) -> Result<(ir::Value, i32), &'static str> {
        let opcode = match self.width {
            2 => Opcode::Uload16,
            4 => Opcode::Uload32,
            8 => Opcode::Load,
            _ => return Err("word pack uses an unsupported width"),
        };
        let InstructionData::Load { opcode: selected, flags, offset, .. } = f.dfg.insts[self.load]
        else {
            return Err("word pack changed its selected load opcode");
        };
        if selected != opcode
            || !matches!(f.dfg.inst_results(self.load), [result] if f.dfg.value_type(*result) == types::I64)
            || flags != MemFlags::new().with_notrap().with_endianness(Endianness::Little)
        {
            return Err("word pack changed its selected load width or flags");
        }
        let &[address] = f.dfg.inst_args(self.load) else {
            return Err("word pack lost its selected load address");
        };
        Ok((address, i32::from(offset)))
    }

    /// Width and offset originate in one confined source pack. The data,
    /// initialized length and dimension words come from the same current row.
    fn bind(
        self,
        f: &ir::Function,
        control: &ReadControl,
        words: PackOperands,
        selected: Option<(&Context, &IndexFormula)>,
    ) -> Result<Operand, &'static str> {
        f.layout.inst_block(self.load)
            .filter(|&block| control.dom.is_reachable(block))
            .ok_or("word pack lost its reachable selected load")?;
        let stop = self.offset.checked_add(u64::from(self.width) - 1)
            .ok_or("word pack window overflows")?;
        let start = self.offset.checked_sub(1).ok_or("word pack starts before the first element")?;
        let (address, offset) = self.load_address(f)?;
        let mut operands = Operands { f, cfg: &control.cfg, roots: BTreeMap::new() };
        let pointer = operands.root(words.data).ok_or("word pack lost its current row pointer")?;
        let length = operands.root(words.length).ok_or("word pack lost its current initialized length")?;
        let base = operands.read_index(words.base, selected).ok_or("word pack lost its current base")?;
        let rows = operands.root(words.rows).ok_or("word pack lost its current row count")?;
        let columns = operands.root(words.columns).ok_or("word pack lost its current column count")?;
        let ordinal = Operand::add(base.clone(), Operand::Constant(start as i64));
        let actual = Operand::add(
            operands.selected(address).ok_or("word pack load address has an unknown selected term")?,
            Operand::Constant(offset.into()),
        );
        if linear_address(actual) != linear_address(Operand::add(pointer.clone(), ordinal.clone())) {
            return Err("word pack load address differs from the current row and ordinal");
        }

        let stop = Operand::Constant(stop as i64);
        // Subtraction safety and the nonwrapping whole window are independent.
        // A runtime check of length alone does not prove the current base fits.
        let within = Operand::difference(length.clone(), stop.clone());
        let effect = self.matrix.map_or(self.load, |matrix| matrix.branch);
        if !selected_order(&operands, control, effect, (&stop, &length)) {
            return Err("word pack lost the current length guard before subtraction");
        }
        if !selected_order(&operands, control, effect, (&base, &within)) {
            return Err("word pack lost the bound on its current base");
        }
        if let Some(matrix) = self.matrix {
            matrix.verify(&operands, control, self, [pointer, ordinal, rows, columns])
                .ok_or("word pack changed its selected matrix alternative")?;
        } else if !self.linear && rows != Operand::Constant(1) && columns != Operand::Constant(1)
            && !selected_predicate(&operands, control, self.load, |test, positive| {
                if !positive {
                    return false;
                }
                if operands.unit(test).is_some_and(|value| value == rows || value == columns) {
                    return true;
                }
                let Some(inst) = producer(f, test) else { return false };
                let InstructionData::Binary { opcode: Opcode::Bor, args } = f.dfg.insts[inst]
                else { return false };
                matches!(args.map(|arg| operands.unit(arg)),
                    [Some(a), Some(b)] if (a == rows && b == columns) || (a == columns && b == rows))
            }) {
            return Err("word pack has no selected alternative for its matrix shape");
        }
        Ok(base)
    }
}

impl MatrixAlternative {
    fn verify(
        self,
        operands: &Operands<'_>,
        control: &ReadControl,
        access: PackAccess,
        [pointer, ordinal, rows, columns]: [Operand; 4],
    ) -> Option<()> {
        let f = operands.f;
        let (flat, [contiguous, general]) = branch(f, self.branch)?;
        if contiguous == general
            || !only_predecessor(&control.cfg, contiguous, self.branch)
            || !only_predecessor(&control.cfg, general, self.branch)
            || !control.dom.dominates(contiguous, access.load, &f.layout)
            || !control.dom.dominates(general, self.call, &f.layout)
        {
            return None;
        }
        let InstructionData::Binary {
            opcode: Opcode::Bor,
            args: [first, second],
        } = f.dfg.insts[producer(f, flat)?]
        else {
            return None;
        };
        let checked = [operands.unit(first)?, operands.unit(second)?];
        if checked != [rows.clone(), columns.clone()] && checked != [columns.clone(), rows.clone()]
        {
            return None;
        }
        let InstructionData::Call {
            opcode: Opcode::Call,
            func_ref,
            ..
        } = f.dfg.insts[self.call]
        else {
            return None;
        };
        let declaration = &f.dfg.ext_funcs[func_ref];
        let ir::ExternalName::User(name) = declaration.name else {
            return None;
        };
        let name = &f.params.user_named_funcs()[name];
        let signature = &f.dfg.signatures[declaration.signature];
        let word = ir::AbiParam::new(types::I64);
        if name.namespace != 0
            || name.index != self.target
            || signature.call_conv != f.signature.call_conv
            || signature.params.as_slice() != [word; 5]
            || signature.returns.as_slice() != [word]
        {
            return None;
        }
        let [p, i, r, c, w] = f.dfg.inst_args(self.call) else {
            return None;
        };
        let selected = [*p, *r, *c, *w].map(|word| operands.selected(word));
        if selected != [pointer, rows, columns, Operand::Constant(access.width.into())].map(Some)
            || linear_address(operands.selected(*i)?) != linear_address(ordinal)
        {
            return None;
        }
        let [load] = f.dfg.inst_results(access.load) else {
            return None;
        };
        let [call] = f.dfg.inst_results(self.call) else {
            return None;
        };
        let ValueDef::Param(join, lane) = f.dfg.value_def(f.dfg.try_resolve_aliases(self.result)?)
        else {
            return None;
        };
        let entries: Vec<_> = incoming_block_arguments(f, &control.cfg, join, lane).collect();
        let [(a, Some(x)), (b, Some(y))] = entries.as_slice() else {
            return None;
        };
        let [load, call] = [*load, *call].map(|value| f.dfg.resolve_aliases(value));
        let branch_value = |arm, predecessors: [ir::Block; 2], value, actual: [ir::Value; 2]| {
            predecessors
                .into_iter()
                .zip(actual)
                .any(|(block, actual)| actual == value && control.dom.block_dominates(arm, block))
        };
        (branch_value(contiguous, [*a, *b], load, [*x, *y])
            && branch_value(general, [*a, *b], call, [*x, *y]))
        .then_some(())
    }
}

fn selected_order(
    operands: &Operands<'_>,
    control: &ReadControl,
    use_site: ir::Inst,
    (lower, upper): (&Operand, &Operand),
) -> bool {
    if let (Operand::Constant(lower), Operand::Constant(upper)) = (lower, upper) {
        return (*lower as u64) <= (*upper as u64);
    }
    selected_predicate(operands, control, use_site, |predicate, positive| {
        let Some((test, lhs, rhs)) = operands.compare(predicate) else { return false };
        let test = if positive { test } else { test.complement() };
        match test {
            IntCC::UnsignedLessThanOrEqual => same_order((&lhs, &rhs), (lower, upper)),
            IntCC::UnsignedLessThan => same_strict_order((&lhs, &rhs), (lower, upper)),
            IntCC::UnsignedGreaterThanOrEqual => same_order((&rhs, &lhs), (lower, upper)),
            IntCC::UnsignedGreaterThan => same_strict_order((&rhs, &lhs), (lower, upper)),
            _ => false,
        }
    })
}

fn selected_predicate(
    operands: &Operands<'_>,
    control: &ReadControl,
    use_site: ir::Inst,
    proves: impl Fn(ir::Value, bool) -> bool,
) -> bool {
    fn test(
        f: &ir::Function,
        condition: ir::Value,
        positive: bool,
        remaining: u8,
        proves: &impl Fn(ir::Value, bool) -> bool,
    ) -> bool {
        let Some(next) = remaining.checked_sub(1) else { return false };
        if let Some(inst) = producer(f, condition)
            && let InstructionData::Binary { opcode, args } = f.dfg.insts[inst]
            && matches!((positive, opcode), (true, Opcode::Band) | (false, Opcode::Bor))
        {
            return args.into_iter().any(|arg| test(f, arg, positive, next, proves));
        }
        proves(condition, positive)
            || predicate(f, condition).is_some_and(|(word, unnegated)| proves(word, positive == unnegated))
    }

    let f = operands.f;
    let Some(mut block) = f.layout.inst_block(use_site) else {
        return false;
    };
    if !control.dom.is_reachable(block) {
        return false;
    }
    loop {
        let mut incoming = control.cfg.pred_iter(block);
        if let Some(edge) = incoming.next()
            && incoming.next().is_none()
            && let Some((condition, [yes, no])) = branch(f, edge.inst)
            && yes != no
            && test(f, condition, block == yes, 8, &proves)
        {
            return true;
        }
        let Some(parent) = control.dom.idom(block) else {
            return false;
        };
        block = parent;
    }
}

fn same_order((left, right): (&Operand, &Operand), (lower, upper): (&Operand, &Operand)) -> bool {
    let at_least = |actual: &Operand, bound: &Operand| {
        linear_address(actual.clone()) == linear_address(bound.clone())
            || matches!((actual, bound), (Operand::Constant(actual), Operand::Constant(bound))
                if (*actual as u64) >= (*bound as u64))
    };
    at_least(left, lower) && at_least(upper, right)
}

fn same_strict_order(
    (left, right): (&Operand, &Operand),
    (lower, upper): (&Operand, &Operand),
) -> bool {
    if same_order((left, right), (lower, upper)) {
        return true;
    }
    if let Operand::Constant(value) = left
        && let Some(next) = (*value as u64).checked_add(1)
        && same_order((&Operand::Constant(next as i64), right), (lower, upper))
    {
        return true;
    }
    if let Operand::Constant(value) = right
        && let Some(previous) = (*value as u64).checked_sub(1)
    {
        return same_order((left, &Operand::Constant(previous as i64)), (lower, upper));
    }
    false
}

/// Selection can test a comparison directly, through bit zero, or by
/// comparing its zero extension against a Boolean literal.
fn predicate(f: &ir::Function, condition: ir::Value) -> Option<(ir::Value, bool)> {
    let literal = |value| {
        let InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } = f.dfg.insts[producer(f, value)?]
        else {
            return None;
        };
        Some(imm.bits())
    };
    let (test, value, bit) = match f.dfg.insts[producer(f, condition)?] {
        InstructionData::BinaryImm64 { opcode: Opcode::BandImm, arg, imm } if imm.bits() == 1 => {
            // A Cranelift integer comparison produces exactly zero or one.
            let compare = f.dfg.insts[producer(f, arg)?].opcode();
            return matches!(compare, Opcode::Icmp | Opcode::IcmpImm).then_some((arg, true));
        }
        InstructionData::Unary { opcode: Opcode::Uextend, arg } => {
            let compare = f.dfg.insts[producer(f, arg)?].opcode();
            return matches!(compare, Opcode::Icmp | Opcode::IcmpImm).then_some((arg, true));
        }
        InstructionData::IntCompareImm { cond, arg, imm, .. } => (cond, arg, imm.bits()),
        InstructionData::IntCompare {
            cond, args: [a, b], ..
        } => {
            if let Some(bit) = literal(b) {
                (cond, a, bit)
            } else if let Some(bit) = literal(a) {
                (cond, b, bit)
            } else {
                return Some((condition, true));
            }
        }
        _ => return None,
    };
    if !matches!(test, IntCC::Equal | IntCC::NotEqual) || !matches!(bit, 0 | 1) {
        return Some((condition, true));
    }
    let value = match f.dfg.insts[producer(f, value)?] {
        InstructionData::Unary {
            opcode: Opcode::Uextend,
            arg,
        } => arg,
        InstructionData::IntCompare { .. } | InstructionData::IntCompareImm { .. } => value,
        _ => return Some((condition, true)),
    };
    Some((value, (test == IntCC::Equal) == (bit == 1)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{
        Context,
        ir::{AbiParam, InstBuilder, Signature, UserExternalName},
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    struct Fixture {
        context: Context,
        access: PackAccess,
        words: PackOperands,
        other: ir::Value,
        subtract: ir::Inst,
        enough: ir::Inst,
        bound: ir::Value,
        fits: ir::Inst,
    }

    fn fixture() -> Fixture {
        fixture_with_window(4, false)
    }

    fn fixture_with_window(minimum: i64, rematerialize: bool) -> Fixture {
        let mut context = Context::new();
        let cc = cranelift_codegen::isa::CallConv::SystemV;
        let word = AbiParam::new(types::I64);
        context.func.signature = Signature {
            params: vec![word; 6],
            returns: vec![word],
            call_conv: cc,
        };
        let signature = context.func.import_signature(Signature {
            params: vec![word; 5],
            returns: vec![word],
            call_conv: cc,
        });
        let name = context
            .func
            .declare_imported_user_function(UserExternalName {
                namespace: 0,
                index: 7,
            });
        let target = context.func.import_function(ir::ExtFuncData {
            name: ir::ExternalName::user(name),
            signature,
            colocated: true,
            patchable: false,
        });
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        let subtraction = b.create_block();
        let split = b.create_block();
        let flat = b.create_block();
        let matrix = b.create_block();
        let next = b.create_block();
        let failure = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.append_block_param(next, types::I64);
        b.switch_to_block(entry);
        let [data, length, initial, rows, columns, other] = b.block_params(entry).try_into().unwrap();
        let enough = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, length, minimum);
        let enough = b.ins().brif(enough, subtraction, &[], failure, &[]);
        b.switch_to_block(subtraction);
        let base = if rematerialize { b.ins().iadd_imm(initial, 1) } else { initial };
        let limit = b.ins().iadd_imm(length, -4);
        let subtract = producer(b.func, limit).unwrap();
        let bound = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, base, limit);
        let fits = if rematerialize {
            b.ins().band_imm(bound, 1)
        } else {
            let extended = b.ins().uextend(types::I64, bound);
            b.ins().icmp_imm(IntCC::Equal, extended, 1)
        };
        let fit_test = producer(b.func, fits).unwrap();
        b.ins().brif(fits, split, &[], failure, &[]);
        b.switch_to_block(split);
        let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
        let column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
        let contiguous = b.ins().bor(row, column);
        let branch = b.ins().brif(contiguous, flat, &[], matrix, &[]);
        b.switch_to_block(flat);
        let ordinal = if rematerialize { b.ins().iadd_imm(initial, 1) } else { base };
        let address = b.ins().iadd(data, ordinal);
        let loaded = b.ins().uload32(
            MemFlags::new()
                .with_notrap()
                .with_endianness(Endianness::Little),
            address,
            0,
        );
        let load = producer(b.func, loaded).unwrap();
        b.ins().jump(next, &[loaded.into()]);
        b.switch_to_block(matrix);
        let width = b.ins().iconst(types::I64, 4);
        let ordinal = if rematerialize { b.ins().iadd_imm(initial, 1) } else { base };
        let call = b.ins().call(target, &[data, ordinal, rows, columns, width]);
        let called = b.inst_results(call)[0];
        b.ins().jump(next, &[called.into()]);
        b.switch_to_block(next);
        let result = b.block_params(next)[0];
        b.ins().return_(&[result]);
        b.switch_to_block(failure);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero]);
        b.seal_all_blocks();
        b.finalize();
        Fixture {
            context,
            access: PackAccess {
                width: 4,
                offset: 1,
                linear: false,
                load,
                matrix: Some(MatrixAlternative {
                    branch,
                    call,
                    target: 7,
                    result,
                }),
            },
            words: PackOperands {
                data,
                length,
                base,
                rows,
                columns,
            },
            other,
            subtract,
            enough,
            bound,
            fits: fit_test,
        }
    }

    fn selected(fixture: &Fixture) -> bool {
        let f = &fixture.context.func;
        fixture
            .access
            .bind(f, &ReadControl::new(f), fixture.words, None)
            .is_ok()
    }

    #[test]
    fn both_selected_alternatives_require_the_current_packed_window() {
        let fixture = fixture();
        assert!(selected(&fixture));
    }

    #[test]
    fn word_pack_window_survives_ordinary_cranelift_optimization() {
        let mut fixture = fixture();
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(cranelift_codegen::settings::Flags::new(
                cranelift_codegen::settings::builder(),
            ))
            .unwrap();
        fixture
            .context
            .optimize(isa.as_ref(), &mut Default::default())
            .unwrap();
        assert!(selected(&fixture), "{}", fixture.context.func.display());
    }

    #[test]
    fn packed_window_accepts_a_stronger_guard_and_the_same_rematerialized_base() {
        let mut fixture = fixture_with_window(8, true);
        assert!(selected(&fixture));
        assert!(!selected(&fixture_with_window(2, true)));
        let mut wrong_guard = fixture_with_window(8, true);
        wrong_guard.context.func.dfg.replace(wrong_guard.fits).band_imm(wrong_guard.bound, 2);
        assert!(!selected(&wrong_guard));
        let call = fixture.access.matrix.unwrap().call;
        let f = &mut fixture.context.func;
        let wrong = producer(f, f.dfg.inst_args(call)[1]).unwrap();
        let entry = f.layout.entry_block().unwrap();
        let initial = f.dfg.block_params(entry)[2];
        f.dfg.replace(wrong).iadd_imm(initial, 2);
        assert!(!selected(&fixture));
    }

    #[test]
    fn packed_window_retains_its_index_when_selection_cancels_a_rebase() {
        use cranelift_codegen::cursor::{Cursor, FuncCursor};

        let mut fixture = fixture_with_window(8, true);
        let f = &mut fixture.context.func;
        let entry = f.layout.entry_block().unwrap();
        let initial = f.dfg.block_params(entry)[2];
        let base = producer(f, fixture.words.base).unwrap();
        let mut cursor = FuncCursor::new(f).at_inst(base);
        let ordinal = cursor.ins().iadd_imm(initial, 1);
        let relative = cursor.ins().isub(ordinal, fixture.other);
        let relative_inst = producer(cursor.func, relative).unwrap();
        cursor.func.dfg.replace(base).iadd(fixture.other, relative);
        assert!(selected(&fixture));

        fixture.context.func.dfg.replace(relative_inst).isub(ordinal, fixture.words.rows);
        assert!(!selected(&fixture));
    }

    fn observe(fixture: &mut Fixture) -> ObservedPackRead {
        let anchor = PackReadAnchor {
            source: SourcePack {
                first: 0,
                next: 1,
                scope: None,
                members: Vec::new(),
                width: 4,
                offset: 1,
            },
            access: fixture.access,
            words: fixture.words,
            scalar_fallback: false,
        };
        let compacted = anchor.before_compaction(&fixture.context.func).unwrap();
        fixture.context.func.dfg.compact_values();
        let control = ReadControl::new(&fixture.context.func);
        compacted.observe(&mut fixture.context, &control).unwrap()
    }

    #[test]
    fn observed_word_pack_rebinds_the_original_index_after_reassociation() {
        use cranelift_codegen::cursor::{Cursor, FuncCursor};
        use cranelift_codegen::settings::Configurable;

        let mut fixture = fixture_with_window(8, true);
        let f = &mut fixture.context.func;
        let entry = f.layout.entry_block().unwrap();
        let initial = f.dfg.block_params(entry)[2];
        let base = producer(f, fixture.words.base).unwrap();
        // This matches the sliding window in a production four-byte pack.
        // Selection folds x + (i - x) before rematerializing i + 1.
        let mut cursor = FuncCursor::new(f).at_inst(base);
        let relative = cursor.ins().isub(initial, fixture.other);
        let index = cursor.ins().iadd(fixture.other, relative);
        cursor.func.dfg.replace(base).iadd_imm(index, 1);
        let witness = observe(&mut fixture);
        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(cranelift_codegen::settings::Flags::new(flags))
            .unwrap();
        fixture.context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_some());
    }

    #[test]
    fn observed_word_pack_rejects_a_consistently_redirected_guard_load_and_helper() {
        let mut fixture = fixture_with_window(8, true);
        let witness = observe(&mut fixture);
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_some());
        let f = &mut fixture.context.func.stencil;
        let entry = f.layout.entry_block().unwrap();
        let initial = f.dfg.block_params(entry)[2];
        let other = f.dfg.block_params(entry)[5];
        let mut redirected = 0;
        for block in f.layout.blocks() {
            for inst in f.layout.block_insts(block) {
                if let InstructionData::BinaryImm64 { opcode: Opcode::IaddImm, arg, imm } =
                    &mut f.dfg.insts[inst]
                    && *arg == initial && imm.bits() == 1
                {
                    *arg = other;
                    redirected += 1;
                }
            }
        }
        assert_eq!(redirected, 3);
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_none());
    }

    // Model selection duplicating an opaque index on the two successor
    // edges. The guard keeps the original select and both copies must
    // still describe that exact word.
    fn rematerialized_select() -> (Fixture, ObservedPackRead, ir::Inst) {
        let mut fixture = fixture_with_window(8, true);
        let f = &mut fixture.context.func;
        let entry = f.layout.entry_block().unwrap();
        let [_, _, initial, rows, _, other] = f.dfg.block_params(entry).try_into().unwrap();
        let address = producer(f, f.dfg.inst_args(fixture.access.load)[0]).unwrap();
        let call = fixture.access.matrix.unwrap().call;
        let guard_index = producer(f, fixture.words.base).unwrap();
        let load_index = producer(f, f.dfg.inst_args(address)[1]).unwrap();
        let helper_index = producer(f, f.dfg.inst_args(call)[1]).unwrap();
        for inst in [guard_index, load_index, helper_index] {
            f.dfg.replace(inst).select(rows, initial, other);
        }
        let witness = observe(&mut fixture);
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_some());
        (fixture, witness, load_index)
    }

    #[test]
    fn rematerialized_pack_index_rejects_swapped_select_arms() {
        let (mut fixture, witness, copy) = rematerialized_select();
        fixture.context.func.dfg.inst_args_mut(copy).swap(1, 2);
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_none());
    }

    #[test]
    fn rematerialized_pack_index_rejects_another_predicate() {
        let (mut fixture, witness, copy) = rematerialized_select();
        let columns = fixture.context.observed_value(witness.words[4]).unwrap();
        fixture.context.func.dfg.inst_args_mut(copy)[0] = columns;
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_none());
    }

    #[test]
    fn rematerialized_pack_index_rejects_a_stale_source_root() {
        let (mut fixture, witness, _) = rematerialized_select();
        let context = &mut fixture.context;
        let base = context.observed_value(witness.words[2]).unwrap();
        let stale = context.observed_value(witness.words[4]).unwrap();
        context.repair_scoped_observations(&[(witness.access.load, [(base, stale)].into())].into());
        let control = ReadControl::new(&context.func);
        assert!(witness.bind(context, &control).is_none());
    }

    #[test]
    fn missing_pack_needs_verified_removal_of_both_alternatives() {
        let mut fixture = fixture();
        let marker = ir::SourceLoc::new(42);
        let load = fixture.access.load;
        let arm = fixture.access.matrix.unwrap();
        fixture.context.func.set_srcloc(load, marker);
        fixture.context.func.set_srcloc(arm.call, marker);
        let witness = observe(&mut fixture);
        let mut omitted = fixture.context.clone_for_recompile();
        omitted.func.layout.remove_inst(load);
        omitted.func.layout.remove_inst(arm.call);
        assert_eq!(witness.elimination(&omitted, marker.bits()), None);

        let flags = cranelift_codegen::settings::Flags::new(cranelift_codegen::settings::builder());
        let mut partial = fixture.context.clone_for_recompile();
        let (_, [_, matrix]) = branch(&partial.func, arm.branch).unwrap();
        partial.func.dfg.replace(arm.branch).jump(matrix, &[]);
        partial.flowgraph();
        partial.eliminate_unreachable_code(&flags).unwrap();
        assert!(partial.was_pruned_unreachable(load));
        assert_eq!(witness.elimination(&partial, marker.bits()), None);

        let context = &mut fixture.context;
        let (_, [_, failure]) = branch(&context.func, fixture.enough).unwrap();
        context.func.dfg.replace(fixture.enough).jump(failure, &[]);
        context.flowgraph();
        context.eliminate_unreachable_code(&flags).unwrap();
        assert_eq!(witness.elimination(context, marker.bits()), Some(PackElimination::Unreachable));
        context.func.set_srcloc(arm.call, ir::SourceLoc::new(43));
        assert_eq!(witness.elimination(context, marker.bits()), None);
    }

    #[test]
    fn forwarded_pack_keeps_its_observed_address_and_width() {
        use cranelift_codegen::{
            cursor::{Cursor, FuncCursor},
            settings::{Configurable, Flags},
        };

        let mut flags = cranelift_codegen::settings::builder();
        flags.set("opt_level", "speed").unwrap();
        let isa = cranelift_native::builder().unwrap().finish(Flags::new(flags)).unwrap();
        let mut fixture = fixture();
        let load = fixture.access.load;
        let arm = fixture.access.matrix.unwrap();
        let marker = ir::SourceLoc::new(42);
        fixture.context.func.set_srcloc(load, marker);
        fixture.context.func.set_srcloc(arm.call, marker);
        let witness = observe(&mut fixture);
        let context = &mut fixture.context;
        let f = &mut context.func;
        let (_, [flat, _]) = branch(f, arm.branch).unwrap();
        f.dfg.replace(arm.branch).jump(flat, &[]);
        let InstructionData::Load { arg, flags, .. } = f.dfg.insts[load] else { unreachable!() };
        FuncCursor::new(f).at_inst(load).ins().uload32(flags, arg, 0);
        context.optimize(isa.as_ref(), &mut Default::default()).unwrap();
        assert_eq!(witness.elimination(context, marker.bits()), Some(PackElimination::Forwarded));
        let f = &mut context.func;
        let address = f.dfg.inst_args(load)[0];
        f.dfg.replace(load).uload32(flags, address, 1);
        assert_eq!(witness.elimination(context, marker.bits()), None);
        context.func.dfg.replace(load).uload16(types::I64, flags, address, 0);
        assert_eq!(witness.elimination(context, marker.bits()), None);
        let entry = context.func.layout.entry_block().unwrap();
        let other = context.func.dfg.block_params(entry)[5];
        context.func.dfg.replace(load).uload32(flags, other, 0);
        assert_eq!(witness.elimination(context, marker.bits()), None);
    }

    #[test]
    fn observed_word_pack_survives_compaction_and_retains_exact_load_use() {
        let mut fixture = fixture();
        let witness = observe(&mut fixture);
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(cranelift_codegen::settings::Flags::new(
                cranelift_codegen::settings::builder(),
            ))
            .unwrap();
        fixture
            .context
            .optimize(isa.as_ref(), &mut Default::default())
            .unwrap();
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_some());
        let f = &mut fixture.context.func;
        let load = fixture.access.load;
        let address = f.dfg.inst_args(load)[0];
        let flags = MemFlags::new()
            .with_notrap()
            .with_endianness(Endianness::Little);
        f.dfg.replace(load).uload32(flags, address, 1);
        let control = ReadControl::new(&fixture.context.func);
        assert!(witness.bind(&fixture.context, &control).is_none());
    }

    #[test]
    fn packed_read_rejects_stale_row_selector_extent_and_helper_at_the_same_width() {
        let mut stale_row = fixture();
        let address = stale_row.context.func.dfg.inst_args(stale_row.access.load)[0];
        let add = producer(&stale_row.context.func, address).unwrap();
        stale_row.context.func.dfg.inst_args_mut(add)[0] = stale_row.other;
        assert!(!selected(&stale_row));

        let mut selector = fixture();
        let call = selector.access.matrix.unwrap().call;
        selector.context.func.dfg.inst_args_mut(call)[1] = selector.other;
        assert!(!selected(&selector));

        let mut extent = fixture();
        extent.context.func.dfg.inst_args_mut(extent.subtract)[0] = extent.other;
        assert!(!selected(&extent));

        let mut lost_guard = fixture();
        let f = &mut lost_guard.context.func;
        let (_, [success, _]) = branch(f, lost_guard.enough).unwrap();
        f.dfg.replace(lost_guard.enough).jump(success, &[]);
        assert!(!selected(&lost_guard));

        let mut other_helper = fixture();
        other_helper.access.matrix.as_mut().unwrap().target = 8;
        assert!(!selected(&other_helper));
    }
}
