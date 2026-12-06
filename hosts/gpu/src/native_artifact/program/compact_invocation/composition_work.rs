//! Borrowed v6 and v7 tables and the checked work bound for collection compositions.
use super::{
    CompactInput, CompactPortKind,
    collection_work::{Atom, Extent},
    contract::{CompactContract, word, wrapper_work},
};

const PREFIX: usize = 176;
const LOOP: usize = 64;
const BUILDER: usize = 32;

#[derive(Clone, Copy)]
pub(super) struct CompositionWork<'a> {
    loops: &'a [u8],
    builders: &'a [u8],
    export: u64,
    countdown: bool,
    pass: u64,
    allowance: u64,
}

pub(super) fn port_offset(bytes: &[u8]) -> Option<usize> {
    if bytes.len() < PREFIX {
        return None;
    }
    let loops = usize::try_from(word(bytes, 136)).ok()?;
    let builders = usize::try_from(word(bytes, 144)).ok()?;
    if loops < 2 || !(1..=loops).contains(&builders) {
        return None;
    }
    PREFIX
        .checked_add(loops.checked_mul(LOOP)?)?
        .checked_add(builders.checked_mul(BUILDER)?)
        .filter(|&end| end <= bytes.len())
}

#[derive(Clone, Copy)]
struct Builder {
    first: usize,
    last: usize,
    kind: CompactPortKind,
    copies: u64,
}

impl<'a> CompositionWork<'a> {
    pub(super) fn read(bytes: &'a [u8]) -> Option<Self> {
        let end = port_offset(bytes)?;
        let split = PREFIX + word(bytes, 136) as usize * LOOP;
        Some(Self {
            loops: &bytes[PREFIX..split],
            builders: &bytes[split..end],
            export: word(bytes, 152),
            countdown: word(bytes, 8) == 7,
            pass: word(bytes, 160),
            allowance: word(bytes, 168),
        })
    }

    fn loop_count(self) -> usize {
        self.loops.len() / LOOP
    }

    fn builder_count(self) -> usize {
        self.builders.len() / BUILDER
    }

    fn row(self, id: usize) -> &'a [u8] {
        &self.loops[id * LOOP..][..LOOP]
    }

    fn parent(self, id: usize) -> Option<usize> {
        (word(self.row(id), 0) as usize).checked_sub(1)
    }

    fn owner(self, id: usize) -> usize {
        word(self.row(id), 8) as usize
    }

    fn builder(self, id: usize) -> Option<Builder> {
        if id >= self.builder_count() {
            return None;
        }
        let row = &self.builders[id * BUILDER..][..BUILDER];
        let kind = CompactPortKind::decode(word(row, 16))?;
        kind.element_bytes()?;
        Some(Builder {
            first: usize::try_from(word(row, 0)).ok()?,
            last: usize::try_from(word(row, 8)).ok()?,
            kind,
            copies: word(row, 24),
        })
    }

    fn ancestors(self, start: Option<usize>) -> impl Iterator<Item = usize> + 'a {
        std::iter::successors(start, move |&id| self.parent(id))
    }

    pub(super) fn validate(self, contract: CompactContract<'_>) -> Option<()> {
        let k = self.loop_count();
        let b = self.builder_count();
        if !contract.uses_heap() || contract.append_site_count() != b as u64 || self.pass == 0 {
            return None;
        }
        let first_collection = usize::from(self.countdown);
        if self.countdown {
            let root = self.row(0);
            if contract.output().kind != CompactPortKind::U64
                || self.export != u64::MAX
                || word(root, 0) != 0
                || word(root, 8) != u64::MAX
            {
                return None;
            }
            decode_countdown(&root[16..], |tag, index| {
                contract.valid_extent_port(tag, index)
            })?;
        } else if !contract.output().admits_row() || self.export >= b as u64 {
            return None;
        }
        for i in first_collection..k {
            let row = self.row(i);
            if word(row, 0) > i as u64
                || (self.countdown && word(row, 0) == 0)
                || word(row, 8) >= b as u64
            {
                return None;
            }
            decode_extent(&row[16..], |tag, index| {
                contract.valid_extent_port(tag, index)
            })?;
        }
        let mut members = 0usize;
        let mut enclosing_depth = 0u64;
        for id in 0..b {
            let builder = self.builder(id)?;
            if !(first_collection..k).contains(&builder.first)
                || !(first_collection..k).contains(&builder.last)
            {
                return None;
            }
            let enclosing = self.parent(builder.first);
            if enclosing.is_some_and(|p| self.owner(p) == id) {
                return None;
            }
            if id as u64 == self.export
                && (enclosing.is_some() || builder.kind != contract.output().kind)
            {
                return None;
            }
            let mut current = builder.last;
            loop {
                if self.owner(current) != id {
                    return None;
                }
                members = members.checked_add(1)?;
                if current == builder.first {
                    break;
                }
                current = self.parent(current)?;
            }
            enclosing_depth =
                enclosing_depth.checked_add(self.ancestors(enclosing).count() as u64)?;
        }
        if members != k - first_collection {
            return None;
        }
        let depth = (0..k).try_fold(0u64, |sum, id| {
            sum.checked_add(self.ancestors(Some(id)).count() as u64)
        })?;
        let allowance = metadata_work(k as u64, b as u64, depth, enclosing_depth)?;
        let fixed = wrapper_work(contract.input_count() as u64, true)?
            .checked_add(allowance)?
            .checked_add(self.pass)?;
        (self.allowance == allowance && contract.fixed_work() == fixed).then_some(())
    }

    pub(super) fn required(self, fixed: u64, inputs: &[CompactInput<'_>]) -> Option<u64> {
        // Binding already validated atom tags and port indices. Walk the
        // contract directly so each visit accesses its argument in constant time.
        let countdown_visits = if self.countdown {
            decode_countdown(&self.row(0)[16..], |_, _| true)
                .expect("validated countdown seed")
                .get(inputs)
                .checked_add(1)?
        } else {
            0
        };
        let visits = |id| {
            if self.countdown && id == 0 {
                return countdown_visits;
            }
            decode_extent(&self.row(id)[16..], |_, _| true)
                .expect("validated composition extent")
                .visits(inputs)
        };
        let product = |start, stop| {
            let chain = || {
                self.ancestors(start)
                    .take_while(move |&id| Some(id) != stop)
            };
            if chain().any(|id| visits(id) == 0) {
                return Some(0);
            }
            chain().try_fold(1u64, |n, id| n.checked_mul(visits(id)))
        };
        let total = (0..self.loop_count())
            .try_fold(0u64, |sum, id| sum.checked_add(product(Some(id), None)?))?;
        let copies = (0..self.builder_count()).try_fold(0u64, |sum, id| {
            let builder = self.builder(id).expect("validated builder");
            let enclosing = self.parent(builder.first);
            if self.ancestors(enclosing).any(|p| visits(p) == 0) {
                return Some(sum);
            }
            let length = product(Some(builder.last), enclosing)?;
            let bytes = length.checked_mul(builder.kind.element_bytes()?)?;
            sum.checked_add(builder.copies.checked_mul(bytes)?)
        })?;
        let rounds = total.checked_add(1)?;
        let copy_work = rounds.checked_mul(2)?.checked_mul(copies)?;
        fixed
            .checked_add(total.checked_mul(self.pass)?)?
            .checked_add(copy_work)
    }
}

pub(in crate::native_artifact::program) fn metadata_work(
    loops: u64,
    builders: u64,
    depth: u64,
    enclosing_depth: u64,
) -> Option<u64> {
    1u64.checked_add(loops.checked_mul(3)?)?
        .checked_add(builders)?
        .checked_add(depth.checked_mul(2)?)?
        .checked_add(enclosing_depth)?
        .checked_mul(512)
}

pub(super) fn decode_extent(
    bytes: &[u8],
    valid_port: impl Fn(u64, usize) -> bool,
) -> Option<Extent> {
    let domain = word(bytes, 0);
    let start = decode_atom(word(bytes, 8), word(bytes, 16), &valid_port)?;
    let end = decode_atom(word(bytes, 24), word(bytes, 32), valid_port)?;
    match (domain, start, end, word(bytes, 40)) {
        (1, Atom::Length(port), Atom::Literal(0), 0) => Some(Extent::Row(port)),
        (2 | 3, start, end, maximum @ 1..) => Some(Extent::Range {
            start,
            end,
            inclusive: domain == 3,
            maximum,
        }),
        _ => None,
    }
}

fn decode_countdown(bytes: &[u8], valid_port: impl Fn(u64, usize) -> bool) -> Option<Atom> {
    if word(bytes, 0) != 4 || word(bytes, 24) != 0 || word(bytes, 32) != 0 || word(bytes, 40) != 0 {
        return None;
    }
    decode_atom(word(bytes, 8), word(bytes, 16), valid_port)
}

fn decode_atom(tag: u64, payload: u64, valid_port: impl Fn(u64, usize) -> bool) -> Option<Atom> {
    if tag == 0 {
        return Some(Atom::Literal(payload));
    }
    let index = usize::try_from(payload).ok()?;
    if !valid_port(tag, index) {
        return None;
    }
    match tag {
        1 => Some(Atom::Input(index)),
        2 => Some(Atom::Length(index)),
        _ => None,
    }
}
