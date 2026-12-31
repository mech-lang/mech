//! Each table access must be to the history of this scan. A low
//! slot holds a one-based position. Replacements in the disjoint
//! tally region have no effect on this invariant.
use super::{
    Check, CompactPortKind, Loop, Op, Place, Primitive, Shape, Site, Tail, Value, binary,
    operands_for, repeat_scan, scalar, scan_selectors,
};

// Track the largest read and the first write not proved to store an
// earlier position. Their disjointness proves the dictionary partition.
#[derive(Default)]
pub(super) struct Partition {
    read: std::cell::Cell<u64>,
    limit: std::cell::Cell<u64>,
}

impl Partition {
    pub(super) fn disjoint(&self) -> bool {
        self.read.get() <= self.limit.get()
    }
    fn exclude(&self, first: u64) -> Option<()> {
        self.limit.set(self.limit.get().min(first.checked_sub(1)?));
        self.disjoint().then_some(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct Horizon {
    pub(super) position: Value,
    pub(super) count: u64,
    pub(super) group: Option<Site>,
}

impl Check<'_, '_> {
    pub(super) fn initial_history(&self, row: Value, body: &Tail) -> Option<()> {
        let shape = self.shape();
        let init = body.initialize();
        let (at, [zero, _, slot]) =
            operands_for(shape, row, Primitive::MatrixIndexedReplace, init)?;
        let seed = shape
            .zero_initializer(zero, body, CompactPortKind::U16Row)
            .ok()?;
        if !shape.definition_precedes(seed.finish, at) {
            return None;
        }
        self.partition.read.set(0);
        self.partition.limit.set(seed.yields);
        self.partition
            .exclude(scan_selectors::range(self.rows, slot, at, None)?.minimum)
    }

    /// Follow every update back to the supplied current frame. A write
    /// to the head partition must encode a position no later than the
    /// horizon of the current step. A grouped write additionally has
    /// to take the same branch as the larger advance.
    pub(super) fn history(
        &self,
        start: Place,
        anchors: &[Place],
        horizon: Option<Horizon>,
    ) -> Option<()> {
        let shape = self.shape();
        let mut pending = vec![start];
        let mut seen = std::collections::BTreeSet::new();
        while let Some(start) = pending.pop() {
            if !seen.insert((start.value.get(), start.at, start.fields.clone())) {
                continue;
            }
            for row in self.leaves(start)? {
                if anchors.iter().any(|anchor| row.same(anchor)) {
                    if let Some(&(_, body)) = self.resolver.tails.get(&row.value.get())
                        && !shape.definition_precedes(body.exit(), row.at)
                    {
                        return None;
                    }
                    continue;
                }
                if !row.fields.is_empty() {
                    return None;
                }
                let (write, [before, word, slot]) =
                    operands_for(shape, row.value, Primitive::MatrixIndexedReplace, row.at)?;
                let range = scan_selectors::range(self.rows, slot, write, None)?;
                let stores_position = || {
                    let Horizon {
                        position,
                        count,
                        group,
                    } = horizon?;
                    let &[narrow] = scalar(shape, word, Op::U64ToU16, write)? else {
                        return None;
                    };
                    let [stored, mask] = binary(shape, narrow, Op::U64BitAnd, write)?;
                    let offset = repeat_scan::offset(shape, stored, position, write)?;
                    (shape.u64(mask) == Some(u16::MAX.into())
                        && (1..=count).contains(&offset)
                        && (offset == 1
                            || group.is_none_or(|g| shape.true_edge_precedes(g, write))))
                    .then_some(())
                };
                if stores_position().is_none() {
                    self.partition.exclude(range.minimum)?;
                }
                pending.push(Place::value(before, write));
            }
        }
        Some(())
    }

    pub(super) fn predecessor(
        &self,
        previous: Value,
        at: Site,
        anchor: &Place,
        position: Value,
        delta: u64,
    ) -> Option<()> {
        let shape = self.shape();
        let mut present = false;
        for arm in self.leaves(Place::value(previous, at))? {
            if !arm.fields.is_empty() {
                return None;
            }
            if shape.u64(arm.value) == Some(0) {
                continue;
            }
            let &[node] = scalar(shape, arm.value, Op::U16ToU64, arm.at)? else {
                return None;
            };
            let (read, [row, slot]) = operands_for(
                shape,
                node,
                Primitive::MatrixScalarAccess,
                shape.site(arm.value)?,
            )?;
            let range = scan_selectors::range(self.rows, slot, read, None)?;
            self.partition
                .read
                .set(self.partition.read.get().max(range.maximum));
            if range.minimum == 0 || !self.partition.disjoint() {
                return None;
            }
            self.history(
                Place::value(row, read),
                core::slice::from_ref(anchor),
                Some(Horizon {
                    position,
                    count: delta,
                    group: None,
                }),
            )?;
            present = true;
        }
        present.then_some(())
    }

    pub(super) fn after_skip(&self, skip: &Tail, counted: Value, latch: Site) -> Option<()> {
        let shape = self.shape();
        let result = Place::value(skip.result(), skip.exit());
        let mut outputs = Vec::new();
        for (id, cycle) in shape.plan().iterations().iter().enumerate() {
            let Loop::Tail(tally) = cycle else { continue };
            if tally.parent() != skip.parent() {
                continue;
            }
            let init = tally.initialize();
            let Some(&[_, seed, _, _]) = shape.pack(tally.seed(), init) else {
                continue;
            };
            if seed != result.value {
                continue;
            }
            shape.tail_geometry(id as u32, tally)?;
            if !shape.definition_precedes(skip.exit(), init) {
                return None;
            }
            let &[_, updated, _, _] = shape.pack(tally.next(), tally.latch())? else {
                return None;
            };
            let current = Place::field(tally.carrier(), 1, tally.header());
            self.history(
                Place::value(updated, tally.latch()),
                core::slice::from_ref(&current),
                None,
            )?;
            self.history(
                Place::value(tally.returned(), tally.finish()),
                &[current],
                None,
            )?;
            outputs.push(Place::value(tally.result(), tally.exit()));
        }
        self.history(Place::value(counted, latch), &outputs, None)
    }
}

pub(super) fn offset(
    shape: &Shape<'_, '_>,
    value: Value,
    position: Value,
    at: Site,
) -> Option<u64> {
    if value == position {
        return Some(0);
    }
    repeat_scan::offset(shape, value, position, at)
}
