//! Bound a packed positive-gap schedule and the forward traversal of its gathered words.
use super::{
    Action, Loop, Missing, Op, Primitive, Tail, Value,
    latest_write::{Place, Resolver},
    phase_gather,
    shapes::{Shape, Site},
};
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: Site,
    backedge: [Site; 2],
    pub(super) gather: u32,
    pub(super) preserves_ordinals: bool,
    pub(super) visits: u64,
    pub(super) visits_by_gap: Option<Vec<u64>>,
    gaps: Vec<u64>,
    pub(super) replacement: Option<(Site, u64)>,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    gathers: &BTreeMap<u32, Result<phase_gather::Proof, Missing>>,
) -> BTreeMap<u32, Proof> {
    if gathers.is_empty() {
        return BTreeMap::new();
    }
    let resolve = Resolver::new(shape);
    let mut proofs = BTreeMap::new();
    for (id, cycle) in shape.plan().iterations().iter().enumerate() {
        let Loop::Tail(sort) = cycle else { continue };
        let id = id as u32;
        let Some(seed) = shape.pack(sort.seed(), sort.initialize()) else {
            continue;
        };
        let [row, used, gaps] = seed else { continue };
        let [row, used] =
            [*row, *used].map(|value| resolve.resolve(Place::value(value, sort.initialize())));
        if row.value != used.value || row.fields != [0] || used.fields != [1] {
            continue;
        }
        let Some(&(gather, child)) = resolve.tails.get(&row.value.get()) else {
            continue;
        };
        let Some(Ok(gathered)) = gathers.get(&gather) else {
            continue;
        };
        if child.parent() != sort.parent() {
            continue;
        }
        let Some(initial) = shape.u64(*gaps) else {
            continue;
        };
        let Some(schedule) = schedule(shape, id, sort, initial) else {
            continue;
        };
        let Some(&symbol_bound) = gathered.visits.iter().max() else {
            continue;
        };
        let Some(symbol_bound) = symbol_bound.checked_sub(1) else {
            continue;
        };
        let mut ordinal_scan = None;
        let mut scan_count = 0;
        for (scan, cycle) in shape.plan().iterations().iter().enumerate() {
            let Loop::Tail(scan_tail) = cycle else {
                continue;
            };
            if scan_tail.parent() == Some(id)
                && let Some((mut proof, gate)) = traversal(
                    shape,
                    id,
                    sort,
                    &schedule,
                    scan as u32,
                    scan_tail,
                    symbol_bound,
                    gather,
                )
            {
                scan_count += 1;
                let mut ordinal_insertion = None;
                let mut insertion_count = 0;
                for (insert, cycle) in shape.plan().iterations().iter().enumerate() {
                    let Loop::Tail(inner) = cycle else { continue };
                    if inner.parent() == Some(scan as u32)
                        && let Some(insertion) = insertion(
                            shape,
                            scan as u32,
                            scan_tail,
                            insert as u32,
                            inner,
                            &proof,
                            symbol_bound,
                            gathered.copy_bytes,
                        )
                    {
                        insertion_count += 1;
                        if insertion.preserves_ordinals {
                            ordinal_insertion = Some(inner);
                        }
                        proofs.insert(insert as u32, insertion);
                    }
                }
                proof.preserves_ordinals = insertion_count == 1
                    && ordinal_insertion.is_some_and(|inner| {
                        carries_child_row(shape, &resolve, scan as u32, scan_tail, inner)
                    });
                if proof.preserves_ordinals {
                    ordinal_scan = Some((scan_tail, gate));
                }
                proofs.insert(scan as u32, proof);
            }
        }
        proofs.insert(
            id,
            Proof {
                header: sort.header(),
                backedge: [sort.latch(), sort.header()],
                gather,
                preserves_ordinals: scan_count == 1
                    && ordinal_scan.is_some_and(|(scan, gate)| {
                        selected_child_row(shape, &resolve, sort, scan, gate)
                    }),
                visits: schedule.gaps.len() as u64 + 1,
                visits_by_gap: None,
                gaps: schedule.gaps,
                replacement: None,
            },
        );
    }
    proofs
}

struct Schedule {
    gaps: Vec<u64>,
    gap: Value,
    used: Value,
    positive: Value,
}

fn schedule(shape: &Shape<'_, '_>, id: u32, tail: &Tail, initial: u64) -> Option<Schedule> {
    shape.tail_geometry(id, tail)?;
    let &[row, _, ranks] = shape.pack(tail.next(), tail.latch())? else {
        return None;
    };
    let (shift, &[rank, amount]) = shape.primitive(ranks, Op::U64ShrWrap)? else {
        return None;
    };
    let width = shape.u64(amount)?;
    let region = |at| shape.scope(at) == Some(id);
    if width == 0
        || width >= u64::from(u64::BITS)
        || shape.lane(tail.carrier(), rank) != Some(2)
        || !shape.invariant_lane(tail, 1)
        || !shape.definition_precedes(shift, tail.latch())
        || shape.packed_source(tail.returned(), tail.finish()) != row
    {
        return None;
    }
    let mask = (1_u64 << width) - 1;
    let (gap, positive) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(at, _)| {
            let at = at as Site;
            if !region(at) {
                return None;
            }
            let (test, _, _) = shape.branch(at)?;
            let (compare, &[gap, zero]) = shape.primitive(test, Op::U64Ne)? else {
                return None;
            };
            let (read, &[from, bits]) = shape.primitive(gap, Op::U64BitAnd)? else {
                return None;
            };
            (from == rank
                && shape.u64(bits) == Some(mask)
                && shape.u64(zero) == Some(0)
                && shape.definition_precedes(read, compare)
                && shape.definition_precedes(compare, at)
                && shape.true_edge_precedes(at, tail.latch()))
            .then_some((gap, test))
        })?;
    let used = shape.pack(tail.next(), tail.latch())?[1];
    let mut gaps = Vec::new();
    let mut rank = initial;
    while let active @ 1.. = rank & mask {
        gaps.push(active);
        rank >>= width;
    }
    Some(Schedule {
        gaps,
        gap,
        used,
        positive,
    })
}

fn traversal(
    shape: &Shape<'_, '_>,
    parent_id: u32,
    parent: &Tail,
    schedule: &Schedule,
    id: u32,
    tail: &Tail,
    maximum: u64,
    gather: u32,
) -> Option<(Proof, Value)> {
    shape.tail_geometry(id, tail)?;
    let &[row, used, gap, start] = shape.pack(tail.seed(), tail.initialize())? else {
        return None;
    };
    if gap != schedule.gap
        || gap != start
        || used != schedule.used
        || !shape.invariant_lane(tail, 1)
        || !shape.invariant_lane(tail, 2)
        || shape.lane(parent.carrier(), row) != Some(0)
        || shape.lane(parent.carrier(), used) != Some(1)
    {
        return None;
    }
    let gate = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as Site;
            if block.iteration() != Some(parent_id) {
                return None;
            }
            let (condition, _, _) = shape.branch(site)?;
            let (and, &[positive, within]) = shape.primitive(condition, Op::BoolAnd)? else {
                return None;
            };
            let (lt, operands) = shape.primitive(within, Op::U64Lt)?;
            (positive == schedule.positive
                && operands == [gap, used]
                && shape.definition_precedes(lt, and)
                && shape.definition_precedes(and, site)
                && shape.true_edge_precedes(site, tail.initialize()))
                .then_some(condition)
        })?;
    let (index, cap) = shape.rank_guard(id, tail)?;
    let &[_, _, _, next] = shape.pack(tail.next(), tail.latch())? else {
        return None;
    };
    let (advance, operands) = shape.primitive(next, Op::U64Add)?;
    let guarded = shape.lane(tail.carrier(), index) == Some(3)
        && shape.lane(tail.carrier(), cap) == Some(1)
        && shape.plus_one(operands, index)
        && shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .any(|(site, block)| {
                let site = site as Site;
                block.iteration() == Some(id)
                    && shape.branch(site).is_some_and(|(condition, _, _)| {
                        shape
                            .primitive(condition, Op::U64Lt)
                            .is_some_and(|(compare, operands)| {
                                operands == [index, cap]
                                    && shape.definition_precedes(compare, site)
                                    && shape.true_edge_precedes(site, advance)
                            })
                    })
            });
    if !guarded || !shape.definition_precedes(advance, tail.latch()) {
        return None;
    }
    let mut visits: Vec<u64> = schedule
        .gaps
        .iter()
        .map(|&gap| if gap < maximum { maximum - gap + 1 } else { 0 })
        .collect();
    visits.push(0);
    Some((Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        gather,
        preserves_ordinals: false,
        visits: visits.iter().copied().max()?,
        visits_by_gap: Some(visits),
        gaps: schedule.gaps.clone(),
        replacement: None,
    }, gate))
}

fn insertion(
    shape: &Shape<'_, '_>,
    parent_id: u32,
    parent: &Tail,
    id: u32,
    tail: &Tail,
    forward: &Proof,
    maximum: u64,
    copy_bytes: u64,
) -> Option<Proof> {
    shape.tail_geometry(id, tail)?;
    let &[row, gap, initial, key_seed] = shape.pack(tail.seed(), tail.initialize())? else {
        return None;
    };
    let (index, cap) = shape.rank_guard(parent_id, parent)?;
    if shape.lane(parent.carrier(), row) != Some(0)
        || shape.lane(parent.carrier(), gap) != Some(2)
        || initial != index
        || !shape.invariant_lane(tail, 1)
        || !shape.invariant_lane(tail, 3)
        || !shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .any(|(site, block)| {
                let site = site as Site;
                block.iteration() == Some(parent_id)
                    && shape.branch(site).is_some_and(|(test, _, _)| {
                        shape.primitive(test, Op::U64Lt).is_some_and(|(at, args)| {
                            args == [index, cap]
                                && shape.definition_precedes(at, site)
                                && shape.true_edge_precedes(site, tail.initialize())
                        })
                    })
            })
    {
        return None;
    }
    let &[updated, _, previous, key] = shape.pack(tail.next(), tail.latch())? else {
        return None;
    };
    let write = shape.site(updated)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(write)
    else {
        return None;
    };
    let &[words, value, selector] = operands.as_ref() else {
        return None;
    };
    let (at, &[current, one]) = shape
        .primitive(selector, Op::U64WrappingAdd)
        .or_else(|| shape.primitive(selector, Op::U64Add))?
    else {
        return None;
    };
    if template.primitive() != Primitive::MatrixIndexedReplace
        || *output != updated
        || shape.lane(tail.carrier(), words) != Some(0)
        || shape.lane(tail.carrier(), current) != Some(2)
        || shape.u64(one) != Some(1)
        || !shape.definition_precedes(at, write)
        || shape.packed_source(tail.returned(), tail.finish()) != updated
    {
        return None;
    }
    let (can_move_branch, can_move, [decrement, unchanged]) =
        shape.boolean_selection(previous, tail.latch())?;
    let (compare, &[left, gap]) = shape.primitive(can_move, Op::U64Ge)? else {
        return None;
    };
    let (difference, args) = shape.primitive(decrement, Op::U64Sub)?;
    if left != current
        || shape.lane(tail.carrier(), gap) != Some(1)
        || unchanged != current
        || args != [current, gap]
        || !shape.definition_precedes(compare, can_move_branch)
        || !shape.true_edge_precedes(can_move_branch, difference)
    {
        return None;
    }
    let (value_branch, moving, [prior, idle]) = shape.boolean_selection(value, write)?;
    let (test, args) = shape.primitive(moving, Op::U32Gt)?;
    let (_, [(shifted, shift_use), (when_stopped, _)]) =
        shape.values_selected_by(prior, can_move, test)?;
    if args != [prior, key]
        || idle != key
        || when_stopped != key
        || !shape.definition_precedes(test, value_branch)
        || !shape
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .any(|(site, block)| {
                let site = site as Site;
                block.iteration() == Some(id)
                    && shape
                        .branch(site)
                        .is_some_and(|(condition, _, _)| condition == moving)
                    && shape.true_edge_precedes(site, tail.latch())
            })
    {
        return None;
    }
    // Each move decreases by a positive gap. The initial selector is within
    // the gathered words and every replacement has the same row length.
    let smallest = *forward.gaps.iter().min()?;
    let visits = maximum
        .checked_sub(1)?
        .checked_div(smallest)?
        .checked_add(1)?;
    Some(Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        gather: forward.gather,
        preserves_ordinals: shape.guarded_u32(key_seed, tail.initialize())
            .is_some_and(|(input, ordinal, _)| input == row && ordinal == initial)
            && shape.guarded_u32(shifted, shift_use)
                .is_some_and(|(input, ordinal, _)| input == words && ordinal == previous)
            && has_outcomes(shape, tail, moving),
        visits,
        visits_by_gap: None,
        gaps: forward.gaps.clone(),
        replacement: Some((write, copy_bytes)),
    })
}


fn carries_child_row(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    parent_id: u32,
    tail: &Tail,
    child: &Tail,
) -> bool {
    let Some((index, cap)) = shape.rank_guard(parent_id, tail) else { return false };
    shape.plan().blocks().iter().enumerate().any(|(site, _)| {
        let site = site as Site;
        let Some((predicate, _, _)) = shape.branch(site) else { return false };
        shape.primitive(predicate, Op::U64Lt).is_some_and(|(cmp, args)| {
            args == [index, cap]
                && shape.definition_precedes(cmp, site)
                && shape.true_edge_precedes(site, child.initialize())
                && selected_child_row(shape, resolve, tail, child, predicate)
                && has_outcomes(shape, tail, predicate)
        })
    })
}

fn selected_child_row(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    tail: &Tail,
    child: &Tail,
    predicate: Value,
) -> bool {
    let Some(&row) = shape.pack(tail.next(), tail.latch()).and_then(|args| args.first()) else {
        return false;
    };
    let Some((_, [(selected, use_site), (unchanged, _)])) =
        shape.values_selected_by(row, predicate, tail.latch())
    else {
        return false;
    };
    let returned = resolve.resolve(Place::value(selected, use_site));
    returned.value == child.result()
        && returned.fields.is_empty()
        && shape.definition_precedes(child.exit(), use_site)
        && shape.lane(tail.carrier(), unchanged) == Some(0)
        && shape.packed_source(tail.returned(), tail.finish()) == row
}

fn has_outcomes(shape: &Shape<'_, '_>, tail: &Tail, predicate: Value) -> bool {
    [(true, tail.latch()), (false, tail.finish())].into_iter().all(|(truth, target)| {
        shape.plan().blocks().iter().enumerate().any(|(site, _)| {
            let site = site as Site;
            shape.branch(site).is_some_and(|(test, _, _)| test == predicate)
                && shape.branch_edge_precedes(site, truth, target)
        })
    })
}
