//! Join adjacent, already proved mirrored writes and inward selections.
//! The outer state is recovered exactly after every complete pair of runs.
//! A partial final span, a width change and the first copy-on-write stay checked.
use super::{
    ARRAY_OWNER, Analysis, BTreeSet, Buffers, Direction, FunctionBuilder, INDEX, InstBuilder,
    IntCC, LayoutKind, MemFlags, Op, Pattern, Run, State, Tail, Value, Word, Words, Work,
    cell_pointer, emit_span, guard_sole_owner, ordered_selection, span, types, upper_bound,
};

pub(super) fn primitive(op: Op, operands: &[Word]) -> Option<Word> {
    use Word::*;
    Some(match (op, operands) {
        (Op::U64Mul, [Width, Bits(2)] | [Bits(2), Width]) => DoubleWidth,
        (Op::U64Add, [First, DoubleWidth] | [DoubleWidth, First]) => End,
        (Op::U64Sub, [End, Bits(1)]) => Last,
        (Op::U64Lt, [Cursor, End]) | (Op::U64Gt, [End, Cursor]) => Active,
        _ => {
            if let Some((last, active_when_true)) = upper_bound(op, operands, Width) {
                WidthThrough {
                    last,
                    active_when_true,
                }
            } else {
                let (last, active_when_true) = upper_bound(op, operands, First)?;
                Through {
                    last,
                    active_when_true,
                }
            }
        }
    })
}

pub(super) struct Kernel {
    pub(super) copy_entry: usize,
    pub(super) selection_entry: usize,
    pub(super) last: u64,
    pub(super) maximum_width: u64,
    width: usize,
    comparison: IntCC,
}

pub(super) fn derive(analysis: &Analysis<'_>, tail: &Tail, runs: &[Run]) -> Vec<Run> {
    let mut result = vec![];
    let LayoutKind::Tagged(variants) = &analysis.layout.ty(tail.carrier().get()).kind else {
        return result;
    };
    for copy in runs
        .iter()
        .filter(|r| matches!(r.work, Work::Mirrored { .. }))
    {
        for selection in runs.iter().filter(|r| matches!(r.work, Work::Selection(_))) {
            for (tag, variant) in variants.iter().enumerate() {
                if variant
                    .ty
                    .as_ref()
                    .is_some_and(|p| p.words == 2 * super::ARRAY_WORDS + 2)
                    && let Some(run) = prove(analysis, tail, tag as u64, copy, selection)
                {
                    result.push(run);
                }
            }
        }
    }
    result
}

fn prove(
    analysis: &Analysis<'_>,
    tail: &Tail,
    tag: u64,
    copy: &Run,
    selection: &Run,
) -> Option<Run> {
    let carrier = tail.carrier().get();
    let ty = analysis.layout.ty(carrier);
    let LayoutKind::Tagged(variants) = &ty.kind else {
        return None;
    };
    let base = analysis.layout.slot(carrier);
    let Work::Mirrored { first, width } = copy.work else {
        return None;
    };
    let Work::Selection(ref inward) = selection.work else {
        return None;
    };
    let (first, width) = (first - base, width - base);
    let (lo, hi, comparison) = inward.adjacent(first, width)?;
    let copy_tag = copy.tag?.1;
    let select_tag = selection.tag?.1;
    let buffers = copy.buffers?;
    let reversed = selection.buffers?;
    if buffers.source != reversed.destination
        || buffers.destination != reversed.source
        || tag == copy_tag
        || tag == select_tag
        || copy_tag == select_tag
    {
        return None;
    }

    // Only the common representation is admissible. The active run proofs
    // establish the array directions, element order and exact affine limit.
    let state = |tag: u64, cursor: usize| -> Option<State> {
        let v = variants.get(tag as usize)?;
        let payload = v.ty.as_ref()?;
        let fields = payload.fields().ok()?;
        for lane in [first, width, cursor] {
            fields
                .iter()
                .any(|f| v.offset + f.offset == lane && f.ty.kind == INDEX)
                .then_some(())?;
        }
        for slot in [buffers.source, buffers.destination] {
            fields
                .iter()
                .any(|f| {
                    base + v.offset + f.offset == slot
                        && matches!(f.ty.kind, LayoutKind::Array { .. })
                })
                .then_some(())?;
        }
        Some(State {
            tag: Some(tag),
            payload: v.offset,
            payload_words: payload.words,
            buffers: None,
            cursor,
            pattern: Pattern::SpanLink { first, width },
        })
    };
    let outer = state(tag, first)?;
    let mirror = state(copy_tag, copy.cursor - base)?;
    let select = state(select_tag, selection.cursor - base)?;
    if [outer, mirror, select]
        .iter()
        .zip([2, 3, 5])
        .any(|(s, n)| s.payload_words != 2 * super::ARRAY_WORDS + n || s.payload != outer.payload)
    {
        return None;
    }
    let begin = analysis.walk(tail, outer, false, None, None)?;
    let handoff = analysis.walk(tail, mirror, false, None, None)?;
    let finish = analysis.walk(tail, select, false, None, None)?;
    let last = begin.trace.last?;
    let maximum_width = begin.trace.group?.min(last / 2);
    if maximum_width == 0
        || last > (isize::MAX / 8) as u64
        || handoff.sites[handoff.cursor_entry] != copy.entry
        || handoff.trace.guard? != copy.guard
        || finish.sites[finish.cursor_entry] != selection.entry
        || finish.trace.guard? != selection.guard
        || [&handoff, &finish]
            .iter()
            .any(|w| w.trace.group.is_some() || w.trace.last.is_some())
    {
        return None;
    }
    let mut seed = mirror.basis(ty.words);
    seed[mirror.cursor] = Word::First;
    let mut ready = select.basis(ty.words);
    ready[select.cursor] = Word::First;
    ready[lo] = Word::First;
    ready[hi] = Word::Last;
    let mut back = outer.basis(ty.words);
    back[first] = Word::Cursor;
    if begin.trace.words(tail.next())? != seed
        || handoff.trace.words(tail.next())? != ready
        || finish.trace.words(tail.next())? != back
    {
        return None;
    }

    // Check every transition separately. A temporary retain across an
    // entry would invalidate the sole-owner assumption inside the next run.
    let owners = ty
        .owners
        .iter()
        .map(|lane| base + lane)
        .collect::<BTreeSet<_>>();
    let active = [
        buffers.source + ARRAY_OWNER,
        buffers.destination + ARRAY_OWNER,
    ];
    if owners.len() != 2 || !active.iter().all(|s| owners.contains(s)) {
        return None;
    }
    let initial = active.map(|s| (s, s)).into_iter().collect();
    let mut seen = BTreeSet::new();
    for (from, to) in [(&begin, &handoff), (&handoff, &finish), (&finish, &begin)] {
        let entry = from.sites[from.cursor_entry];
        if !active
            .iter()
            .all(|&slot| analysis.owners.live_at_entry(entry, slot))
        {
            return None;
        }
        let mut sites = from.sites[from.cursor_entry..].to_vec();
        sites.push(tail.latch() as usize);
        sites.extend_from_slice(&to.sites[..to.cursor_entry]);
        analysis.prove_owners(
            &sites,
            to.sites[to.cursor_entry],
            None,
            &[],
            &owners,
            &initial,
        )?;
        seen.extend(sites);
    }
    // Include the two active arms in the escape check. Each has already
    // passed the independent write, owner and loop-carried value proofs.
    let signed = variants[select_tag as usize]
        .ty
        .as_ref()?
        .fields()
        .ok()?
        .iter()
        .find_map(|field| {
            if let LayoutKind::Array { element } = &field.ty.kind
                && let LayoutKind::Scalar { signed, .. } = element.kind
            {
                Some(signed)
            } else {
                None
            }
        })?;
    for (visit, roles, pattern) in [
        (mirror, buffers, Pattern::Mirrored { first, width }),
        (select, reversed, Pattern::Selection { signed }),
    ] {
        let state = State {
            pattern,
            buffers: Some(Buffers {
                source: roles.source - base,
                destination: roles.destination - base,
            }),
            ..visit
        };
        for arm in [true, false] {
            seen.extend(analysis.trace(tail, state, arm, None)?.sites);
        }
    }
    // The outer tag and width are invariant. Ordinary execution always
    // recomputes the projected fields through the outer cursor test before
    // either of its exits can read them.
    let guard = begin.trace.guard?;
    let test = begin.sites.iter().position(|&site| site == guard)?;
    let replayed = begin.sites.get(begin.cursor_entry..=test)?;
    if !analysis.no_escape(&seen, replayed, carrier) {
        return None;
    }
    Some(Run {
        entry: begin.sites[begin.cursor_entry],
        guard,
        copy: None,
        tag: Some((base, tag)),
        buffers: Some(buffers),
        cursor: base + first,
        work: Work::SpanCycle(Kernel {
            copy_entry: copy.entry,
            selection_entry: selection.entry,
            last,
            maximum_width,
            width: base + width,
            comparison,
        }),
    })
}

impl Kernel {
    pub(super) fn emit(&self, run: &Run, b: &mut FunctionBuilder<'_>, words: &Words) {
        let (tag_slot, tag) = run.tag.expect("proved tagged cycle");
        let actual = words.read(b, tag_slot);
        let first = words.read(b, run.cursor);
        let width = words.read(b, self.width);
        // 0 < width <= last/2, so every admitted group's exclusive
        // end and all intermediate one-based indices are representable.
        let double = b.ins().iadd(width, width);
        let limit = b.ins().iconst(types::I64, (self.last + 1) as i64);
        let final_start = b.ins().isub(limit, double);
        let lower = b.ins().iadd_imm(first, -1);
        let lower = b.ins().ishl_imm(lower, 3);
        let length = b.ins().iconst(types::I64, self.last as i64);
        let bytes = b.ins().ishl_imm(length, 3);
        let buffers = run.buffers.expect("proved cycle views");
        let input = span(b, words, buffers.source, lower, bytes, length);
        let scratch = span(b, words, buffers.destination, lower, bytes, length);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, input.limit, scratch.lower);
        let after = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, scratch.limit, input.lower);
        let mut valid = b.ins().bor(before, after);
        for check in [
            b.ins().icmp_imm(IntCC::Equal, actual, tag as i64),
            b.ins().icmp_imm(IntCC::NotEqual, first, 0),
            b.ins().icmp_imm(IntCC::NotEqual, width, 0),
            b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                width,
                self.maximum_width as i64,
            ),
            b.ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, first, final_start),
            input.valid,
            scratch.valid,
            b.ins().icmp(IntCC::NotEqual, input.owner, scratch.owner),
        ] {
            valid = b.ins().band(valid, check);
        }
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        guard_sole_owner(b, input.owner, ordinary);
        guard_sole_owner(b, scratch.owner, ordinary);

        if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            // Bound straight-line selection to four live source cells.
            // Wider ranges retain the shared-progress loop below.
            for half in [1, 2] {
                if self.maximum_width < half {
                    break;
                }
                let short = b.create_block();
                let general = b.create_block();
                let matches = b.ins().icmp_imm(IntCC::Equal, width, half as i64);
                b.ins().brif(matches, short, &[], general, &[]);
                b.switch_to_block(short);
                let end = emit_short_spans(
                    b,
                    self.comparison,
                    input.lower,
                    scratch.lower,
                    first,
                    final_start,
                    half as usize,
                );
                words.write(b, run.cursor, end);
                b.ins().jump(ordinary, &[]);
                b.switch_to_block(general);
            }
        }

        let group = b.create_block();
        let done = b.create_block();
        let resumed = b.append_block_param(done, types::I64);
        b.append_block_param(group, types::I64);
        b.ins().jump(group, &[first.into()]);
        b.switch_to_block(group);
        let first = b.block_params(group)[0];
        let mirror = |b: &mut FunctionBuilder<'_>, start: Value| {
            let end = b.ins().iadd(start, double);
            let last = b.ins().iadd_imm(end, -1);
            let middle = b.ins().iadd(start, width);
            let data = cell_pointer(b, input.data, start);
            let out = cell_pointer(b, scratch.data, start);
            let reflected = cell_pointer(b, input.data, last);
            let tail = cell_pointer(b, scratch.data, middle);
            if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                // The short-span exits above consumed widths one and two.
                emit_equal_halves(b, data, reflected, out, tail, width);
            } else {
                emit_span(b, data, out, width, Direction::Forward);
                emit_span(b, reflected, tail, width, Direction::Reflected);
            }
            (data, out, last, end)
        };
        let (data, out, last, end) = mirror(b, first);
        let stop = cell_pointer(b, input.data, end);
        if cfg!(target_arch = "aarch64") {
            // In both banks [first,end) is disjoint from [end,after).
            // Complete the second copy early only after proving both
            // spans fit. No state between them escapes or can fail.
            let paired = b.create_block();
            let single = b.create_block();
            let adjacent = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, end, final_start);
            b.ins().brif(adjacent, paired, &[], single, &[]);
            b.switch_to_block(paired);
            let (_, next, _, after) = mirror(b, end);
            let past = cell_pointer(b, scratch.data, after);
            // With four complete disjoint ranges, all four exclusive
            // high cursors advance independently under one progress value.
            // AArch64 has room for the cursors and output bases. Do not
            // duplicate the copy paths if even the shortest eligible group
            // cannot fit. Shorter widths already select in registers.
            if cfg!(target_endian = "little") && self.maximum_width > 2 && self.last >= 4 * 2 * 3 {
                let four = b.create_block();
                let two = b.create_block();
                // The first pair fitted. Its end is at most last+1 and
                // double at most last, with last bounded by isize::MAX/8.
                let fourth = b.ins().iadd(after, double);
                let complete = b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, fourth, final_start);
                b.ins().brif(complete, four, &[], two, &[]);
                b.switch_to_block(four);
                let (third_out, _, _, third_end) = mirror(b, after);
                let (fourth_out, fourth_in, _, end) = mirror(b, third_end);
                let limit = cell_pointer(b, scratch.data, end);
                emit_complete_ranges(
                    b,
                    self.comparison,
                    out,
                    [next, past, fourth_in, limit],
                    [data, stop, third_out, fourth_out],
                );
                let more = b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, end, final_start);
                b.ins()
                    .brif(more, group, &[end.into()], done, &[end.into()]);
                b.switch_to_block(two);
            }
            emit_neighbor_ranges(b, self.comparison, [out, next, past], [data, stop]);
            let more = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, after, final_start);
            b.ins()
                .brif(more, group, &[after.into()], done, &[after.into()]);
            b.switch_to_block(single);
            let scratch_end = cell_pointer(b, scratch.data, end);
            emit_complete_ranges(b, self.comparison, out, [scratch_end], [data]);
        } else {
            ordered_selection::emit_range(b, self.comparison, scratch.data, first, last, data, stop);
        }
        let more = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, end, final_start);
        b.ins()
            .brif(more, group, &[end.into()], done, &[end.into()]);
        b.seal_block(group);
        b.switch_to_block(done);
        words.write(b, run.cursor, resumed);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
    }
}

// The two admitted copy ranges have equal length, disjoint destinations
// and immutable sources in a separate bank. Share one offset and backedge.
// The first source and both destinations advance together. Only the high
// source walks back. Width is at least three and its byte span is proved.
fn emit_equal_halves(
    b: &mut FunctionBuilder<'_>,
    first: Value,
    last: Value,
    left: Value,
    right: Value,
    width: Value,
) {
    let flags = MemFlags::new();
    let zero = b.ins().iconst(types::I64, 0);
    let even = b.ins().band_imm(width, -2);
    let limit = b.ins().ishl_imm(even, 3);
    let pairs = b.create_block();
    let finish = b.create_block();
    let tail = b.create_block();
    let done = b.create_block();
    let at = b.append_block_param(pairs, types::I64);
    b.ins().jump(pairs, &[zero.into()]);
    b.switch_to_block(pairs);
    let lo = b.ins().iadd(first, at);
    let hi = b.ins().isub(last, at);
    let a = b.ins().load(types::I8X16, flags, lo, 0);
    let pair = b.ins().load(types::I128, flags, hi, -8);
    let (lower, upper) = b.ins().isplit(pair);
    let reversed = b.ins().iconcat(upper, lower);
    let lhs = b.ins().iadd(left, at);
    let rhs = b.ins().iadd(right, at);
    b.ins().store(flags, a, lhs, 0);
    b.ins().store(flags, reversed, rhs, 0);
    let next = b.ins().iadd_imm(at, 16);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, limit);
    b.ins().brif(more, pairs, &[next.into()], finish, &[]);
    b.seal_block(pairs);
    b.switch_to_block(finish);
    b.seal_block(finish);
    let odd = b.ins().band_imm(width, 1);
    b.ins().brif(odd, tail, &[], done, &[]);
    b.switch_to_block(tail);
    b.seal_block(tail);
    let lo = b.ins().iadd(first, limit);
    let hi = b.ins().isub(last, limit);
    let lhs = b.ins().iadd(left, limit);
    let rhs = b.ins().iadd(right, limit);
    let a = b.ins().load(types::I64, flags, lo, 0);
    let c = b.ins().load(types::I64, flags, hi, 0);
    b.ins().store(flags, a, lhs, 0);
    b.ins().store(flags, c, rhs, 0);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    b.seal_block(done);
}

// All ranges have the same positive length. With k cells emitted, the
// distance from the last unread cell to the first unread cell depends
// only on k. A shared offset therefore locates both low cells and both
// output cells, while each exclusive high cursor moves independently.
fn emit_neighbor_ranges(
    b: &mut FunctionBuilder<'_>,
    comparison: IntCC,
    sources: [Value; 3],
    outputs: [Value; 2],
) {
    let [low, second, end] = sources;
    emit_complete_ranges(b, comparison, low, [second, end], outputs);
}

fn emit_complete_ranges<const LANES: usize>(
    b: &mut FunctionBuilder<'_>,
    comparison: IntCC,
    low: Value,
    highs: [Value; LANES],
    outputs: [Value; LANES],
) {
    let first_offset = b.ins().isub(low, highs[0]);
    let output_ends = outputs.map(|out| b.ins().isub(out, first_offset));
    let zero = b.ins().iconst(types::I64, 0);
    let cell_bytes = b.ins().iconst(types::I64, 8);
    b.func.preserve_value_placement(cell_bytes);
    let body = b.create_block();
    let done = b.create_block();
    let offset = b.append_block_param(body, types::I64);
    let cursors = highs.map(|_| b.append_block_param(body, types::I64));
    let values = std::iter::once(first_offset)
        .chain(highs)
        .map(Into::into)
        .collect::<Vec<_>>();
    b.ins().jump(body, &values);
    b.switch_to_block(body);
    let step = |b: &mut FunctionBuilder<'_>, high: Value, output_end: Value| {
        let flags = MemFlags::new();
        let low = b.ins().iadd(high, offset);
        let left = b.ins().load(types::I64, flags, low, 0);
        let right = b.ins().load(types::I64, flags, high, -8);
        let take_high = b.ins().icmp(comparison, right, left);
        let high_choice = b.ins().iconcat(right, cell_bytes);
        let low_choice = b.ins().iconcat(left, zero);
        let choice = b.ins().select(take_high, high_choice, low_choice);
        let (selected, retreat) = b.ins().isplit(choice);
        let out = b.ins().iadd(output_end, offset);
        b.ins().store(flags, selected, out, 0);
        b.ins().isub(high, retreat)
    };
    let cursors = cursors
        .into_iter()
        .zip(output_ends)
        .map(|(high, out)| step(b, high, out))
        .collect::<Vec<_>>();
    let next = b.ins().iadd_imm(offset, 8);
    let values = std::iter::once(next)
        .chain(cursors)
        .map(Into::into)
        .collect::<Vec<_>>();
    b.ins().brif(next, body, &values, done, &[]);
    b.seal_block(body);
    b.switch_to_block(done);
    b.seal_block(done);
}

// The outer edge discards the inward cursors but both arrays are
// observable. Store the mirrored words to scratch and make each choice
// from the same words in registers. Neither half needs to be sorted.
fn emit_short_spans(
    b: &mut FunctionBuilder<'_>,
    comparison: IntCC,
    input: Value,
    scratch: Value,
    first: Value,
    final_start: Value,
    half: usize,
) -> Value {
    debug_assert!(matches!(half, 1 | 2));
    let group = b.create_block();
    let done = b.create_block();
    let data = b.append_block_param(group, types::I64);
    let out = b.append_block_param(group, types::I64);
    let start = b.append_block_param(group, types::I64);
    b.ins()
        .jump(group, &[input.into(), scratch.into(), first.into()]);
    b.switch_to_block(group);
    let flags = MemFlags::new();
    let cells = 2 * half;
    let mut live = Vec::with_capacity(cells);
    for pair in 0..half {
        let words = b.ins().load(types::I128, flags, data, (pair * 16) as i32);
        let (lo, hi) = b.ins().isplit(words);
        live.extend([lo, hi]);
    }
    live[half..].reverse();
    for (i, pair) in live.chunks_exact(2).enumerate() {
        let words = b.ins().iconcat(pair[0], pair[1]);
        b.ins().store(flags, words, out, (i * 16) as i32);
    }
    let mut selected = Vec::with_capacity(cells);
    for last in (1..cells).rev() {
        let take_high = b.ins().icmp(comparison, live[last], live[0]);
        selected.push(b.ins().select(take_high, live[last], live[0]));
        // Taking the high endpoint leaves the prefix. Taking the low
        // endpoint leaves the suffix. The final choice has a single value.
        for i in 0..last {
            live[i] = b.ins().select(take_high, live[i], live[i + 1]);
        }
    }
    selected.push(live[0]);
    for (i, pair) in selected.chunks_exact(2).enumerate() {
        let words = b.ins().iconcat(pair[0], pair[1]);
        b.ins().store(flags, words, data, (i * 16) as i32);
    }
    let next = b.ins().iadd_imm(start, cells as i64);
    let data = b.ins().iadd_imm(data, (cells * 8) as i64);
    let out = b.ins().iadd_imm(out, (cells * 8) as i64);
    let more = b
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, next, final_start);
    b.ins().brif(
        more,
        group,
        &[data.into(), out.into(), next.into()],
        done,
        &[],
    );
    b.seal_block(group);
    b.switch_to_block(done);
    b.seal_block(done);
    next
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn unit_pairs_preserve_both_views_and_stop_before_an_incomplete_pair() {
    check_short_spans(1);
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn register_spans_preserve_reflection_and_each_inward_choice() {
    check_short_spans(2);
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
fn check_short_spans(half: usize) {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 4];
    signature.returns.push(AbiParam::new(types::I64));
    let variants = [IntCC::SignedLessThan, IntCC::UnsignedGreaterThanOrEqual].map(|cmp| {
        let function = module.declare_anonymous_function(&signature).unwrap();
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [data, scratch, first, last] = b.block_params(entry).try_into().unwrap();
        let end = emit_short_spans(&mut b, cmp, data, scratch, first, last, half);
        b.ins().return_(&[end]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function, &mut context).unwrap();
        (function, cmp)
    });
    module.finalize_definitions().unwrap();
    for (function, cmp) in variants {
        let apply: unsafe extern "C" fn(*mut i64, *mut i64, u64, u64) -> u64 =
            unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        let original = [41, 2, -1, i64::MIN, i64::MAX, 0, 0, 9, -10, 3, 1, 50];
        for offset in [1, 2] {
            let cells = 2 * half;
            for length in cells..original.len() - offset {
                let mut data = original;
                let mut scratch = [123; 12];
                let mut expected = original;
                let mut copied = scratch;
                let stop = offset + length / cells * cells;
                copied[offset..stop].copy_from_slice(&original[offset..stop]);
                for start in (offset..stop).step_by(cells) {
                    copied[start + half..start + cells].reverse();
                    let mut lo = start;
                    let mut hi = start + cells - 1;
                    for word in &mut expected[start..start + cells] {
                        let take_high = if cmp == IntCC::SignedLessThan {
                            copied[hi] < copied[lo]
                        } else {
                            copied[hi] as u64 >= copied[lo] as u64
                        };
                        if take_high {
                            *word = copied[hi];
                            hi -= 1;
                        } else {
                            *word = copied[lo];
                            lo += 1;
                        }
                    }
                }
                // At least one complete span. The buffers are disjoint
                // and an untouched sentinel bounds both ends.
                let next = unsafe {
                    apply(
                        data.as_mut_ptr().add(offset),
                        scratch.as_mut_ptr().add(offset),
                        offset as u64 + 1,
                        (offset + length - cells + 1) as u64,
                    )
                };
                assert_eq!(next, stop as u64 + 1);
                assert_eq!(data, expected);
                assert_eq!(scratch, copied);
            }
        }
    }
}

#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn neighboring_selections_stay_inside_their_own_slices() {
    check_range_group::<2>();
}

#[test]
fn four_selections_stay_inside_their_own_slices() {
    check_range_group::<4>();
}

#[cfg(test)]
fn check_range_group<const N: usize>() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut context = module.make_context();
    context.func.signature = module.make_signature();
    context.func.signature.params = vec![AbiParam::new(types::I64); 3];
    let function = module
        .declare_anonymous_function(&context.func.signature)
        .unwrap();
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [src, dst, bytes] = b.block_params(entry).try_into().unwrap();
    let mut high = src;
    let highs = std::array::from_fn(|_| {
        high = b.ins().iadd(high, bytes);
        high
    });
    let mut next = dst;
    let outputs = std::array::from_fn(|_| {
        let out = next;
        next = b.ins().iadd(next, bytes);
        out
    });
    emit_complete_ranges::<N>(&mut b, IntCC::SignedLessThan, src, highs, outputs);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(function, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    type Apply = unsafe extern "C" fn(*const i64, *mut i64, usize);
    let apply: Apply = unsafe { std::mem::transmute(module.get_finalized_function(function)) };
    for len in 1..=35 {
        for seed in 0..8 {
            let mut input = vec![0i64; len * N + 2];
            for (i, word) in input.iter_mut().enumerate() {
                *word = match seed {
                    0 => i as i64,
                    1 => -(i as i64),
                    2 => i64::MIN,
                    3 => {
                        if (i.saturating_sub(1) / len).is_multiple_of(2) {
                            i64::MAX
                        } else {
                            i64::MIN
                        }
                    }
                    _ => (i * seed % 11) as i64 - 5,
                };
            }
            let mut expected = vec![101; input.len()];
            for start in (1..=len * N).step_by(len) {
                let mut lo = start;
                let mut hi = start + len - 1;
                for result in &mut expected[start..start + len] {
                    *result = if input[hi] < input[lo] {
                        hi -= 1;
                        input[hi + 1]
                    } else {
                        lo += 1;
                        input[lo - 1]
                    };
                }
            }
            let mut actual = vec![101; input.len()];
            // Inputs and outputs have N adjacent ranges of len words and
            // one guard cell on each side. Each range is nonempty.
            unsafe {
                let src = input.as_ptr().add(1);
                let dst = actual.as_mut_ptr().add(1);
                apply(src, dst, len * 8);
            }
            assert_eq!(actual, expected);
        }
    }
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn equal_halves_preserve_odd_and_even_ends() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut context = module.make_context();
    context.func.signature = module.make_signature();
    context.func.signature.params = vec![AbiParam::new(types::I64); 5];
    let function = module
        .declare_anonymous_function(&context.func.signature)
        .unwrap();
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [first, last, left, right, width] = b.block_params(entry).try_into().unwrap();
    emit_equal_halves(&mut b, first, last, left, right, width);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(function, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    type Apply = unsafe extern "C" fn(*const u64, *const u64, *mut u64, *mut u64, u64);
    let apply: Apply = unsafe { std::mem::transmute(module.get_finalized_function(function)) };
    for width in 3..=65 {
        let input = (0..2 * width)
            .map(|i| (i as u64).wrapping_mul(0x9e3779b97f4a7c15))
            .collect::<Vec<_>>();
        let mut output = vec![u64::MAX; input.len() + 2];
        // The input consists of exactly two adjacent complete halves.
        // Keep a sentinel on either side of the disjoint result.
        unsafe {
            let out = output.as_mut_ptr().add(1);
            apply(
                input.as_ptr(),
                input.as_ptr().add(input.len() - 1),
                out,
                out.add(width),
                width as u64,
            );
        }
        assert_eq!(output[0], u64::MAX);
        assert_eq!(output[2 * width + 1], u64::MAX);
        assert_eq!(output[1..=width], input[..width]);
        assert!(
            output[width + 1..=2 * width]
                .iter()
                .eq(input[width..].iter().rev())
        );
    }
}
