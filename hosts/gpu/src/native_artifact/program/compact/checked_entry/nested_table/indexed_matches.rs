//! Indexed probes carry separate length and distance fields. An
//! improved match selects both fields together, a failed probe
//! returns zero distance, and each lazy deferral advances one byte.
use super::super::{
    Missing,
    header_runs::branches,
    huffman_tree::scalar,
    latest_write::Resolver,
    match_blocks::{self, project},
};
use super::{
    Guards, Loop, Op, Place, Shape, Site, Tail, Transport, Value, binary, indexed::Indexed,
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Matches {
    pub(super) maximum: u64,
    pub(super) seek: u32,
    pub(super) lazy: u32,
    pub(super) cursor: Value,
    pub(super) limit: Value,
    pub(super) length: Value,
    pub(super) distance: Value,
    pub(super) position: Value,
    pub(super) result: Value,
    pub(super) decision: Site,
    probes: [Probe; 2],
}

#[derive(Serialize)]
struct Probe {
    maximum: u64,
    search: u32,
    extension: u32,
    floor: Value,
    improvement: Site,
}

struct Check<'a, 'p> {
    rows: &'a Transport<'a, 'p>,
    shape: &'a Shape<'a, 'p>,
    guards: &'a Guards,
    resolver: Resolver<'a, 'p>,
}

pub(in super::super) fn derive(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    scans: &BTreeMap<u32, Result<Indexed, Missing>>,
) -> BTreeMap<u32, Result<Matches, Missing>> {
    let check = Check {
        rows,
        shape: rows.shape,
        guards,
        resolver: Resolver::new(rows.shape),
    };
    scans
        .iter()
        .filter_map(|(&id, scan)| {
            let parent = check.tail(id)?.parent()?;
            Some((parent, check.prove(scan.as_ref().ok()?, id, parent)))
        })
        .collect()
}

impl<'a, 'p> Check<'a, 'p> {
    fn tail(&self, id: u32) -> Option<&'p Tail> {
        let Loop::Tail(tail) = &self.shape.plan().iterations()[id as usize] else {
            return None;
        };
        Some(tail)
    }

    fn probe(
        &self,
        scan: &Indexed,
        parent: u32,
        frame: Value,
        at: Site,
        cursor: Value,
    ) -> Option<Probe> {
        let shape = self.shape;
        let (&id, chain) = scan.chains.iter().find(|(id, _)| {
            self.tail(**id)
                .is_some_and(|body| body.parent() == Some(parent))
        })?;
        let body = self.tail(id)?;
        let init = body.initialize();
        let latch = body.latch();
        let leaves = self.rows.sources_until(
            Place::value(frame, at),
            |p| p.value == body.result() || shape.pack(p.value, p.at).is_some(),
            |_| Some(()),
        )?;
        let mut live = false;
        for p in leaves {
            if !p.fields.is_empty() {
                return None;
            }
            if p.value == body.result() {
                live |= shape.definition_precedes(body.exit(), p.at);
            } else {
                let &[_, _, _, zero] = shape.pack(p.value, p.at)? else {
                    return None;
                };
                if shape.u64(zero)? != 0 {
                    return None;
                }
            }
        }
        let &[_, _, start, _, _, _, floor, zero, maximum, _] = shape.pack(body.seed(), init)?
        else {
            return None;
        };
        let &[_, _, position, _, _, _, length, offset, cap, _] = shape.pack(body.next(), latch)?
        else {
            return None;
        };
        let &[_, _, width, distance] = shape.pack(body.returned(), body.finish())? else {
            return None;
        };
        let maximum = shape.clipped_limit(maximum, Some(parent), init)?.1;
        if !live
            || start != cursor
            || shape.u64(zero)? != 0
            || [width, distance] != [length, offset]
            || chain.position != position
            || !(4..(1 << 9)).contains(&maximum)
        {
            return None;
        }
        let (improvement, test, [(candidate, _), (old, _)]) =
            shape.conditional_copies(length, latch)?;
        let (_, [(selected, _), (prior, _)]) = shape.values_selected_by(offset, test, latch)?;
        if binary(shape, test, Op::U64Gt, improvement)? != [candidate, old]
            || selected != chain.selected
            || shape.lane(body.carrier(), old) != Some(6)
            || shape.lane(body.carrier(), prior) != Some(7)
        {
            return None;
        }
        let (gate, found, [(extended, used), (unchanged, _)]) =
            shape.conditional_copies(candidate, improvement)?;
        let [remaining, none] = binary(shape, found, Op::U64Ne, gate)?;
        let [source, bits] = binary(shape, remaining, Op::U64ShrWrap, gate)?;
        if shape.u64(none)? != 0
            || source != chain.found
            || shape.u64(bits)? != 16
            || unchanged != old
        {
            return None;
        }
        let &(extension, child) = self.resolver.tails.get(&extended.get())?;
        let begin = child.initialize();
        let &[_, pos, previous, four, limit] = shape.pack(child.seed(), begin)? else {
            return None;
        };
        if child.parent() != Some(id)
            || !shape.definition_precedes(child.exit(), used)
            || pos != position
            || limit != cap
            || shape.u64(four)? != 4
            || binary(shape, previous, Op::U64WrappingSub, begin)? != [position, selected]
        {
            return None;
        }
        match_blocks::extend_words(shape, &self.resolver, extension, child)?;
        Some(Probe {
            maximum,
            search: id,
            extension,
            floor,
            improvement,
        })
    }

    fn prove(&self, scan: &Indexed, id: u32, parent: u32) -> Result<Matches, Missing> {
        let shape = self.shape;
        let bad = (
            scan.more.branch,
            "a live indexed seek must return a bounded match or the exhausted position",
        );
        let body = self.tail(id).ok_or(bad)?;
        let phase = self.tail(parent).ok_or(bad)?;
        let &[_, _, cursor, limit, _, minimum] =
            shape.pack(body.seed(), body.initialize()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let &[_, _, position, length, distance] =
            shape.pack(body.returned(), body.finish()).ok_or(bad)?
        else {
            return Err(bad);
        };
        let (frame, 3) = project(shape, distance).ok_or(bad)? else {
            return Err(bad);
        };
        if project(shape, length) != Some((frame, 2))
            || position != scan.position
            || !shape.invariant_lane(body, 5)
        {
            return Err(bad);
        }
        let first = self
            .probe(scan, id, frame, shape.site(distance).ok_or(bad)?, position)
            .ok_or((
                body.finish(),
                "indexed search must extend a selected prefix from the current position",
            ))?;
        let [level, one] = binary(
            shape,
            first.floor,
            Op::U64Sub,
            self.tail(first.search).ok_or(bad)?.initialize(),
        )
        .ok_or(bad)?;
        if shape.u64(one) != Some(1) || shape.lane(body.carrier(), level) != Some(5) {
            return Err(bad);
        }
        super::phase::raised(self.rows, minimum, body.initialize()).ok_or((
            body.initialize(),
            "indexed match floor must admit four whole bytes",
        ))?;
        let exhausted = branches(shape, id).any(|(site, test)| {
            let Some([more, absent]) = binary(shape, test, Op::BoolAnd, site) else {
                return false;
            };
            let Some(&[found]) = scalar(shape, absent, Op::BoolNot, site) else {
                return false;
            };
            let Some([gap, zero]) = binary(shape, found, Op::U64Ne, site) else {
                return false;
            };
            more == scan.test
                && project(shape, gap) == Some((frame, 3))
                && shape.u64(zero) == Some(0)
                && shape.true_edge_precedes(site, body.latch())
                && shape.branch_edge_precedes(site, false, body.finish())
        });
        if !exhausted {
            return Err(bad);
        }
        let (lazy, inner) = scan
            .scopes
            .iter()
            .find_map(|s| {
                let tail = self.tail(s.source)?;
                (s.source != id && shape.pack(tail.seed(), tail.initialize())?.len() == 10)
                    .then_some((s.source, tail))
            })
            .ok_or(bad)?;
        let bad = (
            inner.initialize(),
            "a deferral must carry the current indexed match and an advancing position",
        );
        let seed = shape.pack(inner.seed(), inner.initialize()).ok_or(bad)?;
        let next = shape.pack(inner.next(), inner.latch()).ok_or(bad)?;
        let (choice, 3) = project(shape, next[9]).ok_or(bad)? else {
            return Err(bad);
        };
        if project(shape, next[8]) != Some((choice, 2))
            || project(shape, seed[8]) != Some((body.result(), 3))
            || project(shape, seed[9]) != Some((body.result(), 4))
        {
            return Err(bad);
        }
        let second = self
            .probe(scan, lazy, choice, shape.site(next[9]).ok_or(bad)?, next[5])
            .ok_or(bad)?;
        let (_, _, [(length, _), (lower, arm)]) = shape
            .conditional_copies(
                second.floor,
                self.tail(second.search).ok_or(bad)?.initialize(),
            )
            .ok_or(bad)?;
        let [old, one] = binary(shape, lower, Op::U64WrappingSub, arm).ok_or(bad)?;
        if old != length
            || shape.u64(one) != Some(1)
            || shape.lane(inner.carrier(), length) != Some(8)
        {
            return Err(bad);
        }
        let returned = shape.pack(inner.returned(), inner.finish()).ok_or(bad)?;
        let [position, span] = binary(
            shape,
            *returned.get(5).ok_or(bad)?,
            Op::U64Add,
            inner.finish(),
        )
        .ok_or(bad)?;
        if span != length || shape.lane(inner.carrier(), position) != Some(5) {
            return Err(bad);
        }
        let distance = shape
            .plan()
            .blocks()
            .iter()
            .find_map(|b| {
                let super::Action::Structural { output, .. } = b.action() else {
                    return None;
                };
                (b.iteration() == Some(lazy) && shape.lane(inner.carrier(), *output) == Some(9))
                    .then_some(*output)
            })
            .ok_or(bad)?;
        let carried = shape.pack(phase.next(), phase.latch()).ok_or(bad)?;
        let (result, 5) = project(shape, *carried.get(5).ok_or(bad)?).ok_or(bad)? else {
            return Err(bad);
        };
        let (decision, hit, [(accepted, yes), (empty, no)]) = shape
            .conditional_copies(result, shape.site(carried[5]).ok_or(bad)?)
            .ok_or(bad)?;
        let [gap, zero] = binary(shape, hit, Op::U64Ne, decision).ok_or(bad)?;
        let &[_, _, _, _, _, end] = shape.pack(empty, no).ok_or(bad)? else {
            return Err(bad);
        };
        if accepted != inner.result()
            || !shape.definition_precedes(inner.exit(), yes)
            || !shape.true_edge_precedes(decision, inner.initialize())
            || project(shape, gap) != Some((body.result(), 4))
            || shape.u64(zero) != Some(0)
            || project(shape, end) != Some((body.result(), 2))
            || shape.lane(phase.carrier(), cursor) != Some(5)
            || shape.lane(phase.carrier(), limit) != Some(7)
            || !shape.invariant_lane(phase, 7)
            || result != shape.packed_source(phase.returned(), phase.finish())
            || !self.guards.within(Some(parent)).any(|g| {
                g.strict
                    && project(shape, g.lower) == Some((result, 5))
                    && g.upper == limit
                    && g.reaches(shape, phase.latch())
            })
        {
            return Err(bad);
        }
        if first.maximum != second.maximum {
            return Err(bad);
        }
        Ok(Matches {
            maximum: first.maximum,
            seek: id,
            lazy,
            cursor,
            limit,
            length,
            distance,
            position,
            result,
            decision,
            probes: [first, second],
        })
    }
}
