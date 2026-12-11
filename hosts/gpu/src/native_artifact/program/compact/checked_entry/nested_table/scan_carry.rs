//! Verify how the checkpoint and current cache travel between blocks.
use super::super::super::{
    Action, Kind, Loop, Op, Primitive, Tail, Value,
    latest_write::{Place, Resolver},
};
use super::{
    Caller, Ordinary, RewindHeaderWalk, Shape, Site, Step, branches, implies_inside, operands,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    checkpoint_write: Site,
    changed_under_limit: Vec<Site>,
    pub(super) checkpoint_progress: Option<u64>,
    rewind_selected: Site,
    carry_backedge: [Site; 2],
    carry_read: Site,
    carry_write: Site,
    reset_pointer: u64,
    preserved_length: bool,
    scan_position_is_distinct_from_block_end: bool,
    #[serde(skip)]
    block_end_field: usize,
    #[serde(skip)]
    cache_fields: [usize; 2],
}

impl Proof {
    pub(super) fn resource_sites(&self) -> ([Site; 2], Site, Site) {
        (self.carry_backedge, self.carry_read, self.carry_write)
    }

    pub(super) fn block_end_field(&self) -> usize {
        self.block_end_field
    }

    pub(super) fn cache_fields(&self) -> [usize; 2] {
        self.cache_fields
    }
}

struct Returned {
    row: usize,
    pointer: usize,
    end: usize,
    length: usize,
    changed: usize,
    has_checkpoint: usize,
    position: usize,
    block_end: usize,
}

pub(super) fn derive(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    scan: &Tail,
    step: &Step,
    ordinary: &Ordinary,
    caller: &Caller,
    rewind: &RewindHeaderWalk,
) -> Option<Proof> {
    let Loop::Tail(outer) = &shape.plan().iterations()[scan.parent()? as usize] else {
        return None;
    };
    let rewind_tail = rewind_tail(shape, rewind)?;
    let init = rewind_tail.initialize();
    let &[row, pointer, count] = shape.pack(rewind_tail.seed(), init)? else {
        return None;
    };
    let &[position, previous] = operands(shape, count, Op::U64Sub, init)? else {
        return None;
    };
    let (rewind_selected, rewind_test, changed, has_checkpoint) =
        branches(shape, shape.scope(init)).find_map(|(site, test, _, _)| {
            let &[first, second] = operands(shape, test, Op::BoolAnd, site)? else {
                return None;
            };
            let changed = equals_one(shape, first, site)?;
            let have = equals_one(shape, second, site)?;
            shape
                .true_edge_precedes(site, init)
                .then_some((site, test, changed, have))
        })?;
    let (checkpoint_write, changed_under_limit, checkpoint_progress) = checkpoint(
        shape,
        resolve,
        scan,
        ordinary,
        caller.scan_begin_lane,
        position,
        previous,
        changed,
        has_checkpoint,
    )?;

    let scan_return = shape.pack(scan.returned(), scan.finish())?;
    let returned = |value| scan_return.iter().position(|&field| field == value);
    let (end, length, block_end) = returned_extent(
        shape,
        resolve,
        scan,
        rewind_tail,
        rewind_test,
        pointer,
        position,
        previous,
    )?;
    let fields = Returned {
        row: returned(row)?,
        pointer: returned(pointer)?,
        end,
        length,
        changed: returned(changed)?,
        has_checkpoint: returned(has_checkpoint)?,
        position: returned(position)?,
        block_end,
    };
    if !step.returned_cursor_fields.contains(&fields.position)
        || fields.position == fields.block_end
        || fields.pointer == fields.length
    {
        return None;
    }
    let (carry_backedge, carry_read, carry_write) =
        continue_outer(shape, resolve, outer, scan, caller, &fields)?;
    Some(Proof {
        checkpoint_write,
        changed_under_limit,
        checkpoint_progress,
        rewind_selected,
        carry_backedge,
        carry_read,
        carry_write,
        reset_pointer: 0,
        preserved_length: true,
        scan_position_is_distinct_from_block_end: true,
        block_end_field: fields.block_end,
        cache_fields: [fields.row, fields.end],
    })
}

fn rewind_tail<'p>(shape: &Shape<'_, 'p>, proof: &RewindHeaderWalk) -> Option<&'p Tail> {
    shape.plan().iterations().iter().find_map(|loop_| {
        let Loop::Tail(tail) = loop_ else { return None };
        (tail.header() == proof.header && tail.initialize() == proof.entry_arguments)
            .then_some(tail)
    })
}

fn checkpoint(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    scan: &Tail,
    ordinary: &Ordinary,
    begin_lane: u32,
    position: Value,
    previous: Value,
    changed: Value,
    has_checkpoint: Value,
) -> Option<(Site, Vec<Site>, Option<u64>)> {
    let at = scan.finish();
    let previous = resolve.resolve(Place::value(previous, at));
    let have = resolve.resolve(Place::value(has_checkpoint, at));
    let changed = resolve.resolve(Place::value(changed, at));
    if previous.value != have.value
        || previous.value != changed.value
        || previous.fields.len() != 1
        || have.fields.len() != 1
        || changed.fields.len() != 1
    {
        return None;
    }
    let seed = shape.pack(scan.seed(), scan.initialize())?;
    let next = shape.pack(scan.next(), scan.latch())?;
    let carried = |slot: &Place| {
        next.iter().enumerate().find_map(|(i, &value)| {
            (resolve
                .resolve(Place::value(value, scan.latch()))
                .same(slot)
                && shape.u64(seed[i]) == Some(0))
            .then_some(i)
        })
    };
    let previous_lane = carried(&previous)?;
    let have_lane = carried(&have)?;
    let (zero, _, _) = shape.branch(ordinary.zero_edge[0])?;
    let (_, [ordinary_arm, skip_arm]) =
        shape.values_selected_by(previous.value, zero, previous.at)?;
    let field = |place: &Place, arm: (Value, Site)| resolve.resolve(place.copy_from(arm.0, arm.1));
    let is_carried = |value: &Place, lane| value.value == scan.carrier() && value.fields == [lane];
    if !is_carried(&field(&previous, skip_arm), previous_lane)
        || !is_carried(&field(&have, skip_arm), have_lane)
        || shape.u64(field(&changed, skip_arm).value) != Some(0)
    {
        return None;
    }
    let ordinary_previous = field(&previous, ordinary_arm);
    let ordinary_have = field(&have, ordinary_arm);
    let ordinary_changed = field(&changed, ordinary_arm);
    if ordinary_previous.value != ordinary_have.value
        || ordinary_have.value != ordinary_changed.value
    {
        return None;
    }
    let (commit, [(advanced, advanced_use), (unchanged, unchanged_use)]) =
        branches(shape, shape.scope(ordinary_previous.at)).find_map(|(site, test, _, _)| {
            let (fork, choices) =
                shape.values_selected_by(ordinary_previous.value, test, ordinary_previous.at)?;
            (site == fork && implies_inside(shape, test, site, ordinary.at_limit))
                .then_some((site, choices))
        })?;
    let advance = (advanced, advanced_use);
    let idle = (unchanged, unchanged_use);
    let now = resolve.resolve(Place::value(position, at));
    let checkpoint = field(&ordinary_previous, advance);
    if !checkpoint.same(&now)
        || shape.u64(field(&ordinary_have, advance).value) != Some(1)
        || shape.u64(field(&ordinary_changed, advance).value) != Some(0)
        || !is_carried(&field(&ordinary_previous, idle), previous_lane)
        || !is_carried(&field(&ordinary_have, idle), have_lane)
    {
        return None;
    }
    // Only a decision reached with !at_limit can return a nonzero change.
    let pending_change = field(&ordinary_changed, idle);
    let mut observed = Vec::new();
    let mut pending = vec![pending_change.clone()];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(value) = pending.pop() {
        let use_site = value.at;
        let value = resolve.resolve(value);
        if !seen.insert((value.value.get(), value.at, use_site, value.fields.clone())) {
            continue;
        }
        if value.fields.is_empty() && shape.u64(value.value) == Some(0) {
            continue;
        }
        if let Some(check) =
            branches(shape, shape.scope(use_site)).find_map(|(site, test, _, _)| {
                (implies_inside(shape, test, site, ordinary.at_limit)
                    && shape.true_edge_precedes(site, use_site))
                .then_some(site)
            })
        {
            observed.push(check);
        } else {
            pending.extend(resolve.copies(&value)?);
        }
    }
    if observed.is_empty() {
        return None;
    }
    let checkpoint_progress = (|| {
        let stop = shape.branch(ordinary.keep_going)?.0;
        let keep = resolve.resolve(Place::value(stop, ordinary.keep_going));
        if keep.value != previous.value || keep.fields.len() != 1 {
            return None;
        }
        let ordinary_keep = field(&keep, ordinary_arm);
        if ordinary_keep.value != ordinary_previous.value
            || shape.boolean(field(&ordinary_keep, advance).value) != Some(true)
        {
            return None;
        }
        let idle_keep = field(&ordinary_keep, idle);
        let &[inside, unchanged] = operands(shape, idle_keep.value, Op::BoolAnd, idle_keep.at)? else {
            return None;
        };
        let at = shape.site(idle_keep.value)?;
        let &[change, zero] = operands(shape, unchanged, Op::U64Eq, at)? else { return None };
        if operands(shape, inside, Op::BoolNot, at) != Some(&[ordinary.at_limit])
            || shape.u64(zero) != Some(0)
            || !resolve.resolve(Place::value(change, shape.site(unchanged)?)).same(&pending_change)
        {
            return None;
        }

        // A stop below both hard limits requires a nonzero change. Prove
        // progress on every change path, and at every stored checkpoint
        // that a later rewind may use in place of the current position.
        let progress = |site| guarded_progress(shape, resolve, scan, &now, begin_lane, site);
        let mut minimum = progress(commit)?;
        for &check in &observed {
            minimum = minimum.min(progress(check)?);
        }
        (minimum > 0).then_some(minimum)
    })();
    Some((commit, observed, checkpoint_progress))
}

fn guarded_progress(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    scan: &Tail,
    position: &Place,
    begin_lane: u32,
    branch: Site,
) -> Option<u64> {
    let mut terms = vec![(shape.branch(branch)?.0, branch)];
    let mut seen = std::collections::BTreeSet::new();
    while let Some((term, at)) = terms.pop() {
        if !seen.insert((term.get(), at)) {
            continue;
        }
        if let Some(children) = operands(shape, term, Op::BoolAnd, at) {
            let definition = shape.site(term)?;
            terms.extend(children.iter().map(|&value| (value, definition)));
            continue;
        }
        let Some(&[distance, floor]) = operands(shape, term, Op::U64Ge, at) else { continue };
        let Some(&[end, begin]) = operands(shape, distance, Op::U64WrappingSub, shape.site(term)?) else {
            continue;
        };
        if shape.lane(scan.carrier(), begin) == Some(begin_lane)
            && resolve.resolve(Place::value(end, shape.site(distance)?)).same(position)
        {
            return shape.u64(floor);
        }
    }
    None
}

fn returned_extent(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    scan: &Tail,
    rewind: &Tail,
    predicate: Value,
    pointer: Value,
    position: Value,
    previous: Value,
) -> Option<(usize, usize, usize)> {
    let finish = scan.finish();
    let fields = shape.pack(scan.returned(), finish)?;
    let choice = |value| {
        shape
            .values_selected_by(value, predicate, finish)
            .map(|(_, arms)| arms)
    };
    let end = fields.iter().position(|&field| {
        choice(field).is_some_and(|[(active, at), (idle, _)]| {
            let selected = resolve.resolve(Place::value(active, at));
            selected.value == rewind.result()
                && selected.fields.is_empty()
                && shape.definition_precedes(rewind.exit(), at)
                && idle == pointer
        })
    })?;
    let length = fields.iter().position(|&field| {
        choice(field).is_some_and(|[(active, at), (idle, _)]| {
            shape.u64(idle) == Some(0)
                && operands(shape, active, Op::U64Sub, at) == Some(&[pointer, fields[end]])
        })
    })?;
    let block_end = fields.iter().position(|&field| {
        choice(field).is_some_and(|[(active, _), (idle, _)]| active == previous && idle == position)
    })?;
    Some((end, length, block_end))
}

fn continue_outer(
    shape: &Shape<'_, '_>,
    resolve: &Resolver<'_, '_>,
    outer: &Tail,
    scan: &Tail,
    caller: &Caller,
    fields: &Returned,
) -> Option<([Site; 2], Site, Site)> {
    let next = shape.pack(outer.next(), outer.latch())?;
    let cache = resolve.resolve(Place::value(
        next[caller.outer_cache_lane as usize],
        outer.latch(),
    ));
    let pointer = resolve.resolve(Place::value(
        next[caller.outer_pointer_lane as usize],
        outer.latch(),
    ));
    let begin = resolve.resolve(Place::value(
        next[caller.outer_begin_lane as usize],
        outer.latch(),
    ));
    if cache.value != pointer.value || pointer.value != begin.value {
        return None;
    }
    let field = |value: Value, at, field| {
        let place = resolve.resolve(Place::value(value, at));
        place.value == scan.result()
            && place.fields == [field]
            && shape.definition_precedes(scan.exit(), place.at)
    };
    let (guard, [(rewound, moved_at), (reset, reset_at)]) =
        branches(shape, shape.scope(scan.initialize())).find_map(|(site, test, _, _)| {
            let &[first, second] = operands(shape, test, Op::BoolAnd, site)? else {
                return None;
            };
            if !field(equals_one(shape, first, site)?, site, fields.changed)
                || !field(
                    equals_one(shape, second, site)?,
                    site,
                    fields.has_checkpoint,
                )
            {
                return None;
            }
            shape.values_selected_by(cache.value, test, cache.at)
        })?;
    let resolve_arm = |place: &Place, arm, at| resolve.resolve(place.copy_from(arm, at));
    let reset_cache = resolve_arm(&cache, reset, reset_at);
    let reset_pointer = resolve_arm(&pointer, reset, reset_at);
    let reset_begin = resolve_arm(&begin, reset, reset_at);
    if reset_cache.value != scan.result()
        || reset_cache.fields != [fields.row]
        || !reset_pointer.fields.is_empty()
        || shape.u64(reset_pointer.value) != Some(0)
        || reset_begin.value != scan.result()
        || reset_begin.fields != [fields.position]
    {
        return None;
    }
    let moved_cache = resolve_arm(&cache, rewound, moved_at);
    let moved_pointer = resolve_arm(&pointer, rewound, moved_at);
    let moved_begin = resolve_arm(&begin, rewound, moved_at);
    let &(copy_id, copier) = resolve.tails.get(&moved_cache.value.get())?;
    if !moved_cache.fields.is_empty()
        || copier.parent() != scan.parent()
        || !shape.true_edge_precedes(guard, copier.initialize())
        || !shape.definition_precedes(copier.exit(), moved_at)
        || moved_pointer.value != scan.result()
        || moved_pointer.fields != [fields.length]
        || moved_begin.value != scan.result()
        || moved_begin.fields != [fields.block_end]
    {
        return None;
    }
    let init = copier.initialize();
    let &[cache, source, length, index] = shape.pack(copier.seed(), init)? else {
        return None;
    };
    if !field(cache, init, fields.row)
        || !field(source, init, fields.end)
        || !field(length, init, fields.length)
        || shape.u64(index) != Some(0)
    {
        return None;
    }
    carry_copy(shape, copy_id, copier)
}

fn carry_copy(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<([Site; 2], Site, Site)> {
    shape.tail_geometry(id, tail)?;
    let latch = tail.latch();
    let &[next_row, source, count, advanced] = shape.pack(tail.next(), latch)? else {
        return None;
    };
    let (index, same_count) = shape.rank_guard(id, tail)?;
    if count != same_count
        || shape.lane(tail.carrier(), source) != Some(1)
        || shape.lane(tail.carrier(), count) != Some(2)
        || shape.lane(tail.carrier(), index) != Some(3)
        || shape.packed_source(tail.returned(), tail.finish()) != next_row
        || !operands(shape, advanced, Op::U64Add, latch)
            .is_some_and(|args| shape.plus_one(args, index))
    {
        return None;
    }
    let predicate = |test, site| operands(shape, test, Op::U64Lt, site) == Some(&[index, count]);
    let (branch, [(updated, updated_at), (row, _)]) =
        branches(shape, Some(id)).find_map(|(site, test, _, _)| {
            predicate(test, site).then(|| shape.values_selected_by(next_row, test, latch))?
        })?;
    let write = shape.site(updated)?;
    let Action::LibraryCall {
        template,
        operands: args,
        output,
    } = shape.action(write)
    else {
        return None;
    };
    let &[from, word, selector] = args.as_ref() else {
        return None;
    };
    let (value_gate, [(read_value, read_at), (empty, _)]) =
        branches(shape, Some(id)).find_map(|(site, test, _, _)| {
            predicate(test, site).then(|| shape.values_selected_by(word, test, write))?
        })?;
    let (read_row, read_index, read) = shape.guarded_u32(read_value, read_at)?;
    if template.primitive() != Primitive::MatrixIndexedReplace
        || *output != updated
        || !shape.definition_precedes(write, updated_at)
        || !shape.true_edge_precedes(branch, write)
        || !shape.true_edge_precedes(value_gate, read)
        || shape.lane(tail.carrier(), row) != Some(0)
        || from != row
        || read_row != row
        || !shape.is_zero_u32(empty)
        || !operands(shape, selector, Op::U64Add, write)
            .is_some_and(|args| shape.plus_one(args, index))
        || operands(shape, read_index, Op::U64Add, read) != Some(&[source, index])
        || shape.kind(word) != Some(Kind::U32)
        || !branches(shape, Some(id)).any(|(site, test, _, _)| {
            predicate(test, site) && shape.branch_edge_precedes(site, false, tail.finish())
        })
        || !branches(shape, Some(id)).any(|(site, test, _, _)| {
            predicate(test, site) && shape.true_edge_precedes(site, latch)
        })
    {
        return None;
    }
    if !shape.only_row_effects(
        id,
        &std::collections::BTreeSet::from([read]),
        &std::collections::BTreeSet::from([write]),
        None,
    ) {
        return None;
    }
    // At index i, source+i is in the preserved suffix. The lower locations
    // written on earlier visits cannot overlap this or any later source read.
    Some(([latch, tail.header()], read, write))
}

fn equals_one(shape: &Shape<'_, '_>, test: Value, at: Site) -> Option<Value> {
    let &[value, one] = operands(shape, test, Op::U64Eq, at)? else {
        return None;
    };
    (shape.u64(one) == Some(1)).then_some(value)
}
