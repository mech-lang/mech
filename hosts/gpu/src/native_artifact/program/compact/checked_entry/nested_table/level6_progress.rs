//! Check inequalities on the actual branch edges that reach a use in the
//! current activation. A Boolean join only contributes facts which follow
//! from the selected edge (e.g. both operands of a true conjunction).
use super::{
    Action, Kind, Loop, Op, Primitive, Scalar, Shape, Site, Tail, Value,
    huffman_tree::binary,
    latest_write::Place,
    level6_scopes::Coverage,
    repeat_scan,
    scanned_cursor::induction::resources::{scan_selectors, scan_values::Transport},
    stored_writer::operands_for,
};
use serde::Serialize;

#[path = "level6_clipped_seek.rs"]
pub(super) mod seek;
#[path = "level6_short_window.rs"]
pub(super) mod short;
#[path = "level6_grid_interval.rs"]
pub(super) mod interval;
#[path = "level6_adaptive_cursor.rs"]
pub(super) mod adaptive;
#[path = "level6_attempts.rs"]
pub(super) mod attempts;
#[path = "level6_extension_bounds.rs"]
pub(super) mod extensions;
#[path = "level6_history_fill.rs"]
pub(super) mod fill;
#[path = "level6_medium_blocks.rs"]
pub(super) mod medium;
#[path = "level6_match_phase.rs"]
pub(super) mod phase;
#[path = "level6_medium_packets.rs"]
pub(super) mod packets;
#[path = "level6_medium_chain.rs"]
pub(super) mod chain;
#[path = "level6_indexed_blocks.rs"]
pub(super) mod indexed_blocks;
#[path = "level6_indexed_matches.rs"]
pub(super) mod matches;
#[path = "level6_indexed_cursor.rs"]
pub(super) mod indexed;
#[path = "level6_index.rs"]
pub(super) mod index;
#[path = "level6_lengths.rs"]
pub(super) mod lengths;
#[path = "level6_regular_blocks.rs"]
pub(super) mod regular;
#[path = "level6_sliding_seek.rs"]
pub(super) mod sliding;
#[path = "level6_suffix.rs"]
pub(super) mod suffix;
#[path = "level6_windows.rs"]
pub(super) mod windows;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Serialize)]
struct Guard {
    branch: Site,
    taken: bool,
    comparison: Site,
    // lower + strict <= upper, over mathematical unsigned values.
    lower: Value,
    upper: Value,
    strict: bool,
}

impl Guard {
    fn reaches(self, shape: &Shape<'_, '_>, at: Site) -> bool {
        shape.branch_edge_precedes(self.branch, self.taken, at)
    }

    fn minimum(self, shape: &Shape<'_, '_>, value: Value) -> Option<u64> {
        (self.upper == value).then_some(())?;
        shape.u64(self.lower)?.checked_add(u64::from(self.strict))
    }
}

#[derive(Default)]
pub(super) struct Guards {
    edges: BTreeMap<Option<u32>, Vec<Guard>>,
    cursors: BTreeMap<u32, u64>,
}

impl Guards {
    pub(super) fn new(shape: &Shape<'_, '_>) -> Self {
        let mut result = Self::default();
        for (site, block) in shape.plan().blocks().iter().enumerate() {
            let branch = site as Site;
            let Some((condition, _, _)) = shape.branch(branch) else {
                continue;
            };
            let guards = result.edges.entry(block.iteration()).or_default();
            for taken in [true, false] {
                let mut pending = vec![(condition, branch, taken)];
                let mut visited = BTreeSet::new();
                while let Some((test, at, truth)) = pending.pop() {
                    if !visited.insert((test.get(), at, truth)) {
                        continue;
                    }
                    let Some(comparison) = shape.site(test) else {
                        // A constant fallback which contradicts the observed
                        // result rules out that edge. The other edge's test
                        // must have held in this activation.
                        if let Some((join, condition, [(yes, _), (no, _)])) =
                            shape.conditional_copies(test, at)
                        {
                            if shape.boolean(no) == Some(!truth) {
                                pending.push((condition, join, true));
                            }
                            if shape.boolean(yes) == Some(!truth) {
                                pending.push((condition, join, false));
                            }
                        }
                        continue;
                    };
                    let Action::Scalar(Scalar::Primitive {
                        op,
                        operands,
                        output,
                    }) = shape.action(comparison)
                    else {
                        continue;
                    };
                    if *output != test || !shape.definition_precedes(comparison, at) {
                        continue;
                    }
                    let (lower, upper, strict) = match (*op, operands.as_ref(), truth) {
                        (Op::BoolAnd, &[a, b], true) | (Op::BoolOr, &[a, b], false) => {
                            pending.extend([(a, comparison, truth), (b, comparison, truth)]);
                            continue;
                        }
                        (Op::BoolNot, &[arg], _) => {
                            pending.push((arg, comparison, !truth));
                            continue;
                        }
                        (Op::U64Lt, &[a, b], true) | (Op::U64Ge, &[a, b], false) => (a, b, true),
                        (Op::U64Le, &[a, b], true) | (Op::U64Gt, &[a, b], false) => (a, b, false),
                        (Op::U64Gt, &[a, b], true) | (Op::U64Le, &[a, b], false) => (b, a, true),
                        (Op::U64Ge, &[a, b], true) | (Op::U64Lt, &[a, b], false) => (b, a, false),
                        (Op::U64Ne, &[a, b], true) | (Op::U64Eq, &[a, b], false)
                            if shape.u64(b) == Some(0) =>
                        {
                            (b, a, true)
                        }
                        _ => continue,
                    };
                    // An unsigned value strictly above any lower bound
                    // is nonzero. A zero fallback cannot reach this edge.
                    if strict && shape.site(upper).is_none()
                        && let Some((join, condition, [(yes, _), (no, _)])) =
                            shape.conditional_copies(upper, comparison)
                    {
                        if shape.u64(no) == Some(0) {
                            pending.push((condition, join, true));
                        }
                        if shape.u64(yes) == Some(0) {
                            pending.push((condition, join, false));
                        }
                    }
                    guards.push(Guard {
                        branch,
                        taken,
                        comparison,
                        lower,
                        upper,
                        strict,
                    });
                }
            }
        }
        result
    }

    fn within(&self, scope: Option<u32>) -> impl Iterator<Item = Guard> + '_ {
        self.edges.get(&scope).into_iter().flatten().copied()
    }

    /// Prove 1 <= selector <= length(row). A guarded subtraction must
    /// have its own width check before the subtraction executes.
    pub(super) fn window(
        &self,
        shape: &Shape<'_, '_>,
        read: Site,
        row: Value,
        selector: Value,
    ) -> Option<Window> {
        let scope = shape.scope(read);
        let fixed = constant_offset(shape, selector, read);
        self.within(scope).find_map(|guard| {
            let (length, width_guard, offset) = if let Some(offset) = fixed {
                let minimum = guard.minimum(shape, guard.upper)?;
                if offset == 0 || minimum < offset {
                    return None;
                }
                (guard.upper, None, offset)
            } else {
                let offset = repeat_scan::offset(shape, selector, guard.lower, read)?;
                if offset == 0 {
                    return None;
                }
                if guard.strict && offset == 1 {
                    (guard.upper, None, offset)
                } else {
                    let [length, width] = binary(shape, guard.upper, Op::U64Sub, guard.comparison)?;
                    let width = shape.u64(width)?;
                    if offset > width.checked_add(u64::from(guard.strict))? {
                        return None;
                    }
                    let subtraction = shape.site(guard.upper)?;
                    let before = self.within(scope).find(|check| {
                        check.minimum(shape, length).is_some_and(|n| n >= width)
                            && check.reaches(shape, subtraction)
                    })?;
                    (length, Some(before), offset)
                }
            };
            let (measure, [measured]) =
                operands_for(shape, length, Primitive::SequenceLength, guard.comparison)?;
            (measured == row && guard.reaches(shape, read)).then_some(Window {
                measure,
                guard,
                width_guard,
                offset,
            })
        })
    }

    /// Follow the actual cap through frame projections and both sides of
    /// joins. Stop at a guarded alternative before looking through its
    /// incoming copies, which may have a larger range before that edge.
    pub(super) fn ceiling(&self, rows: &Transport<'_, '_>, value: Value, at: Site) -> Option<u64> {
        let shape = rows.shape;
        let local = |place: &Place| {
            if !place.fields.is_empty() {
                return None;
            }
            if let Some(n) = shape.u64(place.value) {
                return Some(n);
            }
            if let Some(&maximum) = self.cursors.get(&place.value.get())
                && rows.available(shape.site(place.value)?, place.at)
            {
                return Some(maximum);
            }
            self.within(shape.scope(place.at))
                .filter_map(|edge| {
                    if edge.lower != place.value {
                        return None;
                    }
                    let n = shape.u64(edge.upper)?.checked_sub(u64::from(edge.strict))?;
                    edge.reaches(shape, place.at).then_some(n)
                })
                .min()
        };
        let leaves = rows.sources_until(
            Place::value(value, at),
            |p| local(p).is_some(),
            |_| Some(()),
        )?;
        leaves.iter().try_fold(0, |maximum, place| {
            if !place.fields.is_empty() || shape.kind(place.value) != Some(Kind::U64) {
                return None;
            }
            let bound = local(place).or_else(|| {
                scan_selectors::range(rows, place.value, place.at, None).map(|r| r.maximum)
            })?;
            Some(maximum.max(bound))
        })
    }

    /// Only fill missing budgets. In particular a local rank cannot replace
    /// an existing whole-call or phase-correlated visit certificate.
    pub(super) fn strides(
        &mut self,
        rows: &Transport<'_, '_>,
        coverage: &Coverage,
    ) -> BTreeMap<u32, Stride> {
        let shape = rows.shape;
        let mut strides = BTreeMap::new();
        for (id, _) in coverage.uncovered(shape) {
            let Some(proof) = self.stride(rows, id) else {
                continue;
            };
            if let Some(ceiling) = proof.cursor_maximum(shape) {
                self.cursors.insert(proof.step.cursor.get(), ceiling);
            }
            strides.insert(id, proof);
        }
        strides
    }

    // A conditional accumulator update can produce two different
    // frames at the latch. Require the same positive rank change on
    // every incoming edge, even if the other fields differ.
    fn joined_stride(
        &self, rows: &Transport<'_, '_>, id: u32, tail: &Tail, seed: &[Value],
    ) -> Option<Stride> {
        let shape = rows.shape;
        let (_, _, [(first, left), (second, right)]) =
            shape.conditional_copies(tail.next(), tail.latch())?;
        let a = shape.pack(first, left)?;
        let b = shape.pack(second, right)?;
        if a.len() != seed.len() || b.len() != seed.len() {
            return None;
        }
        self.within(Some(id)).find_map(|guard| {
            if !guard.strict || !guard.reaches(shape, tail.latch()) {
                return None;
            }
            let lane = shape.lane(tail.carrier(), guard.lower)? as usize;
            let end = shape.u64(guard.upper)?;
            let initial = shape.u64(*seed.get(lane)?)?;
            let active = end.saturating_sub(initial);
            active.checked_add(1)?;
            let on_edge = |value, at| {
                let step = Step::derive_before(shape, tail, lane, value, seed[lane], at)?;
                (!step.decreasing && step.cursor == guard.lower && step.stride == 1).then_some(step)
            };
            let step = on_edge(a[lane], left)?;
            let other = on_edge(b[lane], right)?;
            if !guard.reaches(shape, step.update) || !guard.reaches(shape, other.update) {
                return None;
            }
            Some(Stride { step, guard, active, alternative_update: Some(other.update) })
        })
    }

    fn stride(&self, rows: &Transport<'_, '_>, id: u32) -> Option<Stride> {
        let shape = rows.shape;
        let Loop::Tail(tail) = &shape.plan().iterations()[id as usize] else {
            return None;
        };
        shape.tail_geometry(id, tail)?;
        let seed = shape.pack(tail.seed(), tail.initialize())?;
        let Some(next) = shape.pack(tail.next(), tail.latch()) else {
            return self.joined_stride(rows, id, tail, seed);
        };
        next.iter().enumerate().find_map(|(lane, &value)| {
            let step = Step::derive(shape, tail, lane, value, *seed.get(lane)?)?;
            self.within(Some(id)).find_map(|guard| {
                let active = step.bound(rows, tail, guard, self)?;
                active.checked_add(1)?;
                (guard.reaches(shape, tail.latch()) && guard.reaches(shape, step.update)).then_some(
                    Stride {
                        alternative_update: None,
                        step,
                        guard,
                        active,
                    },
                )
            })
        })
    }
}

#[derive(Serialize)]
pub(super) struct Window {
    measure: Site,
    guard: Guard,
    width_guard: Option<Guard>,
    offset: u64,
}

fn constant_offset(shape: &Shape<'_, '_>, mut value: Value, mut at: Site) -> Option<u64> {
    let mut sum = 0_u64;
    loop {
        if let Some(n) = shape.u64(value) {
            return sum.checked_add(n);
        }
        let [base, delta] = binary(shape, value, Op::U64Add, at)
            .or_else(|| binary(shape, value, Op::U64WrappingAdd, at))?;
        sum = sum.checked_add(shape.u64(delta)?)?;
        at = shape.site(value)?;
        value = base;
    }
}

#[derive(Clone, Copy, Serialize)]
pub(super) struct Stride {
    alternative_update: Option<Site>,
    step: Step,
    guard: Guard,
    pub(super) active: u64,
}

#[derive(Clone, Copy, Serialize)]
struct Step {
    cursor: Value,
    initial: Value,
    update: Site,
    decreasing: bool,
    stride: u64,
}

impl Stride {
    /// Include the terminal cursor. A tighter body bound needs its own
    /// dominating continuation guard at the consuming operation.
    fn cursor_maximum(self, shape: &Shape<'_, '_>) -> Option<u64> {
        let start = shape.u64(self.step.initial)?;
        if self.step.decreasing {
            Some(start)
        } else {
            start.checked_add(self.active.checked_mul(self.step.stride)?)
        }
    }
}

impl Step {
    fn derive(
        shape: &Shape<'_, '_>, tail: &Tail, lane: usize, value: Value, initial: Value,
    ) -> Option<Self> {
        Self::derive_before(shape, tail, lane, value, initial, tail.latch())
    }

    fn derive_before(
        shape: &Shape<'_, '_>,
        tail: &Tail,
        lane: usize,
        value: Value,
        initial: Value,
        frontier: Site,
    ) -> Option<Self> {
        let update = shape.site(value)?;
        let Action::Scalar(Scalar::Primitive {
            op,
            operands,
            output,
        }) = shape.action(update)
        else {
            return None;
        };
        let decreasing = match op {
            Op::U64Add | Op::U64WrappingAdd => false,
            Op::U64Sub | Op::U64WrappingSub => true,
            _ => return None,
        };
        let &[cursor, amount] = operands.as_ref() else {
            return None;
        };
        let stride = shape.u64(amount).or_else(|| {
            let lane = shape.lane(tail.carrier(), amount)?;
            if !shape.invariant_lane(tail, lane)
                || !shape.definition_precedes(shape.site(amount)?, update)
            {
                return None;
            }
            let seed = shape.pack(tail.seed(), tail.initialize())?;
            shape.u64(*seed.get(lane as usize)?)
        })?;
        if *output != value
            || stride == 0
            || shape.kind(initial) != Some(Kind::U64)
            || shape.lane(tail.carrier(), cursor)? as usize != lane
            || !shape.definition_precedes(shape.site(cursor)?, update)
            || !shape.definition_precedes(update, frontier)
        {
            return None;
        }
        Some(Self {
            cursor,
            initial,
            update,
            decreasing,
            stride,
        })
    }

    /// For a wrapped endpoint below the initial cursor the strict
    /// continuation cannot fire. Otherwise exact divisibility ensures
    /// that the final update reaches the endpoint without passing it.
    fn relative_width(self, shape: &Shape<'_, '_>, tail: &Tail, upper: Value) -> Option<u64> {
        let lane = shape.lane(tail.carrier(), upper)?;
        if !shape.invariant_lane(tail, lane) {
            return None;
        }
        let init = tail.initialize();
        let end = *shape.pack(tail.seed(), init)?.get(lane as usize)?;
        let width = if let Some([start, amount]) = binary(shape, end, Op::U64WrappingAdd, init)
            .or_else(|| binary(shape, end, Op::U64Add, init))
        {
            (start == self.initial).then_some(())?;
            shape.u64(amount)?
        } else {
            let [length, amount] = binary(shape, self.initial, Op::U64WrappingSub, init)?;
            (length == end).then_some(())?;
            shape.u64(amount)?
        };
        (width % self.stride == 0).then_some(width)
    }

    /// Resolve a bounded displacement through all alternatives without
    /// using that upper bound as the exact width of any fixed tile.
    fn alternative_width(self, rows: &Transport<'_, '_>, tail: &Tail, upper: Value) -> Option<u64> {
        let shape = rows.shape;
        let lane = shape.lane(tail.carrier(), upper)?;
        if !shape.invariant_lane(tail, lane) {
            return None;
        }
        let init = tail.initialize();
        let end = *shape.pack(tail.seed(), init)?.get(lane as usize)?;
        // A nested decision can return several candidate endpoints.
        // Check the same starting word and divisibility in every arm.
        let mut maximum = 0;
        let ends = rows.sources_until(
            Place::value(end, init), |_| false,
            |place| (shape.scope(place.at) == tail.parent()).then_some(()),
        )?;
        for source in ends {
            let [start, amount] = binary(shape, source.value, Op::U64WrappingAdd, source.at)
                .or_else(|| binary(shape, source.value, Op::U64Add, source.at))?;
            let width = shape.u64(amount)?;
            if !source.fields.is_empty() || start != self.initial || width % self.stride != 0
                || shape.u64(start).is_none() && !(shape.definition_precedes(shape.site(start)?, source.at)
                    && shape.definition_precedes(shape.site(start)?, init))
            {
                return None;
            }
            maximum = maximum.max(width);
        }
        Some(maximum)
    }

    fn bound(
        self,
        rows: &Transport<'_, '_>,
        tail: &Tail,
        guard: Guard,
        guards: &Guards,
    ) -> Option<u64> {
        let shape = rows.shape;
        let bound = |value, site| guards.ceiling(rows, value, site);
        let initial = || bound(self.initial, tail.initialize());
        if self.decreasing {
            let minimum = guard.minimum(shape, self.cursor).or_else(|| {
                // Even a variable unsigned floor establishes cursor >= 1
                // on the strict edge.
                (guard.upper == self.cursor && guard.strict).then_some(1)
            })?;
            if minimum < self.stride {
                return None;
            }
            return Some(initial()?.saturating_sub(minimum - self.stride) / self.stride);
        }
        let start = shape.u64(self.initial).unwrap_or(0);
        if guard.lower == self.cursor {
            if guard.strict
                && let Some(width) = self.relative_width(shape, tail, guard.upper)
                    .or_else(|| self.alternative_width(rows, tail, guard.upper))
            {
                return Some(width / self.stride);
            }
            let maximum = bound(guard.upper, guard.comparison)?;
            let end = maximum.checked_add(u64::from(!guard.strict))?;
            end.saturating_sub(1).checked_add(self.stride)?;
            return Some(end.saturating_sub(start).div_ceil(self.stride));
        }
        // The step itself is compared with the bound. Its computation
        // fits on the first visit and on every visit following a latch.
        let [cursor, amount] = binary(shape, guard.lower, Op::U64Add, guard.comparison)
            .or_else(|| binary(shape, guard.lower, Op::U64WrappingAdd, guard.comparison))?;
        if cursor != self.cursor || shape.u64(amount) != Some(self.stride) {
            return None;
        }
        let limit = bound(guard.upper, guard.comparison)?;
        initial()?.max(limit).checked_add(self.stride)?;
        Some(limit.saturating_sub(start) / self.stride)
    }
}
