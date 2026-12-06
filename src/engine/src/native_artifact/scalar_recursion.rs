//! Scalar control outlined as one recursive machine function. Each call
//! re-enters this body with the updated scrutinee and the same captures.
use super::{NativeMatchBlock, NativeMatchConstant, NativeMatchValue, NativeScalarKind};
use crate::resident::general::MAX_RESIDENT_RECURSION_DEPTH;

#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct NativeScalarSelfCall {
    pub argument: NativeMatchValue,
    pub result: NativeMatchValue,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct NativeScalarRecursion {
    pub(crate) scrutinee: usize,
    pub(crate) arguments: Box<[NativeMatchValue]>,
    pub(crate) result: NativeMatchValue,
    pub(crate) kinds: Box<[NativeScalarKind]>,
    pub(crate) constants: Box<[NativeMatchConstant]>,
    pub(crate) blocks: Box<[NativeMatchBlock]>,
    pub(crate) calls: Box<[Option<NativeScalarSelfCall>]>,
    pub(crate) entry: u32,
}

impl NativeScalarRecursion {
    pub const fn scrutinee(&self) -> usize {
        self.scrutinee
    }

    pub fn arguments(&self) -> &[NativeMatchValue] {
        &self.arguments
    }

    pub const fn result(&self) -> NativeMatchValue {
        self.result
    }

    pub fn kinds(&self) -> &[NativeScalarKind] {
        &self.kinds
    }

    pub fn constants(&self) -> &[NativeMatchConstant] {
        &self.constants
    }

    pub fn blocks(&self) -> &[NativeMatchBlock] {
        &self.blocks
    }

    pub fn call(&self, site: usize) -> Option<NativeScalarSelfCall> {
        self.calls.get(site).copied().flatten()
    }

    pub const fn entry(&self) -> u32 {
        self.entry
    }

    pub const fn recursion_limit(&self) -> usize {
        MAX_RESIDENT_RECURSION_DEPTH
    }
}
