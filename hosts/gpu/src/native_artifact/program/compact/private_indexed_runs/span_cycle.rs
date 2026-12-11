//! Join adjacent, already proved mirrored writes and inward selections.
//! The outer state is recovered exactly after every complete pair of runs.
//! A partial final span, a width change and the first copy-on-write stay checked.
use super::{
    ARRAY_OWNER, Analysis, BTreeSet, Buffers, Direction, FunctionBuilder, INDEX, InstBuilder,
    IntCC, LayoutKind, Op, Pattern, Run, State, Tail, Word, Words, Work, cell_pointer, emit_span,
    guard_sole_owner, ordered_selection, span, types, upper_bound,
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

        let group = b.create_block();
        let done = b.create_block();
        b.append_block_param(group, types::I64);
        b.ins().jump(group, &[first.into()]);
        b.switch_to_block(group);
        let first = b.block_params(group)[0];
        let end = b.ins().iadd(first, double);
        let last = b.ins().iadd_imm(end, -1);
        let middle = b.ins().iadd(first, width);
        let data = cell_pointer(b, input.data, first);
        let out = cell_pointer(b, scratch.data, first);
        emit_span(b, data, out, width, Direction::Forward);
        let reflected = cell_pointer(b, input.data, last);
        let out = cell_pointer(b, scratch.data, middle);
        emit_span(b, reflected, out, width, Direction::Reflected);
        let stop = cell_pointer(b, input.data, end);
        ordered_selection::emit_range(b, self.comparison, scratch.data, first, last, data, stop);
        let more = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, end, final_start);
        b.ins().brif(more, group, &[end.into()], done, &[]);
        b.seal_block(group);
        b.switch_to_block(done);
        words.write(b, run.cursor, end);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
    }
}
