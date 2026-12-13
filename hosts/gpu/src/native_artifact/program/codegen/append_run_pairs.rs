//! Pair two checked visits of the proved scalar append run.
use super::{Compare, Step, Trace, Window, Word, block, mapped, trace::Walk};
use cranelift_codegen::Context;
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{
    Block, BlockArg, Endianness, Inst, InstBuilder, InstructionData as Data, MemFlags, Opcode,
    Value, ValueDef, types,
};
use std::collections::BTreeMap;

const BYTE_LITERAL_COUNT: i64 = 1_i64 << u8::BITS;

#[derive(Clone, Copy, Default)]
pub(super) struct Options {
    pub output_capacity_words: Option<[usize; 2]>,
    pub allow_biased_costs: bool,
    pub rebase_costs: bool,
    pub check_literal_bytes: bool,
    pub limit_literal_span: bool,
    pub group_four: bool,
    pub fuse_scalar_byte_guard: bool,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::native_artifact) struct PacketSpans {
    pub output: [usize; 2],
    pub cache: [usize; 2],
    pub literals: usize,
    pub literal_bytes: i64,
}

impl PacketSpans {
    pub(in crate::native_artifact) fn guard(
        self,
        b: &mut FuncCursor<'_>,
        bases: [Value; 3],
        output_capacity: Value,
        cache_length: Value,
    ) -> Value {
        let unused = b.ins().iconst(types::I64, 0);
        separate(b, bases, [output_capacity, cache_length, unused], Some(self.literal_bytes))
    }
}

#[derive(Clone, Copy)]
pub(super) struct ScalarBytes {
    pub header: Value,
    pub literal_guard: Compare,
    pub mask: i64,
    limit: Word,
    required: i64,
}

impl ScalarBytes {
    pub(super) fn admit(
        self,
        b: &mut FuncCursor<'_>,
        descriptors: &BTreeMap<Value, Value>,
    ) -> Value {
        let available = bound(b, self.limit, descriptors);
        b.ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, available, self.required)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pair {
    cache: Value,
    literals: Value,
    literal_limit: Word,
    literal_bias: i64,
    lookup_bias_bytes: Option<i64>,
    check_literal_bytes: bool,
    pub(super) scalar_bytes: Option<ScalarBytes>,
    literal_prefix_bytes: Option<i64>,
    group_four: bool,
    output: Value,
    pub(super) packet_spans: Option<PacketSpans>,
    selector_bits: u32,
    item_shift: u32,
    item_tag: u64,
    header_flags: MemFlags,
    cost_flags: MemFlags,
    output_flags: MemFlags,
}

fn unsigned_32_load(walk: &Walk<'_>, inst: Inst) -> Option<(Value, MemFlags, Value)> {
    let f = walk.function;
    let result = f.dfg.first_result(inst);
    let Data::Load {
        opcode: Opcode::Uload32,
        arg,
        flags,
        offset,
    } = f.dfg.insts[inst]
    else {
        return None;
    };
    (i32::from(offset) == 0
        && f.dfg.value_type(result) == types::I64
        && flags.endianness(Endianness::Little) == Endianness::Little)
        .then_some((walk.value(arg), flags, result))
}

fn constant(walk: &Walk<'_>, value: Value) -> Option<i64> {
    if let Word::Imm(value) = walk.word(value) {
        return Some(value);
    }
    let Data::BinaryImm64 {
        opcode: Opcode::BandImm,
        arg,
        imm,
    } = *walk.result(value)?
    else {
        return None;
    };
    let Word::Imm(value) = walk.word(arg) else {
        return None;
    };
    Some(value & i64::from(imm))
}

fn constant_binary(walk: &Walk<'_>, result: Value, opcode: Opcode) -> Option<(Value, i64)> {
    if let Data::BinaryImm64 {
        opcode: immediate,
        arg,
        imm,
    } = *walk.result(result)?
    {
        return matches!(
            (opcode, immediate),
            (Opcode::Band, Opcode::BandImm)
                | (Opcode::Bor, Opcode::BorImm)
                | (Opcode::Ushr, Opcode::UshrImm)
                | (Opcode::Ishl, Opcode::IshlImm)
        )
        .then_some((walk.value(arg), imm.into()));
    }
    let [left, right] = walk.pair(result, opcode)?;
    if let Some(value) = constant(walk, right) {
        Some((left, value))
    } else if matches!(opcode, Opcode::Band | Opcode::Bor) {
        Some((right, constant(walk, left)?))
    } else {
        None
    }
}

fn masked_word(walk: &Walk<'_>, value: Value) -> Option<Value> {
    let (source, mask) = constant_binary(walk, value, Opcode::Band)?;
    (mask == i64::from(u32::MAX)).then_some(source)
}

impl Pair {
    pub(super) fn derive(
        context: &Context,
        trace: &Trace,
        params: &[Value],
        options: Options,
    ) -> Result<Self, &'static str> {
        let window = trace.window.ok_or("missing readable window")?;
        // The trace's operand bindings are the values on the empty edge.
        // Interpret the original instructions with exactly those bindings.
        let f = &context.func;
        let aliases = trace
            .steps
            .iter()
            .filter_map(|step| match step {
                Step::Copy { inst, args } => Some(f.dfg.inst_args(*inst).iter().copied().zip(args)),
                Step::Guard(_) => None,
            })
            .flatten()
            .map(|(value, &selected)| (f.dfg.resolve_aliases(value), selected))
            .collect();
        let walk = Walk {
            function: f,
            aliases,
        };
        let mut loads = trace.steps.iter().filter_map(|step| match step {
            Step::Copy { inst, .. } if matches!(f.dfg.insts[*inst], Data::Load { .. }) => {
                Some(*inst)
            }
            _ => None,
        });
        let (cache_addr, header_flags, header) = loads
            .next()
            .and_then(|load| unsigned_32_load(&walk, load))
            .ok_or("unsupported header load")?;
        let (cost_addr, cost_flags, cost) = loads
            .next()
            .and_then(|load| unsigned_32_load(&walk, load))
            .ok_or("unsupported cost load")?;
        let previous = f
            .dfg
            .first_result(loads.next().ok_or("missing previous word load")?);
        if loads.next().is_some() || previous != trace.previous {
            return Err("extra read or different previous word");
        }

        let (cache, cache_cursor, -1) = walk
            .scaled_address(cache_addr, 4)
            .ok_or("unsupported header address")?
        else {
            return Err("cache ordinal is not cursor minus one");
        };
        let (literals, literal, literal_bias) = walk
            .scaled_address(cost_addr, 4)
            .ok_or("unsupported cost address")?;
        if literal_bias != 0 && !options.allow_biased_costs {
            return Err("cost ordinal has an offset");
        }
        let (packed, bits) =
            constant_binary(&walk, literal, Opcode::Ushr).ok_or("missing literal extraction")?;
        let selector_bits = u32::try_from(bits & 63)
            .ok()
            .filter(|bits| (1..32).contains(bits))
            .ok_or("invalid selector width")?;
        let (selector_source, mask) =
            constant_binary(&walk, trace.selector, Opcode::Band).ok_or("missing selector mask")?;
        if cache_cursor != params[window.cursor]
            || packed != header
            || selector_source != header
            || mask != (1_i64 << selector_bits) - 1
        {
            return Err("header cursor or selector differs");
        }

        let Compare {
            cc: IntCC::UnsignedLessThan,
            left: Word::Value(checked_literal),
            right: literal_limit,
        } = trace
            .steps
            .iter()
            .find_map(|step| match step {
                Step::Guard(check)
                    if *check != window.cache_guard && *check != window.previous_guard =>
                {
                    matches!(check.left, Word::Value(value)
                        if walk.addend(value) == (literal, literal_bias))
                    .then_some(*check)
                }
                _ => None,
            })
            .ok_or("missing literal bound")?
        else {
            return Err("literal guard sense differs");
        };
        let literal_guard = Compare::new(
            IntCC::UnsignedLessThan,
            Word::Value(checked_literal),
            literal_limit,
        );
        let count_guard = Compare::new(
            IntCC::NotEqual,
            Word::Value(params[window.count]),
            Word::Imm(0),
        );
        if trace.steps.iter().any(|step| {
            matches!(step, Step::Guard(check)
                if *check != count_guard && *check != window.cache_guard
                    && *check != window.previous_guard && *check != literal_guard)
        }) {
            return Err("an additional guard is required");
        }

        let [low, high] = walk
            .pair(trace.stored, Opcode::Bor)
            .ok_or("append word does not combine item and cost")?;
        let (item, shift) =
            constant_binary(&walk, high, Opcode::Ishl).ok_or("missing item placement")?;
        if shift & 63 != 32 {
            return Err("item placement differs");
        }
        let (item_bits, item_tag) = constant_binary(
            &walk,
            masked_word(&walk, item).ok_or("item word is not masked")?,
            Opcode::Bor,
        )
        .ok_or("missing item tag")?;
        let (item_literal, item_shift) =
            constant_binary(&walk, item_bits, Opcode::Ishl).ok_or("missing item shift")?;
        let item_shift = u32::try_from(item_shift & 63)
            .ok()
            .filter(|shift| *shift <= selector_bits)
            .ok_or("item exceeds word width")?;
        let item_tag = u32::try_from(item_tag).map_err(|_| "item tag exceeds word width")?;
        if masked_word(&walk, item_literal).ok_or("missing literal word mask")? != literal {
            return Err("packed item uses a different literal");
        }

        let low = masked_word(&walk, low).ok_or("missing cost word mask")?;
        let (sum, narrow) = match *walk.result(low).ok_or("missing cost word")? {
            Data::Unary {
                opcode: Opcode::Uextend,
                arg,
            } if f.dfg.value_type(arg) == types::I32 => (arg, true),
            _ => (low, false),
        };
        let [cost_input, previous_input] = walk
            .pair(sum, Opcode::Iadd)
            .ok_or("missing wrapping cost addition")?;
        let input = |value| {
            if !narrow {
                return Some(value);
            }
            let Data::Unary {
                opcode: Opcode::Ireduce,
                arg,
            } = *walk.result(value)?
            else {
                return None;
            };
            Some(walk.value(arg))
        };
        if input(cost_input) != Some(cost)
            || input(previous_input).and_then(|word| masked_word(&walk, word)) != Some(previous)
        {
            return Err("cost sum differs");
        }
        let store = trace
            .steps
            .iter()
            .find_map(|step| match step {
                Step::Copy { inst, .. } if f.dfg.insts[*inst].opcode() == Opcode::Store => {
                    Some(*inst)
                }
                _ => None,
            })
            .ok_or("missing append store")?;
        let Data::Store {
            opcode: Opcode::Store,
            args: [_, address],
            flags: output_flags,
            offset,
        } = f.dfg.insts[store]
        else {
            return Err("append store differs");
        };
        let (output, write_length, 0) = walk
            .scaled_address(address, 8)
            .ok_or("unsupported append address")?
        else {
            return Err("append ordinal has an offset");
        };
        if i32::from(offset) != 0
            || output_flags.endianness(Endianness::Little) != Endianness::Little
            || write_length != params[window.length]
            || params.len() < 3
            || [window.count, window.cursor, window.length] != [0, 1, 2]
            || trace.next[3..]
                .iter()
                .any(|&next| next != trace.next[window.length])
            || trace.next[0] == trace.next[1]
            || trace.next[0] == trace.next[2]
            || trace.next[1] == trace.next[2]
        {
            return Err("unsupported scalar recurrence state");
        }
        // A value cloned inside the visit cannot be used by pair entry.
        let entry = f.layout.entry_block().ok_or("missing phase entry")?;
        let packet_values = f.dfg.block_params(entry);
        let packet = *packet_values.get(1).ok_or("missing phase packet")?;
        let available = |value: Value| {
            let ValueDef::Result(inst, _) = f.dfg.value_def(value) else {
                return false;
            };
            matches!(f.dfg.insts[inst], Data::Load { opcode: Opcode::Load, arg, .. } if arg == packet)
                && context
                    .domtree
                    .dominates(inst, trace.append_term, &f.layout)
        };
        if ![cache, literals, output].into_iter().all(available)
            || matches!(literal_limit, Word::Value(value) if !available(value))
        {
            return Err("packet words are unavailable at pair entry");
        }
        let lookup_bias_bytes = literal_bias
            .checked_mul(4)
            .filter(|&bytes| options.rebase_costs && bytes > 0);
        let check_literal_bytes = options.check_literal_bytes
            && selector_bits <= u32::BITS - u8::BITS
            && (literal_bias == 0 || lookup_bias_bytes.is_some());
        let literal_prefix_bytes = if options.limit_literal_span && check_literal_bytes {
            lookup_bias_bytes
                .unwrap_or(0)
                .checked_add(BYTE_LITERAL_COUNT * 4)
        } else {
            None
        };
        let entry_word = |value| {
            let inst = f.dfg.value_def(value).inst()?;
            let Data::Load { opcode: Opcode::Load, arg, offset, .. } = f.dfg.insts[inst] else {
                return None;
            };
            let offset = usize::try_from(i32::from(offset)).ok()?;
            (arg == packet && f.layout.inst_block(inst) == Some(entry) && offset % 8 == 0)
                .then_some(offset / 8)
        };
        // A caller guard covers the entire output allocation and cache
        // view. The byte-index check below restricts every cost read to
        // the same literal prefix. Refusals keep the per-run proof.
        let packet_spans = (|| {
            let output_words = options.output_capacity_words?;
            if entry_word(output)? != output_words[0] {
                return None;
            }
            let Word::Value(cache_length) = window.limit else { return None };
            Some(PacketSpans {
                output: output_words,
                cache: [entry_word(cache)?, entry_word(cache_length)?],
                literals: entry_word(literals)?,
                literal_bytes: literal_prefix_bytes?,
            })
        })();
        let scalar_bytes = if options.fuse_scalar_byte_guard && check_literal_bytes {
            literal_bias.checked_add(BYTE_LITERAL_COUNT).map(|required| ScalarBytes {
                header,
                literal_guard,
                mask: byte_selector_mask(selector_bits),
                limit: literal_limit,
                required,
            })
        } else {
            None
        };
        Ok(Self {
            cache,
            literals,
            literal_limit,
            literal_bias,
            lookup_bias_bytes,
            check_literal_bytes,
            scalar_bytes,
            literal_prefix_bytes,
            group_four: options.group_four && check_literal_bytes,
            output,
            packet_spans,
            selector_bits,
            item_shift,
            item_tag: u64::from(item_tag),
            header_flags,
            cost_flags,
            output_flags,
        })
    }

    pub(super) fn emit(
        self,
        b: &mut FuncCursor<'_>,
        window: Window,
        seed: &[Value],
        previous: Value,
        descriptors: &BTreeMap<Value, Value>,
        scalar: Block,
        scalar_args: &[BlockArg],
        stores: &mut Vec<Inst>,
    ) -> Vec<(Block, Inst)> {
        let [count, cache_cursor, length] =
            [window.count, window.cursor, window.length].map(|i| seed[i]);
        let cache = mapped(descriptors, self.cache);
        let literals = mapped(descriptors, self.literals);
        let output = mapped(descriptors, self.output);
        let literal_limit = bound(b, self.literal_limit, descriptors);
        let start = block(b.func);
        for _ in 0..4 {
            b.func.dfg.append_block_param(start, types::I64);
        }
        let load = block(b.func);
        let check_literals = block(b.func);
        let append = block(b.func);

        // The local check is the fallback when packet provenance cannot
        // establish fixed buffers and an append capacity.
        let mut valid = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 8);
        if self.packet_spans.is_none() {
            let end = b.ins().iadd(length, count);
            let separated = separate(
                b, [output, cache, literals], [end, cache_cursor, literal_limit],
                self.literal_prefix_bytes,
            );
            valid = b.ins().band(valid, separated);
        }
        let (lookup_base, lookup_limit, index_bias, valid) =
            if let Some(bytes) = self.lookup_bias_bytes {
                // A header extracts at most 31 bits, so adding a positive
                // signed bias cannot wrap. The bias must fit in the admitted
                // original cost span before the adjusted base is dereferenced.
                let fits = b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThanOrEqual,
                    literal_limit,
                    self.literal_bias,
                );
                let base = b.ins().iadd_imm(literals, bytes);
                let limit = b.ins().iadd_imm(literal_limit, -self.literal_bias);
                (base, limit, 0, b.ins().band(valid, fits))
            } else {
                (literals, literal_limit, self.literal_bias, valid)
            };
        let valid = if self.check_literal_bytes {
            let covers_bytes = b.ins().icmp_imm(
                IntCC::UnsignedGreaterThanOrEqual,
                lookup_limit,
                BYTE_LITERAL_COUNT,
            );
            b.ins().band(valid, covers_bytes)
        } else {
            valid
        };
        let mut first = Vec::from([count, cache_cursor, length, previous].map(BlockArg::Value));
        let four = self.group_four.then(|| {
            let entry = block(b.func);
            for _ in 0..4 {
                b.func.dfg.append_block_param(entry, types::I64);
            }
            let stop = b.func.dfg.append_block_param(start, types::I64);
            // Finish eight ordinary pairs before promotion. The position is
            // exactly reachable by the two-visit loop and leaves four words.
            let enough = b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 20);
            let prefix_end = b.ins().iadd_imm(count, -16);
            let one = b.ins().iconst(types::I64, 1);
            first.push(b.ins().select(enough, prefix_end, one).into());
            (entry, stop)
        });
        b.ins().brif(valid, start, &first, scalar, scalar_args);

        b.goto_bottom(start);
        let [count, cache_cursor, length, previous] =
            b.func.dfg.block_params(start)[..4].try_into().unwrap();
        let resume = [count, cache_cursor, length, previous].map(BlockArg::Value);
        if let Some((entry, stop)) = four {
            let leave = block(b.func);
            let more = b.ins().icmp(IntCC::UnsignedGreaterThan, count, stop);
            b.ins().brif(more, load, &[], leave, &[]);
            b.goto_bottom(leave);
            let prefix_finished = b.ins().icmp_imm(IntCC::NotEqual, stop, 1);
            b.ins()
                .brif(prefix_finished, entry, &resume, scalar, &resume);
        } else {
            let enough = b
                .ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 2);
            b.ins().brif(enough, load, &[], scalar, &resume);
        }

        b.goto_bottom(load);
        let next_cache = b.ins().iadd_imm(cache_cursor, -2);
        let address = indexed(b, cache, next_cache, 4);
        // The adjacent source words may start four bytes off an I64
        // boundary. The AArch64 target supports the unaligned read.
        let flags = MemFlags::new()
            .with_endianness(Endianness::Little)
            .with_trap_code(self.header_flags.trap_code());
        let packed = b.ins().load(types::I64, flags, address, 0);
        let mask = if self.check_literal_bytes {
            // Entry admits the entire byte-indexed cost span. Reject
            // selector bits and wider literal indices in the same check.
            byte_selector_mask(self.selector_bits)
        } else {
            (1_i64 << self.selector_bits) - 1
        };
        let mask = mask | (mask << 32);
        let selectors = b.ins().band_imm(packed, mask);
        let empty = b.ins().icmp_imm(IntCC::Equal, selectors, 0);
        b.ins().brif(empty, check_literals, &[], scalar, &resume);

        b.goto_bottom(check_literals);
        let first = b.ins().ushr_imm(packed, i64::from(self.selector_bits + 32));
        let second = b.ins().ushr_imm(packed, i64::from(self.selector_bits));
        let second = b
            .ins()
            .band_imm(second, i64::from(u32::MAX >> self.selector_bits));
        // Keep the original modular index arithmetic. A failed lookahead
        // returns to the same scalar visit before either append is committed.
        let first_index = b.ins().iadd_imm(first, index_bias);
        let second_index = b.ins().iadd_imm(second, index_bias);
        if self.check_literal_bytes {
            b.ins().jump(append, &[]);
        } else {
            let first_valid = b
                .ins()
                .icmp(IntCC::UnsignedLessThan, first_index, lookup_limit);
            let second_valid = b
                .ins()
                .icmp(IntCC::UnsignedLessThan, second_index, lookup_limit);
            let both = b.ins().band(first_valid, second_valid);
            b.ins().brif(both, append, &[], scalar, &resume);
        }

        b.goto_bottom(append);
        let first_addr = indexed(b, lookup_base, first_index, 4);
        let second_addr = indexed(b, lookup_base, second_index, 4);
        let first_cost = b.ins().load(types::I32, self.cost_flags, first_addr, 0);
        let second_cost = b.ins().load(types::I32, self.cost_flags, second_addr, 0);
        let previous = b.ins().ireduce(types::I32, previous);
        let first_cost = b.ins().iadd(previous, first_cost);
        let second_cost = b.ins().iadd(first_cost, second_cost);
        let first_word = self.pack(b, first, first_cost);
        let second_word = self.pack(b, second, second_cost);
        let address = indexed(b, output, length, 8);
        stores.push(b.ins().store(self.output_flags, first_word, address, 0));
        stores.push(b.ins().store(self.output_flags, second_word, address, 8));
        let next_count = b.ins().iadd_imm(count, -2);
        let next_length = b.ins().iadd_imm(length, 2);
        let mut args =
            Vec::from([next_count, next_cache, next_length, second_word].map(BlockArg::Value));
        if let Some((_, stop)) = four {
            args.push(stop.into());
        }
        let mut loops = vec![(start, b.ins().jump(start, &args))];

        if let Some((entry, _)) = four {
            let latch = self.emit_four_loop(
                b,
                entry,
                start,
                cache,
                lookup_base,
                output,
                mask,
                flags,
                stores,
            );
            loops.push((entry, latch));
        }
        loops
    }

    fn emit_four_loop(
        self,
        b: &mut FuncCursor<'_>,
        entry: Block,
        pairs: Block,
        cache: Value,
        lookup_base: Value,
        output: Value,
        mask: i64,
        flags: MemFlags,
        stores: &mut Vec<Inst>,
    ) -> Inst {
        let load = block(b.func);
        let append = block(b.func);
        b.goto_bottom(entry);
        let [count, cache_cursor, length, previous] =
            b.func.dfg.block_params(entry).try_into().unwrap();
        // A failed group returns to the existing pair loop at the same cursor.
        // Its cutoff of one keeps that loop active for the rest of this run.
        let tail = b.ins().iconst(types::I64, 1);
        let resume = [count, cache_cursor, length, previous, tail].map(BlockArg::Value);
        let enough = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 4);
        b.ins().brif(enough, load, &[], pairs, &resume);

        b.goto_bottom(load);
        let source = b.ins().iadd_imm(cache_cursor, -4);
        let address = indexed(b, cache, source, 4);
        let earlier = b.ins().load(types::I64, flags, address, 0);
        let packed = b.ins().load(types::I64, flags, address, 8);
        let bits = b.ins().bor(earlier, packed);
        let bits = b.ins().band_imm(bits, mask);
        let literals_only = b.ins().icmp_imm(IntCC::Equal, bits, 0);
        b.ins().brif(literals_only, append, &[], pairs, &resume);

        b.goto_bottom(append);
        let mut literals = [packed; 4];
        for (words, half) in [packed, earlier]
            .into_iter()
            .zip(literals.chunks_exact_mut(2))
        {
            half[0] = b.ins().ushr_imm(words, i64::from(self.selector_bits + 32));
            let lower = b.ins().ushr_imm(words, i64::from(self.selector_bits));
            half[1] = b.ins().band_imm(lower, BYTE_LITERAL_COUNT - 1);
        }
        let [first, second, third, fourth] = literals.map(|literal| {
            let address = indexed(b, lookup_base, literal, 4);
            b.ins().load(types::I32, self.cost_flags, address, 0)
        });
        let before = b.ins().ireduce(types::I32, previous);
        let first = b.ins().iadd(before, first);
        let second = b.ins().iadd(first, second);
        let final_pair = b.ins().iadd(third, fourth);
        let third = b.ins().iadd(second, third);
        let fourth = b.ins().iadd(second, final_pair);
        let costs = [first, second, third, fourth];
        let target = indexed(b, output, length, 8);
        let words = core::array::from_fn::<_, 4, _>(|index| {
            let value = self.pack(b, literals[index], costs[index]);
            stores.push(
                b.ins()
                    .store(self.output_flags, value, target, index as i32 * 8),
            );
            value
        });
        let left = b.ins().iadd_imm(count, -4);
        let length = b.ins().iadd_imm(length, 4);
        b.ins().jump(
            entry,
            &[left, source, length, words[3]].map(BlockArg::Value),
        )
    }

    fn pack(self, b: &mut FuncCursor<'_>, item: Value, cost: Value) -> Value {
        let cost = b.ins().uextend(types::I64, cost);
        let item = b.ins().ishl_imm(item, i64::from(self.item_shift + 32));
        let item = b.ins().bor_imm(item, (self.item_tag << 32) as i64);
        b.ins().bor(item, cost)
    }
}

fn byte_selector_mask(selector_bits: u32) -> i64 {
    i64::from(u32::MAX) ^ ((BYTE_LITERAL_COUNT - 1) << selector_bits)
}

fn separate(
    b: &mut FuncCursor<'_>,
    bases: [Value; 3],
    lengths: [Value; 3],
    literal_prefix_bytes: Option<i64>,
) -> Value {
    let [output, cache, literals] = bases;
    let (out_end, out_valid) = span(b, output, lengths[0], 8);
    let (cache_end, cache_valid) = span(b, cache, lengths[1], 4);
    let (lit_end, lit_valid) = if let Some(bytes) = literal_prefix_bytes {
        let end = b.ins().iadd_imm(literals, bytes);
        let ordered = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, literals, end);
        (end, ordered)
    } else {
        span(b, literals, lengths[2], 4)
    };
    let cache_clear = disjoint(b, output, out_end, cache, cache_end);
    let lit_clear = disjoint(b, output, out_end, literals, lit_end);
    let valid = b.ins().band(out_valid, cache_valid);
    let valid = b.ins().band(valid, lit_valid);
    let separated = b.ins().band(cache_clear, lit_clear);
    b.ins().band(valid, separated)
}

fn bound(b: &mut FuncCursor<'_>, word: Word, descriptors: &BTreeMap<Value, Value>) -> Value {
    match word {
        Word::Value(value) => mapped(descriptors, value),
        Word::Imm(limit) => b.ins().iconst(types::I64, limit),
    }
}

fn indexed(b: &mut FuncCursor<'_>, base: Value, index: Value, stride: i64) -> Value {
    let delta = b.ins().imul_imm(index, stride);
    b.ins().iadd(base, delta)
}

fn span(b: &mut FuncCursor<'_>, base: Value, length: Value, stride: i64) -> (Value, Value) {
    let fits = b.ins().icmp_imm(
        IntCC::UnsignedLessThanOrEqual,
        length,
        (u64::MAX / stride as u64) as i64,
    );
    let end = indexed(b, base, length, stride);
    let ordered = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, base, end);
    (end, b.ins().band(fits, ordered))
}

fn disjoint(b: &mut FuncCursor<'_>, a: Value, a_end: Value, z: Value, z_end: Value) -> Value {
    let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, a_end, z);
    let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, z_end, a);
    b.ins().bor(before, after)
}

#[cfg(all(test, feature = "jit", target_pointer_width = "64"))]
#[path = "append_run_pairs_tests.rs"]
mod tests;
