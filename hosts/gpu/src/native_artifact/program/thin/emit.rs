//! Direct native code for the selected operations. All handles belong to this
//! invocation; pointers to word buffers stay valid until the entry returns.
use super::{Arg, Helper, JoinedLines, Step};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::{
    Context,
    ir::{
        AbiParam, Block, FuncRef, InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind, Value,
        condcodes::IntCC, types,
    },
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{DataDescription, FuncId, Linkage, Module};
use mech_engine::native_artifact::NativeScalarOp;
use std::collections::BTreeMap;

#[path = "emit_borrowed.rs"]
pub(super) mod borrowed;
#[path = "decimal_histogram.rs"]
pub(super) mod decimal_histogram;
#[path = "dense.rs"]
mod dense;
#[path = "count_domain.rs"]
mod count_domain;
#[path = "emit_flow.rs"]
mod flow;
#[path = "emit_mapped_adjacent.rs"]
mod mapped_adjacent;
#[path = "recursive_scalar.rs"]
pub(super) mod recursive_scalar;
#[path = "emit_range.rs"]
mod range;
#[path = "emit_square_count.rs"]
mod square_count;
type Result<T> = std::result::Result<T, NativeCompileError>;

struct Body<'a, 'f> {
    b: FunctionBuilder<'f>,
    module: &'a mut dyn Module,
    imports: BTreeMap<Helper, FuncRef>,
    values: Vec<Value>,
    value_slots: usize,
    output_lines: usize,
    text_builders: usize,
    ctx: Option<Value>,
    failure: Block,
    overflow: Block,
    packed_grid: Option<FuncId>,
    decimal_counters: Option<StackSlot>,
}

impl Body<'_, '_> {
    fn call_packed_grid(&mut self, grid: Arg) -> Result<Value> {
        let entry = self
            .packed_grid
            .ok_or_else(|| backend("packed grid kernel is missing"))?;
        let grid = self.arg(grid);
        let slot =
            self.b
                .create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
        let output = self.b.ins().stack_addr(types::I64, slot, 0);
        let reference = self.module.declare_func_in_func(entry, self.b.func);
        let call = self.b.ins().call(reference, &[grid, output]);
        let status = self.b.inst_results(call)[0];
        let failed = self.b.ins().icmp_imm(IntCC::NotEqual, status, 0);
        self.reject(failed, self.overflow);
        Ok(self.b.ins().stack_load(types::I64, slot, 0))
    }

    fn arg(&mut self, arg: Arg) -> Value {
        match arg {
            Arg::Register(i) => self.values[i],
            Arg::Literal(n) => self.b.ins().iconst(types::I64, n as i64),
        }
    }
    // All supported thin targets use 64-bit pointers and size_t. The target's
    // default C convention is also used for the std-backed host imports.
    fn c_import(
        &mut self,
        symbol: &str,
        params: usize,
        result: Option<cranelift_codegen::ir::Type>,
    ) -> Result<FuncRef> {
        let mut sig = self.module.make_signature();
        sig.params.resize(params, AbiParam::new(types::I64));
        sig.returns.extend(result.map(AbiParam::new));
        let id = self
            .module
            .declare_function(symbol, Linkage::Import, &sig)
            .map_err(backend)?;
        Ok(self.module.declare_func_in_func(id, self.b.func))
    }
    fn host_context(&self) -> Result<Value> {
        self.ctx.ok_or_else(|| backend("thin helper needs a host context"))
    }

    fn raw(&mut self, helper: Helper, args: &[Value]) -> Result<Value> {
        let context = self.host_context()?;
        let (symbol, arity) = helper.abi();
        debug_assert_eq!(args.len(), arity);
        let func = if let Some(&func) = self.imports.get(&helper) {
            func
        } else {
            let result = match helper {
                Helper::At | Helper::Stdout | Helper::StdoutWord | Helper::Truncate => types::I32,
                _ => types::I64,
            };
            let func = self.c_import(symbol, arity + 1, Some(result))?;
            self.imports.insert(helper, func);
            func
        };
        let mut params = Vec::with_capacity(args.len() + 1);
        params.push(context);
        params.extend_from_slice(args);
        // The admitted straight-line program calls these helpers at most once
        // per emitted site. Its native loops do not insert any host values.
        match helper {
            Helper::Stdin
            | Helper::StdinWithCapacity
            | Helper::StdinBytes
            | Helper::LiteralText
            | Helper::JoinText
            | Helper::ConcatText
            | Helper::MapGraphemes
            | Helper::MapAscii
            | Helper::MapAsciiLines
            | Helper::GraphemeMembership
            | Helper::JoinedGraphemeMembership
            | Helper::PackRows
            | Helper::PackShiftedRows
            | Helper::Present
            | Helper::Unique
            | Helper::Range
            | Helper::SelectorRange
            | Helper::Gather
            | Helper::Table
            | Helper::Sort
            | Helper::SortEnds
            | Helper::RankedHistogram
            | Helper::Text
            | Helper::Zeroed => self.value_slots += 1,
            Helper::DecimalHistogram => self.value_slots += 2,
            Helper::Stdout | Helper::StdoutWord => self.output_lines += 1,
            Helper::At
            | Helper::Length
            | Helper::TextLength
            | Helper::JoinedTextLength
            | Helper::JoinedAsciiBits
            | Helper::JoinedByteBits
            | Helper::JoinedFirstPosition
            | Helper::JoinedTextMetrics
            | Helper::LineLength
            | Helper::TextBytes
            | Helper::WordSlice
            | Helper::Data
            | Helper::DataMut
            | Helper::Truncate => {}
        }
        let call = self.b.ins().call(func, &params);
        Ok(self.b.inst_results(call)[0])
    }
    fn reject(&mut self, condition: Value, error: Block) {
        let ok = self.b.create_block();
        self.b.ins().brif(condition, error, &[], ok, &[]);
        self.b.switch_to_block(ok);
    }
    fn handle(&mut self, helper: Helper, args: &[Value]) -> Result<Value> {
        let result = self.raw(helper, args)?;
        let missing = self.b.ins().icmp_imm(IntCC::Equal, result, 0);
        self.reject(missing, self.failure);
        Ok(result)
    }
    fn static_data(&mut self, mut bytes: Vec<u8>, align: u64) -> Result<Value> {
        if bytes.is_empty() {
            bytes.push(0);
        }
        let data = self
            .module
            .declare_anonymous_data(false, false)
            .map_err(backend)?;
        let mut description = DataDescription::new();
        description.set_align(align);
        description.define(bytes.into_boxed_slice());
        self.module
            .define_data(data, &description)
            .map_err(backend)?;
        let global = self.module.declare_data_in_func(data, self.b.func);
        Ok(self.b.ins().global_value(types::I64, global))
    }
    fn map_graphemes(
        &mut self,
        text: Arg,
        entries: &[(Box<str>, u64)],
        joined: Option<&JoinedLines>,
    ) -> Result<Value> {
        let input = self.arg(text);
        if entries
            .iter()
            .all(|(key, _)| key.len() == 1 && key.is_ascii())
        {
            let mut values = [0u64; 128];
            let mut present = [0u64; 2];
            for (key, value) in entries {
                let byte = usize::from(key.as_bytes()[0]);
                values[byte] = *value;
                present[byte / 64] |= 1u64 << (byte % 64);
            }
            let table =
                self.static_data(values.into_iter().flat_map(u64::to_ne_bytes).collect(), 8)?;
            let low = self.arg(Arg::Literal(present[0]));
            let high = self.arg(Arg::Literal(present[1]));
            if let Some(joined) = joined {
                let affix = self.static_data(joined.affix.as_bytes().to_vec(), 1)?;
                let len = self.arg(Arg::Literal(joined.affix.len() as u64));
                let append = self.arg(Arg::Literal(u64::from(joined.append)));
                return self.handle(
                    Helper::MapAsciiLines,
                    &[input, table, low, high, affix, len, append],
                );
            }
            return self.handle(Helper::MapAscii, &[input, table, low, high]);
        }
        if joined.is_some() {
            return Err(backend(
                "joined ASCII projection needs single-byte ASCII keys",
            ));
        }
        let mut keys = Vec::new();
        let mut table = Vec::new();
        for (key, value) in entries {
            let start = keys.len() as u64;
            keys.extend_from_slice(key.as_bytes());
            let end = keys.len() as u64;
            for word in [start, end, *value] {
                table.extend_from_slice(&word.to_ne_bytes());
            }
        }
        let key_bytes = self.arg(Arg::Literal(keys.len() as u64));
        let table_words = self.arg(Arg::Literal(table.len() as u64 / 8));
        let keys = self.static_data(keys, 1)?;
        let table = self.static_data(table, 8)?;
        self.handle(
            Helper::MapGraphemes,
            &[input, keys, key_bytes, table, table_words],
        )
    }
    fn joined_text_metrics(&mut self, text: Arg, probes: &[u8]) -> Result<(Value, Value)> {
        let text = self.arg(text);
        let count = self.arg(Arg::Literal(probes.len() as u64));
        let probes = self.static_data(probes.to_vec(), 1)?;
        let slot = self.b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot, 8, 3));
        let out = self.b.ins().stack_addr(types::I64, slot, 0);
        let position = self.handle(Helper::JoinedTextMetrics, &[text, probes, count, out])?;
        let length = self.b.ins().stack_load(types::I64, slot, 0);
        Ok((position, length))
    }

    fn array(&mut self, items: &[Value]) -> Result<(Value, Value)> {
        let count = i32::try_from(items.len()).map_err(backend)?;
        let bytes = count
            .max(1)
            .checked_mul(8)
            .ok_or_else(|| backend("thin stack array is too large"))?;
        let slot = self.b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            bytes as u32,
            3,
        ));
        for (i, &v) in items.iter().enumerate() {
            self.b.ins().stack_store(v, slot, 8 * (i as i32));
        }
        let addr = self.b.ins().stack_addr(types::I64, slot, 0);
        let n = self.b.ins().iconst(types::I64, i64::from(count));
        Ok((addr, n))
    }
    fn pointer(&mut self, helper: Helper, source: Value, length: Value) -> Result<Value> {
        let ptr = self.raw(helper, &[source])?;
        let missing = self.b.ins().icmp_imm(IntCC::Equal, ptr, 0);
        let nonempty = self.b.ins().icmp_imm(IntCC::NotEqual, length, 0);
        let invalid = self.b.ins().band(missing, nonempty);
        self.reject(invalid, self.failure);
        Ok(ptr)
    }
    fn counts(&mut self, keys: Value, probes: Value, covered: bool) -> Result<Value> {
        let nk = self.raw(Helper::Length, &[keys])?;
        let np = self.raw(Helper::Length, &[probes])?;
        let out = self.handle(Helper::Zeroed, &[np])?;
        let keys = self.pointer(Helper::Data, keys, nk)?;
        let probes = self.pointer(Helper::Data, probes, np)?;
        let dst = self.pointer(Helper::DataMut, out, np)?;
        let context = self.host_context()?;
        let scratch = self.c_import("mech_thin_scratch_bytes", 2, Some(types::I64))?;
        let target = self.module.target_config();
        let b = &mut self.b;
        let fallback = b.create_block();
        let done = b.create_block();
        let count = b.create_block();
        let bounded = b.create_block();
        let gather = b.create_block();
        for _ in 0..3 {
            b.append_block_param(count, types::I64);
        }
        for _ in 0..2 {
            b.append_block_param(bounded, types::I64);
        }
        dense::select(b, probes, np, nk, dst, count, bounded, fallback, done);

        b.switch_to_block(bounded);
        let base = b.block_params(bounded)[0];
        let width = b.block_params(bounded)[1];
        // The checked span from dense::select fits MAX_COUNTERS. Borrow
        // aligned scratch only until gather, with no intervening host calls.
        // A second count may reuse dirty bytes, so clear the entire live span.
        let bytes = b.ins().ishl_imm(width, 3);
        let padded = b.ins().iadd_imm(bytes, 7);
        let borrow = b.ins().call(scratch, &[context, padded]);
        let raw = b.inst_results(borrow)[0];
        let initialize = b.create_block();
        b.ins().brif(raw, initialize, &[], fallback, &[]);
        b.switch_to_block(initialize);
        let advanced = b.ins().iadd_imm(raw, 7);
        let aligned = b.ins().band_imm(advanced, -8);
        let zero = b.ins().iconst(types::I8, 0);
        b.call_memset(target, aligned, zero, bytes);
        b.ins()
            .jump(count, &[base.into(), width.into(), aligned.into()]);

        b.switch_to_block(count);
        let base = b.block_params(count)[0];
        let width = b.block_params(count)[1];
        let counters = b.block_params(count)[2];
        if covered {
            dense::count_covered(b, keys, nk, base, counters);
        } else {
            dense::count_keys(b, keys, nk, base, width, counters);
        }
        let direct = b.ins().icmp(IntCC::Equal, counters, dst);
        b.ins().brif(direct, done, &[], gather, &[]);
        b.switch_to_block(gather);
        dense::gather(b, probes, np, dst, base, counters);
        b.ins().jump(done, &[]);

        b.switch_to_block(fallback);
        let outer = b.create_block();
        let read_probe = b.create_block();
        let inner = b.create_block();
        let read_key = b.create_block();
        let store = b.create_block();
        b.append_block_param(outer, types::I64);
        b.append_block_param(inner, types::I64);
        b.append_block_param(inner, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(outer, &[zero.into()]);
        b.switch_to_block(outer);
        let i = b.block_params(outer)[0];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, i, np);
        b.ins().brif(more, read_probe, &[], done, &[]);
        b.switch_to_block(read_probe);
        let offset = b.ins().ishl_imm(i, 3);
        let ptr = b.ins().iadd(probes, offset);
        let probe = b.ins().load(types::I64, MemFlags::trusted(), ptr, 0);
        b.ins().jump(inner, &[zero.into(), zero.into()]);
        b.switch_to_block(inner);
        let j = b.block_params(inner)[0];
        let count = b.block_params(inner)[1];
        let more = b.ins().icmp(IntCC::UnsignedLessThan, j, nk);
        b.ins().brif(more, read_key, &[], store, &[]);
        b.switch_to_block(read_key);
        let k = b.ins().ishl_imm(j, 3);
        let ptr = b.ins().iadd(keys, k);
        let key = b.ins().load(types::I64, MemFlags::trusted(), ptr, 0);
        let eq = b.ins().icmp(IntCC::Equal, key, probe);
        let hit = b.ins().uextend(types::I64, eq);
        let count_next = b.ins().iadd(count, hit);
        let j_next = b.ins().iadd_imm(j, 1);
        b.ins().jump(inner, &[j_next.into(), count_next.into()]);
        b.switch_to_block(store);
        let ptr = b.ins().iadd(dst, offset);
        b.ins().store(MemFlags::trusted(), count, ptr, 0);
        let i_next = b.ins().iadd_imm(i, 1);
        b.ins().jump(outer, &[i_next.into()]);
        b.switch_to_block(done);
        Ok(out)
    }
    fn step(&mut self, step: &Step) -> Result<Value> {
        self.emit_step(step, &[])
    }

    fn emit_step(&mut self, step: &Step, prior: &[Step]) -> Result<Value> {
        match step {
            Step::Call(helper, args) => {
                let args = args.iter().map(|&a| self.arg(a)).collect::<Vec<_>>();
                if matches!(helper, Helper::Stdout | Helper::StdoutWord) {
                    let status = self.raw(*helper, &args)?;
                    self.reject(status, self.failure);
                    Ok(status)
                } else if matches!(
                    helper,
                    Helper::Length
                        | Helper::TextLength
                        | Helper::JoinedTextLength
                        | Helper::LineLength
                ) {
                    self.raw(*helper, &args)
                } else {
                    self.handle(*helper, &args)
                }
            }
            Step::UnsignedPosition(ordinal) => {
                let value = self.arg(*ordinal);
                // The host accepts signed words. An oversized unsigned operand
                // must never wrap and acquire a valid from-end interpretation.
                let too_large = self.b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThan,
                    value,
                    mech_core::PORTABLE_SELECTOR_INDEX_MAX as i64,
                );
                let invalid = self.b.ins().iconst(types::I64, 0);
                Ok(self.b.ins().select(too_large, invalid, value))
            }
            Step::FromEnd(words, distance) => {
                let words = self.arg(*words);
                let len = self.raw(Helper::Length, &[words])?;
                let offset = self.arg(Arg::Literal(distance - 1));
                // An out-of-bounds negative index becomes zero and the ordinary
                // scalar-access helper reports its normal invalid-position error.
                let (position, underflow) = self.b.ins().usub_overflow(len, offset);
                let zero = self.b.ins().iconst(types::I64, 0);
                Ok(self.b.ins().select(underflow, zero, position))
            }
            Step::SelectorRange { args, length } => {
                let args = args.map(|a| self.arg(a));
                let out = self.handle(Helper::SelectorRange, &args)?;
                if let Some(expected) = length {
                    let actual = self.raw(Helper::Length, &[out])?;
                    let wrong_shape =
                        self.b
                            .ins()
                            .icmp_imm(IntCC::NotEqual, actual, *expected as i64);
                    self.reject(wrong_shape, self.failure);
                }
                Ok(out)
            }
            Step::LiteralText(text) => {
                let bytes = self.static_data(text.as_bytes().to_vec(), 1)?;
                let len = self.arg(Arg::Literal(text.len() as u64));
                self.handle(Helper::LiteralText, &[bytes, len])
            }
            Step::MapGraphemes { text, map, joined } => {
                self.map_graphemes(*text, map, joined.as_ref())
            }
            Step::MappedAdjacent { text, map, joined, table, comparison } => {
                self.mapped_adjacent(*text, map, joined, table, *comparison)
            }
            Step::FilterRange(range) => self.word_range(range),
            Step::JoinedFirstPosition { text, probes } => {
                let text = self.arg(*text);
                let length = self.arg(Arg::Literal(probes.len() as u64));
                let address = self.static_data(probes.to_vec(), 1)?;
                self.handle(Helper::JoinedFirstPosition, &[text, address, length])
            }
            Step::SquareCount { text, needle } => self.square_count(*text, *needle),
            Step::PackShiftedRows { text, needle } => {
                self.pack_rows(*text, *needle, Helper::PackShiftedRows)
            }
            Step::RotatedSquareCount(grid) => self.call_packed_grid(*grid),
            Step::SelectedFirst(summary) => {
                let ptr = self.arg(*summary);
                let count = self.b.ins().load(types::I64, MemFlags::trusted(), ptr, 0);
                let empty = self.b.ins().icmp_imm(IntCC::Equal, count, 0);
                self.reject(empty, self.failure);
                Ok(self.b.ins().load(types::I64, MemFlags::trusted(), ptr, 8))
            }
            Step::AdjacentCount {
                words,
                length,
                comparison,
            } => {
                let words = self.arg(*words);
                let length = self.arg(*length);
                self.adjacent_words(words, length, *comparison).map(|(count, _)| count)
            }
            Step::U64Range(first, last) => {
                let first = self.arg(*first);
                let last = self.arg(*last);
                // The canonical snapshot range validates space for both inputs
                // and all result drafts, even if the host stores compact words.
                const MAX_COUNT: usize = (isize::MAX as usize)
                    / std::mem::size_of::<mech_core::snapshot::ValueDataDraft>()
                    - 2;
                let distance = self.b.ins().isub(last, first);
                let too_wide = self.b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThanOrEqual,
                    distance,
                    MAX_COUNT as i64,
                );
                self.reject(too_wide, self.failure);
                self.handle(Helper::Range, &[first, last])
            }
            Step::Table(columns) => {
                let handles = columns.iter().map(|&a| self.arg(a)).collect::<Vec<_>>();
                let (ptr, len) = self.array(&handles)?;
                self.handle(Helper::Table, &[ptr, len])
            }
            Step::Sort(table, keys, ends) => {
                let table = self.arg(*table);
                let words = keys
                    .iter()
                    .map(|&k| self.arg(Arg::Literal(k)))
                    .collect::<Vec<_>>();
                let (ptr, len) = self.array(&words)?;
                if let Some(ends) = ends {
                    let first = self.arg(Arg::Literal(ends.first));
                    let last = self.arg(Arg::Literal(ends.last));
                    self.handle(Helper::SortEnds, &[table, ptr, len, first, last])
                } else {
                    self.handle(Helper::Sort, &[table, ptr, len])
                }
            }
            Step::WordSlice { words, first, last } => {
                let words = self.arg(*words);
                let first = self.b.ins().iconst(types::I64, *first);
                let last = self.b.ins().iconst(types::I64, *last);
                self.handle(Helper::WordSlice, &[words, first, last])
            }
            Step::LoadWord { slice, byte_offset } => {
                let base = self.arg(*slice);
                Ok(self
                    .b
                    .ins()
                    .load(types::I64, MemFlags::new(), base, *byte_offset))
            }
            Step::At(words, i) => {
                let words = self.arg(*words);
                let i = self.arg(*i);
                let slot = self.b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    8,
                    3,
                ));
                let ptr = self.b.ins().stack_addr(types::I64, slot, 0);
                let status = self.raw(Helper::At, &[words, i, ptr])?;
                self.reject(status, self.failure);
                Ok(self.b.ins().stack_load(types::I64, slot, 0))
            }
            Step::Counts { keys, probes } => {
                let covered = count_domain::covers(prior, *keys, *probes);
                let keys = self.arg(*keys);
                let probes = self.arg(*probes);
                self.counts(keys, probes, covered)
            }
            Step::DecimalHistogram { text, ranks } => self.decimal_histogram(*text, *ranks),
            Step::Alias(value) => Ok(self.arg(*value)),
            Step::HistogramColumn { histogram, offset } => {
                let first_column = self.arg(*histogram);
                Ok(self.b.ins().iadd_imm(first_column, i64::from(*offset)))
            }
            Step::Arithmetic(op, a, b) => {
                let a = self.arg(*a);
                let b = self.arg(*b);
                let (value, overflow) = match op {
                    NativeScalarOp::U64Add => self.b.ins().uadd_overflow(a, b),
                    NativeScalarOp::U64Sub => self.b.ins().usub_overflow(a, b),
                    NativeScalarOp::U64Mul => self.b.ins().umul_overflow(a, b),
                    _ => return Err(backend("unsupported thin arithmetic")),
                };
                self.reject(overflow, self.overflow);
                Ok(value)
            }
        }
    }
}

pub(super) enum Program<'a> {
    Linear {
        steps: &'a [Step],
        inline_histogram: bool,
    },
    Control {
        plan: &'a mech_engine::native_artifact::NativeProgramArtifactPlan,
        input: mech_engine::native_artifact::NativeMatchValue,
        result: Option<mech_engine::native_artifact::NativeMatchValue>,
        max_stack_bytes: u64,
        recursive_entries: &'a [Option<FuncId>],
    },
}

pub(super) struct Emission {
    pub entry: FuncId,
    pub value_slots: usize,
    pub output_lines: usize,
    pub text_builders: usize,
    pub direct_line: bool,
}

pub(super) fn define(
    module: &mut dyn Module,
    ctx: &mut Context,
    program: Program<'_>,
    packed_grid: Option<FuncId>,
) -> Result<Emission> {
    if module.target_config().pointer_type() != types::I64 {
        return Err(backend("thin entry requires 64-bit pointers"));
    }
    let direct_line = matches!(&program, Program::Control { plan, result, .. }
        if result.is_some() || plan.effects().len() == 1);
    ctx.func
        .signature
        .params
        .resize(if direct_line { 2 } else { 1 }, AbiParam::new(types::I64));
    ctx.func.signature.returns.push(AbiParam::new(types::I32));
    let symbol = if direct_line {
        "mech_standalone_line_entry"
    } else {
        "mech_standalone_entry"
    };
    let id = module
        .declare_function(symbol, Linkage::Export, &ctx.func.signature)
        .map_err(backend)?;
    let mut bc = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut bc);
    let entry = b.create_block();
    let failure = b.create_block();
    let overflow = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let context = b.block_params(entry)[0];
    let line = direct_line.then(|| b.block_params(entry)[1]);
    // The histogram helper consumes its counters before returning a result
    // handle. Sequential histogram sites can use the same private slot.
    let decimal_counters = matches!(
        &program,
        Program::Linear { inline_histogram: true, .. }
    ).then(|| {
        b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            decimal_histogram::COUNTER_BYTES,
            4,
        ))
    });
    let mut body = Body {
        b,
        module,
        imports: BTreeMap::new(),
        values: Vec::new(),
        value_slots: 0,
        output_lines: 0,
        text_builders: 0,
        ctx: Some(context),
        failure,
        overflow,
        packed_grid,
        decimal_counters,
    };
    match program {
        Program::Linear { steps, .. } => {
            body.values.reserve_exact(steps.len());
            let program = steps;
            let mut steps = program.iter().peekable();
            while let Some(step) = steps.next() {
                if let Step::JoinedFirstPosition { text, probes } = step
                    && matches!(steps.peek(), Some(Step::Call(Helper::JoinedTextLength, args))
                        if args.as_slice() == [*text])
                {
                    // Both adjacent observations are private views of the
                    // same joined text. Preserve their register numbers.
                    let (position, length) = body.joined_text_metrics(*text, probes)?;
                    body.values.extend([position, length]);
                    steps.next();
                } else {
                    let value = body.emit_step(step, &program[..body.values.len()])?;
                    body.values.push(value);
                }
            }
        }
        Program::Control { plan, input, result, max_stack_bytes, recursive_entries } => {
            flow::emit(&mut body, plan, input, result, max_stack_bytes, recursive_entries, line)?
        }
    }
    let mut b = body.b;
    let ok = b.ins().iconst(types::I32, 0);
    b.ins().return_(&[ok]);
    for (block, status) in [(failure, 1), (overflow, 2)] {
        b.switch_to_block(block);
        let status = b.ins().iconst(types::I32, status);
        b.ins().return_(&[status]);
    }
    b.seal_all_blocks();
    b.finalize();
    Ok(Emission {
        entry: id,
        value_slots: body.value_slots,
        output_lines: body.output_lines,
        text_builders: body.text_builders,
        direct_line,
    })
}

/// Emit a checked packed entry for a host that owns the validated input and
/// output transaction. Its only memory accesses are in the pinned buffers.
pub(super) fn define_grid<M: Module>(
    module: &mut M,
    ctx: &mut Context,
    rotated: bool,
) -> Result<FuncId> {
    ctx.func
        .signature
        .params
        .resize(2, AbiParam::new(types::I64));
    ctx.func.signature.returns.push(AbiParam::new(types::I64));
    let name = if rotated { "mech_rotated_grid" } else { "mech_aligned_grid" };
    let id = module
        .declare_function(name, Linkage::Local, &ctx.func.signature)
        .map_err(backend)?;
    let mut builder_ctx = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut builder_ctx);
    let entry = b.create_block();
    let overflow = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [grid, output] = b.block_params(entry) else {
        unreachable!()
    };
    let (grid, output) = (*grid, *output);
    let mut body = Body {
        b,
        module,
        imports: BTreeMap::new(),
        values: vec![grid],
        value_slots: 0,
        output_lines: 0,
        text_builders: 0,
        ctx: Some(grid),
        failure: overflow,
        overflow,
        packed_grid: None,
        decimal_counters: None,
    };
    let grid = Arg::Register(0);
    let answer = if rotated {
        body.rotated_square_count(grid)
    } else {
        body.aligned_packed_count(grid)
    };
    let mut b = body.b;
    b.ins().store(MemFlags::trusted(), answer, output, 0);
    let ok = b.ins().iconst(types::I64, 0);
    b.ins().return_(&[ok]);
    b.switch_to_block(overflow);
    let bad = b.ins().iconst(types::I64, 1);
    b.ins().return_(&[bad]);
    b.seal_all_blocks();
    b.finalize();
    Ok(id)
}
