use crate::document::TextSize;

use super::cursor::CursorCheckpoint;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParserCheckpoint {
    pub(crate) cursor: CursorCheckpoint,
    pub(super) events: u32,
    pub(super) diagnostics: u32,
    pub(super) open_markers: u32,
    pub(crate) covered_end: TextSize,
    pub(crate) rule_depth: usize,
    pub(crate) nesting: u32,
}

impl ParserCheckpoint {
    // Events and diagnostics have u32 limits. Each open marker owns an event.
    // Convert the counts to host indices at the journal boundary.
    pub(crate) fn events(self) -> usize {
        self.events as usize
    }

    pub(crate) fn diagnostics(self) -> usize {
        self.diagnostics as usize
    }

    pub(crate) fn open_markers(self) -> usize {
        self.open_markers as usize
    }
}
