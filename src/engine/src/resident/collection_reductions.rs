//! Physical reductions over admitted collection storage. The caller funds
//! traversal and publication before constructing a reduced result.
use mech_core::snapshot::SequenceView;
use mech_core::{Value, ValueData};

/// A private row of one-based positions selected by a canonical String set.
/// Each probe is a complete single-byte grapheme. The fixed-width mask
/// preserves probe order, including repeated probes, without owning strings.
pub struct AsciiMembershipPositions<'a> {
    keys: &'a [mech_core::snapshot::CanonicalKeyValue],
    probes: &'a [u8],
    start: u64,
    include_last: bool,
}

impl<'a> AsciiMembershipPositions<'a> {
    pub fn supports_probes(probes: &str) -> bool {
        probes.len() <= u64::BITS as usize
            && crate::intrinsics::text_graphemes::is_ascii_without_crlf(probes)
    }

    pub fn new(
        probes: &'a str,
        set: &'a Value,
        start: u64,
        count: u64,
        include_last: bool,
    ) -> Option<Self> {
        let ValueData::Set(set) = set.data() else {
            return None;
        };
        if count == 0 || !Self::supports_probes(probes) {
            return None;
        }
        let offset = usize::try_from(start.checked_sub(1)?).ok()?;
        let end = offset.checked_add(usize::try_from(count).ok()?)?;
        Some(Self {
            keys: set.elements(),
            probes: probes.as_bytes().get(offset..end)?,
            start,
            include_last,
        })
    }

    pub fn comparison_work(&self) -> u64 {
        // A lookup follows one binary-search path and compares at most one
        // byte per key. The probe is ASCII even when the key is Unicode.
        let depth = usize::BITS - self.keys.len().leading_zeros();
        (self.probes.len() as u64) * u64::from(depth) * 16
    }

    pub fn compute_work(&self) -> u64 {
        self.comparison_work() + 128 + (self.probes.len() as u64) * 16
    }

    pub fn mask(&self) -> Option<u64> {
        let mut mask = 0;
        for (i, probe) in self.probes.iter().enumerate() {
            if super::set::contains_canonical_string(self.keys, core::slice::from_ref(probe))? {
                mask |= 1u64 << i;
            }
        }
        if self.include_last {
            mask |= 1u64 << (self.probes.len() - 1);
        }
        Some(mask)
    }

    pub fn positions(&self, mut mask: u64) -> impl Iterator<Item = u64> {
        let start = self.start;
        core::iter::from_fn(move || {
            if mask == 0 {
                return None;
            }
            let next = mask.trailing_zeros();
            mask &= mask - 1;
            Some(start + u64::from(next))
        })
    }
}

/// Only an unrestricted row may have its filtered intermediate elided.
/// Bounded dimensions can reject an otherwise valid count at finalization.
pub fn unrestricted_row(schema: &mech_core::Schema, kind: CountKeyKind) -> bool {
    use mech_core::{DimensionExpr as D, SchemaBody as S};
    matches!((schema.body(), schema.dimension_parameters()),
        (S::Matrix { element, dimensions }, [length])
        if kind.matches(element)
            && matches!(dimensions.as_ref(), [D::Constant(1), D::Parameter(id)] if id.get() == 0)
            && length.lower_bound() == &D::Constant(0) && length.upper_bound().is_none())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountKeyKind {
    String,
    U64,
}

impl CountKeyKind {
    pub fn from_element(element: &mech_core::SchemaBody) -> Option<Self> {
        use mech_core::{IntegerWidth, SchemaBody};
        match element {
            SchemaBody::String => Some(Self::String),
            SchemaBody::UnsignedInteger(IntegerWidth::W64) => Some(Self::U64),
            _ => None,
        }
    }

    pub fn matches(self, element: &mech_core::SchemaBody) -> bool {
        Self::from_element(element) == Some(self)
    }
}

#[derive(Clone, Copy)]
pub enum CountInputs<'a> {
    String(&'a [Box<str>], &'a [Box<str>]),
    U64(&'a [u64], &'a [u64]),
}

pub enum CountWork {
    Metadata(u64),
    Compare(u64),
}

pub enum CountPlan<'a> {
    String {
        keys: &'a [Box<str>],
        probes: &'a [Box<str>],
        ordered: bool,
        maximum_bytes: u64,
    },
    Dense {
        keys: &'a [u64],
        base: u64,
        width: usize,
    },
    Ordered {
        keys: &'a [u64],
        probes: &'a [u64],
    },
    Unordered {
        keys: &'a [u64],
        probes: &'a [u64],
    },
}

impl<'a> CountInputs<'a> {
    pub fn new(kind: CountKeyKind, keys: &'a Value, probes: &'a Value) -> Option<Self> {
        let (ValueData::Matrix(keys), ValueData::Matrix(probes)) = (keys.data(), probes.data())
        else {
            return None;
        };
        match (kind, keys.elements(), probes.elements()) {
            (CountKeyKind::String, SequenceView::String(keys), SequenceView::String(probes)) => {
                Some(Self::String(keys, probes))
            }
            (CountKeyKind::U64, SequenceView::U64(keys), SequenceView::U64(probes)) => {
                Some(Self::U64(keys, probes))
            }
            _ => None,
        }
    }

    pub fn probe_count(self) -> usize {
        match self {
            Self::String(_, probes) => probes.len(),
            Self::U64(_, probes) => probes.len(),
        }
    }

    pub fn prepare<E>(
        self,
        mut charge: impl FnMut(CountWork) -> Result<(), E>,
        overflow: impl Fn() -> E,
    ) -> Result<CountPlan<'a>, E> {
        let plan = match self {
            Self::String(keys, probes) => {
                charge(CountWork::Metadata(
                    metadata_work(keys.len(), probes.len()).ok_or_else(&overflow)?,
                ))?;
                let maximum_bytes = maximum_key_bytes(keys, probes);
                charge(CountWork::Compare(
                    order_work(probes.len(), maximum_bytes).ok_or_else(&overflow)?,
                ))?;
                let ordered = ordered(probes);
                charge(CountWork::Compare(
                    counting_work(keys.len(), probes.len(), maximum_bytes, ordered)
                        .ok_or_else(&overflow)?,
                ))?;
                CountPlan::String {
                    keys,
                    probes,
                    ordered,
                    maximum_bytes,
                }
            }
            Self::U64(keys, probes) => {
                let width = probes.len() as u64;
                charge(CountWork::Compare(
                    width.checked_mul(2).ok_or_else(&overflow)?,
                ))?;
                let (plan, comparisons_per_key) = if let (Some(&first), Some(&last)) =
                    (probes.first(), probes.last())
                    && last.checked_sub(first) == width.checked_sub(1)
                    && probes
                        .windows(2)
                        .all(|pair| pair[1].checked_sub(pair[0]) == Some(1))
                {
                    (
                        CountPlan::Dense {
                            keys,
                            base: first,
                            width: probes.len(),
                        },
                        1,
                    )
                } else if probes.windows(2).all(|pair| pair[0] <= pair[1]) {
                    (
                        CountPlan::Ordered { keys, probes },
                        u64::from(width.checked_ilog2().unwrap_or(0)) + 3,
                    )
                } else {
                    (CountPlan::Unordered { keys, probes }, width)
                };
                charge(CountWork::Compare(
                    (keys.len() as u64)
                        .checked_mul(comparisons_per_key)
                        .and_then(|work| work.checked_add(width))
                        .ok_or_else(&overflow)?,
                ))?;
                plan
            }
        };
        Ok(plan)
    }
}

impl CountPlan<'_> {
    pub fn fill(self, counts: &mut [u64]) {
        match self {
            Self::String {
                keys,
                probes,
                ordered,
                maximum_bytes,
            } => {
                count(keys, probes, ordered, maximum_bytes, counts);
            }
            Self::Dense { keys, base, width } => {
                assert_eq!(counts.len(), width);
                counts.fill(0);
                for &key in keys {
                    let offset = key.wrapping_sub(base);
                    if offset < counts.len() as u64 {
                        counts[offset as usize] += 1;
                    }
                }
            }
            Self::Ordered { keys, probes } => count_ordered(keys, probes, counts),
            Self::Unordered { keys, probes } => count_unordered(keys, probes, counts),
        }
    }
}

fn count_ordered<T: Ord>(keys: &[T], probes: &[T], counts: &mut [u64]) {
    assert_eq!(counts.len(), probes.len());
    counts.fill(0);
    for key in keys {
        let index = probes.partition_point(|probe| probe < key);
        if probes.get(index) == Some(key) {
            counts[index] += 1;
        }
    }
    for index in 1..probes.len() {
        if probes[index] == probes[index - 1] {
            counts[index] = counts[index - 1];
        }
    }
}

fn count_unordered<T: Eq>(keys: &[T], probes: &[T], counts: &mut [u64]) {
    assert_eq!(counts.len(), probes.len());
    for (probe, count) in probes.iter().zip(counts) {
        *count = keys.iter().filter(|key| *key == probe).count() as u64;
    }
}

/// A canonical optional matrix whose checked schema proves each payload kind.
#[derive(Clone, Copy)]
pub struct OptionalU64s<'a>(OptionalU64Backing<'a>);

#[derive(Clone, Copy)]
enum OptionalU64Backing<'a> {
    Packed(&'a [Option<u64>]),
    Values(&'a [ValueData]),
}

impl<'a> OptionalU64s<'a> {
    pub fn new(value: &'a Value, schemas: &mech_core::SchemaTable) -> Option<Self> {
        use mech_core::{IntegerWidth, SchemaBody};
        let SchemaBody::Matrix { element, .. } = value.validate_against(schemas).ok()?.body()
        else {
            return None;
        };
        if !matches!(element.as_ref(), SchemaBody::Option(payload)
            if payload.as_ref() == &SchemaBody::UnsignedInteger(IntegerWidth::W64))
        {
            return None;
        }
        let ValueData::Matrix(matrix) = value.data() else {
            return None;
        };
        match matrix.elements() {
            SequenceView::OptionalU64(elements) => Some(Self(OptionalU64Backing::Packed(elements))),
            SequenceView::Values(elements) => Some(Self(OptionalU64Backing::Values(elements))),
            _ => None,
        }
    }

    pub fn element_count(self) -> usize {
        match self.0 {
            OptionalU64Backing::Packed(values) => values.len(),
            OptionalU64Backing::Values(values) => values.len(),
        }
    }

    pub fn present(self) -> impl Iterator<Item = u64> + 'a {
        let (packed, values) = match self.0 {
            OptionalU64Backing::Packed(packed) => (packed, &[][..]),
            OptionalU64Backing::Values(values) => (&[][..], values),
        };
        packed
            .iter()
            .copied()
            .flatten()
            .chain(values.iter().filter_map(|element| match element {
                ValueData::Option(Some(payload)) => match payload.as_ref() {
                    ValueData::U64(number) => Some(*number),
                    _ => unreachable!("validated optional U64 payload"),
                },
                ValueData::Option(None) => None,
                _ => unreachable!("validated optional U64 element"),
            }))
    }
}

/// A proved one-byte lookup from a canonical String-to-U64 map.
pub struct AsciiWordProjection<'a> {
    bytes: &'a [u8],
    table: [u64; 128],
}

impl<'a> AsciiWordProjection<'a> {
    pub const WORKSPACE_BYTES: u64 = core::mem::size_of::<Self>() as u64 + 128;

    /// Whole scans, key comparisons and the table's fixed setup. Callers
    /// admit this bound before examining the representation.
    pub fn work(bytes: usize) -> Option<u64> {
        u64::try_from(bytes).ok()?.checked_mul(8)?.checked_add(1024)
    }

    pub fn new(map: &Value, text: &'a str) -> Option<Self> {
        let ValueData::Map(map) = map.data() else {
            return None;
        };
        if map.entries().len() > 128
            || !crate::intrinsics::text_graphemes::is_ascii_without_crlf(text)
        {
            return None;
        }
        let mut table = [0; 128];
        let mut present = [false; 128];
        for entry in map.entries() {
            let (ValueData::String(key), ValueData::U64(word)) =
                (entry.key().data(), entry.value())
            else {
                return None;
            };
            let &[byte] = key.as_bytes() else {
                return None;
            };
            let slot = present.get_mut(usize::from(byte))?;
            *slot = true;
            table[usize::from(byte)] = *word;
        }
        let bytes = text.as_bytes();
        if bytes.iter().any(|&byte| !present[usize::from(byte)]) {
            return None;
        }
        Some(Self { bytes, table })
    }

    pub fn words(&self) -> impl ExactSizeIterator<Item = u64> + '_ {
        self.bytes.iter().map(|&byte| self.table[usize::from(byte)])
    }
}

#[derive(Clone, Copy, Debug)]
pub enum WordComparison {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl WordComparison {
    pub fn from_scalar(op: crate::native_scalar::NativeScalarOp, reversed: bool) -> Option<Self> {
        use crate::native_scalar::NativeScalarOp::*;
        Some(match (op, reversed) {
            (U64Eq, _) => Self::Eq,
            (U64Ne, _) => Self::Ne,
            (U64Lt, false) | (U64Gt, true) => Self::Lt,
            (U64Le, false) | (U64Ge, true) => Self::Le,
            (U64Gt, false) | (U64Lt, true) => Self::Gt,
            (U64Ge, false) | (U64Le, true) => Self::Ge,
            _ => return None,
        })
    }

    pub(super) fn test(self, current: u64, previous: u64) -> bool {
        match self {
            Self::Eq => current == previous,
            Self::Ne => current != previous,
            Self::Lt => current < previous,
            Self::Le => current <= previous,
            Self::Gt => current > previous,
            Self::Ge => current >= previous,
        }
    }
}

pub(super) fn packed_word_vector(value: &Value) -> Option<&[u64]> {
    let schemas = value.schemas()?;
    let schema = value.validate_against(&schemas).ok()?;
    let (rows, columns) =
        super::numeric::snapshot_matrix_dimensions(value, schema.body()).ok()?;
    if rows != 1 && columns != 1 {
        return None;
    }
    let ValueData::Matrix(matrix) = value.data() else {
        return None;
    };
    match matrix.elements() {
        SequenceView::U64(words) => Some(words),
        _ => None,
    }
}

pub(super) struct IndexedWordSelection<'a> {
    words: &'a [u64],
    first: u64,
    comparison: WordComparison,
    against: u64,
}

impl<'a> IndexedWordSelection<'a> {
    pub(super) fn new(
        source: &'a Value,
        first: u64,
        count: u64,
        comparison: WordComparison,
        against: u64,
    ) -> Option<Self> {
        let from = first.checked_sub(1)?;
        let to = from.checked_add(count)?;
        if to > mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX {
            return None;
        }
        let words = packed_word_vector(source)?
            .get(usize::try_from(from).ok()?..usize::try_from(to).ok()?)?;
        Some(Self {
            words,
            first,
            comparison,
            against,
        })
    }

    /// Prepay counting the result and filling its exact admitted capacity.
    pub(super) fn work(&self) -> Option<u64> {
        u64::try_from(self.words.len()).ok()?.checked_mul(8)?.checked_add(64)
    }

    pub(super) fn matching(&self, yield_index: bool) -> impl Iterator<Item = u64> + '_ {
        self.words.iter().enumerate().filter_map(move |(ordinal, &word)| {
            self.comparison.test(word, self.against).then_some(if yield_index {
                self.first + ordinal as u64
            } else {
                word
            })
        })
    }
}

/// The exact ordinals of a packed U64 row or column that survive a proved
/// `i > 1` guard and a comparison of elements at `i` and `i - 1`.
pub struct AdjacentWordPositions<'a> {
    words: &'a [u64],
    first: u64,
    comparison: WordComparison,
}

impl<'a> AdjacentWordPositions<'a> {
    pub fn new(
        keys: &'a Value,
        start: u64,
        count: u64,
        comparison: WordComparison,
    ) -> Option<Self> {
        let words = packed_word_vector(keys)?;
        let last = start.checked_add(count.checked_sub(1)?)?;
        let first = start.max(2);
        let words = if first > last {
            &[]
        } else {
            if last > mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX {
                return None;
            }
            words.get(usize::try_from(first - 2).ok()?..usize::try_from(last).ok()?)?
        };
        Some(Self {
            words,
            first,
            comparison,
        })
    }

    /// Fund both traversals before counting or filling the packed result.
    pub fn work(&self) -> Option<u64> {
        u64::try_from(self.words.len())
            .ok()?
            .checked_mul(8)?
            .checked_add(64)
    }

    pub fn matching(&self) -> impl Iterator<Item = u64> + '_ {
        self.words
            .windows(2)
            .enumerate()
            .filter_map(move |(offset, pair)| {
                self.comparison
                    .test(pair[1], pair[0])
                    .then_some(self.first + offset as u64)
            })
    }
}

pub fn strings(value: &Value) -> Option<&[Box<str>]> {
    match value.data() {
        ValueData::Matrix(matrix) => match matrix.elements() {
            SequenceView::String(values) => Some(values),
            _ => None,
        },
        _ => None,
    }
}

/// Upper bound for the initial metadata traversal. The second pass checks
/// probe order only after the caller has also funded comparisons.
fn metadata_work(source: usize, probes: usize) -> Option<u64> {
    u64::try_from(source.checked_add(probes)?)
        .ok()?
        .checked_add(1)
}
pub fn maximum_key_bytes(source: &[Box<str>], probes: &[Box<str>]) -> u64 {
    source
        .iter()
        .chain(probes)
        .map(|s| s.len() as u64)
        .max()
        .unwrap_or(0)
        .max(1)
}
fn order_work(probes: usize, bytes: u64) -> Option<u64> {
    u64::try_from(probes.saturating_sub(1))
        .ok()?
        .checked_mul(bytes)
}
fn ordered(probes: &[Box<str>]) -> bool {
    probes.windows(2).all(|pair| pair[0] <= pair[1])
}

// A count can reach source.len(), including when that length is a power of two.
fn packed_count_bits(source: usize, maximum_key_bytes: u64) -> Option<u32> {
    let bits = u64::BITS - (source as u64).leading_zeros();
    let capacity = (u64::BITS - bits) / 9;
    (source > 0 && maximum_key_bytes <= u64::from(capacity)).then_some(bits)
}

fn counting_work(source: usize, probes: usize, bytes: u64, ordered: bool) -> Option<u64> {
    let probes = u64::try_from(probes).ok()?;
    if probes == 0 {
        return Some(0);
    }
    if ordered && packed_count_bits(source, bytes).is_some() {
        // Encode each key once. Each input then costs a logarithmic number
        // of word comparisons. Each output costs one duplicate comparison.
        let encodings = (source as u64).checked_add(probes)?.checked_mul(bytes)?;
        let searches = (source as u64).checked_mul(u64::from(probes.ilog2()) + 2)?;
        return encodings.checked_add(searches)?.checked_add(probes);
    }
    let checks = if ordered {
        u64::from(probes.ilog2()) + 3
    } else {
        probes
    };
    (source as u64)
        .checked_mul(checks)?
        .checked_add(probes)?
        .checked_mul(bytes)
}

/// Keep every requested probe in its original position, including absent
/// and duplicated probes. Ordered probes allow a binary search per input.
fn count(source: &[Box<str>], probes: &[Box<str>], ordered: bool, bytes: u64, counts: &mut [u64]) {
    assert_eq!(probes.len(), counts.len());
    if probes.is_empty() {
        return;
    }
    if ordered
        && let Some(bits) = packed_count_bits(source.len(), bytes)
        && count_packed(source, probes, bits, bytes as usize, counts).is_some()
    {
        return;
    }
    if ordered {
        count_ordered(source, probes, counts);
    } else {
        count_unordered(source, probes, counts);
    }
}

// The high bits are the immutable search key. The low bits have room for
// every input to match the same probe. Incrementing preserves search order
// across distinct keys and leaves the first duplicate as the lower bound.
fn count_packed(
    source: &[Box<str>],
    probes: &[Box<str>],
    count_bits: u32,
    width: usize,
    counts: &mut [u64],
) -> Option<()> {
    use crate::intrinsics::short_string_key::pack;
    for (probe, slot) in probes.iter().zip(counts.iter_mut()) {
        *slot = pack(probe, width)? << count_bits;
    }
    let count_mask = u64::MAX >> (u64::BITS - count_bits);
    for key in source {
        let Some(key) = pack(key, width) else {
            continue;
        };
        let needle = key << count_bits;
        let index = counts.partition_point(|word| *word < needle);
        if let Some(word) = counts.get_mut(index)
            && *word & !count_mask == needle
        {
            *word += 1;
        }
    }
    let (first, rest) = counts.split_first_mut()?;
    let mut previous = *first;
    *first &= count_mask;
    for word in rest {
        if *word >> count_bits != previous >> count_bits {
            previous = *word;
        }
        *word = previous & count_mask;
    }
    Some(())
}

// Selections are traversed twice so the exact output allocation is admitted
// before any String is copied. An invalid index returns to the source CFG,
// which reports its ordinary one-based bounds error at the original site.
pub enum Selection<'a> {
    Gather(&'a [u64]),
    Changes,
}
impl Selection<'_> {
    pub fn visit<E>(
        &self,
        keys: &[Box<str>],
        mut consume: impl FnMut(&str) -> Result<(), E>,
    ) -> Result<bool, E> {
        match self {
            Self::Gather(indices) => {
                for &index in *indices {
                    let Some(text) = index
                        .checked_sub(1)
                        .and_then(|i| usize::try_from(i).ok())
                        .and_then(|i| keys.get(i))
                    else {
                        return Ok(false);
                    };
                    consume(text)?;
                }
            }
            Self::Changes => {
                for pair in keys.windows(2) {
                    if pair[0] != pair[1] {
                        consume(&pair[1])?;
                    }
                }
            }
        }
        Ok(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projections_preserve_order_one_based_indices_and_utf8_changes() {
        let keys = ["", "", "é", "e\u{301}", "é", "é"].map(Box::<str>::from);
        for (selection, expected) in [
            (Selection::Gather(&[6, 1, 3, 3]), vec!["é", "", "é", "é"]),
            (Selection::Changes, vec!["é", "e\u{301}", "é"]),
            (Selection::Gather(&[]), vec![]),
        ] {
            let mut seen = Vec::new();
            assert!(
                selection
                    .visit(&keys, |s| {
                        seen.push(s.to_owned());
                        Ok::<_, ()>(())
                    })
                    .unwrap()
            );
            assert_eq!(seen, expected);
        }
        for bad in [0, 7, u64::MAX] {
            assert!(
                !Selection::Gather(&[bad])
                    .visit(&keys, |_| Ok::<_, ()>(()))
                    .unwrap()
            );
        }
    }

    #[test]
    fn indexed_word_selection_retains_position_order_and_repeated_values() {
        let words = [7, 3, 7, 10, 7, 3];
        let selected = IndexedWordSelection {
            words: &words[1..5],
            first: 2,
            comparison: WordComparison::Ne,
            against: 10,
        };
        assert_eq!(selected.matching(true).collect::<Vec<_>>(), [2, 3, 5]);
        assert_eq!(selected.matching(false).collect::<Vec<_>>(), [3, 7, 7]);
    }

    #[test]
    fn preserves_probe_order_duplicates_and_utf8_identity() {
        let keys = ["", "a", "a", "é", "e\u{301}"].map(Box::<str>::from);
        for input in [&keys[..], &keys[..0]] {
            for probes in [
                vec!["", "a", "a", "e\u{301}", "missing", "é"],
                vec!["é", "a", "", "a", "missing", "e\u{301}"],
                vec![],
            ] {
                let probes: Vec<_> = probes.into_iter().map(Box::<str>::from).collect();
                let mut actual = vec![9; probes.len()];
                count(
                    input,
                    &probes,
                    ordered(&probes),
                    maximum_key_bytes(input, &probes),
                    &mut actual,
                );
                let expected: Vec<_> = probes
                    .iter()
                    .map(|p| input.iter().filter(|k| *k == p).count() as u64)
                    .collect();
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn packed_counts_preserve_prefixes_embedded_nuls_and_full_count() {
        let probes = ["", "\0", "\0\0", "a", "a", "a\0", "aa", "é", "🦀"].map(Box::<str>::from);
        let mut keys = probes.to_vec();
        keys.extend(["", "a", "🦀", "nope"].map(Box::<str>::from));
        for input in [keys, vec![Box::<str>::from("a"); 256]] {
            let mut result = vec![u64::MAX; probes.len()];
            let width = maximum_key_bytes(&input, &probes);
            count(&input, &probes, ordered(&probes), width, &mut result);
            let expected: Vec<_> = probes
                .iter()
                .map(|probe| input.iter().filter(|key| *key == probe).count() as u64)
                .collect();
            assert_eq!(result, expected);
        }
    }
}
