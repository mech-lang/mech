//! Batch a selected unit-stride histogram arm of a checked numeric loop.
//! The caller admits the writable owners and the phase admits current extents.
//! Every group proves all original visits before its first increment.
use super::composed_reads::{View, between, defaulted_read, scalar};
use super::window_bounds::{comparison, sole_predecessor};
use super::{MAX_CONSTANT_DEPTH, MAX_CONSTANT_STEPS, constant_integer};
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use cranelift_codegen::Context;
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::{
    Block, BlockCall, Endianness, FuncRef, Function, Inst, InstBuilder, InstructionData as Data,
    MemFlags, Opcode as Op, Value, ValueDef, condcodes::IntCC, types,
};
use std::collections::BTreeMap;

#[path = "grouped_histogram_arm.rs"]
mod arm;

#[path = "grouped_histogram_chunks.rs"]
mod chunks;
#[path = "grouped_histogram_fields.rs"]
mod fields;
pub(in crate::native_artifact) use fields::fold as fold_fields;
#[path = "grouped_histogram_seed.rs"]
pub(in crate::native_artifact) mod seeded;

#[cfg(test)]
#[path = "grouped_histogram_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(in crate::native_artifact) struct Admission {
    pub node_word: usize,
    pub bin_word: usize,
    pub minimum_bins: u64,
    #[serde(skip)]
    pub end_word: Option<usize>,
}

pub(in crate::native_artifact) struct LiteralSample {
    top_word: usize,
    end_word: usize,
    length_mask: u32,
}

pub(in crate::native_artifact) struct Options {
    pub visits: usize,
    pub wide_keys: bool,
    pub progressive: bool,
    pub vector_chunks: bool,
    pub stream_chunks: bool,
    pub byte_keys: bool,
    pub pair_vector_chunks: bool,
}

#[derive(Clone, Copy)]
struct Group {
    header: Block,
    cursor: Value,
    end: Value,
    top: Value,
    length: Value,
    body: Block,
    done: Block,
    ordinal: Value,
    nodes: Value,
    bins: Value,
    packed: Value,
    length_mask: u32,
    key_mask: u32,
    key_shift: u32,
    boundary: Inst,
    literal: Inst,
    selected: usize,
    admission: Admission,
}

#[derive(Clone, Copy)]
enum Operand {
    Value(Value),
    Immediate(u64),
}

fn definition(f: &Function, value: Value) -> Option<Data> {
    let ValueDef::Result(inst, 0) = f.dfg.value_def(f.dfg.resolve_aliases(value)) else {
        return None;
    };
    Some(f.dfg.insts[inst])
}

fn constant(f: &Function, value: Value) -> Option<u64> {
    let mut steps = MAX_CONSTANT_STEPS;
    constant_integer(f, value, MAX_CONSTANT_DEPTH, &mut steps)
}

fn predicate(f: &Function, branch: Inst) -> Option<(IntCC, Value, Operand, [BlockCall; 2])> {
    let Data::Brif { arg, blocks, .. } = f.dfg.insts[branch] else {
        return None;
    };
    let (cond, left, right) = match f.dfg.insts[comparison(f, arg)?] {
        Data::IntCompare { cond, args, .. } => (cond, args[0], Operand::Value(args[1])),
        Data::IntCompareImm { cond, arg, imm, .. } => {
            (cond, arg, Operand::Immediate(imm.bits() as u64))
        }
        _ => return None,
    };
    Some((cond, left, right, blocks))
}

fn with_constant(
    f: &Function,
    value: Value,
    opcode: Op,
    immediate: Op,
    commutative: bool,
) -> Option<(Value, u64)> {
    match definition(f, value)? {
        Data::BinaryImm64 { opcode, arg, imm } if opcode == immediate => {
            Some((f.dfg.resolve_aliases(arg), imm.bits() as u64))
        }
        Data::Binary {
            opcode: op,
            args: [a, b],
        } if op == opcode => constant(f, b)
            .map(|n| (f.dfg.resolve_aliases(a), n))
            .or_else(|| {
                if commutative {
                    constant(f, a).map(|n| (f.dfg.resolve_aliases(b), n))
                } else {
                    None
                }
            }),
        _ => None,
    }
}

fn invariant(ctx: &Context, value: Value, header: Block) -> bool {
    let f = &ctx.func;
    let value = f.dfg.resolve_aliases(value);
    if f.dfg.value_type(value) != types::I64 {
        return false;
    }
    let Some(first) = f.layout.first_inst(header) else {
        return false;
    };
    match f.dfg.value_def(value) {
        ValueDef::Result(inst, _) => inst != first && ctx.domtree.dominates(inst, first, &f.layout),
        ValueDef::Param(block, _) => {
            block != header && ctx.domtree.dominates(block, first, &f.layout)
        }
        ValueDef::Union(..) => false,
    }
}

fn recognize(
    ctx: &Context,
    header: Block,
    loads: &BTreeMap<Value, (Inst, usize)>,
    nodes: &[View],
    bins: &[View],
) -> Option<Group> {
    let f = &ctx.func;
    let cfg = &ctx.cfg;
    let [cursor] = *f.dfg.block_params(header) else {
        return None;
    };
    if f.dfg.value_type(cursor) != types::I64 {
        return None;
    }
    let (boundary, _) = between(f, cfg, header)?;
    let (sense, left, Operand::Value(right), calls) = predicate(f, boundary)? else {
        return None;
    };
    let [left, right] = [left, right].map(|v| f.dfg.resolve_aliases(v));
    let end = match (left == cursor, right == cursor) {
        (true, false) => right,
        (false, true) => left,
        _ => return None,
    };
    if !matches!(sense, IntCC::Equal | IntCC::NotEqual) || !invariant(ctx, end, header) {
        return None;
    }
    let active = calls[usize::from(sense == IntCC::Equal)];
    let body = active.block(&f.dfg.value_lists);
    let done = calls[usize::from(sense == IntCC::NotEqual)].block(&f.dfg.value_lists);
    if active.args(&f.dfg.value_lists).next().is_some()
        || sole_predecessor(cfg, body)?.1 != boundary
    {
        return None;
    }
    let (read_branch, _) = between(f, cfg, body)?;
    let read = defaulted_read(f, cfg, loads, nodes, read_branch, Endianness::Little)?;
    let Data::Binary {
        opcode: Op::Isub,
        args: [top, index],
    } = definition(f, read.index)?
    else {
        return None;
    };
    if read.view.width != 8
        || f.dfg.resolve_aliases(index) != cursor
        || !invariant(ctx, top, header)
    {
        return None;
    }
    let (literal, _) = between(f, cfg, read.join)?;
    let (sense, mut length, right, calls) = predicate(f, literal)?;
    let expected = match right {
        Operand::Immediate(n) => n,
        Operand::Value(right) if constant(f, length) == Some(1) => {
            length = right;
            1
        }
        Operand::Value(right) => constant(f, right)?,
    };
    if expected != 1 || !matches!(sense, IntCC::Equal | IntCC::NotEqual) {
        return None;
    }
    let length = f.dfg.resolve_aliases(length);
    let (packed, length_mask) = with_constant(f, length, Op::Band, Op::BandImm, true)?;
    let (high, mask) = with_constant(f, packed, Op::Band, Op::BandImm, true)?;
    let (raw, 32) = with_constant(f, high, Op::Ushr, Op::UshrImm, false)? else {
        return None;
    };
    if [length, packed, high]
        .iter()
        .any(|&value| f.dfg.value_type(value) != types::I64)
    {
        return None;
    }
    // The default read produces zero and cannot select length one.
    if raw != read.result || mask != u64::from(u32::MAX) || length_mask & 1 == 0 {
        return None;
    }
    let selected = usize::from(sense == IntCC::NotEqual);
    let tail = arm::prove(
        ctx,
        calls[selected],
        header,
        cursor,
        length,
        packed,
        loads,
        bins,
    )?;
    // Grouped visits use the same snapshot even if a bin is updated in between.
    // Disallow packet reloads of the two views after the phase entry.
    let entry = f.layout.entry_block()?;
    let fixed = |view: &View| {
        [view.pointer_word, view.length_word]
            .into_iter()
            .all(|word| {
                loads
                    .iter()
                    .any(|(_, &(inst, at))| at == word && f.layout.inst_block(inst) == Some(entry))
                    && loads.iter().all(|(_, &(inst, at))| {
                        at != word || f.layout.inst_block(inst) == Some(entry)
                    })
            })
    };
    if !fixed(&read.view)
        || !fixed(tail.view)
        || read.view.length_word != read.view.pointer_word.checked_add(1)?
        || tail.view.length_word != tail.view.pointer_word.checked_add(1)?
    {
        return None;
    }
    let input = |word| {
        loads.iter().find_map(|(&value, &(_, index))| {
            (index == word && invariant(ctx, value, header)).then_some(value)
        })
    };
    Some(Group {
        header,
        cursor,
        end,
        top,
        length,
        body,
        done,
        ordinal: read.index,
        nodes: input(read.view.pointer_word)?,
        bins: input(tail.view.pointer_word)?,
        packed,
        length_mask: u32::try_from(length_mask).ok()?,
        key_mask: tail.key_mask,
        key_shift: tail.key_shift,
        boundary,
        literal,
        selected,
        admission: Admission {
            node_word: read.view.pointer_word,
            bin_word: tail.view.pointer_word,
            minimum_bins: u64::from(tail.key_mask) + 1,
            end_word: super::bounded_byte_histogram::fixed_word(f, cfg, loads, end),
        },
    })
}

fn block(f: &mut Function) -> Block {
    let block = f.dfg.make_block();
    f.layout.append_block(block);
    block
}

fn emit(f: &mut Function, group: Group, visits: usize, wide_keys: bool) {
    let Data::Brif {
        arg, mut blocks, ..
    } = f.dfg.insts[group.literal]
    else {
        unreachable!("group was derived from an integer branch")
    };
    let fallback = blocks[group.selected];
    let scalar = fallback.block(&f.dfg.value_lists);
    let scalar_args = fallback.args(&f.dfg.value_lists).collect::<Vec<_>>();
    let check = block(f);
    let read = block(f);
    let update = block(f);
    blocks[group.selected] = BlockCall::new(check, [], &mut f.dfg.value_lists);
    f.dfg.insts[group.literal] = Data::Brif {
        opcode: Op::Brif,
        arg,
        blocks,
    };
    let mut c = FuncCursor::new(f);
    c.goto_bottom(check);
    let before_end = c
        .ins()
        .icmp(IntCC::UnsignedLessThan, group.cursor, group.end);
    let remaining = c.ins().isub(group.end, group.cursor);
    let enough = c
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, visits as i64);
    let readable = c.ins().icmp_imm(
        IntCC::UnsignedGreaterThanOrEqual,
        group.ordinal,
        (visits - 1) as i64,
    );
    let enough = c.ins().band(before_end, enough);
    let ready = c.ins().band(enough, readable);
    c.ins().brif(ready, read, &[], scalar, &scalar_args);

    c.goto_bottom(read);
    let offset = c.ins().ishl_imm(group.ordinal, 3);
    let address = c.ins().iadd(group.nodes, offset);
    let flags = MemFlags::new().with_notrap();
    let first = if wide_keys {
        group.packed
    } else {
        c.ins().ireduce(types::I32, group.packed)
    };
    let next = (1..visits)
        .map(|visit| {
            let at = 4 - 8 * visit as i32;
            if wide_keys {
                c.ins().uload32(flags, address, at)
            } else {
                c.ins().load(types::I32, flags, address, at)
            }
        })
        .collect::<Vec<_>>();
    let mut tags = next
        .iter()
        .map(|&value| c.ins().bxor_imm(value, 1))
        .collect::<Vec<_>>();
    let mut other = tags.remove(0);
    for tag in tags {
        other = c.ins().bor(other, tag);
    }
    let other = c.ins().band_imm(other, i64::from(group.length_mask));
    let literals = c.ins().icmp_imm(IntCC::Equal, other, 0);
    c.ins().brif(literals, update, &[], scalar, &scalar_args);

    c.goto_bottom(update);
    for packed in std::iter::once(first).chain(next) {
        let key = c.ins().ushr_imm(packed, i64::from(group.key_shift));
        let key = c.ins().band_imm(key, i64::from(group.key_mask));
        let key = if wide_keys {
            key
        } else {
            c.ins().uextend(types::I64, key)
        };
        let offset = c.ins().ishl_imm(key, 2);
        let address = c.ins().iadd(group.bins, offset);
        // A later visit must load the new count when two keys agree.
        let count = c.ins().load(types::I32, flags, address, 0);
        let updated = c.ins().iadd_imm(count, 1);
        c.ins().store(flags, updated, address, 0);
    }
    let next = c.ins().iadd_imm(group.cursor, visits as i64);
    c.ins().jump(group.header, &[next.into()]);
}

/// Effects issued by the proved packed-tally replacement. The existing
/// numeric instructions keep their original source observations.
pub(in crate::native_artifact) struct Variant {
    pub header: Block,
    pub backedges: Vec<Inst>,
    pub segment: Option<(Block, Inst)>,
    pub accesses: Vec<Inst>,
}

impl Variant {
    fn capture(f: &Function, header: Block, last_original: Block, segment: Option<(Block, Inst)>) -> Self {
        let mut variant = Self { header, backedges: Vec::new(), segment, accesses: Vec::new() };
        let blocks = std::iter::successors(f.layout.next_block(last_original), |&block| {
            f.layout.next_block(block)
        });
        for block in blocks {
            if f.block_successors(block).any(|edge| edge == header) {
                variant.backedges.extend(f.layout.last_inst(block));
            }
            variant.accesses.extend(f.layout.block_insts(block).filter(|&inst| {
                let opcode = f.dfg.insts[inst].opcode();
                opcode.can_load() || opcode.can_store()
            }));
        }
        variant
    }
}

pub(in crate::native_artifact) fn optimize(
    compiler_inputs: &CompilationInputs,
    ctx: &mut Context,
    header: Block,
    loads: &BTreeMap<Value, (Inst, usize)>,
    nodes: &[View],
    bins: &[View],
    options: Options,
    record: impl FnOnce(Variant),
) -> Option<Admission> {
    // Keep code growth finite. Each descending input read is covered by the
    // original current read and the group's non-wrapping ordinal floor.
    if !matches!(options.visits, 4 | 8 | 16) {
        return None;
    }
    ctx.compute_cfg();
    ctx.compute_domtree();
    let group = recognize(ctx, header, loads, nodes, bins)?;
    let admission = group.admission;
    let last_original = ctx.func.layout.last_block()?;
    let segment = if options.progressive && options.visits > 4 {
        chunks::emit(compiler_inputs, &mut ctx.func, group, options)
    } else {
        emit(&mut ctx.func, group, options.visits, options.wide_keys);
        None
    };
    record(Variant::capture(&ctx.func, header, last_original, segment));
    ctx.compute_cfg();
    ctx.compute_domtree();
    Some(admission)
}

pub(in crate::native_artifact) fn specialize_single_literals(
    compiler_inputs: &CompilationInputs,
    context: &mut Context,
    header: Block,
    loads: &BTreeMap<Value, (Inst, usize)>,
    nodes: &[View],
    bins: &[View],
    record: impl FnOnce(Variant),
) -> Option<LiteralSample> {
    context.compute_cfg();
    context.compute_domtree();
    let group = recognize(context, header, loads, nodes, bins)?;
    let sample = LiteralSample {
        top_word: super::bounded_byte_histogram::fixed_word(
            &context.func,
            &context.cfg,
            loads,
            group.top,
        )?,
        end_word: group.admission.end_word?,
        length_mask: group.length_mask,
    };
    let last_original = context.func.layout.last_block()?;
    let descending = compiler_inputs
        .var_os("MECH_GROUP_PACKED_HISTOGRAM_ADMITTED_PREFIX_READS")
        .is_some()
        && admit_prefix_read(context, group, loads, nodes);
    let step = if descending { -1 } else { 1 };
    chunks::emit_single(&mut context.func, group, step);
    record(Variant::capture(&context.func, header, last_original, None));
    context.flowgraph();
    Some(sample)
}

fn admit_prefix_read(
    context: &mut Context,
    group: Group,
    loads: &BTreeMap<Value, (Inst, usize)>,
    nodes: &[View],
) -> bool {
    let f = &context.func;
    let Some((branch, setup)) = between(f, &context.cfg, group.body) else {
        return false;
    };
    let Some(read) = defaulted_read(f, &context.cfg, loads, nodes, branch, Endianness::Little)
    else {
        return false;
    };
    let bypassed = setup.into_iter().chain(read.arms).collect::<Vec<_>>();
    let closed = f
        .layout
        .blocks()
        .filter(|block| !bypassed.contains(block))
        .all(|block| {
            f.layout.block_insts(block).all(|inst| {
                f.dfg.inst_values(inst).all(|value| {
                    let definition = match f.dfg.value_def(f.dfg.resolve_aliases(value)) {
                        ValueDef::Result(inst, _) => f.layout.inst_block(inst),
                        ValueDef::Param(block, _) => Some(block),
                        ValueDef::Union(..) => None,
                    };
                    definition.is_none_or(|block| !bypassed.contains(&block))
                })
            })
        });
    if !closed {
        return false;
    }

    // This alternative is entered only after top < node_len and
    // end - 1 <= top. Every cursor below end therefore has an initialized
    // node at top - cursor. The original branch handles the boundary and
    // any cursor outside that interval.
    let rebased = rebase_single_cursor(context, group);
    let f = &mut context.func;
    f.aarch64_hoist_wide_load_bases |= rebased.is_some();
    let unchecked = block(f);
    let fallback = block(f);
    let boundary = f.dfg.insts[group.boundary];
    let original = f.dfg.make_inst(boundary);
    f.layout.append_inst(original, fallback);
    let mut c = FuncCursor::new(f).at_inst(group.boundary);
    let active = c
        .ins()
        .icmp(IntCC::UnsignedLessThan, group.cursor, group.end);
    c.func
        .dfg
        .replace(group.boundary)
        .brif(active, unchecked, &[], fallback, &[]);

    c.goto_bottom(unchecked);
    let (base, ordinal) = match rebased {
        Some(base) => (base, group.cursor),
        None => (group.nodes, c.ins().isub(group.top, group.cursor)),
    };
    let offset = c.ins().ishl_imm(ordinal, 3);
    let address = c.ins().iadd(base, offset);
    let node = c
        .ins()
        .load(types::I64, MemFlags::new().with_notrap(), address, 0);
    c.ins().jump(read.join, &[node.into()]);
    rebased.is_some()
}

// Represent the current position by end - 1 - position. Its unsigned
// comparison with end admits exactly the original nonempty prefix. Adding
// that index to the biased base reads the same record at top - position.
fn rebase_single_cursor(context: &mut Context, group: Group) -> Option<Value> {
    enum Incoming {
        Position(Value),
        Advance(Operand),
    }

    let f = &context.func;
    let entry = f.layout.entry_block()?;
    let entry_end = f.layout.last_inst(entry)?;
    if entry == group.header
        || [group.end, group.top, group.nodes]
            .into_iter()
            .any(
                |value| match f.dfg.value_def(f.dfg.resolve_aliases(value)) {
                    ValueDef::Result(inst, _) => {
                        f.layout.inst_block(inst) != Some(entry) || inst == entry_end
                    }
                    ValueDef::Param(block, _) => block != entry,
                    ValueDef::Union(..) => true,
                },
            )
    {
        return None;
    }
    let mut incoming = Vec::new();
    for edge in context.cfg.pred_iter(group.header) {
        let inst = edge.inst;
        let calls = match &f.dfg.insts[inst] {
            Data::Jump { destination, .. } => core::slice::from_ref(destination),
            Data::Brif { blocks, .. } => blocks.as_slice(),
            _ => return None,
        };
        for (index, call) in calls.iter().enumerate() {
            if call.block(&f.dfg.value_lists) != group.header {
                continue;
            }
            let mut args = call.args(&f.dfg.value_lists);
            let value = f.dfg.resolve_aliases(args.next()?.as_value()?);
            if args.next().is_some() {
                return None;
            }
            let next = if value == group.cursor {
                Incoming::Advance(Operand::Immediate(0))
            } else {
                match definition(f, value) {
                    Some(Data::BinaryImm64 {
                        opcode: Op::IaddImm,
                        arg,
                        imm,
                    }) if f.dfg.resolve_aliases(arg) == group.cursor => {
                        Incoming::Advance(Operand::Immediate(imm.bits() as u64))
                    }
                    Some(Data::Binary {
                        opcode: Op::Iadd,
                        args,
                    }) => {
                        let [left, right] = args.map(|arg| f.dfg.resolve_aliases(arg));
                        match (left == group.cursor, right == group.cursor) {
                            (true, false) => Incoming::Advance(Operand::Value(right)),
                            (false, true) => Incoming::Advance(Operand::Value(left)),
                            _ => Incoming::Position(value),
                        }
                    }
                    _ => Incoming::Position(value),
                }
            };
            incoming.push((inst, index, next));
        }
    }
    let uses = f
        .layout
        .blocks()
        .flat_map(|block| f.layout.block_insts(block))
        .filter_map(|inst| {
            let aliases: Vec<_> = f
                .dfg
                .inst_values(inst)
                .filter(|&value| f.dfg.resolve_aliases(value) == group.cursor)
                .collect();
            (!aliases.is_empty()).then_some((inst, aliases))
        })
        .collect::<Vec<_>>();

    let mut c = FuncCursor::new(&mut context.func).at_inst(entry_end);
    let origin = c.ins().iadd_imm(group.end, -1);
    let bias = c.ins().isub(group.top, origin);
    let bytes = c.ins().ishl_imm(bias, 3);
    let base = c.ins().iadd(group.nodes, bytes);
    c.goto_first_inst(group.header);
    let position = c.ins().isub(origin, group.cursor);
    for (inst, aliases) in uses {
        c.func.dfg.map_inst_values(inst, |value| {
            if aliases.contains(&value) {
                position
            } else {
                value
            }
        });
    }
    for (inst, index, next) in incoming {
        c.goto_inst(inst);
        let next = match next {
            Incoming::Position(value) => c.ins().isub(origin, value),
            Incoming::Advance(Operand::Value(value)) => c.ins().isub(group.cursor, value),
            Incoming::Advance(Operand::Immediate(value)) => c
                .ins()
                .iadd_imm(group.cursor, (value as i64).wrapping_neg()),
        };
        let dfg = &mut c.func.dfg;
        let call = &mut dfg.insts[inst]
            .branch_destination_mut(&mut dfg.jump_tables, &mut dfg.exception_tables)[index];
        call.update_args(&mut dfg.value_lists, |_| next.into());
    }
    Some(base)
}

fn call_phase(cursor: &mut FuncCursor<'_>, phase: FuncRef, inputs: &[Value; 3]) -> Inst {
    let call = cursor.ins().call(phase, inputs);
    let [status, at] = *cursor.func.dfg.inst_results(call) else {
        unreachable!("numeric phase alternatives have the same signature")
    };
    cursor.ins().return_(&[status, at]);
    call
}

pub(in crate::native_artifact) struct TallySample {
    pub call: Inst,
    pub guard: Inst,
    pub reads: Vec<Inst>,
}

pub(in crate::native_artifact) struct Dispatch {
    pub guard: Inst,
    pub grouped: Inst,
    pub sample: Option<TallySample>,
}

// Check the current packet once on entry. The phase caller has already
// admitted exclusive writable owners and their initialized lengths.
pub(in crate::native_artifact) fn guard_entry(
    compiler_inputs: &CompilationInputs,
    context: &mut Context,
    admission: Admission,
    fast: FuncRef,
    single: Option<(FuncRef, LiteralSample)>,
) -> Dispatch {
    let f = &mut context.func;
    let original = f.layout.entry_block().expect("numeric phase has an entry");
    let entry = f.dfg.make_block();
    f.layout.insert_block(entry, original);
    let ready = block(f);
    let inputs = [(); 3].map(|()| f.dfg.append_block_param(entry, types::I64));
    let [_, packet, _] = inputs;
    let mut cursor = FuncCursor::new(f);
    cursor.goto_bottom(entry);
    let load = |cursor: &mut FuncCursor<'_>, word| {
        cursor.ins().load(
            types::I64,
            MemFlags::new(),
            packet,
            i32::try_from(word * 8).expect("word was loaded from the input packet"),
        )
    };
    let start = load(&mut cursor, admission.node_word);
    let len = load(&mut cursor, admission.node_word + 1);
    let bins = load(&mut cursor, admission.bin_word);
    let count = load(&mut cursor, admission.bin_word + 1);
    let fits = cursor
        .ins()
        .icmp_imm(IntCC::UnsignedLessThanOrEqual, len, (u64::MAX / 8) as i64);
    let bytes = cursor.ins().ishl_imm(len, 3);
    let end = cursor.ins().iadd(start, bytes);
    let node_end = cursor
        .ins()
        .icmp(IntCC::UnsignedGreaterThanOrEqual, end, start);
    let enough = cursor.ins().icmp_imm(
        IntCC::UnsignedGreaterThanOrEqual,
        count,
        admission.minimum_bins as i64,
    );
    let bin_end = cursor
        .ins()
        .iadd_imm(bins, (admission.minimum_bins * 4) as i64);
    let bin_fits = cursor
        .ins()
        .icmp(IntCC::UnsignedGreaterThanOrEqual, bin_end, bins);
    let before = cursor.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, bins);
    let after = cursor
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, bin_end, start);
    let disjoint = cursor.ins().bor(before, after);
    let nodes = cursor.ins().band(fits, node_end);
    let counts = cursor.ins().band(enough, bin_fits);
    let admitted = cursor.ins().band(nodes, counts);
    let admitted = cursor.ins().band(admitted, disjoint);
    let guard = cursor.ins().brif(admitted, ready, &[], original, &inputs.map(Into::into));
    cursor.goto_bottom(ready);
    let sample = if let Some((single, sample)) = single {
        let grouped = block(cursor.func);
        let probe = block(cursor.func);
        let scalar = block(cursor.func);
        let top = load(&mut cursor, sample.top_word);
        let end = load(&mut cursor, sample.end_word);
        let last = cursor.ins().iadd_imm(end, -1);
        // Sample only spans long enough to amortize the selection. The
        // admitted node length bounds every word inspected below.
        let enough = cursor
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, end, 8192);
        let bounded = cursor.ins().icmp(IntCC::UnsignedLessThan, top, len);
        let reaches = cursor.ins().icmp(IntCC::UnsignedLessThanOrEqual, last, top);
        let within = cursor.ins().band(bounded, reaches);
        let can_sample = cursor.ins().band(enough, within);
        let sample_guard = cursor.ins().brif(can_sample, probe, &[], grouped, &[]);

        cursor.goto_bottom(probe);
        // Each cursor is below end-4. With top >= end-1, the sampled
        // ordinal and its three preceding records lie inside the view.
        let mixed = [2, 1].map(|shift| {
            let position = cursor.ins().ushr_imm(end, shift);
            let ordinal = cursor.ins().isub(top, position);
            let offset = cursor.ins().ishl_imm(ordinal, 3);
            let address = cursor.ins().iadd(start, offset);
            let words = chunks::vector_words(&mut cursor, address, -24);
            chunks::vector_mixed(&mut cursor, sample.length_mask, words, None)
        });
        let prefer_scalar = if compiler_inputs
            .var_os("MECH_GROUP_PACKED_HISTOGRAM_MIXED_IF_EITHER")
            .is_some()
        {
            cursor.ins().bor(mixed[0], mixed[1])
        } else {
            cursor.ins().band(mixed[0], mixed[1])
        };
        cursor.ins().brif(prefer_scalar, scalar, &[], grouped, &[]);
        let reads = cursor.func.layout.block_insts(probe)
            .filter(|&inst| cursor.func.dfg.insts[inst].opcode().can_load())
            .collect();
        cursor.goto_bottom(scalar);
        let call = call_phase(&mut cursor, single, &inputs);
        cursor.goto_bottom(grouped);
        Some(TallySample { call, guard: sample_guard, reads })
    } else {
        None
    };
    let grouped = call_phase(&mut cursor, fast, &inputs);
    context.compute_cfg();
    context.compute_domtree();
    Dispatch { guard, grouped, sample }
}
