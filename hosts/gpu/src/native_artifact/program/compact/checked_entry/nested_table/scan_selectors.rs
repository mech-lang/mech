//! Unsigned selector ranges. Wrapping arithmetic is admitted here only when
//! the ordinary mathematical range fits in U64 at every operation.

use super::{
    CompactPortKind, Kind, Op, Site, SourceValue as Value, scan_rows, scan_values::Transport,
};
use super::{Place, scan_values::available};
use mech_core::{ValueData, snapshot::SequenceView};
use mech_engine::native_artifact::{NativeCollectionSource, NativeControlLoop, NativeCollectionPrimitive};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(in crate::native_artifact::program::compact::checked_entry) struct Range {
    pub minimum: u64,
    pub maximum: u64,
}

impl Range {
    fn constant(value: u64) -> Self {
        Self {
            minimum: value,
            maximum: value,
        }
    }

    fn up_to(maximum: u64) -> Self {
        Self {
            minimum: 0,
            maximum,
        }
    }

    fn join(self, other: Self) -> Self {
        Self {
            minimum: self.minimum.min(other.minimum),
            maximum: self.maximum.max(other.maximum),
        }
    }

    fn exact(self) -> Option<u64> {
        (self.minimum == self.maximum).then_some(self.maximum)
    }

    fn sum(self, rhs: Self) -> Option<Self> {
        Some(Self {
            minimum: self.minimum.checked_add(rhs.minimum)?,
            maximum: self.maximum.checked_add(rhs.maximum)?,
        })
    }

    fn difference(self, rhs: Self) -> Option<Self> {
        Some(Self {
            minimum: self.minimum.checked_sub(rhs.maximum)?,
            maximum: self.maximum.checked_sub(rhs.minimum)?,
        })
    }

    fn product(self, rhs: Self) -> Option<Self> {
        Some(Self {
            minimum: self.minimum.checked_mul(rhs.minimum)?,
            maximum: self.maximum.checked_mul(rhs.maximum)?,
        })
    }
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact::checked_entry::nested_table) struct ProvenLimit {
    pub value: Value,
    pub definition: Site,
    pub maximum: u64,
}

pub(in crate::native_artifact::program::compact::checked_entry::nested_table) fn range(
    values: &Transport<'_, '_>,
    value: Value,
    at: Site,
    limit: Option<ProvenLimit>,
) -> Option<Range> {
    if values.shape.kind(value) != Some(Kind::U64) {
        return None;
    }
    let mut solver = Solver {
        values,
        limit,
        active: BTreeSet::new(),
        solved: BTreeMap::new(),
    };
    solver.at(value, at)
}

struct Solver<'a, 's, 'p> {
    values: &'a Transport<'s, 'p>,
    limit: Option<ProvenLimit>,
    active: BTreeSet<(u32, Site)>,
    solved: BTreeMap<(u32, Site), Option<Range>>,
}

impl Solver<'_, '_, '_> {
    fn at(&mut self, value: Value, at: Site) -> Option<Range> {
        let key = (value.get(), at);
        if let Some(&answer) = self.solved.get(&key) {
            return answer;
        }
        if self.active.len() >= 48 || !self.active.insert(key) {
            return None;
        }
        let inferred = self.bounds(value, at);
        let answer = self.guard(value, at).map_or(inferred, |guarded| {
            if let Some(inferred) = inferred {
                let minimum = inferred.minimum.max(guarded.minimum);
                let maximum = inferred.maximum.min(guarded.maximum);
                (minimum <= maximum).then_some(Range { minimum, maximum })
            } else {
                Some(guarded)
            }
        });
        self.active.remove(&key);
        self.solved.insert(key, answer);
        answer
    }

    fn bounds(&mut self, value: Value, at: Site) -> Option<Range> {
        let shape = self.values.shape;
        if let Some(value) = shape.u64(value) {
            return Some(Range::constant(value));
        }
        let sources = self.values.sources(Place::value(value, at))?;
        let mut range: Option<Range> = None;
        for source in sources {
            if !source.fields.is_empty() {
                return None;
            }
            let source = self.leaf(source.value, source.at)?;
            range = Some(range.map_or(source, |old| old.join(source)));
        }
        range
    }

    fn guard(&self, value: Value, at: Site) -> Option<Range> {
        let shape = self.values.shape;
        let scope = shape.scope(at);
        shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .filter_map(|(site, block)| {
                let site = site as Site;
                if block.iteration() != scope || site == at {
                    return None;
                }
                let (test, _, _) = shape.branch(site)?;
                let comparison = |op| {
                    let (definition, &[left, right]) = shape.primitive(test, op)? else {
                        return None;
                    };
                    if !available(shape, definition, site) || left != value {
                        return None;
                    }
                    shape.u64(right)
                };
                let range = if let Some(maximum) = comparison(Op::U64Le).or_else(|| comparison(Op::U64Lt)?.checked_sub(1)) {
                    Range::up_to(maximum)
                } else {
                    let minimum = comparison(Op::U64Ge).or_else(|| comparison(Op::U64Gt)?.checked_add(1))?;
                    Range { minimum, maximum: u64::MAX }
                };
                shape.true_edge_precedes(site, at).then_some(range)
            })
            .reduce(|a, b| Range { minimum: a.minimum.max(b.minimum), maximum: a.maximum.min(b.maximum) })
    }

    fn guarded_byte_maximum(&self, value: Value, at: Site) -> Option<u64> {
        let shape = self.values.shape;
        let (row, _, _) = shape.guarded_integer(value, at, Kind::U8)?;
        let mut maximum = 0;
        for source in self.values.sources(Place::value(row, at))? {
            if !source.fields.is_empty()
                || scan_rows::kind(shape, source.value) != Some(CompactPortKind::U8)
            {
                return None;
            }
            let constant = shape
                .plan()
                .constants()
                .iter()
                .find(|constant| constant.value() == source.value)?;
            let ValueData::Matrix(matrix) = constant.constant().data() else {
                return None;
            };
            let bound = match matrix.elements() {
                SequenceView::U8(values) => values.iter().copied().max().unwrap_or(0),
                SequenceView::Values(values) => values.iter().try_fold(0, |bound, value| {
                    let ValueData::U8(word) = value else { return None };
                    Some(bound.max(*word))
                })?,
                _ => return None,
            };
            maximum = maximum.max(bound);
        }
        Some(u64::from(maximum))
    }

    fn collection_element(&mut self, value: Value, site: Site) -> Option<Range> {
        let shape = self.values.shape;
        let super::Action::CollectionElement { iteration } = shape.action(site) else { return None };
        let NativeControlLoop::Collection(cursor) = shape.plan().iterations().get(*iteration as usize)? else { return None };
        if cursor.body() != site || cursor.element() != Some(value) {
            return None;
        }
        let NativeCollectionSource::U64Range(range) = cursor.source() else { return None };
        let &[start, end] = range.operands();
        let minimum = self.at(start, range.prepare())?.minimum;
        let end = self.at(end, range.prepare())?.maximum;
        let maximum = match range.template().primitive() {
            NativeCollectionPrimitive::RangeInclusive => end,
            NativeCollectionPrimitive::RangeExclusive => end.checked_sub(1)?,
            _ => return None,
        };
        (minimum <= maximum).then_some(Range { minimum, maximum })
    }

    fn constant_word_mask(&mut self, value: Value, at: Site, mask: u64) -> Option<Range> {
        let shape = self.values.shape;
        let (cast, &[word]) = shape.primitive(value, Op::U32ToU64)? else { return None };
        let read = shape.site(word)?;
        let super::Action::LibraryCall { template, operands, output } = shape.action(read) else { return None };
        let &[row, index] = operands.as_ref() else { return None };
        if *output != word || template.primitive() != NativeCollectionPrimitive::MatrixScalarAccess
            || !available(shape, read, cast) || !available(shape, cast, at)
        {
            return None;
        }
        let constant = shape.plan().constants().iter().find(|constant| constant.value() == row)?;
        let ValueData::Matrix(matrix) = constant.constant().data() else { return None };
        let Range { minimum, maximum } = self.at(index, read)?;
        let start = usize::try_from(minimum.checked_sub(1)?).ok()?;
        let stop = usize::try_from(maximum).ok()?;
        fn masked_bounds(mut words: impl Iterator<Item = Option<u32>>, mask: u64) -> Option<(u64, u64)> {
            words.try_fold((u64::MAX, 0), |(minimum, maximum), word| {
                let value = u64::from(word?) & mask;
                Some((minimum.min(value), maximum.max(value)))
            })
        }
        let (minimum, maximum) = match matrix.elements() {
            SequenceView::U32(words) => masked_bounds(words.get(start..stop)?.iter().copied().map(Some), mask),
            SequenceView::Values(words) => masked_bounds(words.get(start..stop)?.iter().map(|word| {
                if let ValueData::U32(word) = word { Some(*word) } else { None }
            }), mask),
            _ => None,
        }?;
        (minimum <= maximum).then_some(Range { minimum, maximum })
    }

    fn leaf(&mut self, value: Value, at: Site) -> Option<Range> {
        let shape = self.values.shape;
        if let Some(value) = shape.u64(value) {
            return Some(Range::constant(value));
        }
        let site = shape.site(value)?;
        if !available(shape, site, at) || shape.kind(value) != Some(Kind::U64) {
            return None;
        }
        if let Some(limit) = self.limit
            && limit.value == value
            && limit.definition == site
        {
            return Some(Range::up_to(limit.maximum));
        }
        if let Some(range) = self.collection_element(value, site) {
            return Some(range);
        }
        let operands = |op| {
            let (_, values) = shape.primitive(value, op)?;
            <[Value; 2]>::try_from(values).ok()
        };
        if let Some([a, b]) = operands(Op::U64BitAnd) {
            let (bits, mask) = if let Some(mask) = shape.u64(b) {
                (a, mask)
            } else {
                (b, shape.u64(a)?)
            };
            return (shape.kind(bits) == Some(Kind::U64)).then(|| {
                self.constant_word_mask(bits, site, mask).unwrap_or(Range::up_to(mask))
            });
        }
        for (op, kind, maximum) in [
            (Op::U8ToU64, Kind::U8, u64::from(u8::MAX)),
            (Op::U16ToU64, Kind::U16, u64::from(u16::MAX)),
            (Op::U32ToU64, Kind::U32, u64::from(u32::MAX)),
        ] {
            if let Some((_, &[arg])) = shape.primitive(value, op) {
                if shape.kind(arg) != Some(kind) {
                    return None;
                }
                let maximum = if kind == Kind::U8 {
                    self.guarded_byte_maximum(arg, site).unwrap_or(maximum)
                } else {
                    maximum
                };
                return Some(Range::up_to(maximum));
            }
        }
        if let Some([a, b]) = operands(Op::U64Add).or_else(|| operands(Op::U64WrappingAdd)) {
            return self.at(a, site)?.sum(self.at(b, site)?);
        }
        if let Some([a, b]) = operands(Op::U64Sub).or_else(|| operands(Op::U64WrappingSub)) {
            return self.at(a, site)?.difference(self.at(b, site)?);
        }
        if let Some([a, b]) = operands(Op::U64Mul).or_else(|| operands(Op::U64WrappingMul)) {
            return self.at(a, site)?.product(self.at(b, site)?);
        }
        if let Some([base, shift]) = operands(Op::U64ShrWrap) {
            let shift = u32::try_from(self.at(shift, site)?.exact()?).ok()?;
            let base = self.at(base, site).unwrap_or(Range::up_to(u64::MAX));
            return Some(Range {
                minimum: base.minimum.checked_shr(shift)?,
                maximum: base.maximum.checked_shr(shift)?,
            });
        }
        if let Some([base, shift]) = operands(Op::U64ShlWrap) {
            let shift = self.at(shift, site)?;
            let high = u32::try_from(shift.maximum).ok()?;
            let low = u32::try_from(shift.minimum).ok()?;
            let base = self.at(base, site)?;
            if base.maximum > u64::MAX.checked_shr(high)? {
                return None;
            }
            return Some(Range {
                minimum: base.minimum.checked_shl(low)?,
                maximum: base.maximum.checked_shl(high)?,
            });
        }
        if let Some([a, b]) = operands(Op::U64BitOr) {
            let fill = |upper: u64| u64::MAX.checked_shr(upper.leading_zeros()).unwrap_or(0);
            let a = self.at(a, site)?;
            let b = self.at(b, site)?;
            return Some(Range::up_to(fill(a.maximum) | fill(b.maximum)));
        }
        None
    }
}
