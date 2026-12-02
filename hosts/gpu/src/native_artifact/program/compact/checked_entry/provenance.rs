use super::invalid;
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::ir::SourceLoc;
use std::collections::BTreeSet;

pub(super) const SITE_MASK: u32 = 0x1fff_ffff;
pub(super) const SPAN: u32 = 0x2000_0000;
pub(super) const HEADER: u32 = 0x4000_0000;
pub(super) const LATCH: u32 = 0x6000_0000;
pub(super) const PREFIX: u32 = 0x8000_0000;
pub(super) const SEED: u32 = 0xa000_0000;

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct LoopSites {
    pub(super) iteration: u32,
    pub(super) header: usize,
    pub(super) latch: usize,
    pub(super) constructor: Option<u32>,
    pub(super) spans: BTreeSet<u32>,
    pub(super) mutations: BTreeSet<u32>,
}
impl LoopSites {
    pub(super) fn new(
        iteration: u32,
        header: usize,
        latch: usize,
        constructor: Option<usize>,
        spans: BTreeSet<u32>,
        mutations: BTreeSet<u32>,
        blocks: usize,
    ) -> Result<Self, NativeCompileError> {
        if iteration > SITE_MASK
            || blocks.saturating_sub(1) > SITE_MASK as usize
            || constructor.is_some_and(|s| s >= blocks)
        {
            return Err(invalid("bounded compact provenance ID exceeds 29 bits"));
        }
        Ok(Self {
            iteration,
            header,
            latch,
            constructor: constructor.map(|s| s as u32),
            spans,
            mutations,
        })
    }
    pub(in crate::native_artifact::program::compact) fn borrows_destination(&self) -> bool {
        self.constructor.is_none()
    }
    pub(in crate::native_artifact::program::compact) fn operation(
        &self,
        site: usize,
    ) -> Option<SourceLoc> {
        let i = u32::try_from(site).ok()?;
        if Some(i) == self.constructor {
            Some(SourceLoc::new(SEED | i))
        } else if self.mutations.contains(&i) {
            Some(SourceLoc::new(PREFIX | i))
        } else {
            None
        }
    }
    pub(in crate::native_artifact::program::compact) fn span(
        &self,
        site: usize,
    ) -> Option<SourceLoc> {
        let i = u32::try_from(site).ok()?;
        self.spans.contains(&i).then(|| SourceLoc::new(SPAN | i))
    }
    pub(in crate::native_artifact::program::compact) fn header(
        &self,
        site: usize,
    ) -> Option<SourceLoc> {
        (site == self.header).then(|| SourceLoc::new(HEADER | self.iteration))
    }
    pub(in crate::native_artifact::program::compact) fn latch(
        &self,
        site: usize,
        target: usize,
    ) -> Option<SourceLoc> {
        (site == self.latch && target == self.header)
            .then(|| SourceLoc::new(LATCH | self.iteration))
    }
    pub(super) fn origin(&self, bits: u32, inherited: Origin) -> Origin {
        let site = bits & SITE_MASK;
        match bits & !SITE_MASK {
            PREFIX if self.mutations.contains(&site) => Origin::Prefix,
            SPAN if self.spans.contains(&site) => Origin::Span,
            SEED if self.constructor == Some(site) => Origin::Seed,
            0 => inherited,
            _ if bits == u32::MAX => inherited,
            _ => Origin::None,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Origin {
    None,
    Prefix,
    Span,
    Seed,
}
