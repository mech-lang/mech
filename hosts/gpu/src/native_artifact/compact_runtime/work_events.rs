//! Additional source-work events in the existing three-word compact diagnostic observer ABI.
//! All legacy phase/owner events keep their existing encodings.
pub(super) const PREFIX: u64 = 0xa5 << 56;
pub const BACKING: u8 = 1;
pub const CELLS: u8 = 2;
pub const COPY: u8 = 3;
pub const PHASE: u8 = 4;
pub const RANGE_READS: u8 = 5;
pub const RANGE_CERTIFIED: u8 = 6;
pub const RANGE_REUSED: u8 = 7;

pub fn encode(kind: u8, site: Option<u32>) -> u64 {
    PREFIX
        | (u64::from(kind) << 48)
        | (u64::from(site.is_some()) << 32)
        | u64::from(site.unwrap_or(0))
}
