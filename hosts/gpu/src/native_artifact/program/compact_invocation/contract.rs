use super::{
    CompactLinkError,
    collection_work::CollectionWork,
    composition_work::{self, CompositionWork},
    production_work::{self, ProductionWork},
};
use crate::native_artifact::{compact_runtime::invocation_abi, identity::host_target_tag};
use sha2::{Digest, Sha256};

pub(crate) const MAGIC: &[u8; 8] = b"MCCTRT01";
pub(crate) const MAGIC_V2: &[u8; 8] = b"MCCTRT02";
pub(crate) const MAGIC_V3: &[u8; 8] = b"MCCTRT03";
pub(crate) const MAGIC_V4: &[u8; 8] = b"MCCTRT04";
pub(crate) const MAGIC_V5: &[u8; 8] = b"MCCTRT05";
pub(crate) const MAGIC_V6: &[u8; 8] = b"MCCTRT06";
pub(crate) const MAGIC_V7: &[u8; 8] = b"MCCTRT07";
pub(crate) const MAGIC_V8: &[u8; 8] = b"MCCTRT08";
pub(crate) const MAGIC_V9: &[u8; 8] = b"MCCTRT09";
const COLLECTION_HEADER: usize = 200;
pub(crate) const DESTINATION_HEADER: usize = 200;
pub(crate) const ITERATION_HEADER: usize = 184;
pub(crate) const HEADER: usize = 136;
pub(crate) const PORT: usize = 56;
pub(crate) const VERSION: u64 = 1;
pub(crate) const BASELINE: u64 = 1;
pub(crate) const WORK_POLICY: u64 = 1;

pub(crate) fn wrapper_work(ports: u64, heap: bool) -> Option<u64> {
    let setup = if heap { 512 * (25 + 2) } else { 0 };
    ports.checked_mul(16)?.checked_add(64 + setup)
}

#[repr(u64)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompactPortKind {
    Bool = 1,
    U64,
    I64,
    F64,
    U8,
    U16Row,
    U32Row,
    U64Row,
}

impl CompactPortKind {
    pub(super) fn decode(tag: u64) -> Option<Self> {
        Some(match tag {
            1 => Self::Bool,
            2 => Self::U64,
            3 => Self::I64,
            4 => Self::F64,
            5 => Self::U8,
            6 => Self::U16Row,
            7 => Self::U32Row,
            8 => Self::U64Row,
            _ => return None,
        })
    }
    pub(crate) fn element_bytes(self) -> Option<u64> {
        Some(match self {
            Self::U8 => 1,
            Self::U16Row => 2,
            Self::U32Row => 4,
            Self::U64Row => 8,
            _ => return None,
        })
    }

    pub(crate) fn is_wider_row(self) -> bool {
        self.element_bytes().is_some_and(|bytes| bytes > 1)
    }

    pub(crate) fn words(self) -> u64 {
        if self.element_bytes().is_some() { 6 } else { 1 }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompactShape {
    pub row_min: u64,
    pub row_max: u64,
    pub column_min: u64,
    pub column_max: u64,
    pub equal_extents: bool,
}
impl CompactShape {
    pub(super) fn accepts(self, rows: u64, columns: u64) -> bool {
        rows == 1
            && (self.row_min..=self.row_max).contains(&rows)
            && (self.column_min..=self.column_max).contains(&columns)
            && (!self.equal_extents || rows == columns)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompactPort {
    pub kind: CompactPortKind,
    pub word_offset: u64,
    pub shape: Option<CompactShape>,
}

pub(super) fn word(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}

impl CompactPort {
    pub(in crate::native_artifact::program) fn admits_byte_row(self) -> bool {
        self.kind == CompactPortKind::U8 && self.admits_row()
    }

    pub(in crate::native_artifact::program) fn admits_row(self) -> bool {
        self.kind.element_bytes().is_some()
            && self.shape.is_some_and(|shape| {
                (shape.row_min..=shape.row_max).contains(&1)
                    && (!shape.equal_extents || (shape.column_min..=shape.column_max).contains(&1))
            })
    }

    fn decode(bytes: &[u8], version: u64) -> Option<Self> {
        let kind = CompactPortKind::decode(word(bytes, 0))?;
        if version < 5 && kind.is_wider_row() {
            return None;
        }
        let shape = if kind.element_bytes().is_some() {
            let shape = CompactShape {
                row_min: word(bytes, 16),
                row_max: word(bytes, 24),
                column_min: word(bytes, 32),
                column_max: word(bytes, 40),
                equal_extents: word(bytes, 48) == 1,
            };
            if word(bytes, 48) > 1
                || shape.row_min > shape.row_max
                || shape.column_min > shape.column_max
            {
                return None;
            }
            Some(shape)
        } else {
            if bytes[16..].iter().any(|b| *b != 0) {
                return None;
            }
            None
        };
        let port = Self {
            kind,
            word_offset: word(bytes, 8),
            shape,
        };
        (version < 5 || shape.is_none() || port.admits_row()).then_some(port)
    }
}

pub(crate) fn digest(bytes: &[u8], version: u64) -> [u8; 32] {
    let mut hash = Sha256::new();
    let domain = match version {
        1 => b"mech.checked-compact.contract.v1\0",
        2 => b"mech.checked-compact.contract.v2\0",
        3 => b"mech.checked-compact.contract.v3\0",
        4 => b"mech.checked-compact.contract.v4\0",
        5 => b"mech.checked-compact.contract.v5\0",
        6 => b"mech.checked-compact.contract.v6\0",
        7 => b"mech.checked-compact.contract.v7\0",
        8 => b"mech.checked-compact.contract.v8\0",
        9 => b"mech.checked-compact.contract.v9\0",
        _ => unreachable!("validated compact contract version"),
    };
    hash.update(domain);
    hash.update(bytes);
    hash.finalize().into()
}

/// A borrowed, validated view of a compiled signature and its resource policy.
#[derive(Clone, Copy)]
pub struct CompactContract<'a> {
    bytes: &'a [u8],
}
impl<'a> CompactContract<'a> {
    pub(crate) fn parse(bytes: &'a [u8]) -> Result<Self, CompactLinkError> {
        Self::parse_with(bytes, |target, policy| {
            invocation_abi::linked_fingerprint(target, policy, 1)
        })
    }

    pub(super) fn parse_linked(bytes: &'a [u8], version: u64) -> Result<Self, CompactLinkError> {
        if version == 1 {
            return Self::parse(bytes);
        }
        Self::parse_with(bytes, |target, policy| {
            invocation_abi::linked_fingerprint(target, policy, version)
        })
    }

    #[cfg(feature = "canonical-native-program")]
    pub(in crate::native_artifact) fn parse_library(
        bytes: &'a [u8],
    ) -> Result<Self, CompactLinkError> {
        Self::parse_with(bytes, |target, policy| {
            invocation_abi::fingerprint_for(
                target,
                policy,
                2,
                invocation_abi::LIBRARY_OWNER_RECORDS,
            )
        })
    }

    fn parse_with(
        bytes: &'a [u8],
        fingerprint: impl FnOnce([u8; 8], u64) -> [u8; 32],
    ) -> Result<Self, CompactLinkError> {
        use CompactLinkError as E;
        if bytes.len() < HEADER {
            return Err(E::Contract);
        }
        let policy = word(bytes, 64);
        let header = match (&bytes[..8], word(bytes, 8), policy) {
            (magic, VERSION, WORK_POLICY) if magic == MAGIC => HEADER,
            (magic, 2, 2) if magic == MAGIC_V2 => ITERATION_HEADER,
            (magic, 3, 3) if magic == MAGIC_V3 => DESTINATION_HEADER,
            (magic, 4, 4) if magic == MAGIC_V4 => COLLECTION_HEADER,
            (magic, 5, 5) if magic == MAGIC_V5 => COLLECTION_HEADER,
            (magic, 6, 6) if magic == MAGIC_V6 => {
                composition_work::port_offset(bytes).ok_or(E::Contract)?
            }
            (magic, 7, 7) if magic == MAGIC_V7 => {
                composition_work::port_offset(bytes).ok_or(E::Contract)?
            }
            (magic, 8, 8) if magic == MAGIC_V8 => {
                composition_work::port_offset(bytes).ok_or(E::Contract)?
            }
            (magic, 9, 9) if magic == MAGIC_V9 => {
                production_work::port_offset(bytes).ok_or(E::Contract)?
            }
            _ => return Err(E::Contract),
        };
        let target = host_target_tag().ok_or(E::Target)?;
        if bytes[16..24] != target || word(bytes, 56) != BASELINE {
            return Err(E::Target);
        }
        if bytes[24..56] != fingerprint(target, policy) {
            return Err(E::RuntimeAbi);
        }
        if word(bytes, 72) > 1 {
            return Err(E::Contract);
        }
        let count = usize::try_from(word(bytes, 80)).map_err(|_| E::Contract)?;
        if count
            .checked_add(1)
            .and_then(|n| n.checked_mul(PORT))
            .and_then(|n| n.checked_add(header))
            != Some(bytes.len())
        {
            return Err(E::Contract);
        }
        let mut records = bytes[header..].chunks_exact(PORT);
        let output =
            CompactPort::decode(records.next_back().unwrap(), policy).ok_or(E::Contract)?;
        let mut offset = 0u64;
        let mut has_wider_row = output.kind.is_wider_row();
        for record in records {
            let port = CompactPort::decode(record, policy).ok_or(E::Contract)?;
            has_wider_row |= port.kind.is_wider_row();
            if port.word_offset != offset {
                return Err(E::Contract);
            }
            offset = offset.checked_add(port.kind.words()).ok_or(E::Contract)?;
        }
        let view = Self { bytes };
        if offset != word(bytes, 88)
            || output.word_offset != 0
            || output.kind.words() != word(bytes, 96)
            || view.uses_heap()
                != (view.append_site_count() != 0 || output.kind.element_bytes().is_some())
            || view.generated_code_bytes() == 0
            || view.native_stack_bytes() == 0
            || wrapper_work(count as u64, view.uses_heap())
                .is_none_or(|base| view.fixed_work() <= base)
        {
            return Err(E::Contract);
        }
        if let Some(bound) = view.iteration_work() {
            let payload = word(bytes, HEADER);
            let valid_role = |index: u64| {
                index < count as u64
                    && view
                        .input(index as usize)
                        .is_some_and(CompactPort::admits_byte_row)
            };
            let valid_roles = if policy == 2 {
                count == 1 && payload == 0 && valid_role(payload)
            } else {
                let prefix = word(bytes, 144);
                count >= 2 && prefix != payload && valid_role(prefix) && valid_role(payload)
            };
            if !valid_roles
                || !view.uses_heap()
                || !output.admits_byte_row()
                || bound.chunk == 0
                || bound.pass == 0
                || wrapper_work(count as u64, true).and_then(|w| w.checked_add(bound.pass))
                    != Some(view.fixed_work())
            {
                return Err(E::Contract);
            }
        }
        if matches!(policy, 4 | 5) {
            let work = view.collection_work().ok_or(E::Contract)?;
            if !view.uses_heap()
                || !output.admits_row()
                || (policy == 5 && !has_wider_row)
                || view.append_site_count() != 1
                || work.pass == 0
                || wrapper_work(count as u64, true).and_then(|w| w.checked_add(work.pass))
                    != Some(view.fixed_work())
            {
                return Err(E::Contract);
            }
        }
        if matches!(policy, 6..=8) {
            view.composition_work()
                .and_then(|work| work.validate(view))
                .ok_or(E::Contract)?;
        }
        if policy == 9 {
            view.production_work()
                .and_then(|work| work.validate(view))
                .ok_or(E::Contract)?;
        }
        Ok(view)
    }
    /// Embedded checked-contract format version.
    pub fn runtime_abi(self) -> [u8; 32] {
        self.bytes[24..56]
            .try_into()
            .expect("validated contract header")
    }

    pub fn format_version(self) -> u64 {
        word(self.bytes, 8)
    }
    /// Policy used by the linked program to calculate prepaid work.
    pub fn work_policy_version(self) -> u64 {
        word(self.bytes, 64)
    }
    fn header(self) -> usize {
        match self.format_version() {
            1 => HEADER,
            2 => ITERATION_HEADER,
            3 => DESTINATION_HEADER,
            4 | 5 => COLLECTION_HEADER,
            6..=8 => composition_work::port_offset(self.bytes).unwrap(),
            9 => production_work::port_offset(self.bytes).unwrap(),
            _ => unreachable!("validated compact contract version"),
        }
    }
    pub(super) fn iteration_work(self) -> Option<super::iteration_work::IterationWork> {
        let (chunk, outside, growth) = match self.format_version() {
            1 | 4..=9 => return None,
            2 => (144, 0, 152),
            3 => (152, word(self.bytes, 160), 168),
            _ => unreachable!("validated compact contract version"),
        };
        Some(super::iteration_work::IterationWork {
            payload_port: word(self.bytes, HEADER) as usize,
            prefix_port: (self.format_version() == 3).then(|| word(self.bytes, 144) as usize),
            chunk: word(self.bytes, chunk),
            outside_growth: outside,
            growth: word(self.bytes, growth),
            pass: word(self.bytes, growth + 8),
            prefix_copies: word(self.bytes, growth + 16),
            span_copies: word(self.bytes, growth + 24),
        })
    }
    pub(super) fn collection_work(self) -> Option<CollectionWork> {
        let version = self.format_version();
        if !matches!(version, 4 | 5) {
            return None;
        }
        let extent = composition_work::decode_extent(&self.bytes[136..184], |tag, index| {
            self.valid_extent_port(tag, index)
        })?;
        Some(CollectionWork {
            extent,
            pass: word(self.bytes, 184),
            element_bytes: self.output().kind.element_bytes()?,
            prefix_copies: word(self.bytes, 192),
        })
    }
    pub(super) fn valid_extent_port(self, tag: u64, index: usize) -> bool {
        self.input(index).is_some_and(|port| match tag {
            1 => port.kind == CompactPortKind::U64,
            2 => {
                port.admits_row()
                    && (self.format_version() >= 5 || port.kind == CompactPortKind::U8)
            }
            _ => false,
        })
    }

    pub(super) fn composition_work(self) -> Option<CompositionWork<'a>> {
        CompositionWork::read(self.bytes)
    }
    pub(super) fn production_work(self) -> Option<ProductionWork<'a>> {
        ProductionWork::read(self.bytes)
    }
    pub(super) fn byte_pair(self) -> bool {
        self.input_count() == 2
            && self.inputs().all(CompactPort::admits_byte_row)
            && self.output().admits_byte_row()
            && self.uses_heap()
    }

    pub fn input_count(self) -> usize {
        word(self.bytes, 80) as usize
    }
    pub fn inputs(self) -> impl ExactSizeIterator<Item = CompactPort> + 'a {
        self.bytes[self.header()..self.bytes.len() - PORT]
            .chunks_exact(PORT)
            .map(move |r| CompactPort::decode(r, self.format_version()).unwrap())
    }
    pub fn input(self, index: usize) -> Option<CompactPort> {
        if index >= self.input_count() {
            return None;
        }
        let offset = self.header() + index * PORT;
        CompactPort::decode(&self.bytes[offset..offset + PORT], self.format_version())
    }
    pub fn output(self) -> CompactPort {
        CompactPort::decode(
            &self.bytes[self.bytes.len() - PORT..],
            self.format_version(),
        )
        .unwrap()
    }
    pub fn uses_heap(self) -> bool {
        word(self.bytes, 72) == 1
    }
    pub fn native_stack_bytes(self) -> u64 {
        word(self.bytes, 104)
    }
    pub fn fixed_work(self) -> u64 {
        word(self.bytes, 112)
    }
    /// Static source mutation-site count. Use requirements for the invocation debit.
    pub fn append_site_count(self) -> u64 {
        word(self.bytes, 120)
    }
    pub fn generated_code_bytes(self) -> u64 {
        word(self.bytes, 128)
    }
}
