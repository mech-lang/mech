//! Prove checked unsigned guards from dominating tests and intrinsic ranges.
//! Only an impossible failure edge is removed. No operation, debit, memory
//! access, failure ordering or caller-provided value is speculated.
use cranelift_codegen::ir::condcodes::{CondCode, IntCC};
use cranelift_codegen::ir::{
    Block, Function, InstBuilder, InstructionData as D, Opcode as O, Value, ValueDef, types,
};
use cranelift_codegen::{Context, dominator_tree::DominatorTree, flowgraph::ControlFlowGraph};
use std::collections::{BTreeMap, BTreeSet};

mod intervals;

const MAX_FACTS: usize = 4096;

/// Facts for one immutable CFG. The optimizer may use verified recipe
/// limits. The selected-read verifier always starts again without them.
pub(in crate::native_artifact) struct GuardRanges {
    upper: BTreeMap<Value, Vec<(Block, u64)>>,
    lower: BTreeMap<Value, Vec<(Block, u64)>>,
    known: BTreeMap<Value, u64>,
    modular_addition: bool,
    extrema: bool,
}

impl GuardRanges {
    pub(in crate::native_artifact) fn selected(
        function: &Function,
        cfg: &ControlFlowGraph,
        domtree: &DominatorTree,
    ) -> Self {
        solve_ranges(function, cfg, domtree, &[], true, true)
    }

    pub(in crate::native_artifact) fn range_at(
        &self,
        function: &Function,
        cfg: &ControlFlowGraph,
        domtree: &DominatorTree,
        at: Block,
        value: Value,
    ) -> (u64, u64) {
        let range = self
            .query(function, cfg, domtree, at)
            .operand(Operand::Value(value));
        (range.low, range.high)
    }

    fn query<'a>(
        &'a self,
        function: &'a Function,
        cfg: &'a ControlFlowGraph,
        domtree: &'a DominatorTree,
        at: Block,
    ) -> intervals::Query<'a> {
        intervals::Query {
            function,
            cfg,
            domtree,
            at,
            upper: &self.upper,
            lower: &self.lower,
            known: &self.known,
            modular_addition: self.modular_addition,
            extrema: self.extrema,
        }
    }
}

fn definition(function: &Function, value: Value) -> Option<&D> {
    let value = function.dfg.resolve_aliases(value);
    let ValueDef::Result(inst, 0) = function.dfg.value_def(value) else {
        return None;
    };
    Some(&function.dfg.insts[inst])
}

fn constant(function: &Function, value: Value) -> Option<u64> {
    if function.dfg.value_type(value) != types::I64 {
        return None;
    }
    match definition(function, value)? {
        D::UnaryImm {
            opcode: O::Iconst,
            imm,
            ..
        } => Some(imm.bits() as u64),
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum Operand {
    Value(Value),
    Constant(u64),
}
impl Operand {
    fn value(self) -> Option<Value> {
        if let Self::Value(v) = self {
            Some(v)
        } else {
            None
        }
    }
    fn constant(self, f: &Function) -> Option<u64> {
        match self {
            Self::Value(v) => constant(f, v),
            Self::Constant(v) => Some(v),
        }
    }
    fn word(self, f: &Function) -> bool {
        match self {
            Self::Value(v) => f.dfg.value_type(v) == types::I64,
            Self::Constant(_) => true,
        }
    }
}
fn comparison(
    function: &Function,
    value: Value,
    truth: bool,
    depth: usize,
) -> Option<(IntCC, Operand, Operand)> {
    if depth == 0 {
        return None;
    }
    let (cond, left, right) = match *definition(function, value)? {
        D::Unary {
            opcode: O::Uextend,
            arg,
        } => return comparison(function, arg, truth, depth - 1),
        D::IntCompare { cond, args, .. } => {
            let [a, b] = args.map(|v| Operand::Value(function.dfg.resolve_aliases(v)));
            (cond, a, b)
        }
        D::IntCompareImm { cond, arg, imm, .. } => (
            cond,
            Operand::Value(function.dfg.resolve_aliases(arg)),
            Operand::Constant(imm.bits() as u64),
        ),
        _ => return None,
    };
    // Only actual native comparison expressions can be unwrapped as Bool.
    for (inner, literal) in [(left, right), (right, left)] {
        if matches!(cond, IntCC::Equal | IntCC::NotEqual) {
            if let (Some(inner), Some(word @ (0 | 1))) = (inner.value(), literal.constant(function))
            {
                let wanted = truth == ((cond == IntCC::Equal) == (word == 1));
                if let Some(result) = comparison(function, inner, wanted, depth - 1) {
                    return Some(result);
                }
            }
        }
    }
    (left.word(function) && right.word(function)).then_some((
        if truth { cond } else { cond.complement() },
        left,
        right,
    ))
}

/// A nonzero bitwise AND requires every operand to be nonzero. A zero
/// bitwise OR requires every operand to be zero. The opposite edges imply
/// neither fact. Keep the visit budget finite even for a shared value DAG.
fn implied_comparisons(
    function: &Function,
    arg: Value,
    truth: bool,
) -> impl Iterator<Item = (IntCC, Operand, Operand)> + '_ {
    let connective = if truth { O::Band } else { O::Bor };
    let mut pending = Vec::new();
    let mut current = Some(arg);
    let mut budget = 32;
    std::iter::from_fn(move || {
        while budget > 0 {
            budget -= 1;
            let value = current.take().or_else(|| pending.pop())?;
            match definition(function, value) {
                Some(D::Binary { opcode, args }) if *opcode == connective => {
                    current = Some(args[0]);
                    pending.push(args[1]);
                }
                Some(D::Unary {
                    opcode: O::Uextend,
                    arg,
                }) => current = Some(*arg),
                _ => {
                    if let Some(test) = comparison(function, value, truth, 8) {
                        return Some(test);
                    }
                }
            }
        }
        None
    })
}

fn addition(function: &Function, sum: Value, base: Value) -> Option<Operand> {
    if let D::BinaryImm64 {
        opcode: O::IaddImm,
        arg,
        imm,
    } = *definition(function, sum)?
    {
        return (function.dfg.resolve_aliases(arg) == base)
            .then_some(Operand::Constant(imm.bits() as u64));
    }
    let D::Binary {
        opcode: O::Iadd,
        args,
    } = *definition(function, sum)?
    else {
        return None;
    };
    let [a, b] = args.map(|v| function.dfg.resolve_aliases(v));
    if a == base {
        Some(Operand::Value(b))
    } else if b == base {
        Some(Operand::Value(a))
    } else {
        None
    }
}

// Intrinsic unsigned ranges need no CFG/alias assumptions. Unknown values,
// cyclic block parameters, signed arithmetic and exhausted expression depth
// retain the full range. No load is moved or allowed to trap differently.
fn intrinsic_upper_bound(function: &Function, value: Value, depth: usize) -> u64 {
    let value = function.dfg.resolve_aliases(value);
    let ty = function.dfg.value_type(value);
    if !ty.is_int() || ty.bits() > 64 {
        return u64::MAX;
    }
    // Scalar integer comparisons produce exactly zero or one, even
    // when a select has become an extended comparison in selected IR.
    // An arbitrary byte and a vector mask have different ranges.
    if ty == types::I8
        && matches!(
            definition(function, value).map(|data| data.opcode()),
            Some(O::Icmp | O::IcmpImm)
        )
    {
        return 1;
    }
    if ty.bits() < 64 {
        return (1u64 << ty.bits()) - 1;
    }
    if let Some(value) = constant(function, value) {
        return value;
    }
    if depth == 0 {
        return u64::MAX;
    }
    let Some(data) = definition(function, value) else {
        return u64::MAX;
    };
    if let D::BinaryImm64 { opcode, arg, imm } = *data {
        let left = intrinsic_upper_bound(function, arg, depth - 1);
        let right = imm.bits() as u64;
        let cover = |v: u64| {
            if v == 0 {
                0
            } else {
                u64::MAX >> v.leading_zeros()
            }
        };
        return match opcode {
            O::BandImm => left.min(right),
            O::BorImm | O::BxorImm => cover(left) | right,
            O::UshrImm if right < 64 => left >> right,
            O::IshlImm if right < 64 => cover(left) << right,
            O::UdivImm if right != 0 => left / right,
            O::UremImm if right != 0 => left.min(right - 1),
            O::IaddImm => left.checked_add(right).unwrap_or(u64::MAX),
            _ => u64::MAX,
        };
    }
    let args = data.arguments(&function.dfg.value_lists);
    let bound = |at: usize| intrinsic_upper_bound(function, args[at], depth - 1);
    match data.opcode() {
        O::Uload8 => u8::MAX as u64,
        O::Uload16 => u16::MAX as u64,
        O::Uload32 => u32::MAX as u64,
        O::Uextend => bound(0),
        O::Popcnt | O::Clz | O::Ctz => function.dfg.value_type(args[0]).bits() as u64,
        O::Band => bound(0).min(bound(1)),
        O::Bor | O::Bxor => {
            let cover = |v: u64| {
                if v == 0 {
                    0
                } else {
                    u64::MAX >> v.leading_zeros()
                }
            };
            cover(bound(0)) | cover(bound(1))
        }
        O::Ishl => match constant(function, args[1]) {
            Some(shift) if shift < 64 => {
                let left = bound(0);
                let cover = if left == 0 {
                    0
                } else {
                    u64::MAX >> left.leading_zeros()
                };
                cover << shift
            }
            _ => u64::MAX,
        },
        O::Ushr => match constant(function, args[1]) {
            Some(shift) if shift < 64 => bound(0) >> shift,
            _ => u64::MAX,
        },
        O::Urem => match constant(function, args[1]) {
            Some(divisor) if divisor != 0 => bound(0).min(divisor - 1),
            _ => u64::MAX,
        },
        O::Udiv => match constant(function, args[1]) {
            Some(divisor) if divisor != 0 => bound(0) / divisor,
            _ => u64::MAX,
        },
        O::Iadd => bound(0).checked_add(bound(1)).unwrap_or(u64::MAX),
        O::Select => bound(1).max(bound(2)),
        _ => u64::MAX,
    }
}

#[cfg(test)]
pub(in crate::native_artifact) fn optimize(context: &mut Context) -> usize {
    optimize_with_bounds(context, &[])
}

fn inverse_offset(function: &Function, value: Value) -> Option<(Value, u64)> {
    let (base, offset) = match *definition(function, value)? {
        D::BinaryImm64 {
            opcode: O::IaddImm,
            arg,
            imm,
        } if imm.bits() < 0 => (arg, (imm.bits() as u64).wrapping_neg()),
        D::Binary {
            opcode: O::Isub,
            args,
        } => (args[0], constant(function, args[1])?),
        D::Binary {
            opcode: O::Iadd,
            args,
        } => {
            let (base, addend) = if let Some(addend) = constant(function, args[1]) {
                (args[0], addend)
            } else {
                (args[1], constant(function, args[0])?)
            };
            if addend < 1 << 63 {
                return None;
            }
            (base, addend.wrapping_neg())
        }
        _ => return None,
    };
    Some((function.dfg.resolve_aliases(base), offset))
}

fn insert_bound(
    upper: &mut BTreeMap<Value, Vec<(Block, u64)>>,
    facts: &mut usize,
    value: Value,
    at: Block,
    bound: u64,
) -> bool {
    if bound == u64::MAX {
        return false;
    }
    let entries = upper.entry(value).or_default();
    if let Some((_, old)) = entries.iter_mut().find(|(block, _)| *block == at) {
        if bound < *old {
            *old = bound;
            return true;
        }
        return false;
    }
    if *facts == MAX_FACTS {
        return false;
    }
    entries.push((at, bound));
    *facts += 1;
    true
}

fn insert_lower(
    lower: &mut BTreeMap<Value, Vec<(Block, u64)>>,
    facts: &mut usize,
    value: Value,
    at: Block,
    bound: u64,
) -> bool {
    if bound == 0 {
        return false;
    }
    let entries = lower.entry(value).or_default();
    if let Some((_, old)) = entries.iter_mut().find(|(block, _)| *block == at) {
        if bound > *old {
            *old = bound;
            return true;
        }
        return false;
    }
    if *facts == MAX_FACTS {
        return false;
    }
    entries.push((at, bound));
    *facts += 1;
    true
}

/// `known` is emitted only from validated packed numeric extent recipes;
/// no serialized field or caller-supplied array payload grants a range fact.
#[cfg(test)]
pub(in crate::native_artifact) fn optimize_with_bounds(
    context: &mut Context,
    known: &[(Value, u64)],
) -> usize {
    optimize_with_options(context, known, true)
}

/// The optional modular transfer handles a whole convex sum interval with a
/// common wrap count. It never changes source arithmetic or executes a guard.
pub(in crate::native_artifact) fn optimize_with_options(
    context: &mut Context,
    known: &[(Value, u64)],
    modular_addition: bool,
) -> usize {
    optimize_with_ranges(context, known, modular_addition, false, &[])
}

fn solve_ranges(
    function: &Function,
    cfg: &ControlFlowGraph,
    domtree: &DominatorTree,
    known: &[(Value, u64)],
    modular_addition: bool,
    extrema: bool,
) -> GuardRanges {
    let mut predecessors = vec![0usize; function.dfg.num_blocks()];
    for block in function.layout.blocks() {
        if let Some(inst) = function.layout.last_inst(block) {
            for call in function.dfg.insts[inst]
                .branch_destination(&function.dfg.jump_tables, &function.dfg.exception_tables)
            {
                predecessors[call.block(&function.dfg.value_lists).as_u32() as usize] += 1;
            }
        }
    }
    let mut facts = 0;
    let mut known_ranges = BTreeMap::<Value, u64>::new();
    for &(value, bound) in known {
        let value = function.dfg.resolve_aliases(value);
        if function.dfg.value_type(value) == types::I64 {
            known_ranges
                .entry(value)
                .and_modify(|old| *old = (*old).min(bound))
                .or_insert(bound);
        }
    }
    let mut solved = GuardRanges {
        upper: BTreeMap::new(),
        lower: BTreeMap::new(),
        known: known_ranges,
        modular_addition,
        extrema,
    };
    let mut ranges = Vec::new();
    let mut lower_ranges = Vec::new();
    let mut checked_adds = Vec::new();
    for block in function.layout.blocks() {
        let Some(inst) = function.layout.last_inst(block) else {
            continue;
        };
        let D::Brif { arg, blocks, .. } = function.dfg.insts[inst] else {
            continue;
        };
        let conditions = [(true, blocks[0]), (false, blocks[1])]
            .into_iter()
            .flat_map(|(truth, call)| {
                implied_comparisons(function, arg, truth).map(move |test| (call, test))
            });
        for (call, (cond, a, b)) in conditions {
            let target = call.block(&function.dfg.value_lists);
            // A sole incoming edge makes the chosen comparison true on every
            // entry to this block. Block dominance then carries that fact to
            // the use. Shared joins and alternate loop entries stay unknown.
            if facts == MAX_FACTS
                || Some(target) == function.layout.entry_block()
                || predecessors[target.as_u32() as usize] != 1
            {
                continue;
            }
            // Record an exact non-wrapping relation at its sole success edge.
            // Dynamic addends only prove base<=sum; subtract an increment only
            // when the actual instruction has that exact constant addend.
            if let (Some(left), Some(right)) = (a.value(), b.value()) {
                let pair = match cond {
                    IntCC::UnsignedGreaterThanOrEqual | IntCC::UnsignedGreaterThan => {
                        Some((left, right))
                    }
                    IntCC::UnsignedLessThanOrEqual | IntCC::UnsignedLessThan => Some((right, left)),
                    _ => None,
                };
                if let Some((sum, base)) = pair {
                    if let Some(addend) = addition(function, sum, base) {
                        let exact = addend.constant(function);
                        checked_adds.push((target, base, sum, exact.unwrap_or(0)));
                    }
                }
            }
            let lower_relation = match cond {
                IntCC::UnsignedGreaterThan => Some((a, b, true)),
                IntCC::UnsignedGreaterThanOrEqual | IntCC::Equal => Some((a, b, false)),
                IntCC::UnsignedLessThan => Some((b, a, true)),
                IntCC::UnsignedLessThanOrEqual => Some((b, a, false)),
                IntCC::NotEqual if b.constant(function) == Some(0) => Some((a, b, true)),
                IntCC::NotEqual if a.constant(function) == Some(0) => Some((b, a, true)),
                _ => None,
            };
            if let Some((base, bound, strict)) = lower_relation {
                if let Some(base) = base.value() {
                    lower_ranges.push((block, target, base, bound, strict));
                }
            }
            let (base, bound, strict) = match cond {
                IntCC::UnsignedLessThan => (a, b, true),
                IntCC::UnsignedLessThanOrEqual => (a, b, false),
                IntCC::UnsignedGreaterThan => (b, a, true),
                IntCC::UnsignedGreaterThanOrEqual => (b, a, false),
                IntCC::Equal if a.value().is_some() => (a, b, false),
                IntCC::Equal => (b, a, false),
                IntCC::NotEqual if b.constant(function) == Some(u64::MAX) => (a, b, true),
                IntCC::NotEqual if a.constant(function) == Some(u64::MAX) => (b, a, true),
                _ => continue,
            };
            let Some(base) = base.value() else {
                continue;
            };
            ranges.push((block, target, base, bound, strict));
        }
    }
    // A bound at a successful read may constrain an earlier checked sum.
    // Carry it back to the base only where BOTH success facts dominate; this
    // never speculates the original first overflow/read failure or a debit.
    for _ in 0..8 {
        let mut changed = false;
        for &(source, target, base, bound, strict) in &ranges {
            if let Some(limit) = solved
                .query(function, cfg, domtree, source)
                .operand(bound)
                .high
                .checked_sub(u64::from(strict))
            {
                changed |= insert_bound(&mut solved.upper, &mut facts, base, target, limit);
            }
        }
        for &(source, target, base, bound, strict) in &lower_ranges {
            if let Some(limit) = solved
                .query(function, cfg, domtree, source)
                .operand(bound)
                .low
                .checked_add(u64::from(strict))
            {
                changed |= insert_lower(&mut solved.lower, &mut facts, base, target, limit);
            }
        }
        // A checked one-based read tests (index-1)<length. Invert that
        // modular translation only when the entire inferred interval plus
        // offset fits u64. For example ordinal<=M proves index<=M+1;
        // index==0 produces ordinal==MAX and cannot enter that interval.
        let translated = solved
            .upper
            .iter()
            .filter_map(|(&value, entries)| {
                inverse_offset(function, value)
                    .map(|(base, offset)| (base, offset, entries.clone()))
            })
            .collect::<Vec<_>>();
        for (base, offset, entries) in translated {
            for (at, bound) in entries {
                if let Some(bound) = bound.checked_add(offset) {
                    changed |= insert_bound(&mut solved.upper, &mut facts, base, at, bound);
                    // With no wrap in the inverse translation, the original
                    // word is at least the offset as well as at most bound.
                    changed |= insert_lower(&mut solved.lower, &mut facts, base, at, offset);
                }
            }
        }
        for &(success, base, sum, increment) in &checked_adds {
            let entries = solved.upper.get(&sum).cloned().unwrap_or_default();
            for (at, bound) in entries {
                if domtree.block_dominates(success, at) {
                    if let Some(bound) = bound.checked_sub(increment) {
                        changed |= insert_bound(&mut solved.upper, &mut facts, base, at, bound);
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    solved
}

/// A checked read needs either its live guard or a representable byte
/// extent in addition to a proof of the logical index comparison.
pub(in crate::native_artifact) struct ReadExtent {
    pub guard: cranelift_codegen::ir::Inst,
    pub length: Value,
    pub width: u8,
}

pub(in crate::native_artifact) fn optimize_with_ranges(
    context: &mut Context,
    known: &[(Value, u64)],
    modular_addition: bool,
    extrema: bool,
    extents: &[ReadExtent],
) -> usize {
    context.compute_cfg();
    context.compute_domtree();
    let function = &context.func;
    let solved = solve_ranges(
        function,
        &context.cfg,
        &context.domtree,
        known,
        modular_addition,
        extrema,
    );
    // The minimum initialized count may prove every ordinal is in
    // bounds even when a larger reaching count could overflow in bytes.
    // Keep the live check for every such consumer of a shared guard.
    let retained: BTreeSet<_> = extents
        .iter()
        .filter_map(|read| {
            let at = function.layout.inst_block(read.guard)?;
            let (_, maximum) =
                solved.range_at(function, &context.cfg, &context.domtree, at, read.length);
            maximum
                .checked_mul(u64::from(read.width))
                .is_none()
                .then_some(read.guard)
        })
        .collect();
    let mut changes = Vec::new();
    for block in function.layout.blocks() {
        let Some(inst) = function.layout.last_inst(block) else {
            continue;
        };
        let D::Brif { arg, blocks, .. } = function.dfg.insts[inst] else {
            continue;
        };
        if retained.contains(&inst) {
            continue;
        }
        let Some((cond, a, b)) = comparison(function, arg, true, 8) else {
            continue;
        };
        let query = solved.query(function, &context.cfg, &context.domtree, block);
        if let Some(truth) = intervals::decide(cond, query.operand(a), query.operand(b)) {
            let call = blocks[usize::from(!truth)];
            changes.push((
                inst,
                call.block(&function.dfg.value_lists),
                call.args(&function.dfg.value_lists).collect::<Vec<_>>(),
            ));
            continue;
        }
        let (Some(a), Some(b)) = (a.value(), b.value()) else {
            continue;
        };
        let (sum, base, success) = match cond {
            IntCC::UnsignedGreaterThanOrEqual => (a, b, 0),
            IntCC::UnsignedLessThanOrEqual => (b, a, 0),
            IntCC::UnsignedLessThan => (a, b, 1),
            IntCC::UnsignedGreaterThan => (b, a, 1),
            _ => continue,
        };
        let Some(increment) = addition(function, sum, base) else {
            continue;
        };
        // A dominating coordinate check can constrain either addend.
        let limit = u64::MAX - query.operand(increment).high;
        if query.operand(Operand::Value(base)).high <= limit {
            let call = blocks[success];
            changes.push((
                inst,
                call.block(&function.dfg.value_lists),
                call.args(&function.dfg.value_lists).collect::<Vec<_>>(),
            ));
        }
    }
    for (inst, target, args) in &changes {
        context.func.dfg.replace(*inst).jump(*target, args);
    }
    if !changes.is_empty() {
        context.compute_cfg();
        context.compute_domtree();
    }
    changes.len()
}

#[cfg(test)]
mod arithmetic_tests;
#[cfg(test)]
mod tests;
