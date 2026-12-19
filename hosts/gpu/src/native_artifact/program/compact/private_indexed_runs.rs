//! Close indexed updates over a private carrier with invariant owner slots.
//! Resume at the same source entry with the checked scalar state advanced.
mod grouped_add;
mod inactive_suffix;
mod ordered_float_fold;
mod ordered_selection;
mod row_recurrence;
mod scatter;
mod segmented_prefix;
mod span_cycle;

use super::{
    constants::Initial,
    flow::Flow,
    layout::{ARRAY_OWNER, ARRAY_WORDS, Layout, LayoutKind, Type},
    owner_flow::{OwnerFlow, ProjectedOwners},
    private_chains::guard_sole_owner,
    recipes::Recipe,
};
use crate::native_artifact::codegen::common::ssa_words::Words;
use cranelift_codegen::ir::{ConstantData, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeAggregateWord as Lane, NativeCollectionPrimitive as Primitive, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeMatchValue as SourceValue,
    NativeProgramArtifactPlan as Plan, NativeScalarAggregateAction as Aggregate,
    NativeScalarOp as Op, NativeTailLoop as Tail,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_VISITS: usize = 128;
const INDEX: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: false,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Word {
    Bits(u64),
    Carrier(usize),
    First,
    Width,
    Cursor,
    DoubleWidth,
    Middle,
    End,
    Last,
    BeforeMiddle,
    Active,
    ReflectedOffset,
    ReflectedIndex,
    Next,
    Cell,
    Ordinal,
    GroupNumber(u64),
    GroupIndex(u64),
    // Keep the remainder from a group-count test distinct from the one
    // that permits a segmented prefix reset on a literal zero match.
    GroupRemainder(u64),
    GroupCount(u64),
    Inactive(bool),
    Offset(u64),
    Added(u64),
    PrefixPrevious,
    PrefixSum,
    PrefixRemainder(u64),
    PrefixReset {
        width: u64,
        reset_when_true: bool,
    },
    Through {
        last: u64,
        active_when_true: bool,
    },
    WidthThrough {
        last: u64,
        active_when_true: bool,
    },
    NegativeCell,
    AdjustedCell(u64),
    UnsignedKey,
    Shifted(scatter::Shift),
    Masked(scatter::Digit),
    Scaled(scatter::Digit, u64),
    BucketBase(scatter::Index),
    Bucket(scatter::Index),
    Count(scatter::Index),
    CountNext(scatter::Index),
    Row,
    RowMinusOne,
    RowMinusTwo,
    RowBase(row_recurrence::RowBase),
    RowCell(row_recurrence::Address),
    RowThrough {
        last: u64,
        active_when_true: bool,
    },
    Input(u32, usize),
    Byte(row_recurrence::Axis),
    Score(row_recurrence::Neighbor),
    AdjustedScore(row_recurrence::Neighbor),
    SelectionScale(ordered_selection::Scale),
    SelectionEnd(ordered_selection::Limit),
    SelectionThrough {
        end: ordered_selection::Limit,
        active_when_true: bool,
    },
    SelectionCell(usize),
    SelectionStep {
        lane: usize,
        forward: bool,
    },
    FoldExternal(SourceValue),
    FoldArray(SourceValue, usize),
    FoldRowOrdinal,
    FoldRowBase,
    FoldKeySlot,
    FoldKey,
    FoldOneBased,
    FoldCell(ordered_float_fold::Read),
    FoldExpression(usize),
    FoldAdvance(usize),
    FoldThrough {
        limit: ordered_float_fold::Limit,
        active_when_true: bool,
    },
}

fn upper_bound(op: Op, operands: &[Word], axis: Word) -> Option<(u64, bool)> {
    use Word::*;
    let [left, right] = operands else { return None };
    operands.contains(&axis).then_some(())?;
    let linear = [left, right].map(|&word| if word == axis { Cursor } else { word });
    Some(match (op, &linear[..]) {
        (Op::U64Gt, [Cursor, Bits(last)]) | (Op::U64Lt, [Bits(last), Cursor]) => (*last, false),
        (Op::U64Le, [Cursor, Bits(last)]) | (Op::U64Ge, [Bits(last), Cursor]) => (*last, true),
        (Op::U64Ge, [Cursor, Bits(end)]) | (Op::U64Le, [Bits(end), Cursor]) => {
            (end.checked_sub(1)?, false)
        }
        (Op::U64Lt, [Cursor, Bits(end)]) | (Op::U64Gt, [Bits(end), Cursor]) => {
            (end.checked_sub(1)?, true)
        }
        _ => return None,
    })
}

fn ascending(op: Op, operands: &[Word]) -> Option<Word> {
    use Word::*;
    Some(match (op, operands) {
        (Op::U64Add, [Cursor, Bits(1)] | [Bits(1), Cursor]) => Next,
        (Op::U64Sub, [Cursor, Bits(1)]) => Ordinal,
        _ => {
            let (last, active_when_true) = upper_bound(op, operands, Cursor)?;
            Through {
                last,
                active_when_true,
            }
        }
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Direction {
    Forward,
    Reflected,
}

#[derive(Clone, Copy)]
enum Pattern {
    Mirrored { first: usize, width: usize },
    SpanLink { first: usize, width: usize },
    GroupedAdd,
    InactiveSuffix,
    SegmentedPrefix,
    Histogram,
    Scatter { counts: usize },
    Row { row: usize, directions: usize },
    Selection { signed: bool },
    FloatFold,
    // Link a completed inner fold to the next row's initial state.
    FoldBridge { term: Option<usize> },
}

#[derive(Clone, Copy)]
struct Buffers {
    source: usize,
    destination: usize,
}

struct Trace<'a> {
    layout: &'a Layout,
    initial: &'a BTreeMap<usize, Initial>,
    take_split: bool,
    values: BTreeMap<u32, Vec<Word>>,
    guard: Option<usize>,
    split: Option<usize>,
    read: Option<usize>,
    copy: Option<usize>,
    buffers: Option<Buffers>,
    pattern: Pattern,
    last: Option<u64>,
    group: Option<u64>,
    scatter: Option<scatter::Visit>,
    row: Option<row_recurrence::Visit>,
    selection: Option<ordered_selection::Visit>,
    fold: Option<ordered_float_fold::Visit>,
    row_stores: Vec<(usize, usize, usize)>,
}

fn carrier_array(base: usize) -> [Word; ARRAY_WORDS] {
    std::array::from_fn(|lane| Word::Carrier(base + lane))
}

impl Trace<'_> {
    fn words(&self, value: SourceValue) -> Option<Vec<Word>> {
        if let Some(words) = self.values.get(&value.get()) {
            return Some(words.clone());
        }
        if let Some(Initial::Bits(bits)) = self.initial.get(&self.layout.slot(value.get()))
            && self.layout.ty(value.get()).words == 1
        {
            return Some(vec![Word::Bits(*bits)]);
        }
        self.fold.as_ref()?.external(self.layout, value)
    }

    fn word(&self, value: SourceValue) -> Option<Word> {
        let [word] = self.words(value)?[..] else {
            return None;
        };
        Some(word)
    }

    fn primitive(&mut self, op: Op, operands: &[Word]) -> Option<Word> {
        if let Pattern::FoldBridge { term } = self.pattern {
            // Only the exit from the inner loop can advance the row.
            if term.is_some() && self.guard.is_some() {
                return (ascending(op, operands)? == Word::Next).then_some(Word::Next);
            }
            let axis = term.map_or(Word::Cursor, Word::Carrier);
            let (last, active_when_true) = upper_bound(op, operands, axis)?;
            return Some(Word::Through {
                last,
                active_when_true,
            });
        }
        if matches!(self.pattern, Pattern::SpanLink { .. }) {
            return span_cycle::primitive(op, operands);
        }
        if let Some(fold) = &mut self.fold {
            return fold.primitive(op, operands);
        }
        if let Some(selection) = &mut self.selection {
            return selection.primitive(op, operands);
        }
        if let Some(row) = &mut self.row {
            return row.primitive(op, operands);
        }
        if let Some(scatter) = &mut self.scatter {
            return scatter.primitive(op, operands, self.last, self.split.map(|_| self.take_split));
        }
        if matches!(self.pattern, Pattern::InactiveSuffix) {
            return inactive_suffix::primitive(op, operands);
        }
        if matches!(self.pattern, Pattern::GroupedAdd) {
            return grouped_add::primitive(op, operands);
        }
        if matches!(self.pattern, Pattern::SegmentedPrefix) {
            return segmented_prefix::primitive(op, operands);
        }
        use Word::*;
        Some(match (op, operands) {
            (Op::U64Mul, [Width, Bits(2)] | [Bits(2), Width]) => DoubleWidth,
            (Op::U64Add, [First, Width] | [Width, First]) => Middle,
            (Op::U64Add, [First, DoubleWidth] | [DoubleWidth, First]) => End,
            (Op::U64Sub, [End, Bits(1)]) => Last,
            (Op::U64Lt, [Cursor, End]) | (Op::U64Gt, [End, Cursor]) => Active,
            (Op::U64Lt, [Cursor, Middle]) | (Op::U64Gt, [Middle, Cursor]) => BeforeMiddle,
            (Op::U64Sub, [Cursor, Middle]) => ReflectedOffset,
            (Op::U64Sub, [Last, ReflectedOffset]) => ReflectedIndex,
            (Op::U64Add, [Cursor, Bits(1)] | [Bits(1), Cursor]) => Next,
            _ => return None,
        })
    }

    fn project(&self, source: SourceValue, guards: &[(usize, u32)]) -> Option<Vec<Word>> {
        let words = self.words(source)?;
        guards
            .iter()
            .all(|&(lane, tag)| words.get(lane) == Some(&Word::Bits(u64::from(tag))))
            .then_some(words)
    }

    fn step(&mut self, site: usize, recipe: &Recipe, action: &Action) -> Option<()> {
        let (output, result) = match recipe {
            Recipe::Aggregate(Aggregate::Copy { source, output }) => {
                (*output, self.words(*source)?)
            }
            Recipe::Aggregate(Aggregate::Project {
                source,
                offset,
                guards,
                output,
            }) => {
                let words = self.project(*source, guards)?;
                let width = self.layout.ty(output.get()).words;
                (
                    *output,
                    words.get(*offset..offset.checked_add(width)?)?.to_vec(),
                )
            }
            Recipe::Aggregate(Aggregate::Observe {
                source,
                offset,
                ordinal: Some(tag),
                guards,
                output,
            }) => {
                let Word::Bits(actual) = *self.project(*source, guards)?.get(*offset)? else {
                    return None;
                };
                (
                    *output,
                    vec![Word::Bits(u64::from(actual == u64::from(*tag)))],
                )
            }
            Recipe::Aggregate(Aggregate::Pack { output, words }) => {
                let result = words
                    .iter()
                    .map(|word| match *word {
                        Lane::Constant(bits) => Some(Word::Bits(bits)),
                        Lane::Scalar(value) => self.word(value),
                        Lane::Field(value, lane) => self.words(value)?.get(lane).copied(),
                    })
                    .collect::<Option<Vec<_>>>()?;
                (*output, result)
            }
            Recipe::Read {
                source,
                index,
                column: None,
                output,
            } => {
                let index = self.word(*index)?;
                let view = self.words(*source)?;
                if self.guard.is_none() {
                    return None;
                }
                if matches!(self.pattern, Pattern::InactiveSuffix) {
                    let Word::GroupIndex(width) = index else {
                        return None;
                    };
                    if !view
                        .iter()
                        .enumerate()
                        .all(|(lane, &word)| word == Word::Input(source.get(), lane))
                        || self.read.replace(site).is_some()
                        || self.layout.ty(output.get()).kind != INDEX
                    {
                        return None;
                    }
                    self.group = Some(width);
                    self.values
                        .insert(output.get(), vec![Word::GroupCount(width)]);
                    return Some(());
                }
                if let Some(fold) = &mut self.fold {
                    let kind = &self.layout.ty(output.get()).kind;
                    let result = fold.read(&view, index, kind)?;
                    self.read.get_or_insert(site);
                    self.values.insert(output.get(), vec![result]);
                    return Some(());
                }
                let Buffers {
                    source,
                    destination,
                } = self.buffers?;
                if let Some(selection) = &mut self.selection {
                    let result = selection.read(&view, index, source)?;
                    self.read.get_or_insert(site);
                    (self.layout.ty(output.get()).words == 1).then_some(())?;
                    self.values.insert(output.get(), vec![result]);
                    return Some(());
                }
                if let Some(row) = &mut self.row {
                    let result = row.read(&view, index, source)?;
                    self.read.get_or_insert(site);
                    (self.layout.ty(output.get()).words == 1).then_some(())?;
                    self.values.insert(output.get(), vec![result]);
                    return Some(());
                }
                if let Some(scatter) = &mut self.scatter {
                    let result = scatter.read(&view, index, source)?;
                    if result == Word::Cell {
                        self.read.get_or_insert(site);
                    }
                    (self.layout.ty(output.get()).words == 1).then_some(())?;
                    self.values.insert(output.get(), vec![result]);
                    return Some(());
                }
                let (base, result) = match (self.pattern, index) {
                    (Pattern::Mirrored { .. }, Word::Cursor)
                        if self.take_split && self.split.is_some() =>
                    {
                        (source, Word::Cell)
                    }
                    (Pattern::Mirrored { .. }, Word::ReflectedIndex)
                        if !self.take_split && self.split.is_some() =>
                    {
                        (source, Word::Cell)
                    }
                    (Pattern::GroupedAdd, Word::Cursor) => (destination, Word::Cell),
                    (Pattern::GroupedAdd, Word::GroupIndex(group))
                        if self.group.replace(group).is_none() =>
                    {
                        (source, Word::Offset(group))
                    }
                    (Pattern::SegmentedPrefix, Word::Cursor | Word::Ordinal)
                        if self.take_split && self.group.is_some() && self.copy.is_none() =>
                    {
                        let cell = if index == Word::Cursor {
                            Word::Cell
                        } else {
                            Word::PrefixPrevious
                        };
                        (destination, cell)
                    }
                    _ => return None,
                };
                if view != carrier_array(base)
                    || (result == Word::Cell && self.read.replace(site).is_some())
                {
                    return None;
                }
                (*output, vec![result])
            }
            Recipe::Buffer {
                operation: Primitive::MatrixIndexedReplace,
                operands,
                output,
            } => {
                let &[source, cell, cursor] = operands.as_ref() else {
                    return None;
                };
                let view = self.words(source)?;
                if let Pattern::FoldBridge { term: Some(_) } = self.pattern {
                    self.guard?;
                    let Word::Carrier(slot) = *view.first()? else {
                        return None;
                    };
                    let Word::Carrier(total) = self.word(cell)? else {
                        return None;
                    };
                    if self.word(cursor)? != Word::Cursor
                        || view != carrier_array(slot)
                        || self.layout.ty(source.get()) != self.layout.ty(output.get())
                    {
                        return None;
                    }
                    self.row_stores.push((site, slot, total));
                    self.values.insert(output.get(), view);
                    return Some(());
                }
                let destination = self.buffers?.destination;
                if self.layout.ty(source.get()) != self.layout.ty(output.get()) {
                    return None;
                }
                if self.row.is_some() {
                    let index = self.word(cursor)?;
                    let cell = self.word(cell)?;
                    if self.row.as_mut()?.replace(
                        site,
                        &view,
                        index,
                        cell,
                        destination,
                        self.copy.is_some(),
                    )? {
                        self.copy = Some(site);
                    }
                    self.values.insert(output.get(), view);
                    return Some(());
                }
                if self.scatter.is_some() {
                    let index = self.word(cursor)?;
                    let cell = self.word(cell)?;
                    if self.scatter.as_mut()?.replace(
                        site,
                        &view,
                        index,
                        cell,
                        destination,
                        self.copy.is_some(),
                    )? {
                        self.copy = Some(site);
                    }
                    self.values.insert(output.get(), view);
                    return Some(());
                }
                let cell = self.word(cell)?;
                let expected = match self.pattern {
                    Pattern::Mirrored { .. } => Word::Cell,
                    Pattern::GroupedAdd => Word::Added(self.group?),
                    Pattern::SegmentedPrefix => Word::PrefixSum,
                    Pattern::Selection { .. } => self.selection.as_mut()?.selected(cell)?,
                    Pattern::Scatter { .. } | Pattern::Histogram => {
                        unreachable!("bucket updates handle their own replacements")
                    }
                    Pattern::Row { .. } => unreachable!("row handles both replacements"),
                    Pattern::InactiveSuffix
                    | Pattern::FloatFold
                    | Pattern::FoldBridge { .. }
                    | Pattern::SpanLink { .. } => {
                        return None;
                    }
                };
                if self.copy.replace(site).is_some()
                    || view != carrier_array(destination)
                    || cell != expected
                    || self.word(cursor)? != Word::Cursor
                {
                    return None;
                }
                (*output, view)
            }
            Recipe::None => match action {
                Action::Scalar(Scalar::None) => return Some(()),
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let operands = operands
                        .iter()
                        .map(|value| self.word(*value))
                        .collect::<Option<Vec<_>>>()?;
                    // The subtraction's source proof includes its reached
                    // branch. Do not elide a potentially failing eager offset.
                    if *op == Op::U64Sub
                        && matches!(operands.as_slice(), [Word::Cursor, Word::Middle])
                        && (self.split.is_none() || self.take_split)
                    {
                        return None;
                    }
                    (*output, vec![self.primitive(*op, &operands)?])
                }
                _ => return None,
            },
            _ => return None,
        };
        (self.layout.ty(output.get()).words == result.len()).then_some(())?;
        self.values.insert(output.get(), result);
        Some(())
    }

    fn split(&mut self, site: usize) -> Option<bool> {
        if self.split.replace(site).is_some() || self.guard.is_none() {
            return None;
        }
        Some(self.take_split)
    }

    fn prefix_reset(&mut self, site: usize, width: u64) -> Option<bool> {
        if let Some(previous) = self.group {
            return (previous == width).then_some(!self.take_split);
        }
        let update = self.split(site)?;
        self.group = Some(width);
        Some(!update)
    }

    fn successor(&mut self, site: usize, terminator: Term) -> Option<usize> {
        Some(match terminator {
            Term::TailHeader { body, .. } | Term::Scalar(Branch::Jump(body)) => body,
            Term::Scalar(Branch::Branch { condition, yes, no }) => {
                let take = match self.word(condition)? {
                    Word::Bits(0) => false,
                    Word::Bits(1) => true,
                    Word::Active if self.guard.replace(site).is_none() => {
                        !matches!(self.pattern, Pattern::SpanLink { .. })
                    }
                    Word::WidthThrough {
                        last,
                        active_when_true,
                    } if self.group.replace(last).is_none() => active_when_true,
                    Word::Through {
                        last,
                        active_when_true,
                    } if self.guard.replace(site).is_none() => {
                        self.last = Some(last);
                        if matches!(self.pattern, Pattern::FoldBridge { term: Some(_) }) {
                            !active_when_true
                        } else {
                            active_when_true
                        }
                    }
                    Word::RowThrough {
                        last,
                        active_when_true,
                    } => {
                        self.row.as_mut()?.set_row_bound(last)?;
                        active_when_true
                    }
                    Word::SelectionThrough {
                        end,
                        active_when_true,
                    } if self.guard.replace(site).is_none() => {
                        self.selection.as_mut()?.set_end(end)?;
                        active_when_true
                    }
                    Word::FoldThrough {
                        limit,
                        active_when_true,
                    } if self.guard.replace(site).is_none() => {
                        self.fold.as_mut()?.set_limit(limit, active_when_true)?
                    }
                    Word::FoldExpression(expression) => {
                        self.guard?;
                        self.fold.as_mut()?.branch(expression, self.take_split)?
                    }
                    Word::Inactive(take) => self.split(site)? == take,
                    Word::BeforeMiddle | Word::NegativeCell => self.split(site)?,
                    Word::PrefixReset {
                        width,
                        reset_when_true,
                    } => self.prefix_reset(site, width)? == reset_when_true,
                    _ => return None,
                };
                if take { yes } else { no }
            }
            Term::Scalar(Branch::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                let (left, right) = (self.word(left)?, self.word(right)?);
                let equal = match (left, right) {
                    (Word::Bits(left), Word::Bits(right)) => left == right,
                    (Word::PrefixRemainder(width), Word::Bits(0))
                    | (Word::Bits(0), Word::PrefixRemainder(width)) => {
                        self.prefix_reset(site, width)?
                    }
                    (
                        Word::PrefixReset {
                            width,
                            reset_when_true,
                        },
                        Word::Bits(bits),
                    )
                    | (
                        Word::Bits(bits),
                        Word::PrefixReset {
                            width,
                            reset_when_true,
                        },
                    ) if bits <= 1 => {
                        (self.prefix_reset(site, width)? == reset_when_true) == (bits == 1)
                    }
                    (Word::FoldExpression(expression), Word::Bits(bits))
                    | (Word::Bits(bits), Word::FoldExpression(expression))
                        if bits <= 1 =>
                    {
                        self.guard?;
                        self.fold.as_mut()?.branch(expression, self.take_split)? == (bits == 1)
                    }
                    (Word::BeforeMiddle | Word::NegativeCell, Word::Bits(bits))
                    | (Word::Bits(bits), Word::BeforeMiddle | Word::NegativeCell)
                        if bits <= 1 =>
                    {
                        // An exhaustive Bool match may inspect the same
                        // predicate again in the false arm.
                        let take = if self.split.is_some() {
                            self.take_split
                        } else {
                            self.split(site)?
                        };
                        take == (bits == 1)
                    }
                    _ => return None,
                };
                if equal { yes } else { no }
            }
            _ => return None,
        } as usize)
    }
}

#[derive(Clone, Copy)]
struct State {
    tag: Option<u64>,
    payload: usize,
    payload_words: usize,
    buffers: Option<Buffers>,
    cursor: usize,
    pattern: Pattern,
}

impl State {
    fn basis(self, words: usize) -> Vec<Word> {
        let mut current = vec![Word::Bits(0); words];
        for lane in self.payload..self.payload + self.payload_words {
            current[lane] = Word::Carrier(lane);
        }
        if let Some(tag) = self.tag {
            current[0] = Word::Bits(tag);
        }
        current[self.cursor] = Word::Cursor;
        if let Pattern::Mirrored { first, width } | Pattern::SpanLink { first, width } =
            self.pattern
        {
            current[first] = Word::First;
            current[width] = Word::Width;
        }
        if let Pattern::Row { row, .. } = self.pattern {
            current[row] = Word::Row;
        }
        current
    }
}

pub(super) struct Analysis<'a> {
    pub plan: &'a Plan,
    pub layout: &'a Layout,
    pub flow: &'a Flow,
    pub recipes: &'a [Recipe],
    pub initial: &'a BTreeMap<usize, Initial>,
    pub owners: &'a OwnerFlow,
    pub projected: &'a ProjectedOwners,
    pub square_folds: &'a BTreeMap<usize, super::ordered_square_folds::Fold>,
    pub transfers: &'a [Vec<(usize, usize)>],
    pub consuming: &'a [bool],
    pub buffer_results: &'a [Option<(usize, usize, bool)>],
    pub prechange: &'a [Vec<usize>],
}

struct Path {
    sites: Vec<usize>,
    cursor_entry: usize,
    guard: usize,
    read: Option<usize>,
    copy: Option<usize>,
    grouping: Option<grouped_add::Grouping>,
    segments: Option<segmented_prefix::Segments>,
    scatter: Option<scatter::Proof>,
    row: Option<row_recurrence::Facts>,
    selection: Option<ordered_selection::Facts>,
    fold: Option<ordered_float_fold::Visit>,
    suffix: Option<inactive_suffix::Kernel>,
    split: bool,
}

struct Walk<'a> {
    trace: Trace<'a>,
    sites: Vec<usize>,
    cursor_entry: usize,
    next: Vec<Word>,
}

impl Analysis<'_> {
    fn walk(
        &self,
        tail: &Tail,
        state: State,
        take_split: bool,
        case: Option<row_recurrence::Case>,
        fold: Option<ordered_float_fold::Visit>,
    ) -> Option<Walk<'_>> {
        let header = tail.header() as usize;
        let latch = tail.latch() as usize;
        let carrier = tail.carrier().get();
        let next = state.basis(self.layout.ty(carrier).words);
        let mut values = BTreeMap::from([(carrier, next.clone())]);
        let suffix = matches!(state.pattern, Pattern::InactiveSuffix);
        if case.is_some() || suffix {
            for &input in &self.flow.inputs {
                if let LayoutKind::Array { element } = &self.layout.ty(input).kind
                    && element.kind == if suffix { INDEX } else { row_recurrence::BYTE }
                {
                    let view = (0..ARRAY_WORDS)
                        .map(|lane| Word::Input(input, lane))
                        .collect();
                    values.insert(input, view);
                }
            }
        }
        let mut trace = Trace {
            layout: self.layout,
            initial: self.initial,
            take_split,
            values,
            guard: None,
            split: None,
            read: None,
            copy: None,
            buffers: state.buffers,
            pattern: state.pattern,
            last: None,
            group: None,
            scatter: match state.pattern {
                Pattern::Scatter { counts } => Some(scatter::Visit::new(counts)),
                Pattern::Histogram => Some(scatter::Visit::new(state.buffers?.destination)),
                _ => None,
            },
            row: match state.pattern {
                Pattern::Row { directions, .. } => {
                    Some(row_recurrence::Visit::new(case?, directions))
                }
                _ => None,
            },
            selection: match state.pattern {
                Pattern::Selection { signed } => {
                    Some(ordered_selection::Visit::new(signed, take_split))
                }
                _ => None,
            },
            fold,
            row_stores: Vec::new(),
        };
        let mut sites = Vec::new();
        let mut cursor_entry = None;
        let mut site = header;
        while site != latch {
            if sites.len() == MAX_VISITS
                || sites.contains(&site)
                || !self.flow.reachable[site]
                || self.flow.skip_action[site]
                || self.flow.complete[site]
                || self.flow.defs[site].contains(&carrier)
                || ((case.is_some() || suffix)
                    && self.flow.defs[site]
                        .iter()
                        .any(|v| self.flow.inputs.contains(v)))
            {
                return None;
            }
            sites.push(site);
            let action = self.plan.blocks()[site].action();
            let recipe = &self.recipes[site];
            if cursor_entry.is_none() {
                match recipe {
                    Recipe::Aggregate(Aggregate::Project { source, .. })
                        if *source == tail.carrier() =>
                    {
                        cursor_entry = Some(sites.len() - 1)
                    }
                    Recipe::Aggregate(Aggregate::Observe {
                        source, offset: 0, ..
                    }) if *source == tail.carrier() && state.tag.is_some() => {}
                    Recipe::None if matches!(action, Action::Scalar(Scalar::None)) => {}
                    _ => return None,
                }
            }
            trace.step(site, recipe, action)?;
            site = trace.successor(site, self.plan.blocks()[site].terminator())?;
        }
        Some(Walk {
            trace,
            sites,
            cursor_entry: cursor_entry?,
            next,
        })
    }

    fn trace(
        &self,
        tail: &Tail,
        state: State,
        take_split: bool,
        case: Option<row_recurrence::Case>,
    ) -> Option<Path> {
        let fold =
            matches!(state.pattern, Pattern::FloatFold).then(ordered_float_fold::Visit::default);
        let Walk {
            mut trace,
            mut sites,
            cursor_entry: entry,
            mut next,
        } = self.walk(tail, state, take_split, case, fold)?;
        let latch = tail.latch() as usize;
        let carrier = tail.carrier().get();
        let guard = trace.guard?;
        let read = trace.read;
        let copy = trace.copy;
        let seed_only = matches!(state.pattern, Pattern::SegmentedPrefix) && !take_split;
        if seed_only {
            if read.is_some() || copy.is_some() {
                return None;
            }
        } else {
            read?;
            if state.buffers.is_some() {
                copy?;
            }
        }
        let grouping = match state.pattern {
            Pattern::GroupedAdd => Some(grouped_add::Grouping::new(trace.last?, trace.group?)?),
            _ => None,
        };
        let segments = match state.pattern {
            Pattern::SegmentedPrefix => {
                Some(segmented_prefix::Segments::new(trace.last?, trace.group?)?)
            }
            _ => None,
        };
        let scatter = match &trace.scatter {
            Some(visit) => Some(visit.finish(trace.last?, trace.split.is_some(), take_split)?),
            None => None,
        };
        let row = match &trace.row {
            Some(visit) => Some(visit.finish(trace.last?)?),
            None => None,
        };
        next[state.cursor] = Word::Next;
        let reached = trace.words(tail.next())?;
        let selection = match (&trace.selection, &mut trace.fold) {
            (Some(visit), _) => Some(visit.finish(&next, &reached)?),
            (_, Some(fold)) => {
                fold.finish(
                    ordered_float_fold::accumulator_lanes(self.layout.ty(carrier), state)?,
                    &next,
                    &reached,
                )?;
                None
            }
            _ if next == reached => None,
            _ => return None,
        };
        if sites[..entry].contains(&guard) {
            return None;
        }
        let suffix = if matches!(state.pattern, Pattern::InactiveSuffix) {
            Some(inactive_suffix::prove(self, tail, state, &trace, &sites)?)
        } else {
            None
        };
        sites.push(latch);
        sites.rotate_left(entry);
        Some(Path {
            cursor_entry: sites[0],
            sites,
            guard,
            read,
            copy,
            grouping,
            segments,
            scatter,
            row,
            selection,
            fold: trace.fold,
            suffix,
            split: trace.split.is_some(),
        })
    }

    fn prove(&self, tail: &Tail, state: State, ty: &Type) -> Option<Run> {
        let forward = self.trace(tail, state, true, None)?;
        let alternate = if forward.split {
            Some(self.trace(tail, state, false, None)?)
        } else {
            None
        };
        if let (Some(scatter), Some(alternate)) = (&forward.scatter, &alternate) {
            scatter
                .matches_nonnegative(alternate.scatter.as_ref()?)
                .then_some(())?;
        }
        let base = self.layout.slot(tail.carrier().get());
        let work = match state.pattern {
            Pattern::Mirrored { first, width } => Work::Mirrored {
                first: base + first,
                width: base + width,
            },
            Pattern::GroupedAdd => Work::GroupedAdd(forward.grouping?),
            Pattern::SegmentedPrefix => {
                let segments = forward.segments?;
                (alternate.as_ref()?.segments? == segments).then_some(())?;
                Work::SegmentedPrefix(segments)
            }
            Pattern::Scatter { .. } => Work::Scatter(forward.scatter?.at_base(base)),
            Pattern::Histogram => Work::Histogram(forward.scatter?.at_base(base)),
            Pattern::Row { .. }
            | Pattern::InactiveSuffix
            | Pattern::Selection { .. }
            | Pattern::FloatFold
            | Pattern::FoldBridge { .. }
            | Pattern::SpanLink { .. } => return None,
        };
        let paths = std::iter::once(&forward)
            .chain(alternate.as_ref())
            .collect::<Vec<_>>();
        self.finish(tail, state, ty, &paths, work)
    }

    fn finish(
        &self,
        tail: &Tail,
        state: State,
        ty: &Type,
        paths: &[&Path],
        work: Work,
    ) -> Option<Run> {
        let primary = paths.first()?;
        let entry = primary.cursor_entry;
        let guard = primary.guard;
        let copy = primary.copy;
        let carrier = tail.carrier().get();
        let base = self.layout.slot(carrier);
        let buffers = state.buffers.map(
            |Buffers {
                 source,
                 destination,
             }| Buffers {
                source: base + source,
                destination: base + destination,
            },
        );
        let mut replacements = Vec::new();
        if let Some(buffers) = buffers {
            replacements.push((copy?, buffers.destination + ARRAY_OWNER));
        }
        let mut extra_owners = Vec::new();
        match &work {
            Work::InactiveSuffix(suffix) => extra_owners.push(suffix.input + ARRAY_OWNER),
            Work::Scatter(scatter) => {
                replacements.push((scatter.count_write, scatter.counts + ARRAY_OWNER));
            }
            Work::Row(row) => {
                replacements.push((row.direction_write, row.direction_slot + ARRAY_OWNER));
                extra_owners.extend(row.input_slots.map(|slot| slot + ARRAY_OWNER));
            }
            Work::FloatFold(fold) => {
                extra_owners.extend(fold.array_slots().map(|slot| slot + ARRAY_OWNER));
            }
            _ => {}
        }
        let segmented = matches!(work, Work::SegmentedPrefix(_));
        let forward_guard = primary.sites.iter().position(|&site| site == guard)?;
        for alternate in paths.iter().skip(1) {
            let alternate_guard = alternate.sites.iter().position(|&site| site == guard)?;
            if (entry, guard) != (alternate.cursor_entry, alternate.guard)
                || (!segmented && (primary.read, copy) != (alternate.read, alternate.copy))
                || primary.sites[..forward_guard] != alternate.sites[..alternate_guard]
            {
                return None;
            }
        }
        let seen = paths
            .iter()
            .flat_map(|path| &path.sites)
            .copied()
            .collect::<BTreeSet<_>>();
        if !self.no_escape(&seen, &primary.sites[..=forward_guard], carrier) {
            return None;
        }
        let mut carried_owners = self
            .layout
            .ty(carrier)
            .owners
            .iter()
            .map(|lane| base + lane)
            .collect::<BTreeSet<_>>();
        let mut active = ty
            .owners
            .iter()
            .map(|lane| base + state.payload + lane)
            .filter(|&slot| {
                carried_owners.contains(&slot) && self.owners.live_at_entry(entry, slot)
            })
            .map(|slot| (slot, slot))
            .collect::<BTreeMap<_, _>>();
        for slot in extra_owners {
            self.owners.live_at_entry(entry, slot).then_some(())?;
            carried_owners.insert(slot);
            active.insert(slot, slot);
        }
        for path in paths {
            // At a segment seed the source advances the cursor without
            // claiming or replacing the array.
            let writes = if segmented && path.copy.is_none() {
                &[]
            } else {
                replacements.as_slice()
            };
            self.prove_owners(
                &path.sites,
                path.cursor_entry,
                buffers.map(|buffers| buffers.source + ARRAY_OWNER),
                writes,
                &carried_owners,
                &active,
            )?;
        }
        Some(Run {
            entry,
            guard,
            copy,
            tag: state.tag.map(|tag| (base, tag)),
            buffers,
            cursor: base + state.cursor,
            work,
        })
    }

    fn no_escape(&self, seen: &BTreeSet<usize>, replayed: &[usize], carrier: u32) -> bool {
        let skipped = seen
            .iter()
            .filter(|site| !replayed.contains(site))
            .flat_map(|&site| self.flow.defs[site].iter().copied())
            .filter(|&value| value != carrier)
            .collect::<BTreeSet<_>>();
        // The normal exit can observe the renewed carrier and values
        // recomputed on the way to its guard. Active-arm locals cannot escape.
        !(self
            .flow
            .outputs
            .iter()
            .any(|value| skipped.contains(value))
            || self.flow.uses.iter().enumerate().any(|(site, values)| {
                !seen.contains(&site) && values.iter().any(|value| skipped.contains(value))
            }))
    }

    fn prove_owners(
        &self,
        sites: &[usize],
        next_entry: usize,
        source: Option<usize>,
        replacements: &[(usize, usize)],
        carrier: &BTreeSet<usize>,
        initial: &BTreeMap<usize, usize>,
    ) -> Option<()> {
        let mut writes = BTreeMap::new();
        for &(site, owner) in replacements {
            let (old, new, true) = self.buffer_results[site]? else {
                return None;
            };
            if !initial.contains_key(&owner)
                || !self.consuming[site]
                || !self.prechange[site].is_empty()
                || writes.insert(site, (old, new, owner)).is_some()
            {
                return None;
            }
        }
        let entry = *sites.first()?;
        let local_owners = |site: usize| {
            self.flow.defs[site].iter().flat_map(|&value| {
                self.layout
                    .ty(value)
                    .owners
                    .iter()
                    .map(move |lane| self.layout.slot(value) + lane)
            })
        };
        let mut known = carrier.clone();
        known.extend(sites.iter().flat_map(|&site| local_owners(site)));
        if source.is_some_and(|slot| !initial.contains_key(&slot))
            || known
                .difference(carrier)
                .any(|&slot| self.owners.live_at_entry(entry, slot))
        {
            return None;
        }
        // Track the actual retained owner slots along each emitted source edge.
        // An outside reference cannot authorize reuse or be retired by a bypass.
        let mut held = initial.clone();
        let edges = sites
            .iter()
            .copied()
            .zip(sites.iter().copied().skip(1).chain([next_entry]));
        for (site, next) in edges {
            let mut acquired = Vec::new();
            for slot in local_owners(site) {
                let token = if let Some(&(old, new, owner)) = writes.get(&site) {
                    if slot != new
                        || held.get(&old) != Some(&owner)
                        || held.values().filter(|&&held| held == owner).count() != 1
                    {
                        return None;
                    }
                    held.remove(&old)
                } else if let Some((_, from)) =
                    self.owners.copy_lanes(site).find(|&(to, _)| to == slot)
                {
                    if !known.contains(&from) {
                        return None;
                    }
                    if self.projected.deferred.get(&site) == Some(&slot)
                        || self.owners.unused_copy_owner(site, slot)
                    {
                        None
                    } else {
                        held.get(&from).copied()
                    }
                } else {
                    // Inactive tagged lanes are packed as literal zero.
                    let Recipe::Aggregate(Aggregate::Pack { output, words }) = &self.recipes[site]
                    else {
                        return None;
                    };
                    let lane = slot.checked_sub(self.layout.slot(output.get()))?;
                    if !matches!(words.get(lane), Some(Lane::Constant(0))) {
                        return None;
                    }
                    None
                };
                acquired.push((slot, token));
            }
            for (slot, token) in acquired {
                if held.remove(&slot).is_some() && !self.owners.live_at_entry(site, slot) {
                    return None;
                }
                if let Some(token) = token {
                    held.insert(slot, token);
                }
            }
            for &(_, from) in &self.transfers[site] {
                held.remove(&from);
            }
            retire(&mut held, &known, self.owners.retire_after(site))?;
            if let Some(acquisitions) = self.projected.acquisitions.get(&(site, next)) {
                for &(to, from) in acquisitions {
                    if !known.contains(&from) || !known.contains(&to) || held.contains_key(&to) {
                        return None;
                    }
                    if let Some(owner) = held.get(&from).copied() {
                        held.insert(to, owner);
                    }
                }
            }
            retire(&mut held, &known, self.owners.retire_on_edge(site, next))?;
            if !initial
                .keys()
                .all(|owner| held.values().any(|held| held == owner))
            {
                return None;
            }
        }
        (&held == initial).then_some(())
    }

    pub(super) fn derive(&self) -> BTreeMap<usize, Run> {
        let mut runs = BTreeMap::new();
        for (iteration, control) in self.plan.iterations().iter().enumerate() {
            let Loop::Tail(tail) = control else {
                continue;
            };
            let latch = tail.latch() as usize;
            let block = &self.plan.blocks()[latch];
            if self.flow.skip_action[latch]
                || self.flow.complete[latch]
                || !matches!(block.action(), Action::Latch { iteration: at } if *at as usize == iteration)
                || block.terminator() != Term::Scalar(Branch::Jump(tail.header()))
            {
                continue;
            }
            let ty = self.layout.ty(tail.carrier().get());
            match &ty.kind {
                LayoutKind::Tagged(variants) => {
                    let mut tagged = Vec::new();
                    for (tag, variant) in variants.iter().enumerate() {
                        if let Some(ty) = &variant.ty {
                            if let Some(run) =
                                self.payload(tail, Some(tag as u64), variant.offset, ty)
                            {
                                tagged.push(run);
                            }
                        }
                    }
                    for cycle in span_cycle::derive(self, tail, &tagged) {
                        runs.entry(cycle.entry).or_insert(cycle);
                    }
                    runs.extend(tagged.into_iter().map(|run| (run.entry, run)));
                }
                LayoutKind::Product(_) => {
                    if let Some(run) = self.payload(tail, None, 0, ty) {
                        runs.insert(run.entry, run);
                    }
                }
                _ => {}
            }
        }
        runs
    }

    fn payload(&self, tail: &Tail, tag: Option<u64>, offset: usize, ty: &Type) -> Option<Run> {
        let fields = ty.fields().ok()?;
        let grouped_arrays = fields
            .iter()
            .filter_map(|field| match &field.ty.kind {
                LayoutKind::Array { element } if element.kind == INDEX => {
                    Some(offset + field.offset)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        for source in grouped_arrays.iter().copied() {
            for destination in grouped_arrays.iter().copied() {
                let pattern = if source == destination {
                    Pattern::SegmentedPrefix
                } else {
                    Pattern::GroupedAdd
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
                    if let Some(run) = self.prove(tail, state, ty) {
                        return Some(run);
                    }
                }
            }
        }
        if let Some(scatter) = scatter::derive(self, tail, tag, offset, ty) {
            return Some(scatter);
        }
        if let Some(row) = row_recurrence::derive(self, tail, tag, offset, ty) {
            return Some(row);
        }
        if let Some(selection) = ordered_selection::derive(self, tail, tag, offset, ty) {
            return Some(selection);
        }
        if let Some(fold) = ordered_float_fold::derive(self, tail, tag, offset, ty) {
            return Some(fold);
        }
        if let Some(run) = inactive_suffix::derive(self, tail, tag, offset, ty) {
            return Some(run);
        }
        if fields.len() != 5 {
            return None;
        }
        let mut arrays = Vec::new();
        let mut scalars = Vec::new();
        for field in fields {
            if field.ty.kind == INDEX {
                scalars.push(offset + field.offset);
            } else if let LayoutKind::Array { element } = &field.ty.kind {
                if !matches!(
                    element.kind,
                    LayoutKind::Scalar {
                        bytes: 8,
                        float: false,
                        ..
                    }
                ) {
                    return None;
                }
                arrays.push((offset + field.offset, element));
            } else {
                return None;
            }
        }
        let &[(a, a_element), (b, b_element)] = arrays.as_slice() else {
            return None;
        };
        let &[a_index, b_index, c_index] = scalars.as_slice() else {
            return None;
        };
        if a_element != b_element {
            return None;
        }
        // The read, replacement and backedge identify the fields by use.
        for (source, destination) in [(a, b), (b, a)] {
            for (first, width, cursor) in [
                (a_index, b_index, c_index),
                (a_index, c_index, b_index),
                (b_index, a_index, c_index),
                (b_index, c_index, a_index),
                (c_index, a_index, b_index),
                (c_index, b_index, a_index),
            ] {
                let state = State {
                    tag,
                    payload: offset,
                    payload_words: ty.words,
                    buffers: Some(Buffers {
                        source,
                        destination,
                    }),
                    cursor,
                    pattern: Pattern::Mirrored { first, width },
                };
                if let Some(run) = self.prove(tail, state, ty) {
                    return Some(run);
                }
            }
        }
        None
    }
}

fn retire(
    held: &mut BTreeMap<usize, usize>,
    known: &BTreeSet<usize>,
    slots: Vec<usize>,
) -> Option<()> {
    for slot in slots {
        if !known.contains(&slot) {
            return None;
        }
        held.remove(&slot);
    }
    Some(())
}

pub(super) struct Run {
    entry: usize,
    guard: usize,
    copy: Option<usize>,
    tag: Option<(usize, u64)>,
    buffers: Option<Buffers>,
    cursor: usize,
    work: Work,
}

enum Work {
    Mirrored { first: usize, width: usize },
    GroupedAdd(grouped_add::Grouping),
    InactiveSuffix(inactive_suffix::Kernel),
    SegmentedPrefix(segmented_prefix::Segments),
    Histogram(scatter::Proof),
    Scatter(scatter::Proof),
    Row(row_recurrence::Kernel),
    Selection(ordered_selection::Kernel),
    SpanCycle(span_cycle::Kernel),
    FloatFold(ordered_float_fold::Kernel),
}

impl Run {
    pub(super) fn summary(&self) -> (&'static str, serde_json::Value) {
        let tag = self.tag.map(|(_, tag)| tag);
        match &self.work {
            Work::Mirrored { .. } => (
                "mirrored_copy_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"copy":self.copy,"tag":tag
                }),
            ),
            Work::InactiveSuffix(k) => (
                "inactive_suffix_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"tag":tag,
                    "last":k.last,"group_width":k.width
                }),
            ),
            Work::GroupedAdd(group) => (
                "grouped_add_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"update":self.copy,"tag":tag,
                    "last":group.last,"group_width":group.width
                }),
            ),
            Work::SegmentedPrefix(segments) => (
                "segmented_prefix_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"update":self.copy,"tag":tag,
                    "last":segments.last,"segment_width":segments.width
                }),
            ),
            Work::Histogram(histogram) => (
                "indexed_histogram_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"counter_update":self.copy,
                    "tag":tag,"last":histogram.last,"last_bucket":histogram.last_bucket(),
                    "mask":histogram.index.digit.mask,"bucket_stride":histogram.index.stride,
                    "rows_per_group":histogram.index.group
                }),
            ),
            Work::Scatter(scatter) => (
                "stable_scatter_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"output_update":self.copy,
                    "counter_update":scatter.count_write,"tag":tag,"last":scatter.last,
                    "last_bucket":scatter.last_bucket(),"mask":scatter.index.digit.mask,
                    "bucket_stride":scatter.index.stride,"rows_per_group":scatter.index.group
                }),
            ),
            Work::Row(row) => (
                "score_row_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"score_update":self.copy,
                    "direction_update":row.direction_write,"tag":tag,
                    "rows":row.last_row,"columns":row.last_column,"stride":row.stride
                }),
            ),
            Work::SpanCycle(cycle) => (
                "adjacent_span_cycles",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"tag":tag,
                    "copy_entry":cycle.copy_entry,"selection_entry":cycle.selection_entry,
                    "last":cycle.last,"maximum_width":cycle.maximum_width
                }),
            ),
            Work::Selection(_) => (
                "ordered_selection_runs",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"update":self.copy,"tag":tag
                }),
            ),
            Work::FloatFold(fold) => (
                "ordered_float_range_folds",
                serde_json::json!({
                    "entry":self.entry,"guard":self.guard,"tag":tag,
                    "streams":fold.array_slots().count(),"accumulators":fold.accumulators(),
                    "indexed_stride":fold.indexed_stride(),
                    "key_extent":fold.key_extent,
                    "entry_checked_rows":fold.admitted_rows(),
                    "private_row_cycle":fold.private_row_cycle(),
                    "outer_trip_limit":fold.outer_trip_limit(),
                    "clipped_rank":fold.clipped_rank(),
                    "ordered_range_schedule_capacity":fold.schedule_capacity(),
                    "packed_neighbor_span_bytes":fold.packed_span_bytes(),
                    "direct_comparisons":fold.direct_comparisons()
                }),
            ),
        }
    }

    pub(super) fn admit_inputs(
        &mut self,
        plan: &Plan,
        flow: &Flow,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
    ) {
        if let Work::FloatFold(fold) = &mut self.work {
            fold.admit_inputs(plan, flow, b, words);
        }
    }

    pub(super) fn emit(&self, b: &mut FunctionBuilder<'_>, words: &Words) {
        match &self.work {
            &Work::Mirrored { first, width } => self.emit_copy(b, words, first, width),
            Work::InactiveSuffix(k) => k.emit(b, words),
            Work::GroupedAdd(group) => group.emit(self, b, words),
            Work::SegmentedPrefix(segments) => segments.emit(self, b, words),
            Work::Scatter(scatter) | Work::Histogram(scatter) => scatter.emit(self, b, words),
            Work::Row(row) => row.emit(self, b, words),
            Work::Selection(selection) => selection.emit(self, b, words),
            Work::SpanCycle(cycle) => cycle.emit(self, b, words),
            Work::FloatFold(fold) => fold.emit(self, b, words),
        }
    }

    fn emit_copy(&self, b: &mut FunctionBuilder<'_>, words: &Words, first: usize, width: usize) {
        let [first, width, cursor] = [first, width, self.cursor].map(|lane| words.read(b, lane));
        let (double, multiply_overflow) = b.ins().uadd_overflow(width, width);
        let (end, end_overflow) = b.ins().uadd_overflow(first, double);
        let overflow = b.ins().bor(multiply_overflow, end_overflow);
        let mut valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        let last = b.ins().iadd_imm(end, -1);
        let checks = [
            b.ins().icmp_imm(IntCC::NotEqual, first, 0),
            b.ins()
                .icmp(IntCC::UnsignedGreaterThanOrEqual, cursor, first),
            b.ins().icmp(IntCC::UnsignedLessThan, cursor, end),
            b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                last,
                (isize::MAX / 8) as i64,
            ),
        ];
        for check in checks {
            valid = b.ins().band(valid, check);
        }
        if let Some((slot, tag)) = self.tag {
            let current = words.read(b, slot);
            let matches = b.ins().icmp_imm(IntCC::Equal, current, tag as i64);
            valid = b.ins().band(valid, matches);
        }
        let lower = b.ins().iadd_imm(first, -1);
        let lower = b.ins().ishl_imm(lower, 3);
        let limit = b.ins().ishl_imm(last, 3);
        let Buffers {
            source,
            destination,
        } = self.buffers.expect("proved copy buffers");
        let src = span(b, words, source, lower, limit, last);
        let dst = span(b, words, destination, lower, limit, last);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, src.limit, dst.lower);
        let after = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, dst.limit, src.lower);
        let disjoint = b.ins().bor(before, after);
        let different_owner = b.ins().icmp(IntCC::NotEqual, src.owner, dst.owner);
        for check in [src.valid, dst.valid, disjoint, different_owner] {
            valid = b.ins().band(valid, check);
        }

        let inspect = b.create_block();
        let resume = b.create_block();
        b.ins().brif(valid, inspect, &[], resume, &[]);
        b.switch_to_block(inspect);
        guard_sole_owner(b, dst.owner, resume);
        // Both spans have been proved before the first store. The reached
        // copies cannot fail, acquire backing, or change either descriptor.
        let middle = b.ins().iadd(first, width);
        let split = b.ins().umax(middle, cursor);
        let forward_count = b.ins().isub(split, cursor);
        let reflected_count = b.ins().isub(end, split);
        let reflected_offset = b.ins().isub(split, middle);
        let reflected_index = b.ins().isub(last, reflected_offset);
        let data = cell_pointer(b, src.data, cursor);
        let output = cell_pointer(b, dst.data, cursor);
        emit_span(b, data, output, forward_count, Direction::Forward);
        let data = cell_pointer(b, src.data, reflected_index);
        let output = cell_pointer(b, dst.data, split);
        emit_span(b, data, output, reflected_count, Direction::Reflected);
        words.write(b, self.cursor, end);
        b.ins().jump(resume, &[]);
        b.switch_to_block(resume);
    }
}

struct Span {
    data: Value,
    owner: Value,
    lower: Value,
    limit: Value,
    valid: Value,
}

fn span(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    base: usize,
    low_bytes: Value,
    span_bytes: Value,
    last: Value,
) -> Span {
    let [data, length, capacity, rows, columns, owner] =
        std::array::from_fn(|lane| words.read(b, base + lane));
    let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
    let column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
    let mut valid = b.ins().bor(row, column);
    let lower = b.ins().iadd(data, low_bytes);
    let (limit, overflow) = b.ins().uadd_overflow(data, span_bytes);
    let checks = [
        b.ins().icmp_imm(IntCC::NotEqual, data, 0),
        b.ins().icmp_imm(IntCC::Equal, overflow, 0),
        b.ins().icmp(IntCC::UnsignedLessThanOrEqual, last, length),
        b.ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, length, capacity),
    ];
    for check in checks {
        valid = b.ins().band(valid, check);
    }
    Span {
        data,
        owner,
        lower,
        limit,
        valid,
    }
}

fn cell_pointer(b: &mut FunctionBuilder<'_>, data: Value, index: Value) -> Value {
    let ordinal = b.ins().iadd_imm(index, -1);
    let byte = b.ins().ishl_imm(ordinal, 3);
    b.ins().iadd(data, byte)
}

fn emit_span(
    b: &mut FunctionBuilder<'_>,
    source: Value,
    destination: Value,
    count: Value,
    direction: Direction,
) {
    let pairs = b.create_block();
    let tail = b.create_block();
    for block in [pairs, tail] {
        for _ in 0..3 {
            b.append_block_param(block, types::I64);
        }
    }
    let two_or_more = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 2);
    let args = [source.into(), destination.into(), count.into()];
    b.ins().brif(two_or_more, pairs, &args, tail, &args);

    b.switch_to_block(pairs);
    let [source, destination, left] = b.block_params(pairs).try_into().expect("copy pair lanes");
    let flags = MemFlags::new();
    let (data, source_step) = match direction {
        Direction::Forward => (b.ins().load(types::I8X16, flags, source, 0), 16),
        Direction::Reflected => {
            let data = b.ins().load(types::I8X16, flags, source, -8);
            // The two inputs are identical. Address the wrapped bytes in the
            // second input so AArch64 selects a contiguous extraction.
            let bytes: [u8; 16] = std::array::from_fn(|lane| (lane + 8) as u8);
            let mask = b
                .func
                .dfg
                .immediates
                .push(ConstantData::from(bytes.as_slice()));
            (b.ins().shuffle(data, data, mask), -16)
        }
    };
    b.ins().store(flags, data, destination, 0);
    let source = b.ins().iadd_imm(source, source_step);
    let destination = b.ins().iadd_imm(destination, 16);
    let remaining = b.ins().iadd_imm(left, -2);
    let more = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let args = [source.into(), destination.into(), remaining.into()];
    b.ins().brif(more, pairs, &args, tail, &args);
    b.seal_block(pairs);

    b.switch_to_block(tail);
    b.seal_block(tail);
    let [source, destination, left] = b.block_params(tail).try_into().expect("copy tail lanes");
    let last = b.create_block();
    let done = b.create_block();
    b.ins().brif(left, last, &[], done, &[]);
    b.switch_to_block(last);
    b.seal_block(last);
    let data = b.ins().load(types::I64, flags, source, 0);
    b.ins().store(flags, data, destination, 0);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    b.seal_block(done);
}
