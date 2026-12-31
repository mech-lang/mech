//! Bound the packed parser's setup, improving passes and final replay.
use super::{
    Action, CompactPortKind, Kind, Op, Place, Primitive, Resolver, Shape, Site,
    SourceValue as Value, Tail, binary, scan_rows,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Proof {
    pub(super) maximum: u64,
    backedge: [Site; 2],
    remaining_lane: u32,
    initial_remaining: u64,
    stage_lane: u32,
    optimizing_lane: u32,
    pub(super) length_lane: u32,
    rerun: Value,
    pub(super) rows: Rows,
}

impl Proof {
    pub(super) fn path_scope(&self) -> u32 {
        self.rows.path_scope
    }

    pub(super) fn node_lane(&self) -> u32 {
        self.rows.nodes
    }

    /// The stream flag chooses the solved path exactly when the planner
    /// used the branch that builds fresh nodes for this block.
    pub(super) fn path_for_writer(&self, shape: &Shape<'_, '_>, tail: &Tail) -> Option<()> {
        let resolver = Resolver::new(shape);
        let returned = resolver.resolve(Place::value(tail.returned(), tail.finish()));
        let kept = binary(shape, self.rows.keeps_path, Op::BoolOr, returned.at)?;
        let (_, arms) = super::super::branches(shape, shape.scope(returned.at)).find_map(|(site, test, _, _)| {
            (binary(shape, test, Op::BoolOr, site) == Some(kept))
                .then(|| shape.values_selected_by(returned.value, test, returned.at))?
        })?;
        if !returned.fields.is_empty() {
            return None;
        }
        for ((arm, at), flag) in arms.into_iter().zip([0, 1]) {
            let selected = *shape.pack(arm, at)?.first()?;
            let &[nodes, _, _, use_items, _] = shape.pack(selected, at)? else { return None };
            if shape.data_projection(nodes) != Some((self.rows.path_frame, self.rows.path_field))
                || shape.u64(use_items) != Some(flag)
            {
                return None;
            }
        }
        Some(())
    }

    pub(super) fn codebook_source(&self, shape: &Shape<'_, '_>) -> Option<Place> {
        let row = self.rows.tallied;
        let (frame, field) = shape.data_projection(row)?;
        let (_, [_, (built, at)]) = choose(shape, frame, shape.site(row)?)?;
        Some(Place { value: built, at, fields: vec![field, 1] })
    }

    pub(super) fn precode_member(
        &self,
        shape: &Shape<'_, '_>,
        tail: &Tail,
        field: usize,
    ) -> Option<Place> {
        let precode = self.rows.precode;
        let (frame, ordinal) = shape.data_projection(precode)?;
        let (_, [(retained, retained_at), (rebuilt, rebuilt_at)]) =
            choose(shape, frame, shape.site(precode)?)?;
        let retained = *shape.pack(retained, retained_at)?.get(ordinal)?;
        let previous = *shape.pack(retained, retained_at)?.get(field)?;
        let lane = shape.lane(tail.carrier(), previous)? as usize;
        let next = *shape.pack(tail.next(), tail.latch())?.get(lane)?;
        if shape.data_projection(next) != Some((precode, field)) {
            return None;
        }
        // The pass proof checks that the seed always builds a new header.
        // Subsequent visits either rebuild or reuse this exact field.
        Some(Place { value: rebuilt, at: rebuilt_at, fields: vec![ordinal, field] })
    }
}

type Arm = (Value, Site);

struct Control {
    staged: Value,
    fixed_stage: u64,
    literal_stage: u64,
    seed: Value,
    pricing: Value,
    deferred_seed: Value,
    replay_lits: Value,
    restore: Value,
    improving: Value,
    optimizing: Value,
    start: Value,
    rerun: Value,
    remaining_lane: u32,
    initial_remaining: u64,
    stage_lane: u32,
    optimizing_lane: u32,
    length_lane: u32,
}

pub(super) fn derive(shape: &Shape<'_, '_>, id: u32, tail: &Tail) -> Option<Proof> {
    shape.tail_geometry(id, tail)?;
    let seed = shape.pack(tail.seed(), tail.initialize())?;
    let next = shape.pack(tail.next(), tail.latch())?;
    let control = control(shape, id, tail, seed, next)?;
    let rows = rows(shape, id, tail, seed, next, &control)?;

    // The seed cannot repeat itself. It may visit the pricing stage once,
    // then both setup routes enter the optimizing stage at the seed budget.
    // An optimizing reentry consumes one unit and requires a nonzero
    // remainder. Consequently decrement never starts from zero. Leaving
    // optimization either returns or performs one inactive replay.
    Some(Proof {
        maximum: control.initial_remaining.checked_add(3)?,
        backedge: [tail.latch(), tail.header()],
        remaining_lane: control.remaining_lane,
        initial_remaining: control.initial_remaining,
        stage_lane: control.stage_lane,
        optimizing_lane: control.optimizing_lane,
        length_lane: control.length_lane,
        rerun: control.rerun,
        rows,
    })
}

fn control(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    seed: &[Value],
    next: &[Value],
) -> Option<Control> {
    let latch = tail.latch();
    let carrier = tail.carrier();
    let (remaining_lane, passes, remaining, improving, initial_remaining) =
        next.iter().enumerate().find_map(|(lane, &passes)| {
            let initial = shape.u64(*seed.get(lane)?).filter(|n| *n > 0)?;
            let (test, [(decrement, at), (remaining, _)]) = choose(shape, passes, latch)?;
            (shape.lane(carrier, remaining) == Some(lane as u32)
                && literal_test(shape, decrement, Op::U64Sub, remaining, 1, at))
            .then_some((lane as u32, passes, remaining, test, initial))
        })?;
    let (can_improve, [(lower_cost, improve_at), (disabled, _)]) = choose(shape, improving, latch)?;
    let [optimizing, not_seed] = binary(shape, can_improve, Op::BoolAnd, latch)?;
    let seed_test = not_input(shape, not_seed, latch)?;
    let [stage, one] = binary(shape, seed_test, Op::U64Eq, latch)?;
    let stage_lane = shape.lane(carrier, stage)?;
    let optimizing_lane = shape.lane(carrier, optimizing)?;
    let seed_stage = shape.u64(one)?;
    if shape.u64(*seed.get(stage_lane as usize)?) != Some(seed_stage)
        || shape.boolean(*seed.get(optimizing_lane as usize)?) != Some(false)
        || shape.boolean(disabled) != Some(false)
    {
        return None;
    }
    let [candidate, best] = binary(shape, lower_cost, Op::U64Le, improve_at)?;
    let [actual, one] = binary(shape, candidate, Op::U64Add, improve_at)?;
    if shape.u64(one) != Some(1) {
        return None;
    }
    let [start, more] = binary(
        shape,
        *next.get(optimizing_lane as usize)?,
        Op::BoolOr,
        latch,
    )?;
    let [can_repeat, not_stable] = binary(shape, more, Op::BoolAnd, latch)?;
    let [improves, positive] = binary(shape, can_repeat, Op::BoolAnd, latch)?;
    not_input(shape, not_stable, latch)?;
    if improves != improving || !literal_test(shape, positive, Op::U64Ne, passes, 0, latch) {
        return None;
    }

    let (price_first, [(price, _), (alternatives, alternatives_at)]) =
        choose(shape, *next.get(stage_lane as usize)?, latch)?;
    let (replay_fixed, [(fixed, _), (otherwise, otherwise_at)]) =
        choose(shape, alternatives, alternatives_at)?;
    let (replay_lits, [(literals, _), (dynamic, _)]) = choose(shape, otherwise, otherwise_at)?;
    // The stage discriminants have no intrinsic order or numeric meaning.
    // Each edge must test the value assigned by the associated transition.
    let price_stage = shape.u64(price)?;
    let fixed_stage = shape.u64(fixed)?;
    let literal_stage = shape.u64(literals)?;
    let mut stages = [seed_stage, price_stage, fixed_stage, literal_stage, shape.u64(dynamic)?];
    stages.sort_unstable();
    if stages.windows(2).any(|w| w[0] == w[1]) {
        return None;
    }

    let [initialize, pricing] = binary(shape, start, Op::BoolOr, latch)?;
    let [setup, not_priced] = binary(shape, initialize, Op::BoolAnd, latch)?;
    let (eligible, deferred_seed) = split_guard(
        price_first,
        binary(shape, price_first, Op::BoolOr, latch),
        |arm| binary(shape, arm, Op::BoolAnd, latch),
    )?;
    let [for_price, short] = binary(shape, eligible, Op::BoolAnd, latch)?;
    let [seed_guard, not_final] = binary(shape, setup, Op::BoolAnd, latch)?;
    let final_lits = not_input(shape, not_final, latch)?;
    let final_lane = shape.lane(carrier, final_lits)?;
    let [length, short_cap] = binary(shape, short, Op::U64Le, latch)?;
    let length_lane = shape.lane(carrier, length)?;
    let [price_seed, price_not_final] = binary(shape, for_price, Op::BoolAnd, latch)?;
    if price_seed != seed_test
        || not_input(shape, price_not_final, latch)? != final_lits
        || seed_guard != seed_test
        || not_input(shape, not_priced, latch)? != price_first
        || shape.u64(short_cap).is_none()
        || !literal_test(shape, pricing, Op::U64Eq, stage, price_stage, latch)
        || !shape.invariant_lane(tail, final_lane)
        || !shape.invariant_lane(tail, length_lane)
    {
        return None;
    }

    let [alternative, not_literals] = binary(shape, replay_fixed, Op::BoolAnd, latch)?;
    let [same_alternative, use_literals] = binary(shape, replay_lits, Op::BoolAnd, latch)?;
    let [alternative_gate, _] = binary(shape, alternative, Op::BoolAnd, latch)?;
    if alternative != same_alternative
        || not_input(shape, not_literals, latch)? != use_literals
        || !leaving_optimization(shape, alternative_gate, optimizing, seed_test, more, latch)
    {
        return None;
    }
    let rerun = super::super::branches(shape, Some(id)).find_map(|(site, test, _, _)| {
        (shape.true_edge_precedes(site, latch)
            && super::super::branches(shape, Some(id)).any(|(site, t, _, _)| {
                t == test && shape.branch_edge_precedes(site, false, tail.finish())
            }))
        .then_some(test)
    })?;
    let [left, last] = binary(shape, rerun, Op::BoolOr, latch)?;
    let [left, restore] = binary(shape, left, Op::BoolOr, latch)?;
    let [left, fixed] = binary(shape, left, Op::BoolOr, latch)?;
    let [left, another] = binary(shape, left, Op::BoolOr, latch)?;
    if last != replay_lits
        || fixed != replay_fixed
        || another != more
        || binary(shape, left, Op::BoolOr, latch) != Some([price_first, start])
    {
        return None;
    }
    let (restore_gate, [(restore_cmp, restore_at), (disabled, _)]) = choose(shape, restore, latch)?;
    let [leaving, not_alternative] = binary(shape, restore_gate, Op::BoolAnd, latch)?;
    let [restore_actual, next_best_plus_one] = binary(shape, restore_cmp, Op::U64Ge, restore_at)?;
    let [next_best, one] = binary(shape, next_best_plus_one, Op::U64Add, restore_at)?;
    let [(new, _), (old, _)] = pick(shape, next_best, improving, latch)?;
    if !leaving_optimization(shape, leaving, optimizing, seed_test, more, latch)
        || not_input(shape, not_alternative, latch)? != alternative
        || shape.boolean(disabled) != Some(false)
        || shape.u64(one) != Some(1)
        || restore_actual != actual
        || [new, old] != [actual, best]
        || remaining_lane == stage_lane
        || shape.kind(remaining) != Some(Kind::U64)
    {
        return None;
    }

    Some(Control {
        staged: stage,
        fixed_stage,
        literal_stage,
        seed: seed_test,
        pricing,
        deferred_seed,
        replay_lits,
        restore,
        improving,
        optimizing: *next.get(optimizing_lane as usize)?,
        start,
        rerun,
        remaining_lane,
        initial_remaining,
        stage_lane,
        optimizing_lane,
        length_lane,
    })
}

fn leaving_optimization(
    shape: &Shape<'_, '_>,
    gate: Value,
    opt: Value,
    seed: Value,
    more: Value,
    at: Site,
) -> bool {
    (|| {
        let [candidate, not_more] = binary(shape, gate, Op::BoolAnd, at)?;
        let [optimizing, not_seed] = binary(shape, candidate, Op::BoolAnd, at)?;
        Some(
            optimizing == opt
                && not_input(shape, not_seed, at)? == seed
                && not_input(shape, not_more, at)? == more,
        )
    })() == Some(true)
}

fn literal_test(
    shape: &Shape<'_, '_>,
    value: Value,
    op: Op,
    left: Value,
    n: u64,
    at: Site,
) -> bool {
    binary(shape, value, op, at).is_some_and(|[a, b]| a == left && shape.u64(b) == Some(n))
}

fn not_input(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<Value> {
    let (site, &[argument]) = shape.primitive(value, Op::BoolNot)? else {
        return None;
    };
    shape.definition_precedes(site, at).then_some(argument)
}

fn pick(shape: &Shape<'_, '_>, value: Value, predicate: Value, at: Site) -> Option<[Arm; 2]> {
    Some(shape.values_selected_by(value, predicate, at)?.1)
}

fn choose(shape: &Shape<'_, '_>, value: Value, at: Site) -> Option<(Value, [Arm; 2])> {
    if shape.facts.definition_sites(value.get()).ok()?.len() != 2 {
        return None;
    }
    super::super::branches(shape, shape.scope(at))
        .find_map(|(_, predicate, _, _)| Some((predicate, pick(shape, value, predicate, at)?)))
}

#[derive(Serialize)]
pub(super) struct Rows {
    invariants: Vec<u32>,
    nodes: u32,
    pub(super) initialized_nodes: Site,
    #[serde(skip)]
    pub(super) prefix: NodePrefix,
    path_scope: u32,
    model: u32,
    saved: u32,
    pub(super) price_elements: u64,
    pub(super) fixed_model: Site,
    pub(super) updated_model: u32,
    pub(super) initialized_model: u32,
    counted: u32,
    literal_counts: u32,
    pub(super) count_scope: u32,
    pub(super) count_terminal_write: Site,
    pub(super) sentinel: u64,
    pub(super) alphabet: u64,
    code: u32,
    header: [u32; 3],
    pub(super) code_scope: u32,
    reuse_comparison_scope: u32,
    #[serde(skip)]
    pub(super) current_model: Value,
    #[serde(skip)]
    pub(super) tallied: Value,
    #[serde(skip)]
    pub(super) precode: Value,
    #[serde(skip)]
    path_frame: Value,
    #[serde(skip)]
    path_field: usize,
    #[serde(skip)]
    keeps_path: Value,
}

/// The parser path starts from the exact row certified by its
/// enclosing pass. The shape view cannot replace the initialized row.
pub(super) struct NodePrefix {
    pub(super) row: Value,
    pub(super) clear: Site,
    pub(super) before_clear: Value,
    pub(super) elements: u64,
}

fn rows(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    seed: &[Value],
    next: &[Value],
    control: &Control,
) -> Option<Rows> {
    let latch = tail.latch();
    let carrier = tail.carrier();
    let resolve = Resolver::new(shape);
    let row_lanes = |kind| {
        seed.iter()
            .zip(next)
            .enumerate()
            .filter_map(move |(lane, (&start, &update))| {
                (scan_rows::kind(shape, start) == Some(kind)
                    && scan_rows::kind(shape, update) == Some(kind))
                .then_some((lane as u32, update))
            })
    };

    let (nodes, next_nodes) = row_lanes(CompactPortKind::U64Row).next()?;
    let (path, ord) = shape.data_projection(next_nodes)?;
    let (path_kept, [(unchanged, keep_at), (solved, solve_at)]) =
        choose(shape, path, shape.site(next_nodes)?)?;
    let [initial, restored] = binary(shape, path_kept, Op::BoolOr, latch)?;
    if initial != control.seed
        || !literal_test(shape, restored, Op::U64Eq, control.staged, control.literal_stage, latch)
    {
        return None;
    }
    let old_nodes = *shape.pack(unchanged, keep_at)?.get(ord)?;
    if shape.lane(carrier, old_nodes) != Some(nodes) {
        return None;
    }
    let solved = *shape.pack(solved, solve_at)?.get(ord)?;
    let (path_scope, path_scan) = child(shape, &resolve, id, solved, solve_at)?;
    let [initialized, ..] = shape.pack(path_scan.seed(), path_scan.initialize())? else {
        return None;
    };
    let (row, at) = shape.row_source(*initialized, path_scan)?;
    let (initialized_nodes, [cleared, prefix, first, count]) =
        call(shape, row, Primitive::SequenceAppendSublist, at)?;
    let (clear, [before_clear]) = call(shape, cleared, Primitive::SequenceClear, initialized_nodes)?;
    let elements = shape.u64(count)?;
    if before_clear != old_nodes
        || !returns_current(shape, path_scan, 0)
        || shape.u64(first) != Some(0)
        // The path-length proof checks every accepted length against this
        // initialized prefix. The append must cover exactly that row.
        || elements == 0
        || usize::try_from(elements).ok()?
            != const_row_len(shape, prefix, CompactPortKind::U64Row)?
    {
        return None;
    }

    let (model, initializing, replay) =
        row_lanes(CompactPortKind::U32Row).find_map(|(lane, update)| {
            let [initializing, replay] = pick(shape, update, control.start, latch)?;
            Some((lane, initializing, replay))
        })?;
    let old_model = |value| shape.lane(carrier, value) == Some(model);
    let (initialized_model, init) = child(shape, &resolve, id, initializing.0, initializing.1)?;
    let &[costs, ..] = shape.pack(init.seed(), init.initialize())? else {
        return None;
    };
    if !old_model(costs) || !returns_current(shape, init, 0) {
        return None;
    }
    let [(saved_row, _), (next_costs, next_costs_at)] =
        pick(shape, replay.0, control.restore, replay.1)?;
    let (saved, current_model) = row_lanes(CompactPortKind::U32Row).find_map(|(lane, next)| {
        if next != saved_row {
            return None;
        }
        let [(model, _), (old, _)] = pick(shape, next, control.improving, latch)?;
        (shape.lane(carrier, old) == Some(lane)).then_some((lane, model))
    })?;
    let (fixed, [(reserved, reserve_at), (model_costs, _)]) = choose(shape, current_model, latch)?;
    let [price, replay_fixed_stage] = binary(shape, fixed, Op::BoolOr, latch)?;
    let (source, at) = shape.row_input(reserved, reserve_at, Some(id))?;
    let (fixed_model, [table, extra]) =
        call(shape, source, Primitive::SequenceReserve, at)?;
    let price_elements = u64::try_from(const_row_len(shape, table, CompactPortKind::U32Row)?).ok()?;
    if !old_model(model_costs)
        || price != control.pricing
        || !literal_test(
            shape,
            replay_fixed_stage,
            Op::U64Eq,
            control.staged,
            control.fixed_stage,
            latch,
        )
        || shape.u64(extra) != Some(0)
        || price_elements <= 3
    {
        return None;
    }
    let (changes, [(updated, update_at), (model_again, _)]) =
        choose(shape, next_costs, next_costs_at)?;
    let [improving, rebuild] = binary(shape, changes, Op::BoolOr, latch)?;
    let rebuild_lane = shape.lane(carrier, rebuild)?;
    if improving != control.improving
        || model_again != current_model
        || shape.boolean(*seed.get(rebuild_lane as usize)?) != Some(false)
        || binary(shape, *next.get(rebuild_lane as usize)?, Op::BoolOr, latch)
            != Some([control.restore, control.replay_lits])
    {
        return None;
    }
    let (updated_model, update) = child(shape, &resolve, id, updated, update_at)?;
    let &[updated_from, ..] = shape.pack(update.seed(), update.initialize())? else {
        return None;
    };
    if updated_from != current_model || !returns_current(shape, update, 0) {
        return None;
    }

    // Both successful returns name the same current path, costs, saved
    // costs, and code result. Only their scalar stream-selection flags
    // differ. Consume those same row values at the backedge.
    let result = resolve.resolve(Place::value(tail.returned(), tail.finish()));
    let alternatives = resolve.copies(&result)?;
    let mut current_codes = None;
    for arm in alternatives {
        let &[selected, saved, precode, _] = shape.pack(arm.value, arm.at)? else {
            return None;
        };
        let &[result_nodes, result_costs, tallied, ..] = shape.pack(selected, arm.at)? else {
            return None;
        };
        if shape.data_projection(result_nodes) != Some((path, ord))
            || result_costs != next_costs
            || saved != saved_row
            || current_codes.is_some_and(|pair| pair != (tallied, precode))
        {
            return None;
        }
        current_codes = Some((tallied, precode));
    }
    let (tallied, precode) = current_codes?;
    let (frame, tallied_ordinal) = shape.data_projection(tallied)?;
    let (same_frame, precode_ordinal) = shape.data_projection(precode)?;
    if frame != same_frame || tallied_ordinal == precode_ordinal {
        return None;
    }
    let (reuse, [(retained, retained_at), (rebuilt, rebuilt_at)]) =
        choose(shape, frame, shape.site(tallied)?)?;
    let retained = shape.pack(retained, retained_at)?;
    let tally = shape.pack(*retained.get(tallied_ordinal)?, retained_at)?;
    let header = shape.pack(*retained.get(precode_ordinal)?, retained_at)?;
    let (code_scope, code_loop) = child(shape, &resolve, id, rebuilt, rebuilt_at)?;
    let &[phase, literal_only, frequencies, all_frequencies, ..] =
        shape.pack(code_loop.seed(), code_loop.initialize())?
    else {
        return None;
    };
    let counted_row = *tally.first()?;
    if shape.u64(phase) != Some(0)
        || frequencies != counted_row
        || all_frequencies != counted_row
        || binary(shape, literal_only, Op::BoolOr, code_loop.initialize())
            != Some([control.seed, restored])
    {
        return None;
    }
    let (use_literal_counts, [(literal_counts, _), (path_counts, counts_at)]) =
        choose(shape, counted_row, retained_at)?;
    let [setup, restoring] = binary(shape, use_literal_counts, Op::BoolOr, retained_at)?;
    if restoring != restored
        || binary(shape, setup, Op::BoolOr, retained_at) != Some([control.seed, control.pricing])
    {
        return None;
    }
    let literal_counts = shape.lane(carrier, literal_counts)?;
    let (count_terminal_write, [before, _, selector]) = call(
        shape,
        path_counts,
        Primitive::MatrixIndexedReplace,
        counts_at,
    )?;
    let (increment, operands) = shape.primitive(selector, Op::U64WrappingAdd)?;
    let &[zero_based, one] = operands else { return None };
    let sentinel = shape.u64(zero_based)?;
    if !shape.definition_precedes(increment, count_terminal_write)
        || sentinel <= u64::from(u8::MAX) || shape.u64(one)? != 1
    {
        return None;
    }
    let (count_scope, path_tally) = child(shape, &resolve, id, before, count_terminal_write)?;
    let source_nodes = *shape
        .pack(path_tally.seed(), path_tally.initialize())?
        .first()?;
    if shape.data_projection(source_nodes) != Some((path, ord))
        || !returns_current(shape, path_tally, 4)
    {
        return None;
    }

    let deferred = deferred_reuse(shape, control, reuse, latch);
    let same = deferred.map_or(reuse, |(same, _)| same);
    let (force_build, [(no_reuse, _), (reused_if, use_at)]) = choose(shape, same, latch)?;
    let [(is_fixed_price, _), (verified_previous, verify_at)] =
        pick(shape, reused_if, control.pricing, use_at)?;
    let (previous_valid, [(equal, equal_at), (not_valid, _)]) =
        choose(shape, verified_previous, verify_at)?;
    let valid_lane = shape.lane(carrier, previous_valid)? as usize;
    let (reuse_comparison_scope, comparison) = child(shape, &resolve, id, equal, equal_at)?;
    let &[compared, old_counts, first_symbol, last_symbol] =
        shape.pack(comparison.seed(), comparison.initialize())?
    else {
        return None;
    };
    let alphabet = shape.u64(last_symbol)?;
    let next_valid = *next.get(valid_lane)?;
    let initializes_before_reuse = match deferred {
        None => shape.boolean(is_fixed_price) == Some(true) && next_valid == control.optimizing,
        Some((_, dominated)) => {
            // A skipped seed always proceeds to the pricing visit. A skipped
            // pricing visit starts optimization, but its placeholders cannot
            // be reused because the next validity lane is false.
            shape.boolean(is_fixed_price) == Some(false)
                && binary(shape, next_valid, Op::BoolAnd, latch).is_some_and(|[active, priced]| {
                    active == control.optimizing
                        && not_input(shape, priced, latch) == Some(dominated)
                })
        }
    };
    if binary(shape, force_build, Op::BoolOr, latch) != Some([control.seed, restored])
        || shape.boolean(no_reuse) != Some(false)
        || !initializes_before_reuse
        || shape.boolean(not_valid) != Some(false)
        || shape.boolean(*seed.get(valid_lane)?) != Some(false)
        || compared != counted_row
        || shape.u64(first_symbol) != Some(0)
        || sentinel >= alphabet
    {
        return None;
    }

    let member = |frame, field| {
        row_lanes(CompactPortKind::U32Row).find_map(|(lane, update)| {
            (shape.data_projection(update) == Some((frame, field))).then_some(lane)
        })
    };
    let counted = member(tallied, 0)?;
    let code = member(tallied, 1)?;
    let header_lanes = [
        member(precode, 0)?,
        member(precode, 1)?,
        member(precode, 2)?,
    ];
    if shape.lane(carrier, *tally.get(1)?) != Some(code)
        || header_lanes.iter().enumerate().any(|(field, lane)| {
            header
                .get(field)
                .and_then(|&value| shape.lane(carrier, value))
                != Some(*lane)
        })
        || seed.get(counted as usize)? != seed.get(literal_counts as usize)?
        || !shape.invariant_lane(tail, literal_counts)
        || shape.lane(carrier, old_counts) != Some(counted)
    {
        return None;
    }

    let changed = [
        nodes,
        model,
        saved,
        counted,
        code,
        header_lanes[0],
        header_lanes[1],
        header_lanes[2],
    ];
    let mut invariants = Vec::new();
    for (lane, &entry) in seed.iter().enumerate() {
        let Some(kind) = scan_rows::kind(shape, entry) else {
            continue;
        };
        let lane = lane as u32;
        let update = *next.get(lane as usize)?;
        if scan_rows::kind(shape, update) != Some(kind) {
            return None;
        }
        if !changed.contains(&lane) {
            if !shape.invariant_lane(tail, lane) {
                return None;
            }
            invariants.push(lane);
        }
    }
    Some(Rows {
        invariants,
        nodes,
        initialized_nodes,
        prefix: NodePrefix { row, clear, before_clear, elements },
        path_scope,
        model,
        saved,
        price_elements,
        fixed_model,
        updated_model,
        initialized_model,
        counted,
        literal_counts,
        count_scope,
        count_terminal_write,
        sentinel,
        alphabet,
        code,
        header: header_lanes,
        code_scope,
        reuse_comparison_scope,
        current_model,
        tallied,
        precode,
        path_frame: path,
        path_field: ord,
        keeps_path: path_kept,
    })
}

/// Certify skipped setup => visit => eligible. A single guard witnesses
/// both implications. For (g && a) || (g && b), either arm requires g
/// and the entire first arm suffices to force the visit. Never accept a
/// predicate merely because it shares a subexpression with one arm.
fn split_guard<T: Copy + Eq>(
    visit: T,
    disjunction: Option<[T; 2]>,
    conjunction: impl Fn(T) -> Option<[T; 2]>,
) -> Option<(T, T)> {
    let Some([skip, other]) = disjunction else {
        return Some((visit, visit));
    };
    let [gate, _] = conjunction(skip)?;
    conjunction(other)?.contains(&gate).then_some((gate, skip))
}

fn deferred_reuse(
    shape: &Shape<'_, '_>,
    control: &Control,
    reuse: Value,
    at: Site,
) -> Option<(Value, Value)> {
    let [prior_or_seed, dominated] = binary(shape, reuse, Op::BoolOr, at)?;
    let [same, deferred] = binary(shape, prior_or_seed, Op::BoolOr, at)?;
    if deferred != control.deferred_seed {
        return None;
    }
    let [(bound, checked_at), (cold, _)] = pick(shape, dominated, control.pricing, at)?;
    binary(shape, bound, Op::U64Ge, checked_at)?;
    (shape.boolean(cold) == Some(false)).then_some((same, dominated))
}


fn returns_current(shape: &Shape<'_, '_>, tail: &Tail, lane: u32) -> bool {
    let value = shape.packed_source(tail.returned(), tail.finish());
    shape.lane(tail.carrier(), value) == Some(lane)
}

fn child<'p>(
    shape: &Shape<'_, 'p>,
    resolve: &Resolver<'_, 'p>,
    parent: u32,
    value: Value,
    at: Site,
) -> Option<(u32, &'p Tail)> {
    let from = resolve.resolve(Place::value(value, at));
    let &(id, tail) = resolve.tails.get(&from.value.get())?;
    (from.fields.is_empty()
        && tail.parent() == Some(parent)
        && shape.definition_precedes(tail.exit(), from.at))
    .then_some((id, tail))
}

pub(super) fn call<const N: usize>(
    shape: &Shape<'_, '_>,
    value: Value,
    operation: Primitive,
    at: Site,
) -> Option<(Site, [Value; N])> {
    let site = shape.site(value)?;
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = shape.action(site)
    else {
        return None;
    };
    if *output != value || template.primitive() != operation || !shape.definition_precedes(site, at)
    {
        return None;
    }
    Some((site, operands.as_ref().try_into().ok()?))
}

fn const_row_len(shape: &Shape<'_, '_>, value: Value, kind: CompactPortKind) -> Option<usize> {
    if scan_rows::kind(shape, value) != Some(kind) {
        return None;
    }
    let constant = shape
        .plan()
        .constants()
        .iter()
        .find(|constant| value == constant.value())?;
    let mech_core::ValueData::Matrix(row) = constant.constant().data() else {
        return None;
    };
    Some(row.elements().len())
}

#[cfg(test)]
mod guard_tests {
    use super::split_guard;

    #[test]
    fn a_skipped_seed_must_force_a_bounded_visit() {
        let and = |arm| match arm {
            1 => Some([10, 11]),
            2 => Some([12, 10]),
            3 => Some([12, 13]),
            _ => None,
        };
        assert_eq!(split_guard(1, None, and), Some((1, 1)));
        assert_eq!(split_guard(4, Some([1, 2]), and), Some((10, 1)));
        for arms in [[1, 3], [1, 4], [4, 1]] {
            assert_eq!(split_guard(4, Some(arms), and), None);
        }
    }
}
