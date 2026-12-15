//! An indexed replacement may reuse a private row after the old version's last use.
//! Read-only tails borrow the current backing store. A writing tail reuses a
//! uniquely owned seed or starts with a copy. Nested writing tails must return
//! the version that the enclosing loop will use next.
use super::{
    D, Flow, Helper, Id, IntCC, Loop, P, Plan, Result, S, Scope, U64, Value, types, width,
};
use cranelift_codegen::ir::InstBuilder;
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeProgramFacts,
    NativeProgramProducerRole as Producer, NativeProgramReadRole as Read,
    NativeStructuralObservation as Observation,
    NativeStructuralStep as Step, NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Eq, PartialEq)]
enum Field {
    Row,
    Tuple(usize),
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Alias {
    version: Id,
    field: Field,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Extent {
    Exact(u64),
    Dynamic,
}

fn row_extent(body: &S) -> Option<Extent> {
    if !super::wide::is_flat_word_matrix(body, &U64) {
        return None;
    }
    let S::Matrix { dimensions, .. } = body else { return None };
    match dimensions.as_ref() {
        [D::Constant(1), D::Constant(length)] | [D::Constant(length), D::Constant(1)] => {
            (*length <= mech_core::selector::PORTABLE_SELECTOR_INDEX_MAX)
                .then_some(Extent::Exact(*length))
        }
        _ => Some(Extent::Dynamic),
    }
}

pub(super) fn is_replace(template: &super::NativeProgramLibraryTemplate) -> bool {
    let [row, value, index] = template.inputs() else {
        return false;
    };
    template.primitive() == P::MatrixIndexedReplace
        && row == template.output()
        && super::wide::is_flat_word_matrix(row.body(), &U64)
        && value.body() == &U64
        && index.body() == &U64
}

struct Contract {
    lane: usize,
    extent: Extent,
    returned: Option<Field>,
    use_seed: bool,
    mutates: bool,
    rows: Vec<usize>,
    loans: Vec<(usize, usize)>,
    reused_cells: Vec<(Id, Id)>,
}

struct Proof<'a, 'p> {
    plan: &'p Plan,
    facts: &'a NativeProgramFacts<'p>,
    iteration: u32,
    extent: Extent,
    contracts: &'a BTreeMap<(usize, usize), Contract>,
    returned: Option<Field>,
    loans: Vec<(usize, usize)>,
    observes_cells: bool,
    mutates: bool,
    definitions: BTreeMap<u32, Vec<u32>>,
    aliases: BTreeMap<u32, Alias>,
    pending: Vec<Id>,
    reads: BTreeMap<u32, Id>,
    cells: BTreeMap<u32, (Id, Id)>,
    writes: BTreeMap<u32, Id>,
}

impl Proof<'_, '_> {
    fn body(&self, id: Id) -> &S {
        self.plan.values()[id.get() as usize].definition().body()
    }

    fn add(&mut self, id: Id, mut alias: Alias, site: u32) -> Option<()> {
        if self.plan.value_scopes()[id.get() as usize]
            != (Scope::Immutable {
                iteration: Some(self.iteration),
            })
        {
            return None;
        }
        let definitions = self.facts.definition_sites(id.get()).ok()?;
        if !definitions
            .iter()
            .any(|definition| definition.site() == Some(site))
        {
            return None;
        }
        self.definitions.entry(id.get()).or_default().push(site);
        if definitions.len() > 1 {
            // Every incoming definition must be a known alias of this same
            // private row. The path then joins under one logical version.
            alias.version = id;
            self.writes.insert(site, id);
        }
        let row = match alias.field {
            Field::Row => self.body(id),
            Field::Tuple(field) => {
                let S::Tuple(items) = self.body(id) else {
                    return None;
                };
                items.get(field)?
            }
        };
        if row_extent(row) != Some(self.extent) {
            return None;
        }
        if let Some(old) = self.aliases.insert(id.get(), alias) {
            return (old == alias).then_some(());
        }
        self.pending.push(id);
        Some(())
    }

    fn read(&mut self, site: u32, version: Id) -> Option<()> {
        self.reads
            .insert(site, version)
            .is_none_or(|old| old == version)
            .then_some(())
    }

    fn follow(&mut self, tail: &NativeTailLoop, lane: usize) -> Option<()> {
        while let Some(id) = self.pending.pop() {
            let alias = self.aliases[&id.get()];
            for &role in self.facts.read_roles(id).ok()? {
                let site = match role {
                    Read::Action(site) if site == tail.exit() && id == tail.returned() => {
                        let Action::Scalar(Scalar::Copy { source, output }) =
                            self.plan.blocks()[site as usize].action()
                        else {
                            return None;
                        };
                        if *source != id || *output != tail.result() {
                            return None;
                        }
                        self.returned = Some(alias.field);
                        self.read(tail.finish(), alias.version)?;
                        continue;
                    }
                    Read::LoopReturned(owner)
                        if owner == self.iteration && id == tail.returned() =>
                    {
                        self.returned = Some(alias.field);
                        self.read(tail.finish(), alias.version)?;
                        continue;
                    }
                    Read::LoopSeed(child) if child != self.iteration => {
                        let Field::Tuple(field) = alias.field else {
                            return None;
                        };
                        let Loop::Tail(loop_) = self.plan.iterations().get(child as usize)? else {
                            return None;
                        };
                        let contract = self.contracts.get(&(child as usize, field))?;
                        if loop_.parent() != Some(self.iteration)
                            || contract.extent != self.extent
                            || loop_.seed() != id
                        {
                            return None;
                        }
                        self.read(loop_.initialize(), alias.version)?;
                        self.loans.push((child as usize, field));
                        self.observes_cells = true;
                        self.mutates |= contract.mutates;
                        let Some(returned) = contract.returned else {
                            if contract.mutates {
                                return None;
                            }
                            continue;
                        };
                        self.add(
                            loop_.result(),
                            Alias {
                                version: loop_.result(),
                                field: returned,
                            },
                            loop_.exit(),
                        )?;
                        self.writes.insert(loop_.exit(), loop_.result());
                        continue;
                    }
                    Read::Action(site) => site,
                    Read::LoopNext(owner)
                        if owner == self.iteration && alias.field == Field::Tuple(lane) =>
                    {
                        self.read(tail.latch(), alias.version)?;
                        continue;
                    }
                    _ => return None,
                };
                let block = &self.plan.blocks()[site as usize];
                if block.iteration() != Some(self.iteration) {
                    // Constant carrier fields can become direct captures in a
                    // child. A scalar read there still observes the enclosing
                    // version. Verify that version along the actual CFG path.
                    let mut owner = block.iteration()?;
                    loop {
                        owner = self.plan.iterations().get(owner as usize)?.as_ref().parent()?;
                        if owner == self.iteration {
                            break;
                        }
                    }
                    if alias.field != Field::Row
                        || !matches!(block.action(), Action::LibraryCall { template, operands, .. }
                            if operands.first() == Some(&id)
                                && matches!(template.primitive(), P::MatrixScalarAccess | P::SequenceLength))
                    {
                        return None;
                    }
                    // Indexed replacement preserves extent. A length read of
                    // an older version can use the same backing length.
                    if matches!(block.action(), Action::LibraryCall { template, .. }
                        if template.primitive() == P::MatrixScalarAccess)
                    {
                        self.read(site, alias.version)?;
                    }
                    self.observes_cells = true;
                    continue;
                }
                match block.action() {
                    Action::Scalar(Scalar::Copy { source, output }) if *source == id => {
                        self.add(*output, alias, site)?;
                    }
                    Action::Structural {
                        source,
                        path,
                        observation,
                        output,
                    } if *source == id => {
                        let Field::Tuple(field) = alias.field else {
                            return None;
                        };
                        let Step::TupleItem { ordinal } = *path.first()? else {
                            return None;
                        };
                        if ordinal as usize != field {
                            // Other tuple fields retain their own words when this row is updated.
                            continue;
                        }
                        if path.len() != 1 || *observation != Observation::CanonicalValue {
                            return None;
                        }
                        self.add(
                            *output,
                            Alias {
                                field: Field::Row,
                                ..alias
                            },
                            site,
                        )?;
                    }
                    Action::LibraryCall {
                        template,
                        operands,
                        output,
                    } if matches!(template.primitive(), P::CompositePack(_))
                        && alias.field == Field::Row =>
                    {
                        let mut fields = operands.iter().enumerate().filter(|(_, v)| **v == id);
                        let (field, _) = fields.next()?;
                        if fields.next().is_some() {
                            return None;
                        }
                        self.add(
                            *output,
                            Alias {
                                field: Field::Tuple(field),
                                ..alias
                            },
                            site,
                        )?;
                    }
                    Action::LibraryCall {
                        template,
                        operands,
                        output,
                    } if operands.first() == Some(&id) && alias.field == Field::Row => {
                        if is_replace(template) {
                            self.mutates = true;
                            self.add(
                                *output,
                                Alias {
                                    version: *output,
                                    field: Field::Row,
                                },
                                site,
                            )?;
                            self.writes.insert(site, *output);
                        } else {
                            self.observes_cells = true;
                            match template.primitive() {
                                P::SequenceLength => continue,
                                P::MatrixScalarAccess => {
                                    if let [_, index] = operands.as_ref()
                                        && self.body(*output) == &U64
                                        && let Ok([definition]) =
                                            self.facts.definition_sites(output.get())
                                        && definition.site() == Some(site)
                                    {
                                        self.cells.insert(site, (*index, *output));
                                    }
                                }
                                _ => return None,
                            }
                        }
                    }
                    _ => return None,
                }
                self.read(site, alias.version)?;
            }
        }
        Some(())
    }

    fn verify_visits(&self, tail: &NativeTailLoop) -> Option<Vec<(Id, Id)>> {
        if (!self.mutates && !self.observes_cells) || !self.reads.contains_key(&tail.latch()) {
            return None;
        }
        let mut seen = BTreeMap::new();
        let mut pending = vec![(tail.body(), tail.carrier())];
        while let Some((site, version)) = pending.pop() {
            if let Some(previous) = seen.insert(site, version) {
                if previous != version {
                    return None;
                }
                continue;
            }
            if site != tail.latch() && site != tail.finish() {
                let version = self.writes.get(&site).copied().unwrap_or(version);
                pending.extend(
                    self.facts
                        .successors(site)
                        .ok()?
                        .into_iter()
                        .flatten()
                        .map(|next| (next, version)),
                );
            }
        }
        // Each branch into an aggregate join supplies the version proved
        // above. A definition from an unrelated buffer would break the loan.
        for (&id, known) in &self.definitions {
            if self
                .facts
                .definition_sites(id)
                .ok()?
                .iter()
                .any(|definition| {
                    definition
                        .site()
                        .is_none_or(|site| !known.contains(&site) || !seen.contains_key(&site))
                })
            {
                return None;
            }
        }
        let mut reused = Vec::new();
        for (&site, &version) in &self.reads {
            if *seen.get(&site)? == version {
                continue;
            }
            // Keep the scalar that was loaded from this exact row version
            // and ordinal earlier in the same visit. A prior successful
            // check of that ordinal also covers this read.
            let &(ordinal, output) = self.cells.get(&site)?;
            let earlier = self.cells.iter().find_map(|(&producer, &(index, result))| {
                (index == ordinal
                    && seen.get(&producer) == Some(&version)
                    && self.reads.get(&producer) == Some(&version)
                    && self.precedes_in_visit(tail, producer, site) == Some(true))
                .then_some(result)
            })?;
            reused.push((output, earlier));
        }
        Some(reused)
    }

    fn precedes_in_visit(&self, tail: &NativeTailLoop, producer: u32, target: u32) -> Option<bool> {
        let mut visited = BTreeSet::new();
        let mut pending = vec![tail.body()];
        while let Some(site) = pending.pop() {
            if site == producer || site == tail.latch() || site == tail.finish()
                || !visited.insert(site)
            {
                continue;
            }
            if site == target {
                return Some(false);
            }
            pending.extend(self.facts.successors(site).ok()?.into_iter().flatten());
        }
        Some(true)
    }
}

#[derive(Clone, Copy)]
struct View {
    lane: usize,
    extent: Extent,
    pointer: Variable,
    length: Option<Variable>,
    borrowed: bool,
    use_seed: bool,
    mutates: bool,
    buffer: Option<Value>,
}

pub(super) struct Rows {
    views: Vec<View>,
    by_loop: Vec<Vec<usize>>,
    by_value: Vec<Option<usize>>,
    root_updates: Vec<bool>,
    local_returns: Vec<Id>,
    reused_cells: Vec<Option<Id>>,
}

impl Rows {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>, builder: &mut FunctionBuilder<'_>) -> Self {
        let plan = facts.plan();
        let mut rows = Self {
            views: Vec::new(),
            by_loop: vec![Vec::new(); plan.iterations().len()],
            by_value: vec![None; plan.values().len()],
            root_updates: vec![false; plan.values().len()],
            local_returns: Vec::new(),
            reused_cells: vec![None; plan.values().len()],
        };
        if !plan.blocks().iter().any(|block| {
            matches!(block.action(), Action::LibraryCall { template, .. }
                if is_replace(template) || template.primitive() == P::MatrixScalarAccess)
        }) {
            return rows;
        }
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            if !is_replace(template) {
                continue;
            }
            // Only consume an owning allocation in the same invocation.
            // Each intermediate version must die at the following write.
            // A shared seed, a captured outer row or a join requires a copy.
            let source = operands[0];
            if facts.read_roles(source).is_ok_and(|reads| reads == [Read::Action(site as u32)])
                && facts.definition_sites(source.get()).is_ok_and(|definitions| {
                    let mut published = definitions.iter()
                        .filter(|d| d.role() != Producer::CollectionBuilder);
                    let Some(d) = published.next() else { return false };
                    published.next().is_none()
                        && d.iteration() == block.iteration()
                        && (d.role() == Producer::MaterializedCollection
                            || rows.root_updates[source.get() as usize])
                })
            {
                rows.root_updates[output.get() as usize] = true;
            }
        }
        let mut contracts = BTreeMap::new();
        for (index, control) in plan.iterations().iter().enumerate().rev() {
            let Loop::Tail(tail) = control else { continue };
            let S::Tuple(fields) = plan.values()[tail.carrier().get() as usize]
                .definition()
                .body()
            else {
                continue;
            };
            let mut lane = 0;
            for (field, kind) in fields.iter().enumerate() {
                let physical = lane;
                let Ok(words) = width(kind) else { break };
                lane += words;
                let Some(extent) = row_extent(kind) else {
                    continue;
                };
                let mut proof = Proof {
                    plan,
                    facts,
                    iteration: index as u32,
                    extent,
                    contracts: &contracts,
                    returned: None,
                    loans: Vec::new(),
                    observes_cells: false,
                    mutates: false,
                    definitions: BTreeMap::new(),
                    aliases: BTreeMap::from([(
                        tail.carrier().get(),
                        Alias {
                            version: tail.carrier(),
                            field: Field::Tuple(field),
                        },
                    )]),
                    pending: vec![tail.carrier()],
                    reads: BTreeMap::new(),
                    cells: BTreeMap::new(),
                    writes: BTreeMap::new(),
                };
                if proof.follow(tail, field).is_none() {
                    continue;
                }
                let Some(reused_cells) = proof.verify_visits(tail) else {
                    continue;
                };
                let contract = Contract {
                    lane: physical,
                    extent,
                    returned: proof.returned,
                    use_seed: !proof.mutates || exclusive_seed(facts, tail, field, index),
                    mutates: proof.mutates,
                    loans: proof.loans,
                    reused_cells,
                    rows: proof
                        .aliases
                        .into_iter()
                        .filter_map(|(id, alias)| {
                            (alias.field == Field::Row).then_some(id as usize)
                        })
                        .collect(),
                };
                contracts.insert((index, field), contract);
            }
        }
        let mut assigned = BTreeSet::new();
        for (&key, contract) in &contracts {
            if assigned.contains(&key) {
                continue;
            }
            let pointer = builder.declare_var(types::I64);
            let length = (contract.extent == Extent::Dynamic).then(|| builder.declare_var(types::I64));
            let mut pending = vec![(key, contract, false)];
            while let Some((owner, contract, borrowed)) = pending.pop() {
                if !assigned.insert(owner) {
                    continue;
                }
                let view = rows.views.len();
                rows.views.push(View {
                    lane: contract.lane,
                    extent: contract.extent,
                    pointer,
                    length,
                    borrowed,
                    use_seed: contract.use_seed,
                    mutates: contract.mutates,
                    buffer: None,
                });
                rows.by_loop[owner.0].push(view);
                if !borrowed && !contract.use_seed && contract.returned.is_some()
                    && let Loop::Tail(tail) = &plan.iterations()[owner.0]
                {
                    rows.local_returns.push(tail.returned());
                }
                for &(output, earlier) in &contract.reused_cells {
                    rows.reused_cells[output.get() as usize] = Some(earlier);
                }
                for &id in &contract.rows {
                    if rows.by_value[id].replace(view).is_some() {
                        rows.by_value.fill(None);
                        rows.by_loop.iter_mut().for_each(Vec::clear);
                        rows.views.clear();
                        rows.local_returns.clear();
                        rows.reused_cells.fill(None);
                        return rows;
                    }
                }
                pending.extend(
                    contract
                        .loans
                        .iter()
                        .map(|key| (*key, &contracts[key], true)),
                );
            }
        }
        rows
    }

    pub(super) fn local_returns(&self) -> &[Id] {
        &self.local_returns
    }

    pub(super) fn reused_cell(&self, output: Id) -> Option<Id> {
        self.reused_cells[output.get() as usize]
    }

    pub(super) fn has_view(&self, row: Id) -> bool {
        self.by_value[row.get() as usize].is_some()
    }

    pub(super) fn has_update(&self, from: Id, to: Id) -> bool {
        self.by_value[from.get() as usize]
            .is_some_and(|owner| self.by_value[to.get() as usize] == Some(owner))
    }

    pub(super) fn root_update(&self, output: Id) -> bool {
        self.root_updates[output.get() as usize]
    }

    pub(super) fn owns_lane(&self, iteration: usize, lane: usize) -> bool {
        self.by_loop[iteration]
            .iter()
            .any(|&view| self.views[view].lane == lane)
    }
}

/// A row with a single use can move into the writing loop's carrier.
fn exclusive_seed(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    field: usize,
    iteration: usize,
) -> bool {
    (|| {
        let seed = tail.seed();
        if facts.read_roles(seed).ok()? != [Read::LoopSeed(iteration as u32)] {
            return None;
        }
        let scope = tail.parent();
        let (mut row, mut reader) = packed_row(facts, seed, field, scope)?;
        let plan = facts.plan();
        let mut visited = BTreeSet::new();
        while visited.insert(row.get()) {
            if facts.read_roles(row).ok()? != [Read::Action(reader)] {
                return None;
            }
            let mut published = facts
                .definition_sites(row.get())
                .ok()?
                .iter()
                .filter(|site| site.role() != Producer::CollectionBuilder);
            let producer = published.next()?;
            if producer.iteration() != scope || published.next().is_some() {
                return None;
            }
            if producer.role() == Producer::MaterializedCollection {
                return Some(());
            }
            let site = producer.site()?;
            match plan.blocks()[site as usize].action() {
                Action::Scalar(Scalar::Copy { source, .. }) => {
                    row = *source;
                    reader = site;
                }
                Action::Structural {
                    source,
                    path,
                    observation: Observation::CanonicalValue,
                    ..
                } => {
                    let [Step::TupleItem { ordinal }] = path.as_ref() else {
                        return None;
                    };
                    // Inlining can pack the row with other arguments and
                    // project it back out. Every other use must read a
                    // different field of that tuple.
                    for &read in facts.read_roles(*source).ok()? {
                        if read == Read::Action(site) {
                            continue;
                        }
                        let Read::Action(other) = read else {
                            return None;
                        };
                        let Action::Structural { path, .. } = plan.blocks()[other as usize].action()
                        else {
                            return None;
                        };
                        if !matches!(path.first(), Some(Step::TupleItem { ordinal: field }) if field != ordinal) {
                            return None;
                        }
                    }
                    (row, reader) = packed_row(facts, *source, *ordinal as usize, scope)?;
                }
                Action::LibraryCall { template, operands, .. } if is_replace(template) => {
                    if scope.is_none() {
                        return Some(());
                    }
                    // A nested loop may initialize its private workspace by
                    // updating a freshly materialized row. Walk through each
                    // initialization, requiring the same single use and scope
                    // all the way back to the allocation. An outer carrier
                    // still needs a loan, even after indexed replacement.
                    row = operands[0];
                    reader = site;
                }
                _ => return None,
            }
        }
        None
    })()
    .is_some()
}

fn packed_row(
    facts: &NativeProgramFacts<'_>,
    tuple: Id,
    field: usize,
    scope: Option<u32>,
) -> Option<(Id, u32)> {
    let [pack] = facts.definition_sites(tuple.get()).ok()? else {
        return None;
    };
    if pack.iteration() != scope {
        return None;
    }
    let site = pack.site()?;
    let Action::LibraryCall { template, operands, .. } = facts.plan().blocks()[site as usize].action()
    else {
        return None;
    };
    if !matches!(template.primitive(), P::CompositePack(_)) {
        return None;
    }
    let row = *operands.get(field)?;
    (operands.iter().filter(|&&operand| operand == row).count() == 1).then_some((row, site))
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_private_row_buffers(&mut self) -> Result<()> {
        for index in 0..self.private_rows.views.len() {
            let view = self.private_rows.views[index];
            if view.borrowed || view.use_seed {
                continue;
            }
            // Reserve one reusable handle for this loop, even when a nested
            // fold runs again on every visit of an enclosing loop.
            let zero = self.iconst(0);
            let handle = self.body.handle(Helper::Zeroed, &[zero])?;
            self.private_rows.views[index].buffer = Some(handle);
        }
        Ok(())
    }

    pub(super) fn initialize_private_rows(
        &mut self,
        iteration: u32,
        output: &mut [Value],
    ) -> Result<()> {
        for view in self.private_rows.by_loop[iteration as usize].clone() {
            let View {
                lane,
                extent,
                pointer,
                length,
                borrowed,
                use_seed,
                mutates,
                buffer,
            } = self.private_rows.views[view];
            if borrowed {
                continue;
            }
            let source = output[lane];
            let actual = self.body.raw(Helper::Length, &[source])?;
            if let Extent::Exact(expected) = extent {
                let wrong = self.body.b.ins().icmp_imm(IntCC::NotEqual, actual, expected as i64);
                self.body.reject(wrong, self.body.failure);
            }
            if let Some(length) = length {
                // This loan permits only indexed replacement. Every version
                // therefore has the original backing length and pointer.
                self.body.b.def_var(length, actual);
            }
            let handle = if use_seed {
                source
            } else {
                let handle = buffer.expect("reserved private row buffer");
                let status = self.call("mech_thin_flow_copy_words", &[handle, source])?;
                self.check_status(status);
                handle
            };
            let access = if mutates { Helper::DataMut } else { Helper::Data };
            let data = self.body.handle(access, &[handle])?;
            self.body.b.def_var(pointer, data);
            output[lane] = handle;
        }
        Ok(())
    }

    pub(super) fn private_row(&mut self, row: Id) -> Option<(Value, Value)> {
        let view = self.private_rows.by_value[row.get() as usize]?;
        let View { extent, length, pointer, .. } = self.private_rows.views[view];
        let length = match extent {
            Extent::Exact(count) => self.iconst(count),
            Extent::Dynamic => self.body.b.use_var(length.expect("dynamic row length variable")),
        };
        Some((self.body.b.use_var(pointer), length))
    }
}
