//! Histograms and stable scatters advance the counter selected by each input.
//! A scatter also stores the item at the position observed before either write.
use super::{
    Analysis, Buffers, INDEX, LayoutKind, Op, Pattern, Run, State, Tail, Type, Word, Words,
    ascending, carrier_array, guard_sole_owner, span,
};
use cranelift_codegen::ir::{InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Shift {
    Constant(u64),
    Carrier(usize),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Digit {
    shift: Shift,
    pub(super) mask: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Index {
    pub(super) digit: Digit,
    pub(super) stride: u64,
    pub(super) group: u64,
    origin: u64,
}

// Keep the duplicated checked body small. Complete groups let all lanes
// share a row without an additional tail loop.
fn counter_group_width(group: u64, last: u64) -> u64 {
    if (2..=4).contains(&group) && last.is_multiple_of(group) {
        group
    } else {
        1
    }
}

impl Index {
    fn maximum(self, last: u64) -> Option<u64> {
        self.digit
            .mask
            .checked_mul(self.stride)?
            .checked_add(last.checked_sub(1)? / self.group)?
            .checked_add(self.origin)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Key {
    Unsigned,
    Signed,
    AdjustNegative(u64),
}

pub(super) struct Visit {
    counts: usize,
    key: Option<Key>,
    index: Option<Index>,
    count_write: Option<usize>,
}

impl Visit {
    pub(super) fn new(counts: usize) -> Self {
        Self {
            counts,
            key: None,
            index: None,
            count_write: None,
        }
    }

    fn key(&mut self, key: Key) -> Option<()> {
        if self.key.is_some_and(|before| before != key) {
            return None;
        }
        self.key = Some(key);
        Some(())
    }

    pub(super) fn primitive(
        &mut self,
        op: Op,
        args: &[Word],
        last: Option<u64>,
        negative: Option<bool>,
    ) -> Option<Word> {
        use Word::*;
        Some(match (op, args) {
            (Op::I64Lt, [Cell, Bits(0)]) | (Op::I64Gt, [Bits(0), Cell]) => NegativeCell,
            (Op::I64Add, [Cell, Bits(add)] | [Bits(add), Cell])
                if negative == Some(true) && (1..=i64::MAX as u64).contains(add) =>
            {
                AdjustedCell(*add)
            }
            (Op::I64ToU64, [Cell]) if negative != Some(true) => {
                self.key(Key::Signed)?;
                UnsignedKey
            }
            (Op::I64ToU64, [AdjustedCell(add)]) if negative == Some(true) => {
                self.key(Key::AdjustNegative(*add))?;
                UnsignedKey
            }
            (Op::U64ShrWrap, [cell @ (Cell | UnsignedKey), shift]) => {
                if *cell == Cell {
                    self.key(Key::Unsigned)?;
                }
                Shifted(match shift {
                    Bits(bits) => Shift::Constant(*bits),
                    Carrier(lane) => Shift::Carrier(*lane),
                    _ => return None,
                })
            }
            (Op::U64BitAnd, [Shifted(shift), Bits(mask)] | [Bits(mask), Shifted(shift)]) => {
                Masked(Digit {
                    shift: *shift,
                    mask: *mask,
                })
            }
            (
                Op::U64BitAnd,
                [cell @ (Cell | UnsignedKey), Bits(mask)]
                | [Bits(mask), cell @ (Cell | UnsignedKey)],
            ) => {
                if *cell == Cell {
                    self.key(Key::Unsigned)?;
                }
                Masked(Digit {
                    shift: Shift::Constant(0),
                    mask: *mask,
                })
            }
            (Op::U64Mul, [Masked(digit), Bits(stride)] | [Bits(stride), Masked(digit)]) => {
                digit.mask.checked_mul(*stride)?;
                Scaled(*digit, *stride)
            }
            (Op::U64Div, [Ordinal, Bits(group)]) if *group != 0 => GroupNumber(*group),
            (
                Op::U64Add,
                [
                    scaled @ (Masked(_) | Scaled(_, _)),
                    row @ (Ordinal | GroupNumber(_)),
                ]
                | [
                    row @ (Ordinal | GroupNumber(_)),
                    scaled @ (Masked(_) | Scaled(_, _)),
                ],
            ) => {
                let (digit, stride) = match *scaled {
                    Masked(digit) => (digit, 1),
                    Scaled(digit, stride) => (digit, stride),
                    _ => unreachable!(),
                };
                let group = match *row {
                    Ordinal => 1,
                    GroupNumber(group) => group,
                    _ => unreachable!(),
                };
                let index = Index {
                    digit,
                    stride,
                    group,
                    origin: 0,
                };
                index.maximum(last?)?;
                BucketBase(index)
            }
            (Op::U64Add, [BucketBase(index), Bits(origin)] | [Bits(origin), BucketBase(index)])
                if *origin != 0 =>
            {
                let index = Index {
                    origin: *origin,
                    ..*index
                };
                index.maximum(last?)?;
                Bucket(index)
            }
            (Op::U64Add, [Count(index), Bits(1)] | [Bits(1), Count(index)]) => CountNext(*index),
            _ => return ascending(op, args),
        })
    }

    pub(super) fn read(&mut self, view: &[Word], index: Word, source: usize) -> Option<Word> {
        if index == Word::Cursor && view == carrier_array(source) {
            return Some(Word::Cell);
        }
        let Word::Bucket(index) = index else {
            return None;
        };
        if view != carrier_array(self.counts)
            || self.count_write.is_some()
            || self.index.is_some_and(|before| before != index)
        {
            return None;
        }
        self.index = Some(index);
        Some(Word::Count(index))
    }

    pub(super) fn replace(
        &mut self,
        site: usize,
        view: &[Word],
        index: Word,
        value: Word,
        destination: usize,
        wrote_output: bool,
    ) -> Option<bool> {
        let bucket = self.index?;
        // In a histogram the counter is the only destination. A scatter
        // must write the item before advancing exactly that counter.
        let count_only = destination == self.counts;
        if !count_only && !wrote_output {
            return (view == carrier_array(destination)
                && index == Word::CountNext(bucket)
                && value == Word::Cell)
                .then_some(true);
        }
        if view == carrier_array(self.counts)
            && index == Word::Bucket(bucket)
            && value == Word::CountNext(bucket)
            && self.count_write.replace(site).is_none()
        {
            return Some(count_only);
        }
        None
    }

    pub(super) fn finish(&self, last: u64, split: bool, take_split: bool) -> Option<Proof> {
        let key = self.key?;
        match (split, take_split, key) {
            (true, true, Key::AdjustNegative(_))
            | (true, false, Key::Signed)
            | (false, _, Key::Unsigned | Key::Signed) => (),
            _ => return None,
        }
        let index = self.index?;
        let max = isize::MAX as u64 / 8;
        if !(1..=max).contains(&last) || index.maximum(last)? > max {
            return None;
        }
        Some(Proof {
            last,
            index,
            key,
            counts: self.counts,
            count_write: self.count_write?,
        })
    }
}

#[derive(Clone, Copy)]
pub(super) struct Proof {
    pub(super) last: u64,
    pub(super) index: Index,
    key: Key,
    pub(super) counts: usize,
    pub(super) count_write: usize,
}

impl Proof {
    pub(super) fn matches_nonnegative(&self, other: &Self) -> bool {
        self.last == other.last
            && self.index == other.index
            && self.counts == other.counts
            && self.count_write == other.count_write
            && matches!(self.key, Key::AdjustNegative(_))
            && other.key == Key::Signed
    }

    pub(super) fn at_base(mut self, base: usize) -> Self {
        self.counts += base;
        if let Shift::Carrier(lane) = &mut self.index.digit.shift {
            *lane += base;
        }
        self
    }

    pub(super) fn last_bucket(&self) -> u64 {
        self.index.maximum(self.last).expect("bounded bucket span")
    }

    pub(super) fn emit(&self, run: &Run, b: &mut FunctionBuilder<'_>, words: &Words) {
        let cursor = words.read(b, run.cursor);
        let ordinal = b.ins().iadd_imm(cursor, -1);
        let mut valid = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, ordinal, self.last as i64);
        let width = counter_group_width(self.index.group, self.last);
        if width > 1 {
            // Re-entry can start in the middle of a group. Leave that prefix
            // to ordinary execution until a whole row is available.
            let offset = b.ins().urem_imm(ordinal, width as i64);
            let aligned = b.ins().icmp_imm(IntCC::Equal, offset, 0);
            valid = b.ins().band(valid, aligned);
        }
        if let Some((slot, tag)) = run.tag {
            let current = words.read(b, slot);
            let same = b.ins().icmp_imm(IntCC::Equal, current, tag as i64);
            valid = b.ins().band(valid, same);
        }
        let zero = b.ins().iconst(types::I64, 0);
        let last = b.ins().iconst(types::I64, self.last as i64);
        let bytes = b.ins().iconst(types::I64, (self.last * 8) as i64);
        let Buffers {
            source,
            destination,
        } = run.buffers.expect("proved scatter buffers");
        let src = span(b, words, source, zero, bytes, last);
        let buckets = self.last_bucket();
        let count = b.ins().iconst(types::I64, buckets as i64);
        let bytes = b.ins().iconst(types::I64, (buckets * 8) as i64);
        let counters = span(b, words, self.counts, zero, bytes, count);
        let output = (destination != self.counts).then(|| {
            let length = words.read(b, destination + 1);
            let addressable = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                length,
                (isize::MAX / 8) as i64,
            );
            let bytes = b.ins().ishl_imm(length, 3);
            let dst = span(b, words, destination, zero, bytes, length);
            (dst, length, addressable)
        });
        for check in [src.valid, counters.valid] {
            valid = b.ins().band(valid, check);
        }
        let pairs = if let Some((dst, _, addressable)) = &output {
            valid = b.ins().band(valid, dst.valid);
            valid = b.ins().band(valid, *addressable);
            vec![(&src, dst), (&src, &counters), (dst, &counters)]
        } else {
            vec![(&src, &counters)]
        };
        for (left, right) in pairs {
            let different = b.ins().icmp(IntCC::NotEqual, left.owner, right.owner);
            let before = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, left.limit, right.lower);
            let after = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, right.limit, left.lower);
            let disjoint = b.ins().bor(before, after);
            let separate = b.ins().band(different, disjoint);
            valid = b.ins().band(valid, separate);
        }
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        if let Some((dst, _, _)) = &output {
            guard_sole_owner(b, dst.owner, ordinary);
        }
        guard_sole_owner(b, counters.owner, ordinary);

        let shift = match self.index.digit.shift {
            Shift::Constant(bits) => b.ins().iconst(types::I64, (bits & 63) as i64),
            Shift::Carrier(lane) => {
                let shift = words.read(b, lane);
                b.ins().band_imm(shift, 63)
            }
        };
        let adjust = match self.key {
            Key::AdjustNegative(add) => Some(b.ins().iconst(types::I64, add as i64)),
            _ => None,
        };
        let run_loop = b.create_block();
        let resume = b.create_block();
        for block in [run_loop, resume] {
            b.append_block_param(block, types::I64);
        }
        b.ins().jump(run_loop, &[ordinal.into()]);

        b.switch_to_block(run_loop);
        let ordinal = b.block_params(run_loop)[0];
        let byte = b.ins().ishl_imm(ordinal, 3);
        let address = b.ins().iadd(src.data, byte);
        let flags = MemFlags::new();
        let row = b.ins().udiv_imm(ordinal, self.index.group as i64);
        let first = b.ins().iadd_imm(row, (self.index.origin - 1) as i64);
        let bytes = b.ins().ishl_imm(first, 3);
        let row_base = b.ins().iadd(counters.data, bytes);
        let mut failures = Vec::new();
        for lane in 0..width {
            // A previous lane can have selected the same bucket. Read its
            // counter only after completing all preceding stores.
            let failed = b.create_block();
            failures.push((lane, failed));
            let item = b.ins().load(types::I64, flags, address, (lane * 8) as i32);
            let key = if let Some(adjust) = adjust {
                // The checked source addition is reached only for negative cells.
                // Adding a positive signed constant is representable on that arm.
                let negative = b.ins().icmp_imm(IntCC::SignedLessThan, item, 0);
                let shifted = b.ins().iadd(item, adjust);
                b.ins().select(negative, shifted, item)
            } else {
                item
            };
            if self.key != Key::Unsigned {
                let usable = b.ins().icmp_imm(IntCC::SignedGreaterThanOrEqual, key, 0);
                let body = b.create_block();
                b.ins().brif(usable, body, &[], failed, &[]);
                b.switch_to_block(body);
                b.seal_block(body);
            }
            let digit = b.ins().ushr(key, shift);
            let digit = b.ins().band_imm(digit, self.index.digit.mask as i64);
            // The maximum slot proof bounds every reachable byte offset,
            // including the zero-mask case with an arbitrary stride.
            let offset = b
                .ins()
                .imul_imm(digit, self.index.stride.wrapping_mul(8) as i64);
            let counter = b.ins().iadd(row_base, offset);
            let position = b.ins().load(types::I64, flags, counter, 0);
            // An in-bounds scatter position also proves the increment fits.
            // A standalone counter needs its own checked increment.
            let fits = if let Some((_, length, _)) = &output {
                b.ins().icmp(IntCC::UnsignedLessThan, position, *length)
            } else {
                b.ins().icmp_imm(IntCC::NotEqual, position, -1)
            };
            let put = b.create_block();
            b.ins().brif(fits, put, &[], failed, &[]);
            b.switch_to_block(put);
            b.seal_block(put);
            let target = output.as_ref().map(|(dst, _, _)| {
                let bytes = b.ins().ishl_imm(position, 3);
                b.ins().iadd(dst.data, bytes)
            });
            let next_count = b.ins().iadd_imm(position, 1);
            if let Some(target) = target {
                b.ins().store(flags, item, target, 0);
            }
            b.ins().store(flags, next_count, counter, 0);
        }
        let next = b.ins().iadd_imm(ordinal, width as i64);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, self.last as i64);
        b.ins()
            .brif(more, run_loop, &[next.into()], resume, &[next.into()]);
        b.seal_block(run_loop);

        // Only a failed lane needs its exact cursor. Earlier lanes already
        // committed. Retry the first unfinished item in the ordinary path.
        for (lane, failed) in failures {
            b.switch_to_block(failed);
            b.seal_block(failed);
            let unfinished = b.ins().iadd_imm(ordinal, lane as i64);
            b.ins().jump(resume, &[unfinished.into()]);
        }
        b.switch_to_block(resume);
        b.seal_block(resume);
        let ordinal = b.block_params(resume)[0];
        let cursor = b.ins().iadd_imm(ordinal, 1);
        words.write(b, run.cursor, cursor);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}

pub(super) fn derive(
    analysis: &Analysis<'_>,
    tail: &Tail,
    tag: Option<u64>,
    offset: usize,
    ty: &Type,
) -> Option<Run> {
    let fields = ty.fields().ok()?;
    let arrays = fields
        .iter()
        .filter_map(|field| match &field.ty.kind {
            LayoutKind::Array { element }
                if matches!(
                    element.kind,
                    LayoutKind::Scalar {
                        bytes: 8,
                        float: false,
                        ..
                    }
                ) =>
            {
                Some((offset + field.offset, element))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    for &(source, item) in &arrays {
        for &(destination, result) in &arrays {
            if source == destination {
                continue;
            }
            for &(counts, element) in &arrays {
                if counts == source || element.kind != INDEX {
                    continue;
                }
                let pattern = if counts == destination {
                    Pattern::Histogram
                } else if item == result {
                    Pattern::Scatter { counts }
                } else {
                    continue;
                };
                for cursor in fields
                    .iter()
                    .filter_map(|field| (field.ty.kind == INDEX).then_some(offset + field.offset))
                {
                    let state = State {
                        tag,
                        payload: offset,
                        payload_words: ty.words,
                        buffers: Some(Buffers {
                            source,
                            destination,
                        }),
                        cursor,
                        pattern,
                    };
                    if let Some(run) = analysis.prove(tail, state, ty) {
                        return Some(run);
                    }
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::counter_group_width;

    #[test]
    fn grouped_counters_only_share_rows_for_complete_aligned_spans() {
        for group in 1..=9 {
            for last in 1..=80 {
                let width = counter_group_width(group, last);
                assert!((1..=4).contains(&width));
                assert_eq!(last % width, 0);
                for start in (0..last).step_by(width as usize) {
                    let end = start + width - 1;
                    assert!(end < last);
                    assert_eq!(start / group, end / group);
                }
            }
        }
        assert_eq!(counter_group_width(2, 8), 2);
        assert_eq!(counter_group_width(3, 9), 3);
        assert_eq!(counter_group_width(4, 12), 4);
        assert_eq!(counter_group_width(4, 11), 1);
        assert_eq!(counter_group_width(5, 15), 1);
    }
}
