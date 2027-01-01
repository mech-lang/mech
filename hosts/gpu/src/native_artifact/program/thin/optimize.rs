//! Fuse linear operations when their intermediate buffers cannot be observed.

use super::{
    AdjacentByteLookup, AdjacentByteTable, Arg, Helper, LoopArg, LoopStep,
    RangeRow, Step,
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
            | Self::Alias(text) => visit(*text),
            Self::LoadWord { slice: words, .. }
            | Self::SelectedFirst(words)
            | Self::UnsignedPosition(words)
            | Self::FromEnd(words, _)
            | Self::Sort(words, _) => visit(*words),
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
