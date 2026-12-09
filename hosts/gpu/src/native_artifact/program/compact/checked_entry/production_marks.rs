//! Locations of the distinct retained events in a production row operation.

use cranelift_codegen::ir::SourceLoc;

pub(super) const MASK: u32 = 0xc000_0000;
const ALLOCATION_SITE: u32 = 1 << 28;

pub(super) fn allocation(site: u32) -> Option<SourceLoc> {
    (site < ALLOCATION_SITE).then(|| SourceLoc::new(MASK | ALLOCATION_SITE | site))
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
