//! Emit a context-free entry for checked byte projections with one word output.
use super::range::ADJACENT_POSITION_LIMIT;
use super::{Arg, Body, Helper, Result, Step};
use crate::native_artifact::compiler::{backend, compiled_stack_bytes};
use crate::native_artifact::program::thin::{AdjacentByteTable, ThinByteEntry};
use cranelift_codegen::{
    ir::{AbiParam, InstBuilder, StackSlotData, StackSlotKind, condcodes::IntCC, types},
    isa::CallConv,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{Linkage, Module};
use cranelift_object::ObjectModule;
use mech_engine::native_artifact::NativeScalarOp;
use mech_engine::resident::collection_reductions::WordComparison;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
enum Projection<'a> {
    Adjacent {
        table: &'a AdjacentByteTable,
        map: &'a [(Box<str>, u64)],
        comparison: WordComparison,
    },
    JoinedText(&'a [u8]),
}

#[derive(Clone, Copy)]
struct Bounds {
    low: u64,
    high: u64,
}

impl Bounds {
    const FULL: Self = Self {
        low: 0,
        high: u64::MAX,
    };

    fn of(argument: Arg, words: &[Self]) -> Self {
        match argument {
            Arg::Literal(n) => Self { low: n, high: n },
            Arg::Register(index) => words[index],
        }
    }

    fn arithmetic(self, op: NativeScalarOp, right: Self) -> Option<Self> {
        match op {
            NativeScalarOp::U64Add => {
                let high = self.high.checked_add(right.high)?;
                Some(Self {
                    low: self.low + right.low,
                    high,
                })
            }
            NativeScalarOp::U64Sub if self.low >= right.high => Some(Self {
                low: self.low - right.high,
                high: self.high - right.low,
            }),
            NativeScalarOp::U64Mul => {
                let high = self.high.checked_mul(right.high)?;
                Some(Self {
                    low: self.low * right.low,
                    high,
                })
            }
            _ => None,
        }
    }
}

/// Encode a 32-byte lookup window. Zero represents no probe, and the
/// largest nonzero rank represents the first probe in the source order.
fn packed_probe_order(probes: &[u8]) -> Option<[u8; 33]> {
    let low = probes.iter().copied().min()?;
    let high = probes.iter().copied().max()?;
    let count = u8::try_from(probes.len()).ok()?;
    if high - low >= 32 {
        return None;
    }
    let mut table = [0; 33];
    table[0] = low;
    for (index, &probe) in probes.iter().enumerate().rev() {
        table[1 + usize::from(probe - low)] = count - index as u8;
    }
    Some(table)
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::thin) enum Scan {
    Fast { read_only: bool },
    JoinedLines,
}

pub(in crate::native_artifact::program::thin) struct WordProgram<'a> {
    projection: Projection<'a>,
    rest: &'a [Step],
    result: Arg,
}

impl<'a> WordProgram<'a> {
    pub(in crate::native_artifact::program::thin) fn supports_abi(module: &dyn Module) -> bool {
        // The paired word return follows the C layout on these conventions.
        matches!(
            module.target_config().default_call_conv,
            CallConv::SystemV | CallConv::AppleAarch64
        )
    }

    pub(in crate::native_artifact::program::thin) fn needs_joined_retry(&self) -> bool {
        matches!(self.projection, Projection::Adjacent { .. })
    }

    pub(in crate::native_artifact::program::thin) fn derive(steps: &'a [Step]) -> Option<Self> {
        let [
            Step::Call(read @ (Helper::Stdin | Helper::StdinBytes), arguments),
            operations @ ..,
            Step::Call(Helper::StdoutWord, write),
        ] = steps
        else {
            return None;
        };
        let [result] = write.as_slice() else {
            return None;
        };
        if !arguments.is_empty() {
            return None;
        }
        let stdin = Arg::Register(0);
        let (projection, rest, joined_sites) = match operations {
            [
                Step::MappedAdjacent {
                    text,
                    table,
                    map,
                    comparison,
                    ..
                },
                rest @ ..,
            ] if *text == stdin && *read == Helper::StdinBytes => (
                Projection::Adjacent {
                    table,
                    map,
                    comparison: *comparison,
                },
                rest,
                None,
            ),
            _ => {
                let (first, probes) = operations.iter().enumerate().find_map(
                    |(index, operation)| match operation {
                        Step::JoinedFirstPosition { text, probes } if *text == stdin => {
                            Some((index, probes))
                        }
                        _ => None,
                    },
                )?;
                let length = operations.iter().position(|operation| {
                    matches!(operation, Step::Call(Helper::JoinedTextLength, args)
                        if args.as_slice() == [stdin])
                })?;
                // Both queries use the same line join. Do that work at
                // the first query, where the source was already needed.
                if first.min(length) != 0 {
                    return None;
                }
                (
                    Projection::JoinedText(probes),
                    operations,
                    Some([first, length]),
                )
            }
        };
        // Index zero is the consumed stdin observation. An adjacent
        // projection also reserves index one for its three-field result.
        // Neither index is a scalar in the following arithmetic.
        let adjacent = matches!(projection, Projection::Adjacent { .. });
        let first_scalar = if adjacent { 2 } else { 1 };
        let word = |argument: Arg, end: usize| match argument {
            Arg::Literal(_) => true,
            Arg::Register(index) => (first_scalar..end).contains(&index),
        };
        let start = steps.len() - 1 - rest.len();
        // Only these total register reads and checked scalar operations can
        // follow the projection. Both scans finish validation before using
        // the projected fields or evaluating the resulting word.
        for (offset, step) in rest.iter().enumerate() {
            if joined_sites.is_some_and(|sites| sites.contains(&offset)) {
                continue;
            }
            let index = start + offset;
            match *step {
                Step::LoadWord {
                    slice: Arg::Register(1),
                    byte_offset: 0 | 8 | 16,
                } if adjacent => {}
                Step::Alias(arg) if word(arg, index) => {}
                Step::Arithmetic(_, a, b) if word(a, index) && word(b, index) => {}
                _ => return None,
            }
        }
        word(*result, steps.len() - 1).then_some(Self {
            projection,
            rest,
            result: *result,
        })
    }

    pub(in crate::native_artifact::program::thin) fn emit(
        &self,
        module: &mut dyn Module,
        ctx: &mut cranelift_codegen::Context,
        scan: Scan,
    ) -> Result<cranelift_module::FuncId> {
        ctx.func
            .signature
            .params
            .resize(2, AbiParam::new(types::I64));
        ctx.func
            .signature
            .returns
            .resize(2, AbiParam::new(types::I64));
        let name = match scan {
            Scan::Fast { .. } => "mech_standalone_byte_entry",
            Scan::JoinedLines => "mech_standalone_byte_retry",
        };
        let id = module
            .declare_function(name, Linkage::Export, &ctx.func.signature)
            .map_err(backend)?;
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let entry = b.create_block();
        let (failure, overflow) = (b.create_block(), b.create_block());
        b.set_cold_block(failure);
        b.set_cold_block(overflow);
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [bytes, length] = b
            .block_params(entry)
            .try_into()
            .expect("two byte entry parameters");
        let zero = b.ins().iconst(types::I64, 0);
        let mut body = Body {
            b,
            module,
            imports: BTreeMap::new(),
            values: vec![zero],
            value_slots: 0,
            output_lines: 0,
            text_builders: 0,
            ctx: None,
            failure,
            overflow,
            packed_grid: None,
            decimal_counters: None,
        };
        let missing_key = matches!(scan, Scan::JoinedLines).then(|| {
            let block = body.b.create_block();
            body.b.set_cold_block(block);
            block
        });
        let mut bounds = vec![Bounds::FULL];
        let mut adjacent_fields = None;
        let mut joined_fields = None;
        match self.projection {
            Projection::Adjacent {
                table,
                map,
                comparison,
            } => {
                let [extent, count, last] = if let Some(missing_key) = missing_key {
                    let fields = body.scan_joined_adjacent(
                        [bytes, length],
                        map,
                        table,
                        comparison,
                        missing_key,
                    )?;
                    let outside = body.b.ins().icmp_imm(
                        IntCC::UnsignedGreaterThan,
                        fields[0],
                        ADJACENT_POSITION_LIMIT as i64,
                    );
                    body.reject(outside, failure);
                    fields
                } else {
                    body.scan_mapped_adjacent(bytes, length, table, comparison, failure)?
                };
                body.values.push(zero);
                bounds.push(Bounds::FULL);
                // Both scans bound the extent. Each mapped byte contributes
                // at most one adjacent comparison.
                adjacent_fields = Some([
                    (
                        extent,
                        Bounds {
                            low: 1,
                            high: ADJACENT_POSITION_LIMIT,
                        },
                    ),
                    (
                        count,
                        Bounds {
                            low: 0,
                            high: ADJACENT_POSITION_LIMIT - 1,
                        },
                    ),
                    (
                        last,
                        Bounds {
                            low: 0,
                            high: u64::from(u8::MAX),
                        },
                    ),
                ]);
            }
            Projection::JoinedText(probes) => {
                let probes_len = probes.len();
                let count = body.arg(Arg::Literal(probes_len as u64));
                let mut data = probes.to_vec();
                let read_only = matches!(scan, Scan::Fast { read_only: true });
                let symbol = if read_only {
                    "mech_thin_captured_joined_input_metrics"
                } else if cfg!(target_arch = "aarch64")
                    && let Some(table) = packed_probe_order(probes)
                {
                    data.extend(table);
                    "mech_thin_ranked_input_metrics"
                } else {
                    "mech_thin_joined_input_metrics"
                };
                let probes = body.static_data(data, 1)?;
                let mut signature = body.module.make_signature();
                signature
                    .params
                    .resize(if read_only { 5 } else { 4 }, AbiParam::new(types::I64));
                signature
                    .returns
                    .resize(if read_only { 1 } else { 2 }, AbiParam::new(types::I64));
                let helper = body
                    .module
                    .declare_function(symbol, Linkage::Import, &signature)
                    .map_err(backend)?;
                let helper = body.module.declare_func_in_func(helper, body.b.func);
                let [first, length_or_error] = if read_only {
                    // The captured input belongs to the transaction. The
                    // helper writes its second result into our own frame.
                    let slot = body.b.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        8,
                        3,
                    ));
                    let output = body.b.ins().stack_addr(types::I64, slot, 0);
                    let call = body
                        .b
                        .ins()
                        .call(helper, &[bytes, length, probes, count, output]);
                    let first = body.b.inst_results(call)[0];
                    [first, body.b.ins().stack_load(types::I64, slot, 0)]
                } else {
                    // The standalone host may reuse its private input buffer
                    // to join lines after the last source read.
                    let call = body.b.ins().call(helper, &[bytes, length, probes, count]);
                    body.b
                        .inst_results(call)
                        .try_into()
                        .expect("two joined byte metric results")
                };
                let good = body.b.create_block();
                let bad = body.b.create_block();
                body.b.set_cold_block(bad);
                body.b.ins().brif(first, good, &[], bad, &[]);
                body.b.switch_to_block(bad);
                body.b.ins().return_(&[length_or_error, zero]);
                body.b.switch_to_block(good);
                joined_fields = Some([
                    (
                        first,
                        Bounds {
                            low: 1,
                            high: probes_len as u64 + 1,
                        },
                    ),
                    (
                        length_or_error,
                        Bounds {
                            low: 0,
                            high: isize::MAX as u64,
                        },
                    ),
                ]);
            }
        }
        for step in self.rest {
            let (word, range) = match *step {
                Step::LoadWord { byte_offset, .. } => {
                    adjacent_fields.expect("checked adjacent field")[(byte_offset / 8) as usize]
                }
                Step::JoinedFirstPosition { .. } => joined_fields.expect("checked joined field")[0],
                Step::Call(Helper::JoinedTextLength, _) => {
                    joined_fields.expect("checked joined field")[1]
                }
                Step::Alias(argument) => (body.arg(argument), Bounds::of(argument, &bounds)),
                Step::Arithmetic(op, left, right) => {
                    let range =
                        Bounds::of(left, &bounds).arithmetic(op, Bounds::of(right, &bounds));
                    if let Some(range) = range {
                        let (left, right) = (body.arg(left), body.arg(right));
                        let word = match op {
                            NativeScalarOp::U64Add => body.b.ins().iadd(left, right),
                            NativeScalarOp::U64Sub => body.b.ins().isub(left, right),
                            NativeScalarOp::U64Mul => body.b.ins().imul(left, right),
                            _ => return Err(backend("unsupported thin byte arithmetic")),
                        };
                        (word, range)
                    } else {
                        (body.step(step)?, Bounds::FULL)
                    }
                }
                _ => return Err(backend("unsupported thin byte operation")),
            };
            body.values.push(word);
            bounds.push(range);
        }
        let word = body.arg(self.result);
        let mut b = body.b;
        b.ins().return_(&[zero, word]);
        if let Some(block) = missing_key {
            b.switch_to_block(block);
            // The host validates UTF-8 before reporting the map failure.
            let status = b.ins().iconst(types::I64, 6);
            b.ins().return_(&[status, zero]);
        }
        let failure_status = match scan {
            Scan::Fast { .. } => 1,
            Scan::JoinedLines => 3,
        };
        for (block, status) in [(failure, failure_status), (overflow, 2)] {
            b.switch_to_block(block);
            let status = b.ins().iconst(types::I64, status);
            b.ins().return_(&[status, zero]);
        }
        b.seal_all_blocks();
        b.finalize();
        Ok(id)
    }

    pub(in crate::native_artifact::program::thin) fn define(
        &self,
        module: &mut dyn Module,
        scan: Scan,
    ) -> Result<(cranelift_module::FuncId, u64, u64)> {
        let mut ctx = module.make_context();
        let id = self.emit(module, &mut ctx, scan)?;
        module.define_function(id, &mut ctx).map_err(backend)?;
        let code = ctx
            .compiled_code()
            .ok_or_else(|| backend("thin byte entry has no machine code"))?;
        Ok((
            id,
            compiled_stack_bytes(&code.buffer)?,
            u64::from(code.code_info().total_size),
        ))
    }
}

pub(in crate::native_artifact::program::thin) fn define(
    module: &mut ObjectModule,
    steps: &[Step],
) -> Result<Option<(ThinByteEntry, u64, u64)>> {
    if !WordProgram::supports_abi(module) {
        return Ok(None);
    }
    let Some(program) = WordProgram::derive(steps) else {
        return Ok(None);
    };
    let (_, stack, code) = program.define(module, Scan::Fast { read_only: false })?;
    if program.needs_joined_retry() {
        // These entries run separately, with their own frames. Keep the
        // single-line scan free from the retry's register and layout costs.
        let (_, retry_stack, retry_code) = program.define(module, Scan::JoinedLines)?;
        let total_code = code
            .checked_add(retry_code)
            .ok_or_else(|| backend("thin byte entry code size overflows"))?;
        Ok(Some((
            ThinByteEntry::CanMiss,
            stack.max(retry_stack),
            total_code,
        )))
    } else {
        Ok(Some((ThinByteEntry::Complete, stack, code)))
    }
}
