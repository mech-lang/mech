use crate::document::{NodeFlags, SyntaxKind};

use super::Parser;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Marker {
    pub(crate) offset: crate::document::TextSize,
    pub(super) position: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompletedMarker {
    pub(super) position: u32,
    pub(crate) kind: SyntaxKind,
}

impl Marker {
    pub(super) fn index(self) -> Option<usize> {
        (self.position != u32::MAX).then_some(self.position as usize)
    }

    pub(crate) fn complete(self, parser: &mut Parser<'_>, kind: SyntaxKind) -> CompletedMarker {
        self.complete_with_flags(parser, kind, NodeFlags::NONE)
    }

    pub(crate) fn complete_with_flags(
        self,
        parser: &mut Parser<'_>,
        kind: SyntaxKind,
        flags: NodeFlags,
    ) -> CompletedMarker {
        parser.complete_marker(self, kind, flags)
    }

    pub(crate) fn abandon(self, parser: &mut Parser<'_>) {
        parser.abandon_marker(self);
    }
}

impl CompletedMarker {
    pub fn position(self) -> usize {
        if self.position == u32::MAX {
            usize::MAX
        } else {
            self.position as usize
        }
    }

    pub fn kind(self) -> SyntaxKind {
        self.kind
    }
}
