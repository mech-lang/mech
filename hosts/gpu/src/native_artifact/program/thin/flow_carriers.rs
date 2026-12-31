//! Preserve word buffers across tail edges using two private banks.
//! Incoming lanes can borrow the active bank until the next state is complete.
use super::lifetime::BufferKind;
use super::{
    Flow, Helper, Id, IntCC, Loop, P, Producer, Result, S, Scope, Value, backend, flat_buffer, lines,
    set_buffer, shapes, types, width,
};
use cranelift_codegen::ir::InstBuilder;
use cranelift_frontend::{FunctionBuilder, Variable};
use std::collections::{BTreeMap, BTreeSet};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeProgramFacts,
    NativeScalarKind, NativeStructuralObservation as Observation, NativeStructuralStep as Step,
};

#[derive(Clone, Copy)]
struct Tag {
    lane: usize,
    ordinal: i64,
}

#[derive(Clone)]
struct Lane {
    index: usize,
    kind: BufferKind,
    active: Vec<Vec<Tag>>,
    banks: [Value; 2],
    rotates: bool,
    reverse: Option<Id>,
}

#[derive(Clone, Copy)]
pub(super) struct RotatingBuffer {
    pub(super) phase: Variable,
    pub(super) banks: [Value; 2],
}

#[derive(Clone)]
pub(super) struct Storage {
    phase: Option<Variable>,
    lanes: Vec<Lane>,
}

pub(super) fn uncopy(facts: &NativeProgramFacts<'_>, mut value: Id) -> Option<Id> {
    let mut seen = BTreeSet::new();
    while seen.insert(value.get()) {
        let [definition] = facts.definition_sites(value.get()).ok()? else { return None };
        let Some(site) = definition.site() else { return Some(value) };
        if let Action::Scalar(Scalar::Copy { source, .. }) =
            facts.plan().blocks()[site as usize].action()
        {
            value = *source;
        } else {
            return Some(value);
        }
    }
    None
}

pub(super) fn unchanged_field(facts: &NativeProgramFacts<'_>, carrier: Id, field: usize, argument: Id) -> bool {
    let Some(value) = uncopy(facts, argument) else { return false };
    let Ok([definition]) = facts.definition_sites(value.get()) else { return false };
    let Some(site) = definition.site() else { return false };
    matches!(facts.plan().blocks()[site as usize].action(),
        Action::Structural { source, path, observation: Observation::U64 | Observation::CanonicalValue, .. }
        if *source == carrier && matches!(path.as_ref(), [Step::TupleItem { ordinal }] if *ordinal as usize == field))
}

fn next_packs(facts: &NativeProgramFacts<'_>, next: Id) -> Option<Vec<Vec<Id>>> {
    let mut pending = vec![next];
    let mut visited = BTreeSet::new();
    let mut packs = Vec::new();
    while let Some(value) = pending.pop() {
        if !visited.insert(value.get()) {
            return None;
        }
        let definitions = facts.definition_sites(value.get()).ok()?;
        if definitions.is_empty() {
            return None;
        }
        for definition in definitions {
            match facts.plan().blocks()[definition.site()? as usize].action() {
                Action::Scalar(Scalar::Copy { source, .. }) => pending.push(*source),
                Action::LibraryCall { template, operands, .. }
                    if matches!(template.primitive(), super::P::CompositePack(_)) =>
                {
                    packs.push(operands.to_vec());
                }
                _ => return None,
            }
        }
    }
    (!packs.is_empty()).then_some(packs)
}

fn immutable_lanes(body: &S) -> bool {
    match body {
        S::Matrix { .. } => flat_buffer(body),
        S::Tuple(fields) => fields.iter().all(immutable_lanes),
        _ => NativeScalarKind::from_schema_body(body).is_some(),
    }
}

/// A field passed unchanged on every backedge keeps its initial words.
/// A matrix handle borrowed from the seed only needs to live for this loop.
pub(super) fn invariant_lanes(facts: &NativeProgramFacts<'_>) -> Vec<Vec<usize>> {
    let plan = facts.plan();
    plan.iterations().iter().map(|iteration| {
        let Loop::Tail(tail) = iteration else { return Vec::new() };
        let body = plan.values()[tail.carrier().get() as usize].definition().body();
        let S::Tuple(fields) = body else { return Vec::new() };
        let Some(packs) = next_packs(facts, tail.next()) else { return Vec::new() };
        if packs.iter().any(|operands| operands.len() != fields.len()) {
            return Vec::new();
        }
        let mut lanes = Vec::new();
        let mut offset = 0;
        for (index, field) in fields.iter().enumerate() {
            let Ok(words) = width(field) else { return Vec::new() };
            if immutable_lanes(field) && packs.iter().all(|operands| {
                unchanged_field(facts, tail.carrier(), index, operands[index])
            }) {
                lanes.extend(offset..offset + words);
            }
            offset += words;
        }
        lanes
    }).collect()
}

/// Reuse the pointer and extent of an unchanged word row inside a tail.
pub(super) struct WordViews {
    rows: Vec<Option<(Variable, Variable)>>,
    fields: Vec<BTreeMap<usize, (Variable, Variable)>>,
}

impl WordViews {
    pub(super) fn derive(
        facts: &NativeProgramFacts<'_>,
        invariants: &[Vec<usize>],
        builder: &mut FunctionBuilder<'_>,
    ) -> Self {
        let plan = facts.plan();
        let mut views = Self {
            rows: vec![None; plan.values().len()],
            fields: vec![BTreeMap::new(); plan.iterations().len()],
        };
        for block in plan.blocks() {
            let Action::LibraryCall { template, operands, .. } = block.action() else { continue };
            if !matches!(template.primitive(), P::MatrixScalarAccess | P::SequenceLength) {
                continue;
            }
            let Some(&row) = operands.first() else { continue };
            let kind = plan.values()[row.get() as usize].definition().body();
            // Store the extent in words for all lanes. Tuple readers divide
            // it by the checked cell stride when forming the logical length.
            if !super::wide::is_direct_word_vector(kind)
                && !super::aggregate_buffer(kind)
            {
                continue;
            }
            let Some((owner, lane)) = invariant_word_source(facts, invariants, row) else {
                continue;
            };
            if !facts.lexical_ancestor(Some(owner as u32), block.iteration()) {
                continue;
            }
            let field = views.fields[owner].entry(lane).or_insert_with(|| {
                (builder.declare_var(types::I64), builder.declare_var(types::I64))
            });
            views.rows[row.get() as usize] = Some(*field);
        }
        views
    }

    pub(super) fn view(&self, row: Id) -> Option<(Variable, Variable)> {
        self.rows[row.get() as usize]
    }
}

/// Borrow an ancestor's word row for one visit to a collection or tail loop.
/// Neither a root definition nor an ancestor can reset its storage during
/// this visit. Private indexed writes preserve the backing address and length.
pub(super) fn stable_word_source(plan: &super::Plan, iteration: u32, source: Id) -> bool {
    let owner = match plan.value_scopes()[source.get() as usize] {
        Scope::Immutable { iteration: None } => return true,
        Scope::Immutable { iteration: Some(owner) } | Scope::Carrier { iteration: owner } => owner,
    };
    let mut parent = plan.iterations()[iteration as usize].as_ref().parent();
    while let Some(ancestor) = parent {
        if ancestor == owner {
            return true;
        }
        parent = plan.iterations()[ancestor as usize].as_ref().parent();
    }
    false
}

fn all_paths_copy(facts: &NativeProgramFacts<'_>, source: Id, initialize: u32) -> bool {
    let plan = facts.plan();
    if !matches!(plan.value_scopes()[source.get() as usize], Scope::Immutable { .. }) {
        return false;
    }
    let Ok(definitions) = facts.definition_sites(source.get()) else { return false };
    let mut copies = BTreeSet::new();
    for definition in definitions {
        let Some(site) = definition.site() else { return false };
        if !matches!(plan.blocks()[site as usize].action(),
            Action::Scalar(Scalar::Copy { output, .. }) if *output == source)
        {
            return false;
        }
        copies.insert(site);
    }
    let mut pending = vec![initialize];
    let mut seen = BTreeSet::new();
    while let Some(site) = pending.pop() {
        if copies.contains(&site) || !seen.insert(site) { continue; }
        if site == plan.entry() { return false; }
        let Ok(previous) = facts.predecessors(site) else { return false };
        if previous.is_empty() { return false; }
        pending.extend_from_slice(previous);
    }
    true
}

pub(super) struct CollectionWordViews {
    reads: Vec<Option<(Variable, Variable)>>,
    initializers: Vec<BTreeMap<u32, (Id, Variable, Variable)>>,
}

impl CollectionWordViews {
    pub(super) fn derive(
        facts: &NativeProgramFacts<'_>,
        builder: &mut FunctionBuilder<'_>,
    ) -> Self {
        let plan = facts.plan();
        let mut views = Self {
            reads: vec![None; plan.values().len()],
            initializers: vec![BTreeMap::new(); plan.iterations().len()],
        };
        for block in plan.blocks() {
            let Action::LibraryCall { template, operands, output } = block.action() else { continue };
            let Some(iteration) = block.iteration() else { continue };
            let initialize = match &plan.iterations()[iteration as usize] {
                Loop::Collection(generator) => generator.initialize(),
                Loop::Tail(tail) => tail.initialize(),
                Loop::Iteration(_) => continue,
            };
            let [source, _] = operands.as_ref() else { continue };
            if template.primitive() != P::MatrixScalarAccess
                || !super::wide::is_direct_word_vector(template.inputs()[0].body())
                || !stable_word_source(plan, iteration, *source)
                || !matches!(facts.definition_sites(output.get()), Ok([_]))
            {
                continue;
            }
            let Ok(definitions) = facts.definition_sites(source.get()) else { continue };
            let mut published = definitions.iter().filter(|site| site.role() != Producer::CollectionBuilder);
            let Some(definition) = published.next() else { continue };
            // A view is acquired before the first iteration, so the source
            // must have been published on every entry path into the loop.
            if published.next().is_some() {
                // A branch may publish the same immutable binding from
                // multiple arms. Require a copy on every incoming path.
                if !all_paths_copy(facts, *source, initialize) {
                    continue;
                }
            } else if definition.site().is_some_and(|site|
                facts.strictly_dominates(site, initialize) != Ok(true))
            {
                continue;
            }
            let view = views.initializers[iteration as usize].entry(source.get()).or_insert_with(|| {
                (*source, builder.declare_var(types::I64), builder.declare_var(types::I64))
            });
            views.reads[output.get() as usize] = Some((view.1, view.2));
        }
        // Share only an existing scalar projection. A length-only row
        // may have been replaced by a scalar with no backing allocation.
        for block in plan.blocks() {
            let Action::LibraryCall { template, operands, output } = block.action() else { continue };
            let [source] = operands.as_ref() else { continue };
            let Some(iteration) = block.iteration() else { continue };
            if template.primitive() == P::SequenceLength
                && matches!(facts.definition_sites(output.get()), Ok([_]))
                && let Some(&(_, pointer, length)) = views.initializers[iteration as usize].get(&source.get())
            {
                views.reads[output.get() as usize] = Some((pointer, length));
            }
        }
        views
    }

    pub(super) fn read(&self, output: Id) -> Option<(Variable, Variable)> {
        self.reads[output.get() as usize]
    }
}

impl Flow<'_, '_, '_> {
    pub(super) fn start_collection_word_views(&mut self, iteration: u32) -> Result<()> {
        for (source, pointer, length) in
            self.collection_word_views.initializers[iteration as usize].clone().into_values()
        {
            let index = source.get() as usize;
            // These representations already provide direct access, or have
            // no ordinary word buffer to borrow.
            if self.first_elements[index].is_some()
                || self.private_rows.has_view(source)
                || self.invariant_word_views.view(source).is_some()
                || self.stable_word_views[index].is_some()
            {
                continue;
            }
            let handle = self.word(source)?;
            let extent = self.body.raw(Helper::Length, &[handle])?;
            let data = self.body.handle(Helper::Data, &[handle])?;
            self.body.b.def_var(pointer, data);
            self.body.b.def_var(length, extent);
        }
        Ok(())
    }
}

fn invariant_word_source(
    facts: &NativeProgramFacts<'_>,
    invariants: &[Vec<usize>],
    mut value: Id,
) -> Option<(usize, usize)> {
    let plan = facts.plan();
    let mut lane = 0;
    let mut seen = BTreeSet::new();
    while seen.insert(value.get()) {
        if let Scope::Carrier { iteration } = plan.value_scopes()[value.get() as usize] {
            let owner = iteration as usize;
            return invariants[owner].contains(&lane).then_some((owner, lane));
        }
        let [definition] = facts.definition_sites(value.get()).ok()? else { return None };
        match plan.blocks()[definition.site()? as usize].action() {
            Action::Scalar(Scalar::Copy { source, .. }) => value = *source,
            Action::Structural { source, path, observation: Observation::CanonicalValue, .. } => {
                let mut field = plan.values()[source.get() as usize].definition().body();
                for step in path {
                    let (Step::TupleItem { ordinal }, S::Tuple(items)) = (step, field) else {
                        return None;
                    };
                    let ordinal = *ordinal as usize;
                    field = items.get(ordinal)?;
                    for before in &items[..ordinal] {
                        lane = lane.checked_add(width(before).ok()?)?;
                    }
                }
                value = *source;
            }
            Action::LibraryCall { template, operands, .. }
                if matches!(template.primitive(), P::CompositePack(_)) =>
            {
                (value, lane) = packed_operand(facts, operands, lane)?;
            }
            _ => return None,
        }
    }
    None
}

fn packed_operand(facts: &NativeProgramFacts<'_>, operands: &[Id], mut lane: usize) -> Option<(Id, usize)> {
    for &operand in operands {
        let size = width(facts.plan().values()[operand.get() as usize].definition().body()).ok()?;
        if lane < size {
            return Some((operand, lane));
        }
        lane -= size;
    }
    None
}

/// Recover the initial row of an explicit tail parameter. A carrier is
/// interchangeable with its seed only inside the loop, and only when every
/// backedge forwards the exact same field. The seed operand must be the
/// complete row, never a word inside a wider composite.
pub(super) fn invariant_seed_row(
    facts: &NativeProgramFacts<'_>,
    invariants: &[Vec<usize>],
    row: Id,
    scope: Option<u32>,
) -> Option<Id> {
    let plan = facts.plan();
    let (owner, lane) = invariant_word_source(facts, invariants, row)?;
    let Loop::Tail(tail) = &plan.iterations()[owner] else { return None };
    if !facts.lexical_ancestor(Some(owner as u32), scope) {
        return None;
    }
    let schema = |id: Id| plan.values()[id.get() as usize].definition().body();
    let S::Tuple(fields) = schema(tail.carrier()) else { return None };
    let seed = super::layer_search::seed_operands(facts, tail, fields.len())?;
    let (input, offset) = packed_operand(facts, seed, lane)?;
    (offset == 0 && schema(input) == schema(row) && width(schema(row)).ok()? == 1)
        .then_some(input)
}

/// A vector fold or tail call can return a freshly concatenated row
/// directly in its next bank. The only other legal update keeps that same
/// field. Invariant rows and scalars cannot retain a previous output bank.
fn rotating_row(
    facts: &NativeProgramFacts<'_>, iteration: u32, fields: &[S], carrier: Id, next: Id,
) -> Option<Vec<Option<Id>>> {
    let plan = facts.plan();
    let packs = next_packs(facts, next)?;
    if packs.iter().any(|pack| pack.len() != fields.len()) {
        return None;
    }
    let mut producer = None;
    for (index, field) in fields.iter().enumerate() {
        if NativeScalarKind::from_schema_body(field).is_some() {
            continue;
        }
        if !super::buffered(field) || width(field).ok()? != 1 {
            return None;
        }
        for pack in &packs {
            let argument = pack[index];
            if unchanged_field(facts, carrier, index, argument) {
                continue;
            }
            let source = uncopy(facts, argument)?;
            if plan.value_scopes()[source.get() as usize] != (Scope::Immutable { iteration: Some(iteration) }) {
                return None;
            }
            let [definition] = facts.definition_sites(source.get()).ok()? else { return None };
            let Action::LibraryCall { template, operands, .. } = plan.blocks()[definition.site()? as usize].action()
            else { return None };
            if !super::library::word_vector_concat(template)
                || super::library::fixed_vector_lanes(plan, template, operands).is_some()
                || producer.is_some_and(|prior| prior != (index, source))
            {
                return None;
            }
            producer = Some((index, source));
        }
    }
    let (index, source) = producer?;
    let mut sources = vec![None; fields.len()];
    sources[index] = Some(source);
    Some(sources)
}

/// Every rotating field must be replaced by a local set on every backedge.
/// All other set fields still have private copies. Restricting the carrier
/// to flat sets and scalars keeps a retired bank from escaping through a
/// retained aggregate or matrix alias.
pub(super) fn rotating_sources(facts: &NativeProgramFacts<'_>, iteration: u32) -> Vec<Option<Id>> {
    let plan = facts.plan();
    let Loop::Tail(tail) = &plan.iterations()[iteration as usize] else { return Vec::new() };
    let S::Tuple(fields) = plan.values()[tail.carrier().get() as usize].definition().body()
    else { return Vec::new() };
    if !fields.iter().all(|field| set_buffer(field) || NativeScalarKind::from_schema_body(field).is_some()) {
        return rotating_row(facts, iteration, fields, tail.carrier(), tail.next()).unwrap_or_default();
    }
    let Some(packs) = next_packs(facts, tail.next()) else { return Vec::new() };
    let [arguments] = packs.as_slice() else { return Vec::new() };
    if fields.len() != arguments.len() {
        return Vec::new();
    }
    fields.iter().zip(arguments).map(|(field, &argument)| {
        if !set_buffer(field) { return None; }
        let source = uncopy(facts, argument)?;
        if plan.value_scopes()[source.get() as usize] != (Scope::Immutable { iteration: Some(iteration) }) {
            return None;
        }
        let definitions = facts.definition_sites(source.get()).ok()?;
        let mut values = definitions.iter().filter(|definition| definition.role() != Producer::CollectionBuilder);
        let definition = values.next()?;
        if values.next().is_some() { return None; }
        let site = definition.site()?;
        let fresh = definition.role() == Producer::MaterializedCollection
            || matches!(plan.blocks()[site as usize].action(),
                Action::LibraryCall { template, .. } if matches!(template.primitive(), P::SetDifference));
        (fresh && facts.strictly_dominates(site, tail.latch()) == Ok(true)).then_some(source)
    }).collect()
}

fn buffer_lanes(
    shape: &S,
    offset: usize,
    kinds: [bool; 2],
    tags: &mut Vec<Tag>,
    lanes: &mut BTreeMap<(usize, BufferKind), Vec<Vec<Tag>>>,
) -> Result<()> {
    match shape {
        body if kinds[0] && flat_buffer(body) => {
            if matches!(body, S::Matrix { element, .. } if BufferKind::Words.carries_buffer(element))
            {
                return Err(backend("thin carrier cannot retain nested word buffers"));
            }
            lanes
                .entry((offset, BufferKind::Words))
                .or_default()
                .push(tags.clone());
        }
        body if kinds[1] && (body == &S::String || lines(body)) => {
            lanes
                .entry((offset, BufferKind::Text))
                .or_default()
                .push(tags.clone());
        }
        S::Tuple(items) => {
            let mut next = offset;
            for item in items {
                buffer_lanes(item, next, kinds, tags, lanes)?;
                next += width(item)?;
            }
        }
        S::Option(payload) => {
            tags.push(Tag { lane: offset, ordinal: 1 });
            buffer_lanes(payload, offset + 1, kinds, tags, lanes)?;
            tags.pop();
        }
        S::Enum { variants, .. } => {
            for (ordinal, variant) in variants.iter().enumerate() {
                let Some(payload) = &variant.payload else {
                    continue;
                };
                let tagged = variants.len() > 1;
                if tagged {
                    tags.push(Tag {
                        lane: offset,
                        ordinal: ordinal as i64,
                    });
                }
                buffer_lanes(payload, offset + 1, kinds, tags, lanes)?;
                if tagged {
                    tags.pop();
                }
            }
        }
        _ => {}
    }
    Ok(())
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_owned_carriers(
        &mut self,
        words: Vec<bool>,
        text: Vec<bool>,
    ) -> Result<()> {
        let facts = self.facts;
        for (index, (words, text)) in words.into_iter().zip(text).enumerate() {
            let Loop::Tail(tail) = &self.plan.iterations()[index] else {
                if words || text {
                    return Err(backend("thin word storage needs a tail carrier"));
                }
                continue;
            };
            let append = self.reverse_text.tail_buffer(index);
            let text = text || append.is_some();
            if !words && !text {
                continue;
            }
            let mut fields = BTreeMap::new();
            buffer_lanes(
                self.schema(tail.carrier()).body(),
                0,
                [words, text],
                &mut Vec::new(),
                &mut fields,
            )?;
            fields.retain(|&(lane, kind), _| {
                kind != BufferKind::Words
                    || !(self.private_rows.owns_lane(index, lane)
                        || self.seen_sets.owns_lane(index, lane)
                        || self.private_maps.owns_lane(index, lane)
                        || self.invariant_lanes[index].contains(&lane))
            });
            if fields.is_empty() {
                continue;
            }
            let sources = rotating_sources(facts, index as u32);
            let phase = append.is_none().then(|| self.body.b.declare_var(types::I64));
            let mut lanes = Vec::with_capacity(fields.len());
            for ((lane, kind), active) in fields {
                let in_place = append.filter(|_| lane == 0 && kind == BufferKind::Text);
                let owned = if in_place.is_some() { self.iconst(0) } else { self.reserve_carrier_buffer(kind)? };
                let producer = sources.get(lane).copied().flatten()
                    .and_then(|source| self.buffers[source.get() as usize])
                    .filter(|&handle| kind == BufferKind::Words
                        && self.can_rotate_buffer(handle, index as u32));
                let rotates = producer.is_some() || in_place.is_some();
                let scratch = if let Some(output) = in_place {
                    self.prepare_reverse_append(index as u32, output);
                    owned
                } else if let Some(handle) = producer {
                    let phase = phase.ok_or_else(|| backend("thin rotating carrier lacks a phase"))?;
                    let layout = RotatingBuffer { phase, banks: [owned, handle] };
                    for (value, buffer) in self.buffers.iter().enumerate() {
                        if *buffer == Some(handle) {
                            self.rotating_buffers[value] = Some(layout);
                        }
                    }
                    handle
                } else {
                    self.reserve_carrier_buffer(kind)?
                };
                lanes.push(Lane { index: lane, kind, active, banks: [owned, scratch], rotates, reverse: in_place });
            }
            self.carriers[index] = Some(Storage { phase, lanes });
        }
        Ok(())
    }

    fn can_rotate_buffer(&self, handle: Value, iteration: u32) -> bool {
        self.buffers.iter().enumerate().all(|(value, buffer)| {
            *buffer != Some(handle) || (self.rotating_buffers[value].is_none()
                && self.plan.value_scopes()[value] == (Scope::Immutable { iteration: Some(iteration) }))
        })
    }

    fn write_tail(&mut self, iteration: u32, to: Id, words: &[Value], backedge: bool) -> Result<()> {
        let invariant = &self.invariant_lanes[iteration as usize];
        if !backedge || invariant.is_empty() {
            return self.write(to, words);
        }
        if self.schema(to).body() == &super::F64 {
            // A scalar has only lane zero. This branch already established
            // that a nonempty invariant list skips it on each backedge.
            return Ok(());
        }
        let variables = self.lanes[to.get() as usize].variables()?;
        if words.len() != variables.len() {
            return Err(backend("thin control lane shape differs"));
        }
        for (lane, (&var, &word)) in variables.iter().zip(words).enumerate() {
            if !invariant.contains(&lane) {
                self.body.b.def_var(var, word);
            }
        }
        Ok(())
    }

    fn reserve_carrier_buffer(&mut self, kind: BufferKind) -> Result<Value> {
        match kind {
            BufferKind::Words => {
                let zero = self.iconst(0);
                self.body.handle(Helper::Zeroed, &[zero])
            }
            BufferKind::Text => self.reserve_text_buffer(),
        }
    }

    pub(super) fn transfer_carrier(
        &mut self,
        iteration: u32,
        from: Id,
        to: Id,
        backedge: bool,
    ) -> Result<()> {
        shapes::validate_move(self.schema(from).body(), self.schema(to).body())?;
        let input = self.get(from);
        let mut output = input.clone();
        if !backedge {
            self.initialize_private_rows(iteration, &mut output)?;
            self.seed_membership(iteration, &mut output)?;
            self.seed_private_maps(iteration, &mut output)?;
            for (lane, (pointer, length)) in self.invariant_word_views.fields[iteration as usize].clone() {
                let source = output[lane];
                let data = self.body.handle(Helper::Data, &[source])?;
                let extent = self.body.raw(Helper::Length, &[source])?;
                self.body.b.def_var(pointer, data);
                self.body.b.def_var(length, extent);
            }
        }
        let Some(storage) = self.carriers[iteration as usize].clone() else {
            return self.write_tail(iteration, to, &output, backedge);
        };
        let mut phase = storage.phase.map(|phase| {
            if backedge {
                let current = self.body.b.use_var(phase);
                self.body.b.ins().bxor_imm(current, 1)
            } else {
                self.iconst(0)
            }
        });
        for lane in storage.lanes {
            if backedge && lane.rotates {
                // A row may also pass through unchanged. Pick the next
                // writable bank from the actual result, not the trip count.
                // Set builders always advance in lockstep.
                if let S::Tuple(fields) = self.schema(to).body()
                    && fields.get(lane.index).is_some_and(super::buffered)
                {
                    let second = self.body.b.ins().icmp(IntCC::Equal, input[lane.index], lane.banks[1]);
                    phase = Some(self.body.b.ins().uextend(types::I64, second));
                }
                continue;
            }
            if backedge && lane.kind == BufferKind::Words && lane.active.iter().any(Vec::is_empty) {
                // Each plain word lane owns its two banks. Keep a word
                // buffer passed through unchanged, and select the other
                // bank from the actual retained handle when it changes.
                let current = self.get(to)[lane.index];
                output[lane.index] =
                    self.transfer_word_lane(current, input[lane.index], lane.banks)?;
                continue;
            }
            let target = if backedge {
                let phase = phase.ok_or_else(|| backend("thin carrier copy lacks a phase"))?;
                self.body.b.ins().select(phase, lane.banks[1], lane.banks[0])
            } else {
                lane.banks[0]
            };
            let width = match lane.kind {
                BufferKind::Words => 1,
                BufferKind::Text => 3,
            };
            let span = lane.index..lane.index + width;
            let source = &input[span.clone()];
            let stored = if let Some(reverse) = lane.reverse {
                let target = self.seed_reverse_append(reverse, source)?;
                vec![target, self.iconst(0), source[2]]
            } else if lane.active.iter().any(Vec::is_empty) {
                self.copy_carrier_buffer(lane.kind, target, source)?
            } else {
                let mut active = self.body.b.ins().iconst(types::I8, 0);
                for tags in lane.active {
                    let mut matches = self.body.b.ins().iconst(types::I8, 1);
                    for tag in tags {
                        let equal =
                            self.body
                                .b
                                .ins()
                                .icmp_imm(IntCC::Equal, input[tag.lane], tag.ordinal);
                        matches = self.body.b.ins().band(matches, equal);
                    }
                    active = self.body.b.ins().bor(active, matches);
                }
                let copy = self.body.b.create_block();
                let done = self.body.b.create_block();
                for _ in 0..width {
                    self.body.b.append_block_param(done, types::I64);
                }
                let previous = output[span.clone()]
                    .iter()
                    .copied()
                    .map(Into::into)
                    .collect::<Vec<_>>();
                self.body.b.ins().brif(active, copy, &[], done, &previous);
                self.body.b.switch_to_block(copy);
                let copied = self.copy_carrier_buffer(lane.kind, target, source)?;
                let arguments = copied.into_iter().map(Into::into).collect::<Vec<_>>();
                self.body.b.ins().jump(done, &arguments);
                self.body.b.switch_to_block(done);
                self.body.b.block_params(done).to_vec()
            };
            output[span].copy_from_slice(&stored);
        }
        if let (Some(variable), Some(phase)) = (storage.phase, phase) {
            self.body.b.def_var(variable, phase);
        }
        self.write_tail(iteration, to, &output, backedge)
    }

    fn transfer_word_lane(&mut self, current: Value, source: Value, banks: [Value; 2]) -> Result<Value> {
        let first = self.body.b.ins().icmp(IntCC::Equal, current, banks[0]);
        let target = self.body.b.ins().select(first, banks[1], banks[0]);
        let unchanged = self.body.b.ins().icmp(IntCC::Equal, source, current);
        let in_target = self.body.b.ins().icmp(IntCC::Equal, source, target);
        let retained = self.body.b.ins().bor(unchanged, in_target);
        let copy = self.body.b.create_block();
        let done = self.body.b.create_block();
        let handle = self.body.b.append_block_param(done, types::I64);
        self.body.b.ins().brif(retained, done, &[source.into()], copy, &[]);
        self.body.b.switch_to_block(copy);
        let status = self.call("mech_thin_flow_copy_words", &[target, source])?;
        self.check_status(status);
        self.body.b.ins().jump(done, &[target.into()]);
        self.body.b.switch_to_block(done);
        Ok(handle)
    }

    fn copy_carrier_buffer(
        &mut self,
        kind: BufferKind,
        target: Value,
        source: &[Value],
    ) -> Result<Vec<Value>> {
        match kind {
            BufferKind::Words => {
                let status = self.call("mech_thin_flow_copy_words", &[target, source[0]])?;
                self.check_status(status);
                Ok(vec![target])
            }
            BufferKind::Text if self.borrowed_root_text => {
                let retained = self.body.b.ins().icmp_imm(IntCC::Equal, source[0], -1);
                let copy = self.body.b.create_block();
                let done = self.body.b.create_block();
                for _ in 0..3 {
                    self.body.b.append_block_param(done, types::I64);
                }
                let unchanged = source.iter().copied().map(Into::into).collect::<Vec<_>>();
                self.body.b.ins().brif(retained, done, &unchanged, copy, &[]);
                self.body.b.switch_to_block(copy);
                let copied = self.copy_text_carrier(target, source)?;
                let copied = copied.into_iter().map(Into::into).collect::<Vec<_>>();
                self.body.b.ins().jump(done, &copied);
                self.body.b.switch_to_block(done);
                Ok(self.body.b.block_params(done).to_vec())
            }
            BufferKind::Text => self.copy_text_carrier(target, source),
        }
    }

    fn copy_text_carrier(&mut self, target: Value, source: &[Value]) -> Result<Vec<Value>> {
        let status = self.call(
            "mech_thin_flow_copy_text",
            &[target, source[0], source[1], source[2]],
        )?;
        self.check_status(status);
        let tag = self.iconst(super::text_rows::MATERIALIZED);
        let zero = self.iconst(0);
        let materialized = self.body.b.ins().icmp(IntCC::Equal, source[1], tag);
        let start = self.body.b.ins().select(materialized, tag, zero);
        Ok(vec![target, start, source[2]])
    }
}
