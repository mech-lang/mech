//! Close a checked selection from opposite ends of one immutable indexed range.
use super::{
    Analysis, Buffers, INDEX, LayoutKind, Op, Pattern, Run, State, Tail, Type, Word, Words, Work,
    carrier_array, guard_sole_owner, span, upper_bound,
};
use cranelift_codegen::ir::{
    InstBuilder, MemFlags, Value,
    condcodes::{CondCode, IntCC},
    types,
};
use cranelift_frontend::FunctionBuilder;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Scale {
    lane: usize,
    factor: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Limit {
    Constant(u64),
    Carried(usize),
    Affine { first: usize, width: Scale },
}

impl Limit {
    fn lanes(self) -> [Option<usize>; 2] {
        match self {
            Self::Constant(_) => [None, None],
            Self::Carried(lane) => [Some(lane), None],
            Self::Affine { first, width } => [Some(first), Some(width.lane)],
        }
    }

    fn emit(self, b: &mut FunctionBuilder<'_>, words: &Words, base: usize) -> (Value, Value) {
        let no_overflow = b.ins().iconst(types::I8, 0);
        match self {
            Self::Constant(value) => (b.ins().iconst(types::I64, value as i64), no_overflow),
            Self::Carried(lane) => (words.read(b, base + lane), no_overflow),
            Self::Affine { first, width } => {
                let first = words.read(b, base + first);
                let count = words.read(b, base + width.lane);
                let (width, scaled_overflow) = if width.factor == 2 {
                    b.ins().uadd_overflow(count, count)
                } else {
                    let factor = b.ins().iconst(types::I64, width.factor as i64);
                    b.ins().umul_overflow(count, factor)
                };
                let (end, end_overflow) = b.ins().uadd_overflow(first, width);
                (end, b.ins().bor(scaled_overflow, end_overflow))
            }
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Comparison {
    a: usize,
    b: usize,
    condition: IntCC,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Facts {
    low: usize,
    high: usize,
    comparison: Comparison,
    end: Limit,
    chose_high: bool,
}

pub(super) struct Visit {
    signed: bool,
    test: bool,
    scale: Option<Scale>,
    computed_end: Option<Limit>,
    end: Option<Limit>,
    read_lanes: BTreeSet<usize>,
    steps: BTreeSet<(usize, bool)>,
    comparison: Option<Comparison>,
    chosen: Option<usize>,
}

impl Visit {
    pub(super) fn new(signed: bool, test: bool) -> Self {
        Self {
            signed,
            test,
            scale: None,
            computed_end: None,
            end: None,
            read_lanes: BTreeSet::new(),
            steps: BTreeSet::new(),
            comparison: None,
            chosen: None,
        }
    }

    pub(super) fn primitive(&mut self, op: Op, args: &[Word]) -> Option<Word> {
        use Word::*;
        if let Some((last, active_when_true)) = upper_bound(op, args, Cursor) {
            return Some(SelectionThrough {
                end: Limit::Constant(last.checked_add(1)?),
                active_when_true,
            });
        }
        Some(match (op, args) {
            (Op::U64Mul, [Carrier(lane), Bits(factor)] | [Bits(factor), Carrier(lane)])
                if *factor > 0 =>
            {
                let scale = Scale {
                    lane: *lane,
                    factor: *factor,
                };
                if self.scale.is_some_and(|before| before != scale) {
                    return None;
                }
                self.scale = Some(scale);
                SelectionScale(scale)
            }
            (
                Op::U64Add,
                [Carrier(first), SelectionScale(width)] | [SelectionScale(width), Carrier(first)],
            ) => {
                let end = Limit::Affine {
                    first: *first,
                    width: *width,
                };
                if self.computed_end.is_some_and(|before| before != end) {
                    return None;
                }
                self.computed_end = Some(end);
                SelectionEnd(end)
            }
            (Op::U64Lt | Op::U64Ge, [Cursor, end @ (Carrier(_) | SelectionEnd(_))])
            | (Op::U64Gt | Op::U64Le, [end @ (Carrier(_) | SelectionEnd(_)), Cursor]) => {
                SelectionThrough {
                    end: match end {
                        Carrier(lane) => Limit::Carried(*lane),
                        SelectionEnd(end) => *end,
                        _ => unreachable!("matched an invariant end"),
                    },
                    active_when_true: matches!(op, Op::U64Lt | Op::U64Gt),
                }
            }
            (Op::U64Add, [Cursor, Bits(1)] | [Bits(1), Cursor]) => Next,
            (Op::U64Add, [Carrier(lane), Bits(1)] | [Bits(1), Carrier(lane)])
            | (Op::U64Sub, [Carrier(lane), Bits(1)]) => {
                let forward = op == Op::U64Add;
                self.steps.insert((*lane, forward));
                SelectionStep {
                    lane: *lane,
                    forward,
                }
            }
            (op, [SelectionCell(a), SelectionCell(b)]) if a != b => {
                let condition = match (self.signed, op) {
                    (true, Op::I64Lt) => IntCC::SignedLessThan,
                    (true, Op::I64Le) => IntCC::SignedLessThanOrEqual,
                    (true, Op::I64Gt) => IntCC::SignedGreaterThan,
                    (true, Op::I64Ge) => IntCC::SignedGreaterThanOrEqual,
                    (false, Op::U64Lt) => IntCC::UnsignedLessThan,
                    (false, Op::U64Le) => IntCC::UnsignedLessThanOrEqual,
                    (false, Op::U64Gt) => IntCC::UnsignedGreaterThan,
                    (false, Op::U64Ge) => IntCC::UnsignedGreaterThanOrEqual,
                    _ => return None,
                };
                let comparison = Comparison {
                    a: *a,
                    b: *b,
                    condition,
                };
                if self.comparison.is_some_and(|before| before != comparison) {
                    return None;
                }
                self.comparison = Some(comparison);
                // Trace both outcomes of this same comparison. Later matches
                // of its result must follow the already selected outcome.
                Bits(u64::from(self.test))
            }
            _ => return None,
        })
    }

    pub(super) fn set_end(&mut self, end: Limit) -> Option<()> {
        self.end.replace(end).is_none().then_some(())
    }

    pub(super) fn read(&mut self, view: &[Word], index: Word, source: usize) -> Option<Word> {
        let Word::Carrier(lane) = index else {
            return None;
        };
        if view != carrier_array(source) {
            return None;
        }
        self.read_lanes.insert(lane);
        Some(Word::SelectionCell(lane))
    }

    pub(super) fn selected(&mut self, value: Word) -> Option<Word> {
        let Word::SelectionCell(lane) = value else {
            return None;
        };
        self.comparison?;
        self.chosen.replace(lane).is_none().then_some(value)
    }

    pub(super) fn finish(&self, basis: &[Word], reached: &[Word]) -> Option<Facts> {
        let end = self.end?;
        let comparison = self.comparison?;
        let chosen = self.chosen?;
        let other = match chosen {
            lane if lane == comparison.a => comparison.b,
            lane if lane == comparison.b => comparison.a,
            _ => return None,
        };
        let step = *reached.get(chosen)?;
        let Word::SelectionStep { lane, forward } = step else {
            return None;
        };
        if lane != chosen {
            return None;
        }
        let (low, high) = if forward {
            (chosen, other)
        } else {
            (other, chosen)
        };
        let mut expected = basis.to_vec();
        expected[chosen] = step;
        if reached != expected
            || self.read_lanes.len() != 2
            || !self.read_lanes.contains(&low)
            || !self.read_lanes.contains(&high)
            || self
                .steps
                .iter()
                .any(|s| *s != (low, true) && *s != (high, false))
            || end
                .lanes()
                .into_iter()
                .flatten()
                .any(|lane| lane == low || lane == high)
        {
            return None;
        }
        // Every evaluated bound calculation must be accounted for by the
        // checked end, even if the source result of a calculation is dead.
        match end {
            Limit::Affine { width, .. }
                if self.computed_end == Some(end) && self.scale == Some(width) => {}
            Limit::Constant(_) | Limit::Carried(_)
                if self.computed_end.is_none() && self.scale.is_none() => {}
            _ => return None,
        }
        Some(Facts {
            low,
            high,
            comparison,
            end,
            chose_high: !forward,
        })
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
    let mut arrays = Vec::new();
    let mut indices = Vec::new();
    for field in fields {
        let lane = offset + field.offset;
        if let LayoutKind::Array { element } = &field.ty.kind
            && let LayoutKind::Scalar {
                bytes: 8,
                signed,
                float: false,
            } = element.kind
        {
            arrays.push((lane, signed));
        } else if field.ty.kind == INDEX {
            indices.push(lane);
        }
    }
    let &[(a, signed), (b, other_signed)] = arrays.as_slice() else {
        return None;
    };
    if signed != other_signed || indices.len() < 3 {
        return None;
    }
    for (source, destination) in [(a, b), (b, a)] {
        for &cursor in &indices {
            let state = State {
                tag,
                payload: offset,
                payload_words: ty.words,
                buffers: Some(Buffers {
                    source,
                    destination,
                }),
                cursor,
                pattern: Pattern::Selection { signed },
            };
            if let Some(run) = prove(analysis, tail, state, ty, &indices) {
                return Some(run);
            }
        }
    }
    None
}

fn prove(
    analysis: &Analysis<'_>,
    tail: &Tail,
    state: State,
    ty: &Type,
    indices: &[usize],
) -> Option<Run> {
    let yes = analysis.trace(tail, state, true, None)?;
    let no = analysis.trace(tail, state, false, None)?;
    let selected = yes.selection?;
    let rejected = no.selection?;
    if selected
        != (Facts {
            chose_high: !rejected.chose_high,
            ..rejected
        })
        || [selected.low, selected.high]
            .into_iter()
            .chain(selected.end.lanes().into_iter().flatten())
            .any(|lane| !indices.contains(&lane) || state.cursor == lane)
    {
        return None;
    }
    let condition = selected.comparison.condition;
    let condition = if selected.comparison.a == selected.high {
        condition
    } else {
        condition.swap_args()
    };
    let take_high = if selected.chose_high {
        condition
    } else {
        condition.complement()
    };
    let base = analysis.layout.slot(tail.carrier().get());
    analysis.finish(
        tail,
        state,
        ty,
        &[&yes, &no],
        Work::Selection(Kernel {
            base,
            low: selected.low,
            high: selected.high,
            end: selected.end,
            take_high,
        }),
    )
}

pub(super) struct Kernel {
    base: usize,
    low: usize,
    high: usize,
    end: Limit,
    take_high: IntCC,
}

impl Kernel {
    pub(super) fn emit(&self, run: &Run, b: &mut FunctionBuilder<'_>, words: &Words) {
        let cursor = words.read(b, run.cursor);
        let lo = words.read(b, self.base + self.low);
        let hi = words.read(b, self.base + self.high);
        let (end, overflow) = self.end.emit(b, words, self.base);
        let last = b.ins().iadd_imm(end, -1);
        let count = b.ins().isub(end, cursor);
        let available = b.ins().isub(hi, lo);
        let available = b.ins().iadd_imm(available, 1);
        let mut valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        let checks = [
            b.ins().icmp_imm(IntCC::NotEqual, cursor, 0),
            b.ins().icmp(IntCC::UnsignedLessThan, cursor, end),
            b.ins().icmp_imm(IntCC::NotEqual, lo, 0),
            b.ins().icmp(IntCC::UnsignedLessThanOrEqual, lo, hi),
            b.ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, count, available),
            b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                last,
                (isize::MAX / 8) as i64,
            ),
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, hi, (isize::MAX / 8) as i64),
        ];
        for check in checks {
            valid = b.ins().band(valid, check);
        }
        if let Some((slot, tag)) = run.tag {
            let actual = words.read(b, slot);
            let matches = b.ins().icmp_imm(IntCC::Equal, actual, tag as i64);
            valid = b.ins().band(valid, matches);
        }
        let low_index = b.ins().iadd_imm(lo, -1);
        let input_lower = b.ins().ishl_imm(low_index, 3);
        let input_limit = b.ins().ishl_imm(hi, 3);
        let Buffers {
            source,
            destination,
        } = run.buffers.expect("proved selection buffers");
        let input = span(b, words, source, input_lower, input_limit, hi);
        let out_index = b.ins().iadd_imm(cursor, -1);
        let out_lower = b.ins().ishl_imm(out_index, 3);
        let out_limit = b.ins().ishl_imm(last, 3);
        let output = span(b, words, destination, out_lower, out_limit, last);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, input.limit, output.lower);
        let after = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, output.limit, input.lower);
        let disjoint = b.ins().bor(before, after);
        let different = b.ins().icmp(IntCC::NotEqual, input.owner, output.owner);
        for check in [input.valid, output.valid, disjoint, different] {
            valid = b.ins().band(valid, check);
        }
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        guard_sole_owner(b, output.owner, ordinary);

        let (lo, hi) = select_span(
            b,
            self.take_high,
            input.data,
            input.lower,
            input.limit,
            output.lower,
            output.limit,
        );
        words.write(b, self.base + self.low, lo);
        words.write(b, self.base + self.high, hi);
        words.write(b, run.cursor, end);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}

/// Input and output are nonempty, disjoint and checked above. The output
/// is privately writable and never consumes more than the input holds.
fn select_span(
    b: &mut FunctionBuilder<'_>,
    condition: IntCC,
    data: Value,
    lower: Value,
    limit: Value,
    destination: Value,
    stop: Value,
) -> (Value, Value) {
    // Carry the remaining half-open byte interval. The count proof
    // keeps at least one cell between the pointers on every visit.
    // Either pointer may meet the other after the final store.
    let body = b.create_block();
    let done = b.create_block();
    for _ in 0..3 {
        b.append_block_param(body, types::I64);
    }
    b.ins()
        .jump(body, &[lower.into(), limit.into(), destination.into()]);
    b.switch_to_block(body);
    let [left, right, address] = b
        .block_params(body)
        .try_into()
        .expect("remaining source interval and output");
    let flags = MemFlags::new();
    let low = b.ins().load(types::I64, flags, left, 0);
    let high = b.ins().load(types::I64, flags, right, -8);
    let take_high = b.ins().icmp(condition, high, low);
    let selected = b.ins().select(take_high, high, low);
    // A single choice consumes eight bytes from exactly one end,
    // including ties. No address arithmetic escapes the proved span.
    let bit = b.ins().uextend(types::I64, take_high);
    let consumed = b.ins().ishl_imm(bit, 3);
    let advanced = b.ins().iadd_imm(left, 8);
    let left = b.ins().isub(advanced, consumed);
    let right = b.ins().isub(right, consumed);
    b.ins().store(flags, selected, address, 0);
    let next = b.ins().iadd_imm(address, 8);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
    b.ins().brif(
        more,
        body,
        &[left.into(), right.into(), next.into()],
        done,
        &[],
    );
    b.seal_block(body);
    b.switch_to_block(done);
    b.seal_block(done);
    // Convert back to the inclusive one-based cursors only once.
    let left_bytes = b.ins().isub(left, data);
    let right_bytes = b.ins().isub(right, data);
    let ordinal = b.ins().ushr_imm(left_bytes, 3);
    let lo = b.ins().iadd_imm(ordinal, 1);
    let hi = b.ins().ushr_imm(right_bytes, 3);
    (lo, hi)
}

#[cfg(all(test, target_arch = "aarch64"))]
mod tests;
