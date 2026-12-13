//! Specialize a checked, capacity-proved append recurrence. Every side exit
//! restarts the same source visit before a write, with its current loop state.
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use cranelift_codegen::Context;
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::condcodes::{CondCode, IntCC};
use cranelift_codegen::ir::{Block, BlockArg, Function, Inst, InstBuilder, Value, types};
use std::collections::BTreeMap;

#[path = "packet_reloads.rs"]
mod packet_reloads;
#[path = "append_run_pairs.rs"]
mod pairs;
#[path = "append_previous.rs"]
mod previous;
pub(in crate::native_artifact) use pairs::PacketSpans;
pub(in crate::native_artifact) use previous::{Hint as Previous, SeededRead};
#[path = "append_run_trace.rs"]
mod trace;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Word {
    Value(Value),
    Imm(i64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Compare {
    cc: IntCC,
    left: Word,
    right: Word,
}

impl Compare {
    fn new(cc: IntCC, left: Word, right: Word) -> Self {
        Self { cc, left, right }
    }

    fn sense(self, positive: bool) -> Self {
        Self {
            cc: if positive {
                self.cc
            } else {
                self.cc.complement()
            },
            ..self
        }
    }

    fn values(self) -> impl Iterator<Item = Value> {
        [self.left, self.right]
            .into_iter()
            .filter_map(|word| match word {
                Word::Value(value) => Some(value),
                Word::Imm(_) => None,
            })
    }

    fn constant(self) -> Option<bool> {
        let (left, right) = match (self.left, self.right) {
            (Word::Imm(left), Word::Imm(right)) => (left, right),
            _ if self.left == self.right => (0, 0),
            _ => return None,
        };
        Some(match self.cc {
            IntCC::Equal => left == right,
            IntCC::NotEqual => left != right,
            IntCC::UnsignedLessThan => (left as u64) < (right as u64),
            IntCC::UnsignedGreaterThanOrEqual => (left as u64) >= (right as u64),
            _ => return None,
        })
    }

    fn emit(self, cursor: &mut FuncCursor<'_>, mapped: impl Fn(Value) -> Value) -> Value {
        let mut operand = |word| match word {
            Word::Value(value) => mapped(value),
            Word::Imm(n) => cursor.ins().iconst(types::I64, n),
        };
        let left = operand(self.left);
        let right = operand(self.right);
        cursor.ins().icmp(self.cc, left, right)
    }
}

enum Step {
    Copy { inst: Inst, args: Vec<Value> },
    Guard(Compare),
}

#[derive(Clone, Copy)]
struct Window {
    count: usize,
    cursor: usize,
    length: usize,
    limit: Word,
    cache_guard: Compare,
    previous_guard: Compare,
}

impl Window {
    fn admit(
        self,
        cursor: &mut FuncCursor<'_>,
        seed: &[Value],
        descriptors: &BTreeMap<Value, Value>,
    ) -> Value {
        let limit = match self.limit {
            Word::Value(value) => mapped(descriptors, value),
            Word::Imm(value) => cursor.ins().iconst(types::I64, value),
        };
        let remaining = seed[self.count];
        let position = seed[self.cursor];
        let length = seed[self.length];
        let enough = cursor
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, remaining, position);
        let in_view = cursor
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, position, limit);
        let nonempty = cursor.ins().icmp_imm(IntCC::NotEqual, length, 0);
        let largest = cursor.ins().bnot(remaining);
        let no_wrap = cursor
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, length, largest);
        let readable = cursor.ins().band(enough, in_view);
        let previous = cursor.ins().band(nonempty, no_wrap);
        cursor.ins().band(readable, previous)
    }
}

struct Trace {
    steps: Vec<Step>,
    selector: Value,
    stored: Value,
    previous: Value,
    append_base: Value,
    append_term: Inst,
    append_store: Inst,
    continuation: Block,
    seed_checks: Vec<Compare>,
    next: Vec<Value>,
    window: Option<Window>,
}

fn block(function: &mut Function) -> Block {
    let block = function.dfg.make_block();
    function.layout.append_block(block);
    block
}

fn mapped(values: &BTreeMap<Value, Value>, value: Value) -> Value {
    values.get(&value).copied().unwrap_or(value)
}

pub(in crate::native_artifact) struct Selection {
    pub loops: Vec<(Block, Inst)>,
    pub returns: Vec<Inst>,
    pub accesses: Vec<Inst>,
}

fn emit(
    f: &mut Function,
    header: Block,
    old_params: &[Value],
    trace: Trace,
    reloads: Option<packet_reloads::Reloads>,
    paired: Option<pairs::Pair>,
) -> (usize, Vec<Inst>, Vec<(Block, Inst)>) {
    let mut stores = vec![trace.append_store];
    let hot = block(f);
    let mut state = Vec::new();
    let mut incoming = BTreeMap::new();
    let mut values = BTreeMap::new();
    // After a real append the result may supply the same word in several
    // original positions, such as row length and column count.
    for (&old, &next) in old_params.iter().zip(&trace.next) {
        let param = *incoming.entry(next).or_insert_with(|| {
            state.push(next);
            f.dfg.append_block_param(hot, types::I64)
        });
        values.insert(old, param);
    }
    let carried = f.dfg.append_block_param(hot, types::I64);
    let current = old_params
        .iter()
        .map(|v| BlockArg::Value(values[v]))
        .collect::<Vec<_>>();

    let seed = block(f);
    let mut cursor = FuncCursor::new(f).at_inst(trace.append_term);
    let empty = cursor.ins().icmp_imm(IntCC::Equal, trace.selector, 0);
    cursor
        .func
        .dfg
        .replace(trace.append_term)
        .brif(empty, seed, &[], trace.continuation, &[]);
    cursor.goto_bottom(seed);
    for check in trace.seed_checks {
        let valid = check.emit(&mut cursor, |value| value);
        let success = block(cursor.func);
        cursor
            .ins()
            .brif(valid, success, &[], trace.continuation, &[]);
        cursor.goto_bottom(success);
    }
    if let Some(reloads) = &reloads {
        values.extend(reloads.for_run(&mut cursor));
    }
    let window = trace.window;
    let scalar_bytes = paired.and_then(|pair| pair.scalar_bytes);
    if let Some(window) = window {
        let mut valid = window.admit(&mut cursor, &trace.next, &values);
        if let Some(bytes) = scalar_bytes {
            let covers_bytes = bytes.admit(&mut cursor, &values);
            valid = cursor.ins().band(valid, covers_bytes);
        }
        let success = block(cursor.func);
        cursor
            .ins()
            .brif(valid, success, &[], trace.continuation, &[]);
        cursor.goto_bottom(success);
    }
    let args = state
        .iter()
        .copied()
        .chain([trace.stored])
        .map(BlockArg::Value)
        .collect::<Vec<_>>();
    let mut loops = if let (Some(pair), Some(window)) = (paired, window) {
        pair.emit(
            &mut cursor,
            window,
            &trace.next,
            trace.stored,
            &values,
            hot,
            &args,
            &mut stores,
        )
    } else {
        cursor.ins().jump(hot, &args);
        Vec::new()
    };

    let (fallback, fallback_args) = if let Some(reloads) = reloads {
        let restore = block(cursor.func);
        cursor.goto_bottom(restore);
        let mut args = current;
        args.extend(reloads.emit(&mut cursor).into_iter().map(BlockArg::Value));
        cursor.ins().jump(header, &args);
        (restore, Vec::new())
    } else {
        (header, current)
    };
    cursor.goto_bottom(hot);
    for step in trace.steps {
        match step {
            Step::Copy { inst, args } => {
                let result = cursor.func.dfg.inst_results(inst).first().copied();
                if result == Some(trace.previous) {
                    values.insert(trace.previous, carried);
                    continue;
                }
                let copy = cursor.func.dfg.clone_inst(inst);
                for (value, source) in cursor.func.dfg.inst_args_mut(copy).iter_mut().zip(args) {
                    *value = mapped(&values, source);
                }
                cursor.insert_inst(copy);
                if inst == trace.append_store {
                    stores.push(copy);
                }
                if let Some(result) = result {
                    let value = cursor.func.dfg.first_result(copy);
                    values.insert(result, value);
                    if let Some(bytes) = scalar_bytes
                        && result == bytes.header
                    {
                        // The entry guard admits the full byte price span.
                        // A wider value or a match restarts the original
                        // visit before the cost load and before any append.
                        let word = cursor.ins().ireduce(types::I32, value);
                        let extra = cursor.ins().band_imm(word, bytes.mask);
                        let valid = cursor.ins().icmp_imm(IntCC::Equal, extra, 0);
                        let success = block(cursor.func);
                        cursor
                            .ins()
                            .brif(valid, success, &[], fallback, &fallback_args);
                        cursor.goto_bottom(success);
                    }
                    if result == trace.selector {
                        if scalar_bytes.is_none() {
                            let empty = cursor.ins().icmp_imm(IntCC::Equal, value, 0);
                            let success = block(cursor.func);
                            cursor
                                .ins()
                                .brif(empty, success, &[], fallback, &fallback_args);
                            cursor.goto_bottom(success);
                        }
                        let zero = cursor.ins().iconst(types::I64, 0);
                        values.insert(result, zero);
                    }
                }
            }
            Step::Guard(check) => {
                if window.is_some_and(|proof| {
                    check == proof.cache_guard || check == proof.previous_guard
                }) || scalar_bytes.is_some_and(|bytes| check == bytes.literal_guard) {
                    continue;
                }
                let condition = check.emit(&mut cursor, |v| mapped(&values, v));
                let success = block(cursor.func);
                cursor
                    .ins()
                    .brif(condition, success, &[], fallback, &fallback_args);
                cursor.goto_bottom(success);
            }
        }
    }
    let args = state
        .iter()
        .copied()
        .chain([trace.stored])
        .map(|v| BlockArg::Value(mapped(&values, v)))
        .collect::<Vec<_>>();
    loops.push((hot, cursor.ins().jump(hot, &args)));
    (state.len() + 1, stores, loops)
}

pub(in crate::native_artifact) fn optimize(
    compiler_inputs: &CompilationInputs,
    context: &mut Context,
    header: Block,
    packet: Option<(usize, bool)>,
    pair_appends: bool,
    record: impl FnOnce(Selection),
) -> Result<(usize, usize, usize, bool), &'static str> {
    optimize_inner(compiler_inputs, context, header, packet, pair_appends, None, record)
}

pub(in crate::native_artifact) fn optimize_with_previous(
    compiler_inputs: &CompilationInputs,
    context: &mut Context,
    header: Block,
    packet: Option<(usize, bool)>,
    pair_appends: bool,
    contract: &crate::native_artifact::program::compact::NoGrowth,
    hint: &mut Option<Previous>,
    record: impl FnOnce(Selection),
) -> Result<(usize, usize, usize, bool), &'static str> {
    optimize_inner(
        compiler_inputs,
        context,
        header,
        packet,
        pair_appends,
        contract.permits_append_value_forwarding().then_some((contract, hint)),
        record,
    )
}

fn optimize_inner(
    compiler_inputs: &CompilationInputs,
    context: &mut Context,
    header: Block,
    packet: Option<(usize, bool)>,
    pair_appends: bool,
    forward_previous: Option<(&crate::native_artifact::program::compact::NoGrowth, &mut Option<Previous>)>,
    record: impl FnOnce(Selection),
) -> Result<(usize, usize, usize, bool), &'static str> {
    context.compute_cfg();
    context.compute_domtree();
    let trace = trace::capture(context, header)?;
    let previous_load = context
        .func
        .dfg
        .value_def(trace.previous)
        .inst()
        .ok_or("previous word has no load definition")?;
    let append_base = trace.append_base;
    let old_params = context.func.dfg.block_params(header).to_vec();
    let reloads = packet.and_then(|(words, split_shared)| {
        packet_reloads::split(context, header, &trace, words, split_shared)
    });
    let count = reloads.as_ref().map_or(0, packet_reloads::Reloads::count);
    let entry_proved_guards = if trace.window.is_some() { 2 } else { 0 };
    let mut paired = if pair_appends {
        match pairs::Pair::derive(
            context,
            &trace,
            &old_params,
            pairs::Options {
                output_capacity_words: forward_previous.as_ref()
                    .and_then(|(contract, _)| contract.append_capacity_words()),
                allow_biased_costs: compiler_inputs.var_os("MECH_PAIR_BIASED_APPENDS").is_some(),
                rebase_costs: compiler_inputs
                    .var_os("MECH_PAIR_REBASE_LITERAL_COSTS")
                    .is_some(),
                check_literal_bytes: compiler_inputs
                    .var_os("MECH_CHECK_GROUPED_LITERAL_BYTES")
                    .is_some(),
                limit_literal_span: compiler_inputs
                    .var_os("MECH_GROUPED_LITERAL_PREFIX_SPAN")
                    .is_some(),
                group_four: compiler_inputs
                    .var_os("MECH_COMPACT_GROUP_FOUR_LITERAL_APPENDS")
                    .is_some(),
                fuse_scalar_byte_guard: compiler_inputs
                    .var_os("MECH_FUSE_SCALAR_LITERAL_BYTE_GUARD")
                    .is_some(),
            },
        ) {
            Ok(pair) => Some(pair),
            Err(reason) => {
                if compiler_inputs.var_os("MECH_INSPECT_PHASE_CLIF").is_some() {
                    eprintln!("checked pair append declined: {reason}");
                }
                None
            }
        }
    } else {
        None
    };
    if let Some(pair) = &mut paired
        && let Some(spans) = pair.packet_spans
        && !forward_previous.as_ref().is_some_and(|(contract, _)| contract.bind_append_spans(spans))
    {
        pair.packet_spans = None;
    }
    let first = context.func.dfg.num_insts();
    let (words, stores, loops) = emit(
        &mut context.func,
        header,
        &old_params,
        trace,
        reloads,
        paired,
    );
    context.compute_cfg();
    context.compute_domtree();
    let f = &context.func;
    let issued = |at: Inst| at.as_u32() as usize >= first;
    let returns = f.layout.blocks().filter_map(|block| {
        let latch = f.layout.last_inst(block)?;
        (issued(latch) && f.block_successors(block).any(|target| target == header)).then_some(latch)
    }).collect();
    let accesses = f.layout.blocks().flat_map(|block| f.layout.block_insts(block))
        .filter(|&at| {
            let op = f.dfg.insts[at].opcode();
            // Keep the original checked append on the fallback route as
            // well as the accesses issued by the paired and scalar runs.
            issued(at) && (op.can_load() || op.can_store()) || stores.contains(&at)
        }).collect();
    record(Selection { loops, returns, accesses });
    if let Some((_, hint)) = forward_previous {
        *hint = Some(Previous::new(previous_load, stores, append_base));
    }
    Ok((words, count, entry_proved_guards, paired.is_some()))
}
