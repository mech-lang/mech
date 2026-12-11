//! Bound reads in fixed windows of a borrowed row. Length facts follow
//! the actual entry edge to a child and are valid only for that loan.
use super::super::super::production_entry::{RowExtent, RowFact, RowVersion};
use super::super::scanned_cursor::induction::resources::scan_values::Transport;
use super::super::{
    CompactPortKind, Kind, Loop, Op, Primitive, Shape, Site, Tail, Value,
    huffman_tree::binary,
    reduced_literal_entry::{ActionProof, screening_samples::stride_reads},
    repeat_scan,
    stored_writer::operands_for,
};
use super::{Guard, Guards, Stride};

#[path = "level6_grid.rs"]
mod grid;
use crate::native_artifact::program::compact_invocation::production_work::WorkDag;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize)]
pub(in super::super) struct Minimum {
    loan: Value,
    measure: Site,
    pub(super) length: Value,
    guard: Guard,
    minimum: u64,
}

pub(super) fn minimum(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    loan: Value,
    mut at: Site,
    needed: u64,
) -> Option<Minimum> {
    for _ in 0..=shape.plan().iterations().len() {
        let scope = shape.scope(at);
        for guard in guards.within(scope) {
            let Some(n) = guard.minimum(shape, guard.upper) else {
                continue;
            };
            if n < needed {
                continue;
            }
            let Some((measure, [row])) = operands_for(
                shape,
                guard.upper,
                Primitive::SequenceLength,
                guard.comparison,
            ) else {
                continue;
            };
            if shape.borrowed_row(row, measure) == Some(loan) && guard.reaches(shape, at) {
                return Some(Minimum {
                    loan,
                    measure,
                    length: guard.upper,
                    guard,
                    minimum: n,
                });
            }
        }
        let parent = shape.plan().iterations().get(scope? as usize)?.as_ref();
        if shape.scope(parent.initialize()) != parent.parent() {
            return None;
        }
        at = parent.initialize();
    }
    None
}

#[derive(Serialize)]
pub(in super::super) struct Read {
    loan: Minimum,
    guard: Guard,
    offset: u64,
    maximum_selector: u64,
}

pub(in super::super) fn read(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    row: Value,
    selector: Value,
    at: Site,
) -> Option<Read> {
    let shape = rows.shape;
    guards.within(shape.scope(at)).find_map(|guard| {
        let offset = repeat_scan::offset(shape, selector, guard.lower, at)?;
        if offset == 0 || !guard.reaches(shape, at) {
            return None;
        }
        let public = shape.borrowed_row(row, at)?;
        let maximum = guards
            .ceiling(rows, guard.upper, guard.comparison)?
            .checked_sub(u64::from(guard.strict))?;
        let maximum_selector = maximum.checked_add(offset)?;
        let loan = minimum(shape, guards, public, at, maximum_selector)?;
        Some(Read {
            loan,
            guard,
            offset,
            maximum_selector,
        })
    })
}

/// A positive lower bound on max(length - position, 0) excludes
/// the zero alternative. Check the exact one-based offset against it.
#[derive(Serialize)]
pub(in super::super) struct Remaining {
    public: Value,
    measures: Vec<Site>,
    position: Value,
    subtraction: Option<Site>,
    guard: Guard,
    offset: u64,
}

pub(in super::super) fn remaining(
    rows: &Transport<'_, '_>,
    guards: &Guards,
    row: Value,
    selector: Value,
    at: Site,
) -> Option<Remaining> {
    let shape = rows.shape;
    let public = shape.borrowed_row(row, at)?;
    guards.within(shape.scope(at)).find_map(|guard| {
        // A strict comparison against the captured public length
        // already supplies a one-byte window, even inside a child.
        let (position, limit, branch, offset, subtraction) =
            if guard.strict && repeat_scan::offset(shape, selector, guard.lower, at) == Some(1) {
                (guard.lower, guard.upper, guard.comparison, 1, None)
            } else {
                let width = guard.minimum(shape, guard.upper)?;
                let (branch, test, [zero, difference]) =
                    shape.boolean_selection(guard.upper, guard.comparison)?;
                let [limit, position] = binary(shape, test, Op::U64Lt, branch)?;
                let offset = repeat_scan::offset(shape, selector, position, at)?;
                if offset == 0 || offset > width || shape.u64(zero) != Some(0) {
                    return None;
                }
                let subtraction = shape.site(difference)?;
                let (_, [_, (_, used)]) =
                    shape.values_selected_by(guard.upper, test, guard.comparison)?;
                if binary(shape, difference, Op::U64Sub, used)? != [limit, position]
                    || !shape.branch_edge_precedes(branch, false, subtraction)
                {
                    return None;
                }
                (position, limit, branch, offset, Some(subtraction))
            };
        if !guard.reaches(shape, at) {
            return None;
        }
        let mut measures = Vec::new();
        for source in rows.sources(super::Place::value(limit, branch))? {
            let (measure, [input]) =
                operands_for(shape, source.value, Primitive::SequenceLength, source.at)?;
            if !source.fields.is_empty() || shape.borrowed_row(input, measure) != Some(public) {
                return None;
            }
            measures.push(measure);
        }
        Some(Remaining {
            public,
            measures,
            position,
            subtraction,
            guard,
            offset,
        })
    })
}

#[derive(Serialize)]
pub(in super::super) struct Tile {
    loan: Minimum,
    width: u64,
    read_guard: Site,
    pub(in super::super) actions: BTreeMap<Site, ActionProof>,
}

pub(in super::super) fn tiles(
    rows: &Transport<'_, '_>,
    dag: &mut WorkDag,
    guards: &Guards,
    strides: &BTreeMap<u32, Stride>,
) -> BTreeMap<u32, Tile> {
    let shape = rows.shape;
    strides
        .iter()
        .filter_map(|(&id, proof)| {
            let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
                return None;
            };
            Some((id, tile(rows, dag, guards, id, tail, *proof)?))
        })
        .collect()
}

pub(super) fn soft_limit(
    shape: &Shape<'_, '_>, stop: Value, at: Site,
) -> Option<(Value, Value, Site)> {
    let (test, near, [(end, _), (soft, at)]) = shape.conditional_copies(stop, at)?;
    let [span, cutoff] = binary(shape, near, Op::U64Lt, test)?;
    let [position, count] = binary(shape, soft, Op::U64Add, at)?;
    if binary(shape, span, Op::U64Sub, test)? != [end, position]
        || shape.u64(count)? > shape.u64(cutoff)?
    {
        return None;
    }
    Some((end, position, test))
}

// A block prefix may be sampled only on the edge where the checked
// span is long enough. For a soft stop, the other arm must still be
// within the measured row. A wrapping difference cannot prove this.
fn block_tile(
    rows: &Transport<'_, '_>, guards: &Guards, public: Value, init: Site, begin: Value, width: u64,
) -> Option<Minimum> {
    let shape = rows.shape;
    guards.within(shape.scope(init)).find_map(|guard| {
        let minimum = guard.minimum(shape, guard.upper)?;
        if minimum < width || !guard.reaches(shape, init) {
            return None;
        }
        let [stop, base] = binary(shape, guard.upper, Op::U64Sub, guard.comparison)?;
        if base != begin {
            return None;
        }
        let used = shape.site(guard.upper)?;
        let length = if let Some((end, position, _)) = soft_limit(shape, stop, used) {
            if position != begin {
                return None;
            }
            end
        } else {
            stop
        };
        let sources = rows.sources(super::Place::value(length, used))?;
        let [source] = sources.as_slice() else { return None };
        let (measure, [row]) =
            operands_for(shape, source.value, Primitive::SequenceLength, source.at)?;
        (source.fields.is_empty() && shape.borrowed_row(row, measure) == Some(public))
            .then_some(Minimum { loan: public, measure, length: source.value, guard, minimum })
    })
}

fn tile(
    rows: &Transport<'_, '_>,
    dag: &mut WorkDag,
    guards: &Guards,
    id: u32,
    tail: &Tail,
    stride: Stride,
) -> Option<Tile> {
    let shape = rows.shape;
    let step = stride.step;
    let guard = stride.guard;
    if step.decreasing
        || !guard.strict
        || guard.lower != step.cursor
        || shape.kind(tail.result()) != Some(Kind::Bool)
        || shape.lane(tail.carrier(), step.cursor) != Some(1)
        || shape.lane(tail.carrier(), guard.upper) != Some(2)
        || !shape.invariant_lane(tail, 0)
        || !shape.invariant_lane(tail, 2)
    {
        return None;
    }
    let init = tail.initialize();
    let [row, start, end, ..] = *shape.pack(tail.seed(), init)? else {
        return None;
    };
    let public = shape.borrowed_row(row, init).or_else(|| {
        let sources = rows.sources(super::Place::value(row, init))?;
        let public = sources.first()?.value;
        (sources.iter().all(|source| source.fields.is_empty() && source.value == public)
            && shape.borrowed_row(public, init) == Some(public)).then_some(public)
    })?;
    let port = shape
        .plan()
        .inputs()
        .iter()
        .position(|p| p.value() == public)?;
    let width = stride.active.checked_mul(step.stride)?;
    if width == 0 {
        return None;
    }
    let loan = if let Some(first) = shape.u64(start) {
        let limit = first.checked_add(width)?;
        if shape.u64(end) != Some(limit)
            && step.relative_width(shape, tail, guard.upper) != Some(width)
        {
            return None;
        }
        minimum(shape, guards, public, init, limit)?
    } else if let Some([n, distance]) = binary(shape, start, Op::U64Sub, init)
        .or_else(|| binary(shape, start, Op::U64WrappingSub, init))
    {
        let loan = minimum(shape, guards, public, shape.site(start)?, width)?;
        if loan.length != n
            || shape.u64(distance) != Some(width)
            || (end != n && step.relative_width(shape, tail, guard.upper) != Some(width))
        {
            return None;
        }
        loan
    } else {
        if step.relative_width(shape, tail, guard.upper) != Some(width) {
            return None;
        }
        grid::prove(rows, guards, public, tail, start, width)
            .or_else(|| block_tile(rows, guards, public, init, start, width))?
    };
    let n = dag.row_length(port, CompactPortKind::U8)?;
    let input = RowFact {
        row: RowVersion {
            value: public,
            at: loan.measure,
        },
        kind: CompactPortKind::U8,
        extent: RowExtent {
            exact: Some(n),
            minimum: 0,
            upper: n,
            reservation: None,
        },
    };
    guards
        .within(Some(id))
        .find_map(|edge| {
            if !edge.taken || !edge.strict || edge.lower != step.cursor || edge.upper != guard.upper
            {
                return None;
            }
            let mut actions = BTreeMap::new();
            stride_reads(
                shape,
                id,
                step.cursor,
                step.stride,
                edge.branch,
                input,
                &mut actions,
            )?;
            Some((edge.branch, actions))
        })
        .map(|(read_guard, actions)| Tile {
            loan,
            width,
            read_guard,
            actions,
        })
}

#[derive(Serialize)]
pub(in super::super) struct Trailing {
    loan: Minimum,
    reserve: u64,
    offset: u64,
}

pub(in super::super) fn trailing(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    row: Value,
    selector: Value,
    at: Site,
) -> Option<Trailing> {
    let [position, delta] = binary(shape, selector, Op::U64Add, at)?;
    let addition = shape.site(selector)?;
    let [length, amount] = binary(shape, position, Op::U64Sub, addition)
        .or_else(|| binary(shape, position, Op::U64WrappingSub, addition))?;
    let reserve = shape.u64(amount)?;
    let offset = shape.u64(delta)?;
    if offset == 0 || offset > reserve {
        return None;
    }
    let public = shape.borrowed_row(row, at)?;
    let loan = minimum(shape, guards, public, shape.site(position)?, reserve)?;
    (length == loan.length).then_some(Trailing {
        loan,
        reserve,
        offset,
    })
}

/// Follow a fixed one-based read into a child which borrows the same
/// public row as the caller's length test.
pub(in super::super) fn leading(
    shape: &Shape<'_, '_>,
    guards: &Guards,
    row: Value,
    selector: Value,
    at: Site,
) -> Option<Minimum> {
    let offset = super::constant_offset(shape, selector, at)?;
    if offset == 0 {
        return None;
    }
    minimum(shape, guards, shape.borrowed_row(row, at)?, at, offset)
}
