//! Prepaid policy for one clipped-progress byte accumulator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program) struct IterationWork {
    pub payload_port: usize,
    pub prefix_port: Option<usize>,
    pub outside_growth: u64,
    pub chunk: u64,
    pub growth: u64,
    pub pass: u64,
    pub prefix_copies: u64,
    pub span_copies: u64,
}

impl IterationWork {
    pub(super) fn required(self, fixed: u64, length: u64, prefix_length: u64) -> Option<u64> {
        let quotient = length.checked_div(self.chunk)?;
        let trips = quotient
            .checked_add(u64::from(length % self.chunk != 0))?
            .max(1);
        let visits = trips.checked_add(1)?;
        let extent = prefix_length
            .checked_add(length)?
            .checked_add(self.outside_growth)?
            .checked_add(self.growth.checked_mul(trips)?)?;
        let prefix = self.prefix_copies.checked_mul(extent)?;
        let span = self.span_copies.checked_mul(length.min(self.chunk))?;
        let copies = visits
            .checked_mul(2)?
            .checked_mul(prefix.checked_add(span)?)?;
        fixed
            .checked_add(trips.checked_mul(self.pass)?)?
            .checked_add(copies)
    }
}
