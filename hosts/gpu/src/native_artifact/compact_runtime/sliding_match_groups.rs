//! Page-local groups of complete matches and their literal/match counts.
use super::{HistoryLayout, RelativeFields};
use crate::native_artifact::compact_runtime::{NativeStatus, View};
use std::mem::MaybeUninit;

// Each encoded update has a nine-bit symbol and a count in the higher bits.
const ALPHABET: usize = 1 << 9;
const SYMBOL_BITS: u32 = ALPHABET.ilog2();
const SYMBOL_MASK: u32 = (ALPHABET - 1) as u32;
pub(super) const fn words(tile: usize) -> usize {
    1 + tile / 4 + tile
}
pub(super) const fn token_words(tile: usize, minimum: usize) -> usize {
    tile / minimum + 1
}

#[derive(Clone, Copy)]
pub(super) struct Plan<'a> {
    pub fields: RelativeFields,
    pub minimum: usize,
    pub widths: &'a [u16],
    pub distances: &'a [u16],
    pub cap: usize,
    pub guard: usize,
}

// The selection comes from the private, compiled source invocation.
pub(super) type Sample = unsafe extern "C" fn(*const u8, usize) -> u64;

// Short groups keep adjustment at a live scan boundary small.
const GROUP_SIZE: usize = 4;
const MIN_GROUP: usize = 4;

#[derive(Clone, Copy)]
struct Match {
    at: usize,
    width: usize,
    distance: usize,
}
impl Match {
    fn symbols(self, plan: Plan<'_>) -> [usize; 2] {
        [
            plan.widths[self.width] as usize,
            plan.distances[self.distance] as usize,
        ]
    }

    fn read(plan: Plan<'_>, word: u64, position: usize, limit: usize) -> Option<Self> {
        let at = usize::try_from(word >> plan.fields.position).ok()?;
        let width = (word & plan.fields.length_mask()) as usize;
        let distance = ((word >> plan.fields.distance) & plan.fields.distance_mask()) as usize;
        ((position..limit).contains(&at)
            && (plan.minimum..plan.widths.len()).contains(&width)
            && distance < plan.distances.len()
            && distance != 0
            && at.checked_add(width)? <= limit)
            .then_some(Self { at, width, distance })
    }
}

struct Tally {
    counts: [u16; ALPHABET],
    touched: [u16; ALPHABET],
    used: usize,
}
impl Tally {
    fn new() -> Self {
        Self {
            counts: [0; ALPHABET],
            touched: [0; ALPHABET],
            used: 0,
        }
    }

    fn add(&mut self, symbol: usize) {
        if self.counts[symbol] == 0 {
            self.touched[self.used] = symbol as u16;
            self.used += 1;
        }
        self.counts[symbol] += 1;
    }

    fn match_symbols(&mut self, plan: Plan<'_>, matched: Match) {
        for symbol in matched.symbols(plan) {
            self.add(symbol);
        }
    }

    fn encode(&mut self, output: &mut [u64]) {
        for (dst, symbols) in output.iter_mut().zip(self.touched[..self.used].chunks(2)) {
            let mut packed = 0;
            for (lane, &symbol) in symbols.iter().enumerate() {
                let count = std::mem::take(&mut self.counts[symbol as usize]);
                let update = u64::from(symbol) | (u64::from(count) << SYMBOL_BITS);
                packed |= update << (32 * lane);
            }
            *dst = packed;
        }
        self.used = 0;
    }
}

fn index_set(index: &mut [u64], offset: usize, value: u16) {
    let shift = 16 * (offset & 3);
    let word = &mut index[offset / 4];
    *word = (*word & !(65535 << shift)) | (u64::from(value) << shift);
}

fn index_get(index: &[u64], offset: usize) -> Option<usize> {
    let word = *index.get(offset / 4)?;
    (((word >> (16 * (offset & 3))) & 65535) as usize).checked_sub(1)
}

/// The token source is the original prepared scan for this exact page.
/// Store only complete groups whose last match ends in the agreed interior.
/// The published floor is written only after the packet indexes are ready.
fn prepare(
    plan: Plan<'_>,
    page: &mut [u64],
    bytes: &[u8],
    tokens: &[u64],
    floor: u64,
) -> Option<usize> {
    let (ready, records) = page.split_first_mut()?;
    *ready = 0;
    if records.len() != words(bytes.len()) - 1
        || bytes.len() % 4 != 0
        || !(1..plan.widths.len() as u64).contains(&floor)
    {
        return None;
    }
    let (index, payload) = records.split_at_mut(bytes.len() / 4);
    index.fill(0);
    let mut cursor = 0;
    let mut write = 0usize;
    let mut groups = 0;
    let mut tally = Tally::new();
    let interior = bytes.len().checked_sub(plan.guard)?;

    for tokens in tokens.chunks(GROUP_SIZE) {
        let last = *tokens.last()?;
        let end = usize::try_from(last >> plan.fields.position).ok()?
            .checked_add((last & plan.fields.length_mask()) as usize)?;
        if tokens.len() < MIN_GROUP || end > interior {
            break;
        }
        let first = cursor;
        let mut observations = tokens.len();
        let ptr = u16::try_from(write + 1).ok()?;
        for &word in tokens {
            index_set(index, cursor, ptr);
            let matched = Match::read(plan, word, cursor, end)?;
            let literals = bytes.get(cursor..matched.at)?;
            for &byte in literals {
                tally.add(byte as usize);
            }
            observations += literals.len();
            tally.match_symbols(plan, matched);
            cursor = matched.at + matched.width;
        }
        let count = tally.used;
        let words = 2 + tokens.len() + count.div_ceil(2);
        let output = payload.get_mut(write..write.checked_add(words)?)?;
        output[0] = cursor as u64
            | ((tokens.len() as u64) << 16)
            | ((observations as u64) << 32)
            | ((count as u64) << 48);
        output[1] = first as u64;
        output[2..2 + tokens.len()].copy_from_slice(tokens);
        tally.encode(&mut output[2 + tokens.len()..]);
        write += words;
        groups += 1;
    }
    *ready = floor;
    Some(groups)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct State {
    pub position: usize,
    pub tokens: usize,
    pub observations: u64,
}

pub(super) struct Scan {
    pub begin: usize,
    pub stop: usize,
    pub indexed_through: usize,
    pub floor: u64,
}

pub(super) struct PageView<'a> {
    plan: Plan<'a>,
    base: usize,
    index: &'a [u64],
    payload: &'a [u64],
    bytes: &'a [u8],
}

impl<'a> PageView<'a> {
    pub(super) fn at(
        plan: Plan<'a>,
        page: &'a [u64],
        bytes: &'a [u8],
        base: usize,
        scan: &Scan,
    ) -> Option<Self> {
        let (floor, records) = page.split_first()?;
        if *floor == 0
            || *floor != scan.floor
            || bytes.is_empty()
            || base % bytes.len() != 0
            || base.checked_add(bytes.len())? != scan.indexed_through
            || records.len() != words(bytes.len()) - 1
            || bytes.len() % 4 != 0
            || plan.guard >= bytes.len()
            || plan.cap < 2
        {
            return None;
        }
        let (index, payload) = records.split_at(bytes.len() / 4);
        Some(Self {
            plan,
            base,
            index,
            payload,
            bytes,
        })
    }

    /// Consume adjacent ready groups up to the current scan boundary. A missed
    /// group leaves both rows and the cursor as they were after the last group.
    /// When no group is ready, no initialization or tally changes occur.
    pub(super) fn consume(
        &self,
        scan: &Scan,
        mut state: State,
        tokens: &mut [MaybeUninit<u64>],
        frequencies: &mut [u32],
    ) -> Option<State> {
        if scan.begin > state.position {
            return None;
        }
        let start = state.position;
        while let Some(next) = self.one(scan, state, tokens, frequencies) {
            #[cfg(test)]
            super::tests::observe(|audit| audit.groups += 1);
            state = next;
        }
        (state.position != start).then_some(state)
    }

    fn one(
        &self,
        scan: &Scan,
        state: State,
        tokens: &mut [MaybeUninit<u64>],
        frequencies: &mut [u32],
    ) -> Option<State> {
        let offset = state.position.checked_sub(self.base)?;
        let start = index_get(self.index, offset)?;
        let [header, first, tail @ ..] = self.payload.get(start..)? else {
            return None;
        };
        let first = usize::try_from(*first).ok()?;
        let end = (header & 65535) as usize;
        let n = ((header >> 16) & 65535) as usize;
        let seen = ((header >> 32) & 65535) as u64;
        let updates = (header >> 48) as usize;
        if first > offset
            || end <= offset
            || end > self.bytes.len() - self.plan.guard
            || !(MIN_GROUP..=GROUP_SIZE).contains(&n)
            || !(1..=ALPHABET).contains(&updates)
            || tail.len() < n + updates.div_ceil(2)
        {
            return None;
        }
        let room = tokens
            .len()
            .min(self.plan.cap - 1)
            .checked_sub(state.tokens)?;
        let stop = scan.stop.checked_sub(self.base)?;
        let (words, updates_raw) = tail.split_at(n);
        let (skip, take, reached, added) = if offset == first && n <= room && end < stop {
            // Publication established the complete token chain and its count.
            (0, n, end, seen)
        } else {
            let mut cursor = first;
            let mut observations = 0;
            let mut prefix = None;
            let mut included = None;
            for (ordinal, &token) in words.iter().enumerate() {
                if cursor == offset {
                    prefix = Some((ordinal, observations));
                }
                let matched = Match::read(self.plan, token, cursor, end)?;
                observations += 1 + (matched.at - cursor) as u64;
                cursor = matched.at + matched.width;
                if let Some((skip, _)) = prefix
                    && ordinal - skip < room
                    && cursor < stop
                {
                    included = Some((ordinal + 1, cursor, observations));
                }
            }
            if cursor != end || seen != observations {
                return None;
            }
            let (skip, previous) = prefix?;
            let (take, reached, through) = included?;
            (skip, take, reached, through - previous)
        };
        let ready = &words[skip..take];
        let size = state.tokens.checked_add(ready.len())?;
        let finish = self.base.checked_add(reached)?;
        if finish.checked_sub(scan.begin)? > self.plan.fields.position_limit() as usize {
            return None;
        }
        let observations = state.observations.checked_add(added)?;
        #[cfg(target_endian = "little")]
        let lane_words = {
            // SAFETY: each u64 initialized by the producer holds two
            // little-endian u32 tally lanes. The packet extent was checked
            // above, and the read-only u32 view has weaker alignment.
            unsafe { std::slice::from_raw_parts(updates_raw.as_ptr().cast::<u32>(), updates) }
        };
        #[cfg(target_endian = "little")]
        let update = |i: usize| lane_words[i];
        #[cfg(target_endian = "big")]
        let update = |i: usize| (updates_raw[i / 2] >> ((i & 1) * 32)) as u32;
        for slot in 0..updates {
            let word = update(slot);
            let count = word >> SYMBOL_BITS;
            let next = frequencies.get_mut((word & SYMBOL_MASK) as usize).and_then(|cell| {
                let total = cell.checked_add(count)?;
                *cell = total;
                Some(())
            });
            if count == 0 || next.is_none() {
                // The earlier lanes all completed before this one. Undo
                // their additions before returning to the ordinary scan.
                for lane in 0..slot {
                    let applied = update(lane);
                    frequencies[(applied & SYMBOL_MASK) as usize] -= applied >> SYMBOL_BITS;
                }
                return None;
            }
        }
        // Rebasing the high field by a constant leaves both match fields untouched.
        let base = (self.base as u64).wrapping_sub(scan.begin as u64) << self.plan.fields.position;
        for (slot, &token) in tokens[state.tokens..size].iter_mut().zip(ready) {
            slot.write(token.wrapping_add(base));
        }
        // Remove any portion already observed by the parser and any
        // suffix that reaches the current phase or token boundary.
        let mut remove = |mut cursor, words: &[u64]| {
            for &token in words {
                let matched =
                    Match::read(self.plan, token, cursor, end).expect("validated packet match");
                for &byte in &self.bytes[cursor..matched.at] {
                    let cell = &mut frequencies[byte as usize];
                    *cell -= 1;
                }
                for symbol in matched.symbols(self.plan) {
                    let cell = &mut frequencies[symbol];
                    *cell = cell.wrapping_sub(1);
                }
                cursor = matched.at + matched.width;
            }
        };
        remove(first, &words[..skip]);
        remove(reached, &words[take..]);
        Some(State { position: finish, tokens: size, observations })
    }
}

pub(super) type Probe = unsafe extern "C" fn(*const u64, *mut u64) -> NativeStatus;

#[derive(Clone, Copy)]
pub(super) struct Queries<'a> {
    pub plan: Plan<'a>,
    pub primary: Probe,
    pub lazy: Probe,
    pub sample: Sample,
    pub feedback: bool,
}

fn row<T>(data: &[T]) -> View {
    let len = data.len() as u64;
    [data.as_ptr() as u64, len, len, 1, len, 0]
}

fn fields(plan: Plan<'_>, word: u64) -> Option<(u64, u64)> {
    let width = word >> u16::BITS;
    let distance = word & u64::from(u16::MAX);
    ((plan.minimum as u64..plan.widths.len() as u64).contains(&width)
        && (1..plan.distances.len() as u64).contains(&distance))
        .then_some((width, distance))
}

impl Queries<'_> {
    /// Both functions execute only against the current worker's immutable
    /// input and predecessor rows. The caller selected a complete page.
    pub(super) fn prepare(
        self,
        layout: HistoryLayout,
        data: &[u8],
        links: &[u16],
        begin: usize,
        through: usize,
        history: usize,
        tokens: &mut [u64],
        page: &mut [u64],
    ) -> Option<super::Forecast> {
        *page.first_mut()? = 0;
        let bytes = data.get(begin..through)?;
        // Equality with the live floor is required at both pin and apply.
        if bytes.len() != layout.tile
            || links.len() != layout.row
            || self.plan.guard >= layout.tile
        {
            return None;
        }
        // SAFETY: this invocation can read only the supplied page. Its
        // private row is on its own stack, with no predecessor dependence.
        let sample = unsafe { (self.sample)(bytes.as_ptr(), bytes.len()) };
        let (forecast, floor) = super::Forecast::choose(sample, history)?;
        let valid = 1..self.plan.widths.len() as u64;
        if !valid.contains(&sample) || !valid.contains(&floor) {
            return None;
        }
        let mut input = [0; 16];
        input[..6].copy_from_slice(&row(data));
        input[6..12].copy_from_slice(&row(links));
        input[12] = through as u64;
        let stop = through - self.plan.guard;
        let mut position = begin;
        let mut size = 0;
        'scan: while position < stop {
            input[13] = position as u64;
            input[14] = floor - 1;
            input[15] = stop as u64;
            let mut reply = [0; 2];
            // SAFETY: the checked primary packet has a complete input and
            // returns the source word and its miss predicate.
            let status = unsafe { (self.primary)(input.as_ptr(), reply.as_mut_ptr()) };
            let [word, miss] = reply;
            if status.status != 0 || miss > 1 {
                return None;
            }
            if miss != 0 {
                position += 1;
                continue;
            }
            let (mut width, mut distance) = fields(self.plan, word)?;
            loop {
                input[13] = position as u64;
                input[14] = width;
                input[15] = distance;
                let mut reply = [0; 2];
                // SAFETY: this read-only query continues through the
                // original scalar decision and returns both results.
                let status = unsafe { (self.lazy)(input.as_ptr(), reply.as_mut_ptr()) };
                let [next, defer] = reply;
                if status.status != 0 || defer > 1 {
                    return None;
                }
                if defer != 0 {
                    let (len, gap) = fields(self.plan, next)?;
                    position += 1;
                    if position >= stop {
                        break 'scan;
                    }
                    (width, distance) = (len, gap);
                } else {
                    let end = position.checked_add(width as usize)?;
                    if end > stop {
                        break 'scan;
                    }
                    *tokens.get_mut(size)? =
                        (((position - begin) as u64) << self.plan.fields.position)
                            | (distance << self.plan.fields.distance) | width;
                    size += 1;
                    position = end;
                    continue 'scan;
                }
            }
        }
        prepare(self.plan, page, bytes, &tokens[..size], floor)?;
        Some(forecast)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: usize = 1 << 13;
    const WORDS: usize = words(PAGE);
    const PLAN: Plan<'static> = Plan {
        fields: RelativeFields::new(8, 24).unwrap(),
        minimum: 3,
        widths: &[305; 131],
        distances: &[351; 1 << 14],
        cap: 100,
        guard: 400,
    };

    fn page() -> ([u8; PAGE], Vec<u64>) {
        let bytes = [42u8; PAGE];
        let tokens = core::array::from_fn::<_, GROUP_SIZE, _>(|i| {
            ((4 * i as u64 + 1) << PLAN.fields.position) | (1 << PLAN.fields.distance) | 3
        });
        let mut page = vec![0; WORDS];
        assert_eq!(prepare(PLAN, &mut page, &bytes, &tokens, 3), Some(1));
        (bytes, page)
    }

    #[test]
    fn page_uses_the_local_sample_and_both_returned_decisions() {
        unsafe extern "C" fn sample(data: *const u8, length: usize) -> u64 {
            if length != PAGE {
                return 0;
            }
            // SAFETY: a complete page is borrowed for this callback.
            u64::from(unsafe { *data })
        }
        unsafe extern "C" fn primary(packet: *const u64, out: *mut u64) -> NativeStatus {
            // SAFETY: the probe ABI supplies sixteen inputs and two results.
            let packet = unsafe { &*packet.cast::<[u64; 16]>() };
            let position = packet[13];
            // Reject a valid candidate at the start and then propose a match.
            unsafe {
                out.cast::<[u64; 2]>()
                    .write([(8 << 16) | 1, u64::from(position % PAGE as u64 == 0)])
            };
            NativeStatus {
                status: u64::from(packet[14] != 6),
                origin: 0,
            }
        }
        unsafe extern "C" fn lazy(packet: *const u64, out: *mut u64) -> NativeStatus {
            // Defer to an equally long, more distant match. A hardcoded
            // scoring policy would incorrectly keep the first choice.
            let distance = unsafe { *packet.add(15) };
            unsafe {
                out.cast::<[u64; 2]>()
                    .write([(8 << 16) | 6, u64::from(distance == 1)])
            };
            NativeStatus {
                status: 0,
                origin: 0,
            }
        }
        let layout = HistoryLayout::new(PAGE * 2, PAGE * 6, 2).unwrap();
        let mut input = vec![13; 3 * PAGE];
        input[2 * PAGE] = 7;
        let mut page = vec![0; WORDS];
        let mut tokens = vec![0; token_words(PAGE, PLAN.minimum)];
        let queries = Queries {
            plan: PLAN,
            primary,
            lazy,
            sample,
            feedback: false,
        };
        queries
            .prepare(
                layout,
                &input,
                &vec![0; layout.row],
                2 * PAGE,
                3 * PAGE,
                0,
                &mut tokens,
                &mut page,
            )
            .unwrap();
        assert_eq!(page[0], 7);
        let first = Match::read(PLAN, tokens[0], 0, PAGE).unwrap();
        assert_eq!((first.at, first.width, first.distance), (2, 8, 6));
        let smaller = Plan { minimum: 2, ..PLAN };
        assert!(fields(smaller, (2 << 16) | 1).is_some());
        assert!(fields(PLAN, (2 << 16) | 1).is_none());
    }

    #[test]
    fn a_compiled_proposal_never_overrides_a_live_argument() {
        let (bytes, page) = page();
        let plan = PLAN;
        let scan = Scan {
            begin: 1,
            stop: 14,
            indexed_through: PAGE,
            floor: 9,
        };
        assert!(PageView::at(plan, &page, &bytes, 0, &scan).is_none());
    }

    #[test]
    fn prepared_subrange_adds_only_live_tokens_and_tallies() {
        let (bytes, page) = page();
        let base = 2 * PAGE;
        let scan = Scan { begin: base + 1, stop: base + 14, indexed_through: base + PAGE, floor: 3 };
        let start = State { position: base + 4, tokens: 1, observations: 55 };
        let mut tokens = [MaybeUninit::new(17); GROUP_SIZE];
        let mut frequencies = [7; 352];
        let view = PageView::at(PLAN, &page, &bytes, base, &scan).unwrap();
        let result = view.consume(&scan, start, &mut tokens, &mut frequencies).unwrap();
        assert_eq!(result, State { position: base + 12, tokens: 3, observations: 59 });
        let tokens = tokens.map(|word| unsafe { word.assume_init() });
        assert_eq!(tokens[0], 17);
        assert_eq!(tokens[3..], [17]);
        assert_eq!(tokens[1..3].iter().map(|word| word >> PLAN.fields.position).collect::<Vec<_>>(), [4, 8]);
        for (i, value) in frequencies.into_iter().enumerate() {
            assert_eq!(value, if [42, 305, 351].contains(&i) { 9 } else { 7 });
        }
    }

    #[test]
    fn prepared_group_leaves_rows_intact_when_tallies_cannot_fit() {
        let (bytes, page) = page();
        let base = 2 * PAGE;
        let scan = Scan { begin: base, stop: base + PAGE, indexed_through: base + PAGE, floor: 3 };
        let state = State { position: base, tokens: 0, observations: 0 };
        let mut tokens = [MaybeUninit::new(17); GROUP_SIZE];
        let mut frequencies = [7; 352];
        // The literal and length lanes precede the overflowing distance lane.
        frequencies[351] = u32::MAX;
        let before = frequencies;
        let view = PageView::at(PLAN, &page, &bytes, base, &scan).unwrap();
        assert_eq!(view.consume(&scan, state, &mut tokens, &mut frequencies), None);
        assert_eq!(tokens.map(|word| unsafe { word.assume_init() }), [17; GROUP_SIZE]);
        assert_eq!(frequencies, before);
    }
}
