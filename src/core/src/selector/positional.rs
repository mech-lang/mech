//! Checked one-based position and range arithmetic shared with standalone hosts.

/// Largest one-based selector value that is portable across supported hosts.
pub const PORTABLE_SELECTOR_INDEX_MAX: u64 = u32::MAX as u64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CanonicalSelectorError {
    UnsupportedSchema,
    NonFinite,
    NonPositive,
    OutOfRange,
}

pub(super) fn checked_ordinal(value: u128) -> Result<u64, CanonicalSelectorError> {
    if value == 0 {
        return Err(CanonicalSelectorError::NonPositive);
    }
    if value > u128::from(PORTABLE_SELECTOR_INDEX_MAX) {
        return Err(CanonicalSelectorError::OutOfRange);
    }
    Ok(value as u64)
}

pub(super) fn float_ordinal(value: f64) -> Result<u64, CanonicalSelectorError> {
    if !value.is_finite() {
        return Err(CanonicalSelectorError::NonFinite);
    }
    if value <= 0.0 {
        return Err(CanonicalSelectorError::NonPositive);
    }
    if value > PORTABLE_SELECTOR_INDEX_MAX as f64 {
        return Err(CanonicalSelectorError::OutOfRange);
    }
    checked_ordinal(value.trunc() as u128)
}

fn positional_ordinal_to_index(
    ordinal: u64,
    upper: usize,
) -> Result<usize, CanonicalSelectorError> {
    let position = usize::try_from(ordinal - 1).map_err(|_| CanonicalSelectorError::OutOfRange)?;
    if position >= upper {
        return Err(CanonicalSelectorError::OutOfRange);
    }
    Ok(position)
}

/// Resolves a signed, one-based selector to a zero-based position in this extent.
pub fn relative_positional_index(
    ordinal: i64,
    upper: usize,
) -> Result<usize, CanonicalSelectorError> {
    let magnitude = checked_ordinal(u128::from(ordinal.unsigned_abs()))?;
    if ordinal > 0 {
        return positional_ordinal_to_index(magnitude, upper);
    }
    let magnitude = usize::try_from(magnitude).map_err(|_| CanonicalSelectorError::OutOfRange)?;
    upper
        .checked_sub(magnitude)
        .filter(|position| (*position as u64) < PORTABLE_SELECTOR_INDEX_MAX)
        .ok_or(CanonicalSelectorError::OutOfRange)
}

/// A directed interval of checked one-based positions, independent of element storage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CanonicalSelectorRange {
    first: i64,
    step: i64,
    len: usize,
}

impl CanonicalSelectorRange {
    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn one_based_positions(self) -> impl ExactSizeIterator<Item = u64> {
        (0..self.len).map(move |k| (self.first + self.step * k as i64) as u64)
    }
}

pub fn canonical_selector_range(
    upper: usize,
    first: i64,
    step: Option<i64>,
    last: i64,
    inclusive: bool,
) -> Result<CanonicalSelectorRange, CanonicalSelectorError> {
    let ordinary = first > 0 && last > 0;
    let (first, last) = if ordinary {
        // The exclusive endpoint or a stepped-over endpoint need not be in bounds.
        (first, last)
    } else {
        (
            relative_positional_index(first, upper)? as i64 + 1,
            relative_positional_index(last, upper)? as i64 + 1,
        )
    };
    let step = step.unwrap_or(if !ordinary && last < first { -1 } else { 1 });
    let stride = checked_ordinal(u128::from(step.unsigned_abs()))?;
    let distance = first.abs_diff(last);
    let count = if (first < last && step < 0) || (last < first && step > 0) {
        0
    } else if inclusive {
        distance / stride + 1
    } else {
        distance.div_ceil(stride)
    };
    if ordinary {
        if count == 0 {
            return Err(CanonicalSelectorError::OutOfRange);
        }
        relative_positional_index(first, upper)?;
        let final_position = i128::from(first) + i128::from(step) * i128::from(count - 1);
        relative_positional_index(
            i64::try_from(final_position).map_err(|_| CanonicalSelectorError::OutOfRange)?,
            upper,
        )?;
    }
    let len = usize::try_from(count).map_err(|_| CanonicalSelectorError::OutOfRange)?;
    Ok(CanonicalSelectorRange { first, step, len })
}
