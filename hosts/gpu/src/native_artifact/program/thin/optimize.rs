//! Fuse linear operations when their intermediate buffers cannot be observed.

use super::{
    AdjacentByteLookup, AdjacentByteTable, Arg, Helper, HistogramRanks, LoopArg, LoopStep,
    RangeRow, RankEnds, Step,
    TextSource,
};

fn visit_text(source: TextSource, visit: &mut impl FnMut(Arg)) {
    let (TextSource::Text(value) | TextSource::JoinedLines(value)) = source;
    visit(value);
}

fn visit_loop_arg(argument: LoopArg, visit: &mut impl FnMut(Arg)) {
    if let LoopArg::Capture(value) = argument {
        visit(value);
    }
}

impl Step {
    fn visit_args(&self, visit: &mut impl FnMut(Arg)) {
        match self {
            Self::Call(_, arguments) | Self::Table(arguments) => {
                for &argument in arguments {
                    visit(argument);
                }
            }
            Self::LiteralText(_) => {}
            Self::MapGraphemes { text, .. }
            | Self::MappedAdjacent { text, .. }
            | Self::JoinedFirstPosition { text, .. }
            | Self::SquareCount { text, .. }
            | Self::PackShiftedRows { text, .. }
            | Self::DecimalHistogram { text, .. }
            | Self::Alias(text) => visit(*text),
            Self::WordSlice { words, .. }
            | Self::LoadWord { slice: words, .. }
            | Self::RotatedSquareCount(words)
            | Self::SelectedFirst(words)
            | Self::UnsignedPosition(words)
            | Self::FromEnd(words, _)
            | Self::Sort(words, _, _)
            | Self::HistogramColumn {
                histogram: words, ..
            } => visit(*words),
            Self::U64Range(first, last)
            | Self::At(first, last)
            | Self::Arithmetic(_, first, last)
            | Self::AdjacentCount {
                words: first,
                length: last,
                ..
            }
            | Self::Counts {
                keys: first,
                probes: last,
            } => {
                visit(*first);
                visit(*last);
            }
            Self::SelectorRange { args, .. } => {
                for &argument in args {
                    visit(argument);
                }
            }
            Self::FilterRange(range) => {
                visit(range.first);
                visit(range.last);
                for row in &range.rows {
                    match row {
                        RangeRow::Words(words)
                        | RangeRow::JoinedAsciiBits { source: words, .. } => {
                            visit(*words);
                        }
                        RangeRow::GraphemeMembership { text, probes } => {
                            visit_text(*text, visit);
                            visit(*probes);
                        }
                    }
                }
                for step in &range.steps {
                    match step {
                        LoopStep::Scalar(_, arguments) => {
                            for &argument in arguments {
                                visit_loop_arg(argument, visit);
                            }
                        }
                        LoopStep::Read { index, .. }
                        | LoopStep::SetContains { member: index, .. }
                        | LoopStep::Guard {
                            condition: index, ..
                        } => {
                            visit_loop_arg(*index, visit);
                        }
                    }
                }
                visit_loop_arg(range.yielded, visit);
            }
        }
    }
}

pub(super) fn linear(steps: &mut [Step]) {
    let mut users = vec![Vec::new(); steps.len()];
    for (index, step) in steps.iter().enumerate() {
        step.visit_args(&mut |argument| {
            if let Arg::Register(producer) = argument {
                users[producer].push(index);
            }
        });
    }
    for projection in 0..steps.len() {
        fuse_mapped_adjacent(steps, &users, projection);
        allow_joined_metrics_bytes(steps, &users, projection);
    }
    // Rank selection only changes the size of private intermediate buffers.
    // The reference graph stays valid for the histogram analysis below.
    for sort in 0..steps.len() {
        if matches!(steps[sort], Step::Sort(..))
            && let Some(ends) = rank_ends(steps, &users, sort)
            && let Step::Sort(_, _, keep) = &mut steps[sort]
        {
            *keep = Some(ends);
        }
    }
    for count in 0..steps.len() {
        let Some((ids, bins, source)) = decimal_histogram(steps, &users, count) else {
            continue;
        };
        if let Arg::Register(read) = source
            && read + 1 == ids
            && users[read].as_slice() == [ids]
            && matches!(&steps[read], Step::Call(Helper::Stdin, args) if args.is_empty())
        {
            // The next operation validates every input byte on its dense
            // path. The sparse path still validates UTF-8 before any output.
            steps[read] = Step::Call(Helper::StdinBytes, Vec::new());
        }
        if let Some(plan) = histogram_ranks(steps, &users, count, bins) {
            steps[ids] = Step::DecimalHistogram {
                text: source,
                ranks: Some(plan.ranks),
            };
            // Preserve linear register numbering. All readers of these four
            // values are within the fused region; the remaining readers use
            // only the private prefix and suffix of the ranked keys.
            for unused in [bins, count, plan.table, plan.sort] {
                steps[unused] = Step::Alias(Arg::Literal(0));
            }
            steps[plan.ranked] = Step::Alias(Arg::Register(ids));
            if let Some((gather, range)) = plan.nested_slice {
                steps[gather] = Step::Call(
                    Helper::Gather,
                    vec![Arg::Register(plan.ranked), Arg::Register(range)],
                );
                users[range][0] = gather;
            }
            borrow_rank_slices(steps, &users, plan.ranked);
            continue;
        }
        steps[ids] = Step::DecimalHistogram {
            text: source,
            ranks: None,
        };
        steps[bins] = Step::HistogramColumn {
            histogram: Arg::Register(ids),
            offset: 0,
        };
        steps[count] = Step::HistogramColumn {
            histogram: Arg::Register(ids),
            offset: 1,
        };
    }
}

fn allow_joined_metrics_bytes(steps: &mut [Step], users: &[Vec<usize>], position: usize) {
    let Step::JoinedFirstPosition {
        text: Arg::Register(read), ..
    } = steps[position] else {
        return;
    };
    let length = position + 1;
    if read + 1 == position
        && users[read].as_slice() == [position, length]
        && matches!(&steps[read], Step::Call(Helper::Stdin, args) if args.is_empty())
        && matches!(steps.get(length), Some(Step::Call(Helper::JoinedTextLength, args))
            if args.as_slice() == [Arg::Register(read)])
    {
        // The combined operation validates a packed ASCII line, or
        // applies ordinary UTF-8 validation before the general line join.
        steps[read] = Step::Call(Helper::StdinBytes, Vec::new());
    }
}

impl AdjacentByteTable {
    fn from_mapping(entries: &[(Box<str>, u64)], prefix: &str) -> Option<Self> {
        let &[prefix] = prefix.as_bytes() else {
            return None;
        };
        if entries.len() > 16
            || entries.iter().any(|(key, value)| {
                key.len() != 1
                    || !key.is_ascii()
                    || matches!(key.as_bytes()[0], b'\r' | b'\n')
                    || *value > u64::from(u8::MAX)
            })
        {
            return None;
        }
        let previous = entries
            .iter()
            .find_map(|(key, value)| (key.as_bytes()[0] == prefix).then_some(*value as u8))?;
        if cfg!(target_arch = "aarch64")
            && entries.iter().all(|(_, value)| *value <= 127)
        {
            let keys = entries.iter().map(|(key, _)| key.as_bytes()[0]);
            let first = keys.clone().min()?;
            let last = keys.max()?;
            if last - first < 32 {
                let aligned = first & !31;
                let base = if last - aligned < 32 { aligned } else { first };
                let mut words = [0; 32];
                for (key, value) in entries {
                    let index = usize::from(key.as_bytes()[0] - base);
                    if words[index] != 0 {
                        return None;
                    }
                    words[index] = *value as u8 | 128;
                }
                return Some(Self {
                    previous: previous | 128,
                    lookup: AdjacentByteLookup::Window { base, words, upper: last - base >= 16 },
                });
            }
        }
        (0..=4).find_map(|shift| {
            // Values in unoccupied cells must disagree with every byte whose
            // four-bit index selects that cell, including non-ASCII bytes.
            let mut keys = [0; 16];
            keys[0] = 1 << shift;
            let mut words = [0; 16];
            let mut used = 0u16;
            for (key, value) in entries {
                let key = key.as_bytes()[0];
                let index = (key >> shift) & 15;
                let bit = 1u16 << index;
                if used & bit != 0 {
                    return None;
                }
                used |= bit;
                keys[usize::from(index)] = key;
                words[usize::from(index)] = *value as u8;
            }
            Some(Self {
                previous,
                lookup: AdjacentByteLookup::Hashed { shift, keys, words },
            })
        })
    }
}

fn fuse_mapped_adjacent(steps: &mut [Step], users: &[Vec<usize>], projection: usize) {
    let Step::MapGraphemes {
        text, map, joined: Some(joined),
    } = &steps[projection] else {
        return;
    };
    let [length, count, end, last] = users[projection].as_slice() else {
        return;
    };
    let projection_arg = Arg::Register(projection);
    let length_arg = Arg::Register(*length);
    // The original map and count must execute in the same order even on
    // failure. The original last access is total after the count's bounds
    // checks. Its one-based position is the same as the vector's length.
    if *length != projection + 1
        || *count != projection + 2
        || joined.append
        || users[*end].as_slice() != [*last]
        || !matches!(&steps[*length], Step::Call(Helper::Length, operands)
            if operands == &[projection_arg])
        || !matches!(steps[*end], Step::FromEnd(source, 1) if source == projection_arg)
        || !matches!(steps[*last], Step::At(source, Arg::Register(position))
            if source == projection_arg && position == *end)
    {
        return;
    }
    let Step::AdjacentCount { words, length: extent, comparison } = steps[*count] else {
        return;
    };
    if words != projection_arg || extent != length_arg {
        return;
    }
    let Some(table) = AdjacentByteTable::from_mapping(map, &joined.affix) else {
        return;
    };
    steps[projection] = Step::MappedAdjacent {
        text: *text,
        map: map.clone(),
        joined: joined.clone(),
        table,
        comparison,
    };
    for (index, byte_offset) in [(*length, 0), (*count, 8), (*last, 16)] {
        steps[index] = Step::LoadWord { slice: projection_arg, byte_offset };
    }
    steps[*end] = Step::Alias(Arg::Literal(0));
    let Step::MappedAdjacent {
        text: Arg::Register(read),
        ..
    } = steps[projection] else {
        return;
    };
    // A successful scan proves that each joined grapheme mapped to one
    // word. The extent includes the one-byte prefix. Only reuse it after
    // validation and only for the same source.
    for &user in &users[read] {
        if user <= *length {
            continue;
        }
        match &mut steps[user] {
            Step::Call(Helper::JoinedTextLength, args) if args.as_slice() == [Arg::Register(read)] => {
                steps[user] = Step::Arithmetic(
                    mech_engine::native_artifact::NativeScalarOp::U64Sub,
                    length_arg,
                    Arg::Literal(1),
                );
            }
            Step::FilterRange(range) => {
                // Both the vector path and its checked fallback reject every
                // non-ASCII key. Joining only discarded LF and CRLF bytes.
                for row in &mut range.rows {
                    if let RangeRow::JoinedAsciiBits { source, ascii_source, .. } = row
                        && *source == Arg::Register(read)
                    {
                        *ascii_source = true;
                    }
                }
            }
            _ => {}
        }
    }
    if read + 1 == projection
        && users[read].as_slice() == [projection]
        && matches!(&steps[read], Step::Call(Helper::Stdin, args) if args.is_empty())
    {
        // The private borrowed scan checks every source byte. Its fallback
        // decodes UTF-8 before performing the original line projection.
        steps[read] = Step::Call(Helper::StdinBytes, Vec::new());
    }
}

fn decimal_histogram(
    steps: &[Step],
    users: &[Vec<usize>],
    count: usize,
) -> Option<(usize, usize, Arg)> {
    let Step::Counts {
        keys: Arg::Register(ids),
        probes: Arg::Register(bins),
    } = steps[count]
    else {
        return None;
    };
    let Step::Call(Helper::Present, source) = &steps[ids] else {
        return None;
    };
    let [source] = source.as_slice() else {
        return None;
    };
    let Step::Call(Helper::Unique, input) = &steps[bins] else {
        return None;
    };
    // The set and the count loop must read exactly the same filtered words.
    // The sorted unique words can still have any number of later consumers.
    (input.as_slice() == [Arg::Register(ids)] && users[ids].as_slice() == [bins, count])
        .then_some((ids, bins, *source))
}

struct HistogramRankPlan {
    table: usize,
    sort: usize,
    ranked: usize,
    ranks: HistogramRanks,
    nested_slice: Option<(usize, usize)>,
}

fn histogram_ranks(
    steps: &[Step],
    users: &[Vec<usize>],
    count: usize,
    bins: usize,
) -> Option<HistogramRankPlan> {
    let [table] = users[count].as_slice() else {
        return None;
    };
    let [sort] = users[*table].as_slice() else {
        return None;
    };
    let [ranked] = users[*sort].as_slice() else {
        return None;
    };
    let Step::Table(columns) = &steps[*table] else {
        return None;
    };
    let count_arg = Arg::Register(count);
    let bins_arg = Arg::Register(bins);
    let (count_column, key_column) = match columns.as_slice() {
        [first, second] if (*first, *second) == (count_arg, bins_arg) => (0, 1),
        [first, second] if (*first, *second) == (bins_arg, count_arg) => (1, 0),
        _ => return None,
    };
    let Step::Sort(Arg::Register(source), keys, ends) = &steps[*sort] else {
        return None;
    };
    let [primary, secondary] = keys.as_slice() else {
        return None;
    };
    if *source != *table || primary >> 1 != count_column || secondary >> 1 != key_column {
        return None;
    }
    let (gather, ends, nested_slice) = if let Some(ends) = *ends {
        if !matches!(&steps[*ranked], Step::Call(Helper::Gather, operands)
            if operands == &[bins_arg, Arg::Register(*sort)])
        {
            return None;
        }
        (*ranked, ends, None)
    } else {
        let (gather, range, last) =
            indexed_rank_slice(steps, users, *sort, *ranked, bins_arg)?;
        (gather, RankEnds { first: last, last: 0 }, Some((gather, range)))
    };
    if users[bins].as_slice() != [count, *table, gather] {
        return None;
    }
    Some(HistogramRankPlan {
        table: *table,
        sort: *sort,
        ranked: *ranked,
        ranks: HistogramRanks {
            ends,
            count_descending: primary & 1 != 0,
            key_descending: secondary & 1 != 0,
        },
        nested_slice,
    })
}

// A column of the sorted table has the same bounds as its permutation.
// For column[order[range]], the fused histogram supplies the ranked prefix.
fn indexed_rank_slice(
    steps: &[Step],
    users: &[Vec<usize>],
    sort: usize,
    indices: usize,
    column: Arg,
) -> Option<(usize, usize, u64)> {
    let Step::Call(Helper::Gather, operands) = &steps[indices] else {
        return None;
    };
    let [order, Arg::Register(range)] = operands.as_slice() else {
        return None;
    };
    let (_, last) = positive_range(&steps[*range])?;
    if *order != Arg::Register(sort) || users[*range].as_slice() != [indices] {
        return None;
    }
    let [gather] = users[indices].as_slice() else {
        return None;
    };
    // Keep the bounds check ahead of intervening operations.
    if *gather != indices + 1
        || !matches!(&steps[*gather], Step::Call(Helper::Gather, operands)
            if operands == &[column, Arg::Register(indices)])
    {
        return None;
    }
    Some((*gather, *range, last))
}

const MAX_RANK_END: u64 = 16;

fn rank_ends(steps: &[Step], users: &[Vec<usize>], sort: usize) -> Option<RankEnds> {
    let [ranked] = users[sort].as_slice() else {
        return None;
    };
    let Step::Call(Helper::Gather, args) = &steps[*ranked] else {
        return None;
    };
    let [column, Arg::Register(order)] = args.as_slice() else {
        return None;
    };
    let Step::Sort(Arg::Register(table), _, _) = &steps[sort] else {
        return None;
    };
    // Gathering the full permutation also validates every index against the
    // source. A column of the same table has already been checked to fit.
    if *order != sort || !matches!(&steps[*table], Step::Table(columns) if columns.contains(column))
    {
        return None;
    }

    let rank = Arg::Register(*ranked);
    let mut keep = RankEnds { first: 0, last: 0 };
    for &consumer in &users[*ranked] {
        match &steps[consumer] {
            Step::Call(Helper::Gather, args) => {
                let [values, Arg::Register(selector)] = args.as_slice() else {
                    return None;
                };
                if *values != rank {
                    return None;
                }
                if let Some((_, last)) = positive_range(&steps[*selector]) {
                    keep.first = keep.first.max(last);
                } else {
                    let (length, last) = negative_endpoint(&steps[*selector])?;
                    if !matches!(&steps[length], Step::Call(Helper::Length, args) if args == &[rank])
                    {
                        return None;
                    }
                    keep.last = keep.last.max(last);
                }
            }
            Step::Call(Helper::Length, args) if args == &[rank] => {
                for &selector in &users[consumer] {
                    let (length, _) = negative_endpoint(&steps[selector])?;
                    if length != consumer
                        || users[selector].iter().any(|&user| {
                            !matches!(&steps[user], Step::Call(Helper::Gather, args)
                            if args == &[rank, Arg::Register(selector)])
                        })
                    {
                        return None;
                    }
                }
            }
            _ => return None,
        }
    }
    (keep.first != 0 || keep.last != 0).then_some(keep)
}

fn positive_range(step: &Step) -> Option<(u64, u64)> {
    let (first, last) = match step {
        Step::Call(Helper::Range, args) => {
            let [Arg::Literal(first), Arg::Literal(last)] = args.as_slice() else {
                return None;
            };
            (*first, *last)
        }
        Step::U64Range(Arg::Literal(first), Arg::Literal(last)) => (*first, *last),
        _ => return None,
    };
    (first != 0 && first <= last && last <= MAX_RANK_END).then_some((first, last))
}

fn negative_endpoint(step: &Step) -> Option<(usize, u64)> {
    let (length, first, last) = negative_range(step)?;
    Some((length, first.unsigned_abs().max(last.unsigned_abs())))
}

fn negative_range(step: &Step) -> Option<(usize, i64, i64)> {
    let Step::SelectorRange {
        args:
            [
                Arg::Register(length),
                Arg::Literal(first),
                Arg::Literal(0),
                Arg::Literal(last),
                Arg::Literal(1),
            ],
        ..
    } = step
    else {
        return None;
    };
    let (first, last) = (*first as i64, *last as i64);
    let end = first.unsigned_abs().max(last.unsigned_abs());
    (first < 0 && last < 0 && end <= MAX_RANK_END).then_some((*length, first, last))
}

// When the only users of a selected slice are scalar reads, validate its
// endpoints once and load directly from the immutable ranked buffer.
fn borrow_rank_slices(steps: &mut [Step], users: &[Vec<usize>], ranked: usize) {
    let words = Arg::Register(ranked);
    for &gather in &users[ranked] {
        let Step::Call(Helper::Gather, args) = &steps[gather] else {
            continue;
        };
        let [Arg::Register(base), Arg::Register(selector)] = args.as_slice() else {
            continue;
        };
        let selector = *selector;
        if *base != ranked || users[selector].as_slice() != [gather] {
            continue;
        }
        let (first, last, extent) = if let Some((first, last)) = positive_range(&steps[selector]) {
            (first as i64, last as i64, None)
        } else if let Some((length, first, last)) = negative_range(&steps[selector]) {
            let Step::SelectorRange {
                length: declared, ..
            } = &steps[selector]
            else {
                continue;
            };
            if declared.is_some_and(|n| n != first.abs_diff(last) + 1)
                || !matches!(&steps[length], Step::Call(Helper::Length, args) if args == &[words])
            {
                continue;
            }
            (first, last, Some(length))
        } else {
            continue;
        };
        let slice = Arg::Register(gather);
        let count = first.abs_diff(last) + 1;
        let stride = if first <= last { 8 } else { -8 };
        let offsets: Option<Vec<_>> = users[gather]
            .iter()
            .map(|&user| match steps[user] {
                Step::At(base, Arg::Literal(index))
                    if base == slice && (1..=count).contains(&index) =>
                {
                    Some((user, (index as i32 - 1) * stride))
                }
                _ => None,
            })
            .collect();
        let Some(offsets) = offsets else {
            continue;
        };
        if let Some(extent) = extent
            && users[extent].as_slice() == [selector]
        {
            steps[extent] = Step::Alias(Arg::Literal(0));
        }
        steps[selector] = Step::Alias(Arg::Literal(0));
        steps[gather] = Step::WordSlice { words, first, last };
        for (user, byte_offset) in offsets {
            steps[user] = Step::LoadWord { slice, byte_offset };
        }
    }
}
