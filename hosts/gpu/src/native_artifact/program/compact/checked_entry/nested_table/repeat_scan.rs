//! Bounded scalar windows with a private fixed-width history row.
use super::*;

const WINDOW: &str =
    "checked history scan needs a finite four-byte window and a saturating outer advance";
const SLOT: &str = "checked history scan selector exceeds the initialized row";
const OWNER: &str = "checked history scan must carry its updated private row";
const PATH: &str = "checked history scan branch must keep accesses on advancing paths";

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) header: u32,
    backedge: [u32; 2],
    pub(super) parent: u32,
    parent_backedge: [u32; 2],
    pub(super) initializer: Initializer,
    pub(super) input: Value,
    input_length: Value,
    minimum_input_length: u64,
    maximum_input_length: u64,
    trailing_bytes: u64,
    pub(super) maximum_windows: u64,
    window_step: u64,
    pub(super) active_visits: u64,
    pub(super) terminal_visits: u64,
    history_slot_maximum: u64,
    history_read: u32,
    pub(super) history_write: u32,
    pub(super) history_copy_bytes: u64,
    input_reads: BTreeSet<u32>,
}

struct Guard {
    condition: Value,
    position: Value,
    end: Value,
    repeats: Value,
    site: u32,
}

fn guard(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Guard> {
    let mut site = tail.body();
    let mut seen = BTreeSet::new();
    while shape.scope(site) == Some(id) && seen.insert(site) {
        if let Term::Scalar(Branch::Jump(next)) = shape.term(site) {
            site = next;
        } else {
            break;
        }
    }
    let (condition, _, _) = shape.branch(site)?;
    let (and, &[a, b]) = shape.primitive(condition, Op::BoolAnd)? else {
        return None;
    };
    let (order, &[position, end]) = shape.primitive(a, Op::U64Lt)? else {
        return None;
    };
    let (count, &[repeats, limit]) = shape.primitive(b, Op::U64Le)? else {
        return None;
    };
    if shape.u64(limit) != Some(8) || ![and, order, count].iter().all(|s| seen.contains(s)) {
        return None;
    }
    for value in [position, end, repeats] {
        shape.lane(tail.carrier(), value)?;
    }
    Some(Guard {
        condition,
        position,
        end,
        repeats,
        site,
    })
}

struct Windows {
    input: Value,
    length: Value,
    min: u64,
    max: u64,
    reserve: u64,
    step: u64,
    visits: u64,
}

fn windows(
    shape: &Shape<'_, '_>,
    parent_id: u32,
    parent: &Tail,
    start: Value,
    input: Value,
    child: &Tail,
) -> Option<Windows> {
    shape.tail_geometry(parent_id, parent)?;
    let position_lane = shape.lane(parent.carrier(), start)? as usize;
    let seed = shape.pack(parent.seed(), parent.initialize())?;
    let next = shape.pack(parent.next(), parent.latch())?;
    if seed.len() != 3 || next.len() != seed.len() {
        return None;
    }
    let position_seed = shape.u64(seed[position_lane])?;
    let input_lane = shape.lane(parent.carrier(), input)? as usize;
    let last_lane = (0..seed.len()).find(|&lane| lane != position_lane && lane != input_lane)?;
    let last = next[last_lane];
    if shape.lane(parent.carrier(), last)? as usize != last_lane
        || !shape.invariant_lane(parent, input_lane as u32)
        || !shape.invariant_lane(parent, last_lane as u32)
    {
        return None;
    }
    let loan = shape.borrowed_row(seed[input_lane], parent.initialize())?;
    let (last_at, &[length, span_tail]) = shape.primitive(seed[last_lane], Op::U64Sub)? else {
        return None;
    };
    let length_at = shape.site(length)?;
    let Action::LibraryCall {
        template, operands, ..
    } = shape.action(length_at)
    else {
        return None;
    };
    if template.primitive() != Primitive::SequenceLength
        || operands.as_ref() != [loan]
        || !shape.definition_precedes(length_at, last_at)
    {
        return None;
    }
    let reserve = shape.u64(span_tail)?;
    let scope = parent.parent();
    let (branch, min, max) = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, _)| {
            let site = site as u32;
            if shape.scope(site) != scope {
                return None;
            }
            let (predicate, _, _) = shape.branch(site)?;
            let (and, &[a, b]) = shape.primitive(predicate, Op::BoolAnd)? else {
                return None;
            };
            let (lo, &[measured_min, min]) = shape.primitive(a, Op::U64Ge)? else {
                return None;
            };
            let (hi, &[measured_max, max]) = shape.primitive(b, Op::U64Le)? else {
                return None;
            };
            if measured_min != length
                || measured_max != length
                || !shape.definition_precedes(length_at, lo)
                || !shape.definition_precedes(length_at, hi)
                || !shape.definition_precedes(lo, and)
                || !shape.definition_precedes(hi, and)
                || !shape.definition_precedes(and, site)
                || !shape.true_edge_precedes(site, last_at)
                || !shape.true_edge_precedes(site, parent.initialize())
            {
                return None;
            }
            Some((site, shape.u64(min)?, shape.u64(max)?))
        })?;
    if min < 4096
        || max > 65_535
        || min > max
        || min.checked_sub(reserve)? < position_seed
        || !shape.definition_precedes(branch, parent.initialize())
        || !shape.definition_precedes(last_at, parent.initialize())
    {
        return None;
    }

    let (advance, &[position, delta]) = shape.primitive(next[position_lane], Op::U64Add)? else {
        return None;
    };
    let (difference, step, _) = shape.clipped_limit(delta, Some(parent_id), advance)?;
    let (subtract, &[limit, current]) = shape.primitive(difference, Op::U64Sub)? else {
        return None;
    };
    if position != start
        || limit != last
        || current != start
        || step == 0
        || !shape.definition_precedes(advance, parent.latch())
    {
        return None;
    }
    let within = shape.plan().blocks().iter().enumerate().any(|(site, _)| {
        let site = site as u32;
        if shape.scope(site) != Some(parent_id) {
            return false;
        }
        let Some((predicate, _, _)) = shape.branch(site) else {
            return false;
        };
        let Some((and, &[child_result, in_range])) = shape.primitive(predicate, Op::BoolAnd) else {
            return false;
        };
        let Some((test, args)) = shape.primitive(in_range, Op::U64Lt) else {
            return false;
        };
        child_result == child.result()
            && args == [start, last]
            && shape.definition_precedes(child.exit(), and)
            && shape.definition_precedes(test, and)
            && shape.definition_precedes(and, site)
            && shape.true_edge_precedes(site, subtract)
            && shape.true_edge_precedes(site, parent.latch())
    });
    if !within {
        return None;
    }
    let visits = (max.checked_sub(reserve)?.checked_sub(position_seed)?)
        .div_ceil(step)
        .checked_add(1)?;
    Some(Windows {
        input: loan,
        length,
        min,
        max,
        reserve,
        step,
        visits,
    })
}

/// Follow one activation with consistent decisions for repeated lowered
/// literal tests of the same predicate. This shape has at most four distinct
/// decisions. Reaching another branch or a cycle withdraws the certificate.
fn paths(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    truths: BTreeMap<u32, bool>,
    stop: u32,
) -> Result<Vec<Vec<u32>>, Missing> {
    let mut done = Vec::new();
    let mut pending = vec![(tail.body(), Vec::new(), truths)];
    while let Some((mut site, mut path, mut truths)) = pending.pop() {
        loop {
            if site == stop {
                done.push(path);
                break;
            }
            if shape.scope(site) != Some(id) || path.contains(&site) {
                return Err((site, PATH));
            }
            path.push(site);
            if let Term::Scalar(Branch::Jump(next)) = shape.term(site) {
                site = next;
                continue;
            }
            let (predicate, no, yes) = shape.branch(site).ok_or((site, PATH))?;
            let predicate = shape.resolve(&path, predicate);
            if let Some(truth) = truths
                .get(&predicate.get())
                .copied()
                .or_else(|| shape.boolean(predicate))
            {
                site = if truth { yes } else { no };
                continue;
            }
            if truths.len() == 4 || !path.contains(&shape.site(predicate).ok_or((site, PATH))?) {
                return Err((site, PATH));
            }
            truths.insert(predicate.get(), false);
            pending.push((no, path.clone(), truths.clone()));
            truths.insert(predicate.get(), true);
            site = yes;
        }
    }
    Ok(done)
}

fn plus(shape: &Shape<'_, '_>, mut value: Value, root: Value, site: u32) -> Option<u64> {
    let mut offset = 0_u64;
    let mut use_site = site;
    while value != root {
        value = shape.packed_source(value, use_site);
        if value == root {
            break;
        }
        let (at, &[source, n]) = shape
            .primitive(value, Op::U64Add)
            .or_else(|| shape.primitive(value, Op::U64WrappingAdd))?
        else {
            return None;
        };
        if !shape.definition_precedes(at, use_site) {
            return None;
        }
        offset = offset.checked_add(shape.u64(n)?)?;
        use_site = at;
        value = source;
    }
    (shape
        .site(root)
        .is_some_and(|at| shape.definition_precedes(at, use_site)))
    .then_some(offset)
}

fn slot(shape: &Shape<'_, '_>, value: Value, use_site: u32) -> Option<u64> {
    let (site, &[mixed, by]) = shape.primitive(value, Op::U64ShrWrap)? else {
        return None;
    };
    let width = u64::from(u32::BITS);
    let by = shape.u64(by)?;
    if by >= width || !shape.definition_precedes(site, use_site) {
        return None;
    }
    let max = if let Some((masked, &[_, mask])) = shape.primitive(mixed, Op::U64BitAnd) {
        if !shape.definition_precedes(masked, site) {
            return None;
        }
        shape.u64(mask)?
    } else {
        let (widen, _) = shape.primitive(mixed, Op::U32ToU64)?;
        if !shape.definition_precedes(widen, site) {
            return None;
        }
        u64::from(u32::MAX)
    };
    (max <= u64::from(u32::MAX)).then_some(max >> by)
}

pub(super) fn candidate(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> bool {
    tail.parent().is_some()
        && shape.kind(tail.result()) == Some(Kind::Bool)
        && guard(shape, id, tail).is_some()
}

pub(super) fn prove(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    write: u32,
) -> Result<Proof, Missing> {
    let bad = (tail.header(), WINDOW);
    let control = guard(shape, id, tail).ok_or(bad)?;
    shape.tail_geometry(id, tail).ok_or(bad)?;
    let parent_id = tail.parent().ok_or(bad)?;
    let Loop::Tail(parent) = &shape.plan().iterations()[parent_id as usize] else {
        return Err(bad);
    };
    let Action::LibraryCall {
        operands,
        output: updated,
        ..
    } = shape.action(write)
    else {
        return Err((write, OWNER));
    };
    let &[row, key, selector] = operands.as_ref() else {
        return Err((write, OWNER));
    };
    let row_lane = shape.lane(tail.carrier(), row).ok_or((write, OWNER))? as usize;
    let seed = shape.pack(tail.seed(), tail.initialize()).ok_or(bad)?;
    let role = |value| {
        shape
            .lane(tail.carrier(), value)
            .map(|lane| lane as usize)
            .ok_or(bad)
    };
    let position_lane = role(control.position)?;
    let end_lane = role(control.end)?;
    let repeat_lane = role(control.repeats)?;
    if seed.len() != 6 || shape.u64(seed[repeat_lane]) != Some(0) {
        return Err(bad);
    }
    let initializer = shape.zero_initializer(seed[row_lane], tail, CompactPortKind::U32Row)?;
    let (end_at, &[start, span]) = shape.primitive(seed[end_lane], Op::U64Add).ok_or(bad)? else {
        return Err(bad);
    };
    let span = shape
        .u64(span)
        .filter(|n| (1..=128).contains(n))
        .ok_or((end_at, WINDOW))?;
    if start != seed[position_lane] || !shape.definition_precedes(end_at, tail.initialize()) {
        return Err(bad);
    }
    let index_expr = |index| {
        shape
            .primitive(index, Op::U64WrappingAdd)
            .or_else(|| shape.primitive(index, Op::U64Add))
    };
    let (index_at, &[hash, one]) = index_expr(selector).ok_or((write, SLOT))? else {
        return Err((write, SLOT));
    };
    let maximum_slot = slot(shape, hash, index_at).ok_or((write, SLOT))?;
    if shape.u64(one) != Some(1)
        || maximum_slot >= initializer.yields
        || !shape.definition_precedes(index_at, write)
        || shape.kind(key) != Some(Kind::U32)
    {
        return Err((write, SLOT));
    }

    let mut input = None;
    let mut history = None;
    let mut input_reads = BTreeSet::new();
    let mut offsets = BTreeSet::new();
    for (at, block) in shape.plan().blocks().iter().enumerate() {
        let at = at as u32;
        if block.iteration() != Some(id) || shape.facts.is_reachable(at) != Ok(true) {
            continue;
        }
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            continue;
        };
        match template.primitive() {
            Primitive::SequenceLength | Primitive::CompositePack(_) => {}
            Primitive::MatrixIndexedReplace if at == write => {}
            Primitive::MatrixScalarAccess => {
                let &[source, index] = operands.as_ref() else {
                    return Err((at, PATH));
                };
                let source = shape.packed_source(source, at);
                if source == row && shape.kind(*output) == Some(Kind::U32) {
                    if history.replace((at, index)).is_some() {
                        return Err((at, OWNER));
                    }
                } else if shape.kind(*output) == Some(Kind::U8)
                    && shape.lane(tail.carrier(), source).is_some()
                    && input.is_none_or(|previous| previous == source)
                {
                    input = Some(source);
                    input_reads.insert(at);
                    let offset = plus(shape, index, control.position, at).ok_or((at, WINDOW))?;
                    offsets.insert(offset);
                } else {
                    return Err((at, OWNER));
                }
            }
            _ => return Err((at, PATH)),
        }
    }
    if input_reads.len() != 4 || offsets != BTreeSet::from([1, 2, 3, 4]) {
        return Err(bad);
    }
    let input = input.ok_or(bad)?;
    let input_lane = role(input)?;
    let bounds = windows(shape, parent_id, parent, start, seed[input_lane], tail).ok_or(bad)?;
    if bounds.reserve < span.checked_add(3).ok_or(bad)? {
        return Err(bad);
    }
    let (read, read_index) = history.ok_or((write, OWNER))?;
    if plus(shape, read_index, hash, read) != Some(1) {
        return Err((read, SLOT));
    }
    let guarded = shape
        .plan()
        .blocks()
        .iter()
        .enumerate()
        .find_map(|(site, block)| {
            let site = site as u32;
            if block.iteration() != Some(id) || !shape.true_edge_precedes(site, read) {
                return None;
            }
            let (predicate, _, _) = shape.branch(site)?;
            let (test, &[slot, length]) = shape.primitive(predicate, Op::U64Lt)? else {
                return None;
            };
            let length_at = shape.site(length)?;
            let Action::LibraryCall {
                template, operands, ..
            } = shape.action(length_at)
            else {
                return None;
            };
            let &[source] = operands.as_ref() else {
                return None;
            };
            (template.primitive() == Primitive::SequenceLength
                && shape.packed_source(slot, test) == hash
                && shape.packed_source(source, length_at) == row
                && shape.definition_precedes(length_at, test)
                && shape.definition_precedes(test, site)
                && shape.definition_precedes(control.site, site))
            .then_some(predicate)
        })
        .ok_or((read, SLOT))?;

    for path in paths(
        shape,
        id,
        tail,
        BTreeMap::from([(control.condition.get(), false)]),
        tail.finish(),
    )? {
        if path
            .iter()
            .any(|site| *site == read || *site == write || input_reads.contains(site))
        {
            return Err((tail.finish(), PATH));
        }
    }
    for path in paths(
        shape,
        id,
        tail,
        BTreeMap::from([(control.condition.get(), true), (guarded.get(), true)]),
        tail.latch(),
    )? {
        if !path.contains(&read)
            || !path.contains(&write)
            || !input_reads.iter().all(|at| path.contains(at))
        {
            return Err((tail.latch(), PATH));
        }
        let next = shape
            .path_pack(&path, tail.next())
            .ok_or((tail.latch(), OWNER))?;
        let next_value = |lane| shape.resolve(&path, next[lane]);
        if next.len() != seed.len()
            || next_value(input_lane) != input
            || next_value(end_lane) != control.end
            || next_value(row_lane) != *updated
        {
            return Err((tail.latch(), OWNER));
        }
        let position = next_value(position_lane);
        if !shape
            .scalar_in(&path, position, Op::U64Add)
            .is_some_and(|(_, args)| shape.plus_one(args, control.position))
        {
            return Err((tail.latch(), WINDOW));
        }
        let count = next_value(repeat_lane);
        if count != control.repeats
            && !shape
                .scalar_in(&path, count, Op::U64Add)
                .is_some_and(|(_, args)| shape.plus_one(args, control.repeats))
        {
            return Err((tail.latch(), WINDOW));
        }
    }

    Ok(Proof {
        header: tail.header(),
        backedge: [tail.latch(), tail.header()],
        parent: parent_id,
        parent_backedge: [parent.latch(), parent.header()],
        history_copy_bytes: initializer.yields.checked_mul(4).ok_or(bad)?,
        initializer,
        input: bounds.input,
        input_length: bounds.length,
        minimum_input_length: bounds.min,
        maximum_input_length: bounds.max,
        trailing_bytes: bounds.reserve,
        maximum_windows: bounds.visits,
        window_step: bounds.step,
        active_visits: span,
        terminal_visits: 1,
        history_slot_maximum: maximum_slot,
        history_read: read,
        history_write: write,
        input_reads,
    })
}
