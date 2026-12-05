//! Borrowed v6–v8 tables and the checked work bound for collection compositions.
use super::{
    CompactInput, CompactPortKind,
    collection_work::{Atom, Extent},
    contract::{CompactContract, word, wrapper_work},
};

// All three formats share the header and builder table. In v8 the ordered
// scan roots precede their row cursors, followed by the exported range cursor.
// A root's final atom pair carries its one-based loan reference and zero. The
// exported range uses tag 5 and carries the native range maximum.
const PREFIX: usize = 176;
const LOOP: usize = 64;
const BUILDER: usize = 32;

#[derive(Clone, Copy)]
pub(super) struct CompositionWork<'a> {
    loops: &'a [u8],
    builders: &'a [u8],
    export: u64,
    countdown: bool,
    scans: usize,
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
        let loops = &bytes[PREFIX..split];
        let scans = if word(bytes, 8) == 8 {
            loops
                .chunks_exact(LOOP)
                .take_while(|row| word(row, 16) == 4)
                .count()
        } else {
            0
        };
        if word(bytes, 8) == 8 && scans < 2 {
            return None;
        }
        Some(Self {
            loops,
            builders: &bytes[split..end],
            export: word(bytes, 152),
            countdown: word(bytes, 8) == 7,
            scans,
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
        let first_collection = usize::from(self.countdown) + self.scans;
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
        if self.scans != 0 {
            self.validate_scans(contract)?;
        }
        for i in first_collection..k {
            let row = self.row(i);
            if word(row, 0) > i as u64
                || (self.countdown && word(row, 0) == 0)
                || word(row, 8) >= b as u64
            {
                return None;
            }
            if self.scans == 0 {
                decode_extent(&row[16..], |tag, index| {
                    contract.valid_extent_port(tag, index)
                })?;
            }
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

    fn scan(self, id: usize) -> Option<(u64, usize)> {
        let row = self.row(id);
        if word(row, 0) != 0
            || word(row, 8) != u64::MAX
            || word(row, 16) != 4
            || word(row, 24) != 0
            || word(row, 48) != 0
            || word(row, 56) != 0
        {
            return None;
        }
        let visits = word(row, 32).checked_add(1)?;
        let port = usize::try_from(word(row, 40)).ok()?.checked_sub(1)?;
        Some((visits, port))
    }

    fn validate_scans(self, contract: CompactContract<'_>) -> Option<()> {
        let count = self.scans;
        if !contract.output().admits_byte_row()
            || self.builder_count() != count + 1
            || self.loop_count() != count.checked_mul(2)?.checked_add(1)?
        {
            return None;
        }
        // Every scan owns exactly one cursor. The last root cursor is the
        // unique exported range, with no ownership connection to a scan.
        let last = self.loop_count() - 1;
        for id in count..=last {
            let row = self.row(id);
            if word(row, 8) >= self.builder_count() as u64 {
                return None;
            }
            let builder = self.builder(self.owner(id))?;
            if !matches!(builder.kind, CompactPortKind::U8)
                || builder.first != id
                || builder.last != id
            {
                return None;
            }
            if id == last {
                if word(row, 0) != 0
                    || self.owner(id) as u64 != self.export
                    || word(row, 16) != 5
                    || word(row, 24) != 0
                    || word(row, 32) != 0
                    || word(row, 40) != 0
                    || word(row, 48) != 0
                    || word(row, 56) != super::collection_work::range_maximum()
                {
                    return None;
                }
            } else {
                let scan = self.parent(id).filter(|&parent| parent == id - count)?;
                let (_, port) = self.scan(scan)?;
                if !contract.inputs().nth(port)?.admits_byte_row()
                    || decode_extent(&row[16..], |tag, index| {
                        contract.valid_extent_port(tag, index)
                    }) != Some(Extent::Row(port))
                {
                    return None;
                }
            }
        }
        Some(())
    }

    pub(super) fn scan_range_bound(self, length: impl Fn(usize) -> u64) -> Option<u64> {
        let sum = (0..self.scans).try_fold(0u64, |sum, id| {
            let (visits, port) = self.scan(id)?;
            sum.checked_add(visits.checked_mul(length(port))?)
        })?;
        // A filtered scan may end well below its bound. An excessive bound
        // must not be mistaken for an invalid actual endpoint.
        Some(sum.min(word(self.row(self.loop_count() - 1), 56)))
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
        let scan_bound = if self.scans == 0 {
            0
        } else {
            self.scan_range_bound(|port| Atom::Length(port).get(inputs))?
        };
        let visits = |id| {
            if id < self.scans {
                return self.scan(id).expect("validated scan").0;
            }
            if self.scans != 0 && id == self.loop_count() - 1 {
                return scan_bound;
            }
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
