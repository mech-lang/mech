//! Prepaid policy for one materialized unsigned row collection.
use super::CompactInput;

/// Preserve the selected range emitter's source representation limit.
pub(in crate::native_artifact::program) const fn range_maximum() -> u64 {
    (isize::MAX as usize / std::mem::size_of::<mech_core::snapshot::ValueDataDraft>() - 2) as u64
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program) enum Atom {
    Literal(u64),
    Input(usize),
    Length(usize),
}

impl Atom {
    #[cfg(feature = "canonical-native-program")]
    pub fn words(self) -> [u64; 2] {
        match self {
            Self::Literal(value) => [0, value],
            Self::Input(port) => [1, port as u64],
            Self::Length(port) => [2, port as u64],
        }
    }

    pub(super) fn get(self, inputs: &[CompactInput<'_>]) -> u64 {
        match self {
            Self::Literal(value) => value,
            Self::Input(port) => inputs[port].payload[0],
            Self::Length(port) => inputs[port].payload[1],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program) enum Extent {
    Row(usize),
    Range {
        start: Atom,
        end: Atom,
        inclusive: bool,
        maximum: u64,
    },
}

impl Extent {
    #[cfg(feature = "canonical-native-program")]
    pub fn words(self) -> [u64; 6] {
        match self {
            Self::Row(port) => [1, 2, port as u64, 0, 0, 0],
            Self::Range {
                start,
                end,
                inclusive,
                maximum,
            } => {
                let [start_kind, start_value] = start.words();
                let [end_kind, end_value] = end.words();
                [
                    2 + u64::from(inclusive),
                    start_kind,
                    start_value,
                    end_kind,
                    end_value,
                    maximum,
                ]
            }
        }
    }

    pub(super) fn visits(self, inputs: &[CompactInput<'_>]) -> u64 {
        match self {
            Self::Row(port) => Atom::Length(port).get(inputs),
            Self::Range {
                start,
                end,
                inclusive,
                maximum,
            } => end
                .get(inputs)
                .checked_sub(start.get(inputs))
                .and_then(|count| count.checked_add(u64::from(inclusive)))
                .filter(|&count| (1..=maximum).contains(&count))
                // Leave range failure to the original native guard after prepayment.
                .unwrap_or(0),
        }
    }
}

pub(super) struct CollectionWork {
    pub extent: Extent,
    pub pass: u64,
    pub element_bytes: u64,
    pub prefix_copies: u64,
}

impl CollectionWork {
    pub fn required(&self, fixed: u64, visits: u64) -> Option<u64> {
        let entries = visits.checked_add(1)?;
        let bytes = visits.checked_mul(self.element_bytes)?;
        let prefix = self.prefix_copies.checked_mul(bytes)?;
        let copy_work = entries.checked_mul(2)?.checked_mul(prefix)?;
        fixed
            .checked_add(visits.checked_mul(self.pass)?)?
            .checked_add(copy_work)
    }
}
