use super::CompactLinkError;
use crate::native_artifact::{compact_runtime::invocation_abi, identity::host_target_tag};
use sha2::{Digest, Sha256};

pub(crate) const MAGIC: &[u8; 8] = b"MCCTRT01";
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
}

impl CompactPortKind {
    fn decode(tag: u64) -> Option<Self> {
        Some(match tag {
            1 => Self::Bool,
            2 => Self::U64,
            3 => Self::I64,
            4 => Self::F64,
            5 => Self::U8,
            _ => return None,
        })
    }
    pub(crate) fn words(self) -> u64 {
        if self == Self::U8 { 6 } else { 1 }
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

fn word(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().unwrap())
}

impl CompactPort {
    fn decode(bytes: &[u8]) -> Option<Self> {
        let kind = CompactPortKind::decode(word(bytes, 0))?;
        let shape = if kind == CompactPortKind::U8 {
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
        Some(Self {
            kind,
            word_offset: word(bytes, 8),
            shape,
        })
    }
}

pub(crate) fn digest(bytes: &[u8]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"mech.checked-compact.contract.v1\0");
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
        use CompactLinkError as E;
        if bytes.len() < HEADER || &bytes[..8] != MAGIC || word(bytes, 8) != VERSION {
            return Err(E::Contract);
        }
        let target = host_target_tag().ok_or(E::Target)?;
        if bytes[16..24] != target || word(bytes, 56) != BASELINE {
            return Err(E::Target);
        }
        if bytes[24..56] != invocation_abi::fingerprint(target) {
            return Err(E::RuntimeAbi);
        }
        if word(bytes, 64) != WORK_POLICY || word(bytes, 72) > 1 {
            return Err(E::Contract);
        }
        let count = usize::try_from(word(bytes, 80)).map_err(|_| E::Contract)?;
        if count
            .checked_add(1)
            .and_then(|n| n.checked_mul(PORT))
            .and_then(|n| n.checked_add(HEADER))
            != Some(bytes.len())
        {
            return Err(E::Contract);
        }
        let mut records = bytes[HEADER..].chunks_exact(PORT);
        let output = CompactPort::decode(records.next_back().unwrap()).ok_or(E::Contract)?;
        let mut offset = 0u64;
        for record in records {
            let port = CompactPort::decode(record).ok_or(E::Contract)?;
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
                != (view.append_site_count() != 0 || output.kind == CompactPortKind::U8)
            || view.generated_code_bytes() == 0
            || view.native_stack_bytes() == 0
            || wrapper_work(count as u64, view.uses_heap())
                .is_none_or(|base| view.fixed_work() <= base)
        {
            return Err(E::Contract);
        }
        Ok(view)
    }
    pub fn input_count(self) -> usize {
        word(self.bytes, 80) as usize
    }
    pub fn inputs(self) -> impl ExactSizeIterator<Item = CompactPort> + 'a {
        self.bytes[HEADER..self.bytes.len() - PORT]
            .chunks_exact(PORT)
            .map(|r| CompactPort::decode(r).unwrap())
    }
    pub fn input(self, index: usize) -> Option<CompactPort> {
        self.inputs().nth(index)
    }
    pub fn output(self) -> CompactPort {
        CompactPort::decode(&self.bytes[self.bytes.len() - PORT..]).unwrap()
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
    pub fn append_site_count(self) -> u64 {
        word(self.bytes, 120)
    }
    pub fn generated_code_bytes(self) -> u64 {
        word(self.bytes, 128)
    }
}
