//! Locations of the distinct retained events in a production row operation.

use cranelift_codegen::ir::SourceLoc;

const OWNER_ACCESS: u32 = 0x0c00_0000;

pub(super) const MASK: u32 = 0xc000_0000;
const ALLOCATION_SITE: u32 = 1 << 28;
const TERMINAL_ROUTE: u32 = 1 << 27;
const OUTLINE_CALL: u32 = 1 << 26;
const ALLOCATION_OWNER: u32 = 1 << 25;
const SPAN_COPY: u32 = 1 << 24;
const SPAN_WRITABLE: u32 = 1 << 23;
const INDEXED_READ: u32 = 1 << 22;
const PACKED_READ: u32 = 1 << 21;
const SPAN_OWNER: u32 = 1 << 20;
const RETIREMENT: u32 = 1 << 19;
const CONTINUATION: u32 = 1 << 18;
// The terminal packet uses the first 128 IDs at 0x0800_0000.
// Keep 17 site bits for large checked sources. Grouped and moved
// instructions also use eight lane bits, so each needs a whole
// 25-bit range. All ranges remain inside the 29-bit memory payload.
const SOURCE_SITES: u32 = 1 << 17;
const PRIVATE_REPLACEMENT: u32 = 0x0802_0000;
const PHASE_ACCESS: u32 = 0x0804_0000;
const DOT_CALL: u32 = 0x0808_0000;
const GAP_SORT: u32 = 0x080a_0000;
const PRIVATE_READ: u32 = 0x080c_0000;
const PREPARED_MATCH_CALL: u32 = 0x0810_0000;
const PREPARED_MATCH_LANE: u32 = 0x0812_0000;
const STRIPED_INDEX_CALL: u32 = 0x0814_0000;

pub(in crate::native_artifact::program::compact) fn prepared_match_lane(lane: usize) -> SourceLoc {
    // Packed argument and reply words keep their individual selected claims.
    SourceLoc::new(MASK | PREPARED_MATCH_LANE | lane as u32)
}

pub(super) fn prepared_match_call(site: u32) -> Option<u32> {
    (site < SOURCE_SITES).then_some(MASK | PREPARED_MATCH_CALL | site)
}
pub(super) fn striped_index_call(site: u32) -> Option<u32> {
    (site < SOURCE_SITES).then_some(MASK | STRIPED_INDEX_CALL | site)
}

const SCALAR_STORE: u32 = 0x0820_0000;
const GROUPED_ACCESS: u32 = 0x0a00_0000;
const HISTOGRAM_CALL: u32 = 0x0d00_0000;
const MOVABLE_ACCESS: u32 = 0x0e00_0000;

pub(in crate::native_artifact::program::compact) fn owner_access(id: u32) -> Option<[SourceLoc; 2]> {
    (id < 1 << 19).then(|| {
        [0, 1].map(|lane| SourceLoc::new(MASK | OWNER_ACCESS | (id << 1) | lane))
    })
}

pub(in crate::native_artifact::program::compact) fn span_owner(
    site: u32,
) -> Option<[SourceLoc; 5]> {
    (site < SPAN_OWNER / 8).then(|| {
        core::array::from_fn(|index| SourceLoc::new(MASK | SPAN_OWNER | (site << 3) | index as u32))
    })
}

pub(in crate::native_artifact::program::compact) fn retirement(id: u32) -> Option<[SourceLoc; 3]> {
    (id < RETIREMENT / 4).then(|| {
        core::array::from_fn(|lane| SourceLoc::new(MASK | RETIREMENT | (id << 2) | lane as u32))
    })
}

pub(super) fn is_frame_retirement(marker: u32) -> bool {
    (marker & !(SPAN_OWNER - 1) == MASK | SPAN_OWNER && marker & 7 == 4)
        || (marker & !(RETIREMENT - 1) == MASK | RETIREMENT && marker & 3 == 2)
        || marker == Role::Release.marker(2)
}

pub(in crate::native_artifact::program::compact) fn scalar_store(site: u32, lane: usize) -> Option<SourceLoc> {
    (site < SOURCE_SITES && lane < 16)
        .then(|| SourceLoc::new(MASK | SCALAR_STORE | (site << 4) | lane as u32))
}

pub(in crate::native_artifact::program::compact) fn continuation(header: usize) -> Option<SourceLoc> {
    let header = u32::try_from(header).ok()?;
    (header < CONTINUATION).then(|| SourceLoc::new(MASK | CONTINUATION | header))
}

pub(in crate::native_artifact::program::compact) fn outline_call(
    header: usize,
    ordinal: u32,
) -> Option<SourceLoc> {
    let header = u32::try_from(header).ok()?;
    (header < OUTLINE_CALL / 8 && ordinal < 8)
        .then(|| SourceLoc::new(MASK | OUTLINE_CALL | (header << 3) | ordinal))
}

pub(super) fn outline_header(marker: u32) -> Option<u32> {
    (marker & !(OUTLINE_CALL - 1) == (MASK | OUTLINE_CALL))
        .then_some((marker & (OUTLINE_CALL - 1)) >> 3)
}

pub(in crate::native_artifact::program::compact) fn indexed_read(site: u32) -> Option<SourceLoc> {
    (site < INDEXED_READ).then(|| SourceLoc::new(MASK | INDEXED_READ | site))
}

// A private chain emits a guarded copy of a read and its ordinary
// fallback. Each load has its own address and guard to verify.
pub(super) fn private_read(site: u32) -> Option<SourceLoc> {
    (site < SOURCE_SITES).then(|| SourceLoc::new(MASK | PRIVATE_READ | site))
}

pub(super) fn private_replacement(site: u32) -> Option<SourceLoc> {
    (site < SOURCE_SITES).then(|| SourceLoc::new(MASK | PRIVATE_REPLACEMENT | site))
}

pub(super) fn grouped_access(site: u32, lane: usize) -> Option<u32> {
    (site < SOURCE_SITES && lane < 256).then(|| MASK | GROUPED_ACCESS | (site << 8) | lane as u32)
}

pub(super) fn movable_access(site: u32, lane: usize) -> Option<u32> {
    (site < SOURCE_SITES && lane < 256).then(|| MASK | MOVABLE_ACCESS | (site << 8) | lane as u32)
}

pub(in crate::native_artifact::program::compact) fn dot_call(site: u32) -> Option<u32> {
    (site < SOURCE_SITES).then_some(MASK | DOT_CALL | site)
}

pub(super) fn histogram_call(site: u32, variant: u8) -> Option<u32> {
    (site < SOURCE_SITES && variant < 4).then_some(MASK | HISTOGRAM_CALL | (site << 2) | u32::from(variant))
}

pub(super) fn gap_sort(site: u32) -> Option<u32> {
    (site < SOURCE_SITES).then_some(MASK | GAP_SORT | site)
}

pub(super) fn is_grouped_access(marker: u32) -> bool {
    marker & !((SOURCE_SITES << 8) - 1) == MASK | GROUPED_ACCESS
}

pub(super) fn phase_access(site: u32, write: bool) -> Option<u32> {
    (site < SOURCE_SITES).then(|| MASK | PHASE_ACCESS | (site << 1) | u32::from(write))
}

pub(in crate::native_artifact::program::compact) fn packed_read(site: u32) -> Option<SourceLoc> {
    (site < PACKED_READ).then(|| SourceLoc::new(MASK | PACKED_READ | site))
}

pub(super) fn span_copy(site: u32) -> Option<SourceLoc> {
    (site < SPAN_COPY).then(|| SourceLoc::new(MASK | SPAN_COPY | site))
}

pub(in crate::native_artifact::program::compact) fn span_writable(site: u32) -> Option<SourceLoc> {
    (site < SPAN_WRITABLE).then(|| SourceLoc::new(MASK | SPAN_WRITABLE | site))
}

pub(super) fn phase_access_site(marker: u32) -> Option<u32> {
    let payload = (SOURCE_SITES << 1) - 1;
    (marker & !payload == MASK | PHASE_ACCESS).then_some((marker & payload) >> 1)
}

pub(in crate::native_artifact::program::compact) fn span_uniqueness(writable: SourceLoc) -> Option<SourceLoc> {
    let marker = writable.bits();
    if marker & !(SPAN_WRITABLE - 1) != MASK | SPAN_WRITABLE {
        return None;
    }
    let site = marker & (SPAN_WRITABLE - 1);
    (site < SPAN_OWNER / 8).then(|| SourceLoc::new(MASK | SPAN_OWNER | (site << 3) | 5))
}

pub(super) fn terminal(route: usize, lane: usize) -> SourceLoc {
    assert!(route < 8 && lane < 16, "terminal route exceeds its packet provenance");
    SourceLoc::new(MASK | TERMINAL_ROUTE | ((route as u32) << 4) | lane as u32)
}

pub(super) fn terminal_packet_lane(marker: u32) -> Option<i32> {
    let lane = marker & 15;
    (marker & !127 == (MASK | TERMINAL_ROUTE) && lane < 12).then_some(lane as i32)
}

pub(in crate::native_artifact::program::compact) fn allocation(site: u32) -> Option<SourceLoc> {
    (site < ALLOCATION_SITE).then(|| SourceLoc::new(MASK | ALLOCATION_SITE | site))
}

pub(super) fn is_allocation(marker: u32) -> bool {
    marker & !(ALLOCATION_SITE - 1) == MASK | ALLOCATION_SITE
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) enum AllocationOwner {
    Packet,
    Refcount,
    Adopt,
}

impl AllocationOwner {
    pub fn location(self, allocation: SourceLoc) -> Option<SourceLoc> {
        let bits = allocation.bits();
        let site = bits & (ALLOCATION_SITE - 1);
        (bits & !(ALLOCATION_SITE - 1) == MASK | ALLOCATION_SITE && site < ALLOCATION_OWNER / 4)
            .then(|| SourceLoc::new(MASK | ALLOCATION_OWNER | (site << 2) | self as u32))
    }

    pub(super) fn allocation_for_packet(marker: u32) -> Option<SourceLoc> {
        (marker & !(ALLOCATION_OWNER - 1) == MASK | ALLOCATION_OWNER && marker & 3 == Self::Packet as u32)
            .then(|| allocation((marker & (ALLOCATION_OWNER - 1)) >> 2)).flatten()
    }

    pub(super) fn is_refcount(marker: u32) -> bool {
        marker & !(ALLOCATION_OWNER - 1) == MASK | ALLOCATION_OWNER
            && matches!(marker & 3, 1 | 2)
    }
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) enum Role {
    AdapterLoad,
    LoanLoad,
    Acquire,
    Copy,
    Retain,
    Release,
    Publish,
    AdapterCall,
    Adopt,
}

impl Role {
    pub fn marker(self, ordinal: usize) -> u32 {
        assert!(
            ordinal < 24,
            "production effect ordinal exceeds its packet role"
        );
        MASK | (self as u32 * 24 + ordinal as u32)
    }

    pub fn location(self, ordinal: usize) -> SourceLoc {
        SourceLoc::new(self.marker(ordinal))
    }
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct RowJoinMarks {
    operation: u32,
    publication: u32,
}

impl RowJoinMarks {
    pub(super) fn new(operation: u32, publication: u32) -> Self {
        Self {
            operation,
            publication,
        }
    }

    pub fn joins_at(self, site: usize) -> bool {
        self.operation as usize == site
    }

    pub fn publishes_at(self, site: usize) -> bool {
        self.publication as usize == site
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn wide_source_marks_preserve_site_lane_and_role() {
        let mut seen = BTreeSet::new();
        for site in [0, 65_535, 65_536, SOURCE_SITES - 1] {
            for write in [false, true] {
                let marker = phase_access(site, write).unwrap();
                assert_eq!(phase_access_site(marker), Some(site));
                assert_eq!(marker & 1, u32::from(write));
                assert!(seen.insert(marker));
            }
            let mut others = vec![
                private_replacement(site).unwrap().bits(),
                dot_call(site).unwrap(),
                gap_sort(site).unwrap(),
                owner_access(site).unwrap()[0].bits(),
                continuation(site as usize).unwrap().bits(),
                indexed_read(site).unwrap().bits(),
                private_read(site).unwrap().bits(),
                span_owner(site).unwrap()[4].bits(),
                allocation(site).unwrap().bits(),
            ];
            for lane in [0, 255] {
                let grouped = grouped_access(site, lane).unwrap();
                assert!(is_grouped_access(grouped));
                assert_eq!(phase_access_site(grouped), None);
                assert!(seen.insert(grouped));
                others.push(movable_access(site, lane).unwrap());
            }
            others.extend([0, 15].map(|lane| scalar_store(site, lane).unwrap().bits()));
            others.extend([0, 3].map(|lane| histogram_call(site, lane).unwrap()));
            for marker in others {
                assert!(!is_grouped_access(marker));
                assert_eq!(phase_access_site(marker), None);
                assert!(seen.insert(marker));
            }
        }
        assert!(phase_access(SOURCE_SITES, false).is_none());
        assert!(private_replacement(SOURCE_SITES).is_none());
        assert!(private_read(SOURCE_SITES).is_none());
        assert!(scalar_store(SOURCE_SITES, 0).is_none());
        assert!(scalar_store(0, 16).is_none());
        assert!(grouped_access(SOURCE_SITES, 0).is_none());
        assert!(grouped_access(0, 256).is_none());
        assert!(movable_access(SOURCE_SITES, 0).is_none());
        assert!(movable_access(0, 256).is_none());
        assert!(histogram_call(SOURCE_SITES, 0).is_none());
        assert!(histogram_call(0, 4).is_none());
        assert!(dot_call(SOURCE_SITES).is_none());
        assert!(gap_sort(SOURCE_SITES).is_none());
    }
}
