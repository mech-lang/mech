//! Index repeated equality projections of an immutable row of unsigned pairs.
use super::{
    Action, End, Flow, Helper, Id, Loop, NativeCollectionResult, NativeStructuralObservation,
    NativeStructuralStep, P, Plan, Read, Result, S, Scalar, Scope, Source, Term, U64, Value,
    Variable, aggregate_buffer, backend, types, word_set, word_set_cardinality,
};
use crate::native_artifact::program::prepare::collection_reductions::after;
use cranelift_codegen::ir::{InstBuilder, MemFlags};
use cranelift_frontend::FunctionBuilder;
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::{NativeProgramFacts, NativeScalarOp};

#[derive(Clone, Copy)]
pub(super) struct Query {
    row: Id,
    probe: Id,
    column: usize,
}

pub(super) struct Indices {
    queries: Vec<Option<Query>>,
    unions: Vec<Option<Query>>,
    discarded: Vec<bool>,
    views: Vec<Option<(Variable, Variable)>>,
    appends: Vec<bool>,
    handles: Vec<[Option<Value>; 3]>,
    index_data: Vec<[Option<Variable>; 3]>,
    active: Vec<[bool; 3]>,
    order_irrelevant: Vec<Option<bool>>,
}

impl Indices {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>, builder: &mut FunctionBuilder<'_>) -> Self {
        let plan = facts.plan();
        let values = plan.values().len();
        let mut queries = vec![None; plan.iterations().len()];
        let mut results = vec![None; values];
        let mut repeated = vec![false; values];
        let mut projections = Vec::new();
        for (id, item) in plan.collections().iter().enumerate() {
            let &[iteration] = item.generators() else {
                continue;
            };
            if let Some(query) = query(plan, facts, id as u32, iteration) {
                let row = query.row.get() as usize;
                repeated[row] |= plan.iterations()[iteration as usize].as_ref().parent().is_some();
                projections.push((iteration, item.output(), query));
            }
        }
        // A one-off projection can scan its source. Once a repeated
        // projection needs an index, all proved readers can reuse it.
        for (iteration, output, query) in projections {
            if repeated[query.row.get() as usize] {
                queries[iteration as usize] = Some(query);
                results[output.get() as usize] = Some(query);
            }
        }
        let unconstrained = |value: Id| {
            matches!(
                word_set_cardinality(plan.values()[value.get() as usize].definition()),
                Ok(None)
            )
        };
        let mut unions = vec![None; values];
        let mut discarded = vec![false; values];
        let mut views = vec![None; values];
        for (site, block) in plan.blocks().iter().enumerate() {
            let Action::LibraryCall {
                template,
                operands,
                output,
            } = block.action()
            else {
                continue;
            };
            let &[left, right] = operands.as_ref() else {
                continue;
            };
            // The selected union derives its upper bound from the two
            // operands. Its exact size remains the deduplicated result.
            if template.primitive() != P::SetUnion
                || !matches!(
                    template.output().body(),
                    S::Set {
                        cardinality: mech_core::CardinalitySpec::Dynamic { .. },
                        ..
                    }
                )
            {
                continue;
            }
            let (Some(a), Some(b)) = (results[left.get() as usize], results[right.get() as usize])
            else {
                continue;
            };
            if a.row != b.row || a.probe != b.probe || a.column == b.column
                || [left, right].into_iter().any(|value| {
                    !unconstrained(value)
                        || !matches!(facts.read_roles(value), Ok([Read::Action(read)]) if *read == site as u32)
                })
            {
                continue;
            }
            discarded[left.get() as usize] = true;
            discarded[right.get() as usize] = true;
            let index = output.get() as usize;
            unions[index] = Some(Query { column: 2, ..a });
            if facts.read_roles(*output).is_ok_and(|reads| {
                !reads.is_empty() && reads.iter().all(|read| match *read {
                    Read::CollectionSource(_) => true,
                    Read::Action(site) => matches!(plan.blocks()[site as usize].action(),
                        Action::LibraryCall { template, operands, .. }
                            if template.primitive() == P::SetSize && operands.as_ref() == [*output]),
                    _ => false,
                })
            }) {
                views[index] = Some((builder.declare_var(types::I64), builder.declare_var(types::I64)));
            }
        }
        // Only reserve the individual directions when they still have a use.
        let mut active = vec![[false; 3]; values];
        for (value, result) in results.into_iter().enumerate() {
            if let Some(query) = result
                && !discarded[value]
            {
                active[query.row.get() as usize][query.column] = true;
            }
        }
        for query in unions.iter().flatten() {
            active[query.row.get() as usize][query.column] = true;
        }
        let mut index_data = vec![[None; 3]; values];
        for (query, view) in unions.iter().zip(&views) {
            if let (Some(query), Some(_)) = (query, view) {
                let cell = &mut index_data[query.row.get() as usize][query.column];
                if cell.is_none() {
                    *cell = Some(builder.declare_var(types::I64));
                }
            }
        }
        let appends: Vec<bool> = plan.iterations().iter().map(|iteration| {
            let Loop::Collection(generator) = iteration else { return false };
            let Source::Value(source) = generator.source() else { return false };
            let owner = &plan.collections()[generator.collection() as usize];
            views[source.get() as usize].is_some()
                && owner.kind() == ComprehensionKind::Set
                && after(plan, generator.body()) == Some(owner.push())
                && after(plan, owner.push()) == Some(generator.latch())
                && matches!(plan.blocks()[owner.push() as usize].action(),
                    Action::CollectionPush { collection, value }
                        if *collection == generator.collection() && Some(*value) == generator.element())
        }).collect();
        // Fixed-size groups can keep insertion order when no consumer
        // observes the iteration order. Every use of a shared index must agree.
        let mut order_irrelevant = vec![None; values];
        for block in plan.blocks() {
            let Action::LibraryCall { output, .. } = block.action() else {
                continue;
            };
            let index = output.get() as usize;
            let Some(query) = unions[index] else { continue };
            let insensitive = views[index].is_some()
                && facts.read_roles(*output).is_ok_and(|reads| {
                    reads.iter().all(|read| {
                        match *read {
                            Read::CollectionSource(iterator) => appends[iterator as usize],
                            Read::Action(_) => true, // Borrowed views admit only SetSize actions.
                            _ => false,
                        }
                    })
                });
            let required = &mut order_irrelevant[query.row.get() as usize];
            *required = Some(required.unwrap_or(true) && insensitive);
        }
        Self {
            queries,
            unions,
            discarded,
            views,
            appends,
            handles: vec![[None; 3]; values],
            index_data,
            active,
            order_irrelevant,
        }
    }

    pub(super) fn query_at(&self, iteration: u32) -> Option<Query> {
        self.queries[iteration as usize]
    }

    pub(super) fn union_at(&self, output: Id) -> Option<Query> {
        self.unions[output.get() as usize]
    }

    pub(super) fn discarded(&self, output: Id) -> bool {
        self.discarded[output.get() as usize]
    }

    pub(super) fn view(&self, output: Id) -> Option<(Variable, Variable)> {
        self.views[output.get() as usize]
    }

    pub(super) fn appends(&self, iteration: u32) -> bool {
        self.appends[iteration as usize]
    }

    pub(super) fn result_is_indexed(&self, iterations: &[u32]) -> bool {
        let [iteration] = *iterations else {
            return false;
        };
        self.query_at(iteration).is_some()
    }
}

pub(super) fn prebuilt_indexes(
    facts: &NativeProgramFacts<'_>,
    indices: &Indices,
    pairs: &super::pair_text::Batches,
) -> Vec<bool> {
    let plan = facts.plan();
    let mut prebuilt = vec![false; plan.values().len()];
    for collection in plan.collections() {
        let [first, ..] = collection.generators() else {
            continue;
        };
        let value = collection.output();
        let row = value.get() as usize;
        if !matches!(
            pairs.inputs[*first as usize],
            Some(super::pair_text::Input::FoldedPairs {
                include_targets: true,
                ..
            })
        ) || indices.active[row] != [false, false, true]
            || indices.order_irrelevant[row].is_none()
        {
            continue;
        }
        prebuilt[row] = facts.read_roles(value).is_ok_and(|reads| {
            reads.iter().all(|read| {
                let Read::CollectionSource(iterator) = *read else {
                    return false;
                };
                let Loop::Collection(generator) = &plan.iterations()[iterator as usize] else {
                    return false;
                };
                let output = plan.collections()[generator.collection() as usize].output();
                pairs.discards(output)
                    || (indices.discarded(output)
                        && indices
                            .query_at(iterator)
                            .is_some_and(|query| query.row == value))
            })
        });
    }
    prebuilt
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PackedIndex {
    Adjacency,
    CheckRectangle,
}

/// Packed neighbors may replace a borrowed index only when every projection
/// of that index is consumed by a fused count or frontier expansion.
pub(super) fn packed_indexes(
    facts: &NativeProgramFacts<'_>,
    indices: &Indices,
    prebuilt: &[bool],
    expansions: &[Option<Expansion>],
    filters: &[Option<CountFilter>],
    searches: &[Option<super::layer_search::Search>],
) -> Vec<Option<PackedIndex>> {
    let plan = facts.plan();
    let mut absorbed = vec![false; plan.values().len()];
    if cfg!(feature = "thin-general") {
        return vec![None; plan.values().len()];
    }
    for (outer, expansion) in expansions.iter().enumerate() {
        let Some(expansion) = expansion else { continue };
        let Loop::Collection(generator) = &plan.iterations()[outer] else { continue };
        let [_, inner] = plan.collections()[generator.collection() as usize].generators()
        else { continue };
        absorbed[expansion.neighbors.get() as usize] = matches!(
            facts.read_roles(expansion.neighbors),
            Ok([Read::CollectionSource(reader)]) if reader == inner
        );
    }
    for filter in filters.iter().flatten() {
        // count_filter proved that its SetSize is the only reader.
        absorbed[filter.neighbors.get() as usize] = true;
    }

    let mut packed = prebuilt.to_vec();
    for (output, query) in indices.unions.iter().enumerate() {
        let Some(query) = query else { continue };
        let row = query.row.get() as usize;
        packed[row] &= absorbed[output] && indices.order_irrelevant[row] == Some(true);
    }
    let mut search_counts = vec![0u8; plan.values().len()];
    for search in searches.iter().flatten() {
        let count = &mut search_counts[search.relation().get() as usize];
        *count = count.saturating_add(1);
    }
    packed.into_iter().zip(search_counts).map(|(can_pack, count)| {
        can_pack.then_some(if count > 1 {
            PackedIndex::CheckRectangle
        } else {
            PackedIndex::Adjacency
        })
    }).collect()
}

fn query(plan: &Plan, facts: &NativeProgramFacts<'_>, id: u32, iteration: u32) -> Option<Query> {
    let collection = &plan.collections()[id as usize];
    let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else {
        return None;
    };
    let Source::Value(row) = generator.source() else {
        return None;
    };
    let body = |id: Id| plan.values()[id.get() as usize].definition().body();
    let S::Matrix { element, .. } = body(*row) else {
        return None;
    };
    if collection.kind() != ComprehensionKind::Set
        || !matches!(collection.result(), NativeCollectionResult::Materialized)
        || generator.collection() != id
        || !aggregate_buffer(body(*row))
        || !matches!(element.as_ref(), S::Tuple(fields) if fields.as_ref() == [U64, U64])
        || !matches!(body(collection.output()), S::Set { element, .. } if **element == U64)
        || after(plan, collection.begin())? != generator.initialize()
        || after(plan, generator.initialize())? != generator.header()
        || after(plan, generator.latch())? != generator.header()
        || after(plan, generator.exit())? != collection.finish()
        || after(plan, collection.push())? != generator.latch()
    {
        return None;
    }
    let producer = plan.collections().iter().find(|candidate| {
        candidate.output() == *row
            && candidate.parent().is_none()
            && candidate.parent_collection().is_none()
            && matches!(candidate.result(), NativeCollectionResult::Materialized)
    })?;
    if !facts
        .strictly_dominates(producer.finish(), generator.initialize())
        .ok()?
    {
        return None;
    }

    let pair = generator.element()?;
    let mut fields = [None; 2];
    let mut site = after(plan, generator.body())?;
    for _ in 0..2 {
        let Action::Structural {
            source,
            path,
            observation,
            output,
        } = plan.blocks()[site as usize].action()
        else {
            return None;
        };
        let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
            return None;
        };
        if *source != pair
            || !matches!(observation, NativeStructuralObservation::U64)
            || body(*output) != &U64
        {
            return None;
        }
        let field = fields.get_mut(*ordinal as usize)?;
        if field.replace(*output).is_some() {
            return None;
        }
        site = after(plan, site)?;
    }
    let [Some(first), Some(second)] = fields else {
        return None;
    };
    let predicate = &plan.blocks()[site as usize];
    let Action::Scalar(Scalar::Primitive {
        op: NativeScalarOp::U64Eq,
        operands,
        output,
    }) = predicate.action()
    else {
        return None;
    };
    let [left, right] = operands.as_ref() else {
        return None;
    };
    let Action::CollectionPush {
        collection: pushed_into,
        value,
    } = plan.blocks()[collection.push() as usize].action()
    else {
        return None;
    };
    let (key, column) = match *value {
        yielded if yielded == second => (first, 0),
        yielded if yielded == first => (second, 1),
        _ => return None,
    };
    let probe = match (*left, *right) {
        (a, b) if a == key => b,
        (a, b) if b == key => a,
        _ => return None,
    };
    let Term::Scalar(End::Branch { condition, yes, no }) = predicate.terminator() else {
        return None;
    };
    if *pushed_into != id
        || condition != *output
        || !reaches(plan, yes, collection.push())
        || !reaches(plan, no, generator.latch())
        || body(probe) != &U64
    {
        return None;
    }
    let Scope::Immutable { iteration: scope } = plan.value_scopes()[probe.get() as usize] else {
        return None;
    };
    let [definition] = facts.definition_sites(probe.get()).ok()? else {
        return None;
    };
    if !facts.lexical_ancestor(scope, generator.parent())
        || definition
            .site()
            .is_some_and(|site| facts.strictly_dominates(site, generator.initialize()) != Ok(true))
    {
        return None;
    }
    Some(Query {
        row: *row,
        probe,
        column,
    })
}

fn reaches(plan: &Plan, start: u32, target: u32) -> bool {
    start == target
        || (matches!(
            plan.blocks()[start as usize].action(),
            Action::Scalar(Scalar::None)
        ) && after(plan, start) == Some(target))
}

impl Flow<'_, '_, '_> {
    pub(super) fn reserve_pair_indices(&mut self) -> Result<()> {
        let zero = self.iconst(0);
        for (handles, active) in self
            .pair_indices
            .handles
            .iter_mut()
            .zip(&self.pair_indices.active)
        {
            for (handle, &active) in handles.iter_mut().zip(active) {
                if active {
                    *handle = Some(self.body.handle(Helper::Zeroed, &[zero])?);
                }
            }
        }
        Ok(())
    }

    pub(super) fn finish_pair_indices(&mut self, value: Id, handle: Value) -> Result<()> {
        for (column, index) in self.pair_indices.handles[value.get() as usize]
            .into_iter()
            .enumerate()
        {
            if let Some(index) = index {
                let mode = if column == 2
                    && self.pair_indices.order_irrelevant[value.get() as usize] == Some(true)
                {
                    3
                } else {
                    column as u64
                };
                if !self.prebuilt_indexes[value.get() as usize] || column != 2 {
                    let mode = self.iconst(mode);
                    let status = self.call("mech_thin_flow_index_pairs", &[index, handle, mode])?;
                    self.check_status(status);
                }
                if let Some(data) = self.pair_indices.index_data[value.get() as usize][column] {
                    let pointer = self.body.handle(Helper::Data, &[index])?;
                    self.body.b.def_var(data, pointer);
                }
            }
        }
        Ok(())
    }

    pub(super) fn prebuilt_index(&self, value: Id) -> Option<(Value, bool)> {
        let value = value.get() as usize;
        if !self.prebuilt_indexes[value] {
            return None;
        }
        let ordered = !self.pair_indices.order_irrelevant[value]?;
        Some((self.pair_indices.handles[value][2]?, ordered))
    }

    pub(super) fn query_pair_index(&mut self, query: Query, output: Id) -> Result<()> {
        if self.pair_indices.discarded(output) {
            return Ok(());
        }
        let handle = self.pair_indices.handles[query.row.get() as usize][query.column]
            .ok_or_else(|| backend("missing thin pair index"))?;
        let probe = self.word(query.probe)?;
        if let Some((pointer, length)) = self.pair_indices.view(output) {
            let index = self.pair_indices.index_data[query.row.get() as usize][query.column]
                .ok_or_else(|| backend("missing thin pair index view"))?;
            let index = self.body.b.use_var(index);
            let (data, count) = self.pair_range(index, handle, probe, query.column == 2)?;
            self.body.b.def_var(pointer, data);
            self.body.b.def_var(length, count);
        } else {
            let target = self.buffer(output)?;
            let status = self.call("mech_thin_flow_query_pairs", &[target, handle, probe])?;
            self.check_status(status);
        }
        Ok(())
    }

    fn pair_range(
        &mut self,
        index: Value,
        handle: Value,
        key: Value,
        may_be_fixed: bool,
    ) -> Result<(Value, Value)> {
        use cranelift_codegen::ir::condcodes::IntCC;
        let dense = self.body.b.create_block();
        let sparse = self.body.b.create_block();
        let found = self.body.b.create_block();
        let done = self.body.b.create_block();
        let pointer = self.body.b.append_block_param(done, types::I64);
        let length = self.body.b.append_block_param(done, types::I64);
        let flags = MemFlags::trusted().with_readonly();
        let count = self.body.b.ins().load(types::I64, flags, index, 8);
        let is_dense = self.body.b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        self.body.b.ins().brif(is_dense, dense, &[], sparse, &[]);

        self.body.b.switch_to_block(sparse);
        let status = self.call(
            "mech_thin_flow_query_pair_range",
            &[handle, key, self.scratch],
        )?;
        self.check_status(status);
        let data = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), self.scratch, 0);
        let len = self
            .body
            .b
            .ins()
            .load(types::I64, MemFlags::trusted(), self.scratch, 8);
        self.body.b.ins().jump(done, &[data.into(), len.into()]);

        self.body.b.switch_to_block(dense);
        let tagged_count = count;
        let count = if may_be_fixed {
            self.body.b.ins().band_imm(count, i64::MAX)
        } else {
            count
        };
        let base = self.body.b.ins().load(types::I64, flags, index, 0);
        let slot = self.body.b.ins().isub(key, base);
        // The dense extent ends at or before u64::MAX. A wrapped key below
        // the base therefore also falls outside the checked interval.
        let present = self.body.b.ins().icmp(IntCC::UnsignedLessThan, slot, count);
        let zero = self.iconst(0);
        self.body
            .b
            .ins()
            .brif(present, found, &[], done, &[index.into(), zero.into()]);

        self.body.b.switch_to_block(found);
        if may_be_fixed {
            let fixed = self.body.b.create_block();
            let variable = self.body.b.create_block();
            let fixed_count = self
                .body
                .b
                .ins()
                .icmp_imm(IntCC::SignedLessThan, tagged_count, 0);
            self.body
                .b
                .ins()
                .brif(fixed_count, fixed, &[], variable, &[]);
            self.body.b.switch_to_block(fixed);
            // The compiler-owned fixed group holds the length and four U64 cells.
            let offset = self.body.b.ins().imul_imm(slot, 40);
            let row = self.body.b.ins().iadd(index, offset);
            let len = self.body.b.ins().load(types::I64, flags, row, 16);
            let data = self.body.b.ins().iadd_imm(row, 24);
            self.body.b.ins().jump(done, &[data.into(), len.into()]);
            self.body.b.switch_to_block(variable);
        }
        let byte = self.body.b.ins().ishl_imm(slot, 3);
        let endpoints = self.body.b.ins().iadd(index, byte);
        let start = self.body.b.ins().load(types::I64, flags, endpoints, 16);
        let stop = self.body.b.ins().load(types::I64, flags, endpoints, 24);
        let len = self.body.b.ins().isub(stop, start);
        let values = self.body.b.ins().iadd(count, start);
        let values = self.body.b.ins().ishl_imm(values, 3);
        let data = self.body.b.ins().iadd(index, values);
        let data = self.body.b.ins().iadd_imm(data, 24);
        self.body.b.ins().jump(done, &[data.into(), len.into()]);

        self.body.b.switch_to_block(done);
        Ok((pointer, length))
    }
}

fn projection_union(facts: &NativeProgramFacts<'_>, body: u32, view: Id) -> Option<u32> {
    let plan = facts.plan();
    let [definition] = facts.definition_sites(view.get()).ok()? else { return None };
    let site = definition.site()?;
    let Action::LibraryCall { operands, .. } = plan.blocks()[site as usize].action() else {
        return None;
    };
    let &[left, right] = operands.as_ref() else { return None };
    let left = plan.collections().iter().find(|item| item.output() == left)?;
    let right = plan.collections().iter().find(|item| item.output() == right)?;
    let ordered = |first: &mech_engine::native_artifact::NativeProgramCollection,
                   second: &mech_engine::native_artifact::NativeProgramCollection| {
        after(plan, body) == Some(first.begin())
            && after(plan, first.finish()) == Some(second.begin())
            && after(plan, second.finish()) == Some(site)
    };
    (ordered(left, right) || ordered(right, left)).then_some(site)
}

#[derive(Clone, Copy)]
pub(super) struct Expansion {
    pub(super) frontier: Id,
    pub(super) source: Id,
    column: usize,
    pub(super) membership: Id,
    neighbors: Id,
}

pub(super) fn expansions(
    facts: &NativeProgramFacts<'_>,
    indices: &Indices,
    seen: &super::seen_sets::Edits,
) -> Vec<Option<Expansion>> {
    let plan = facts.plan();
    let mut work = vec![None; plan.iterations().len()];
    for collection in plan.collections() {
        let &[outer_id, inner_id] = collection.generators() else {
            continue;
        };
        let Some(membership) = seen.collecting(collection.output()) else {
            continue;
        };
        let (Loop::Collection(outer), Loop::Collection(inner)) = (
            &plan.iterations()[outer_id as usize],
            &plan.iterations()[inner_id as usize],
        ) else {
            continue;
        };
        let (Source::Value(frontier), Source::Value(view)) = (outer.source(), inner.source())
        else {
            continue;
        };
        let Some(query) = indices.union_at(*view) else {
            continue;
        };
        if !indices.appends(inner_id)
            || Some(query.probe) != outer.element()
            || !super::word_set(plan.values()[frontier.get() as usize].definition().body())
            || after(plan, collection.begin()) != Some(outer.initialize())
            || after(plan, outer.initialize()) != Some(outer.header())
            || after(plan, outer.latch()) != Some(outer.header())
            || after(plan, outer.exit()) != Some(collection.finish())
            || after(plan, inner.exit()) != Some(outer.latch())
        {
            continue;
        }
        let Some(site) = projection_union(facts, outer.body(), *view) else {
            continue;
        };
        if after(plan, site) != Some(inner.initialize()) {
            continue;
        }
        work[outer_id as usize] = Some(Expansion {
            frontier: *frontier,
            source: query.row,
            column: query.column,
            membership,
            neighbors: *view,
        });
    }
    work
}

impl Flow<'_, '_, '_> {
    pub(super) fn expansion_index(&self, expansion: Expansion) -> Result<Value> {
        self.pair_indices.handles[expansion.source.get() as usize][expansion.column]
            .ok_or_else(|| backend("missing thin relation index"))
    }

    pub(super) fn expand_pair_frontier(&mut self, expansion: Expansion, output: Id) -> Result<()> {
        let handle = self.expansion_index(expansion)?;
        let frontier = self.word(expansion.frontier)?;
        let membership = self.word(expansion.membership)?;
        let target = self.buffer(output)?;
        let status = self.call(
            "mech_thin_flow_expand_pair_frontier",
            &[target, frontier, handle, membership],
        )?;
        self.check_status(status);
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct CountFilter {
    labels: Id,
    index: Query,
    limit: Id,
    neighbors: Id,
}

/// Recognize the identity filter of a canonical set by indexed projection
/// cardinality. Checked parsing and the projection's general index remain in
/// the original order. Only the pure filter loop is replaced.
pub(super) fn count_filters(
    facts: &NativeProgramFacts<'_>, indices: &Indices, seen: &super::seen_sets::Edits,
) -> Vec<Option<CountFilter>> {
    let plan = facts.plan();
    let mut filters = vec![None; plan.iterations().len()];
    for collection in plan.collections() {
        let &[iteration] = collection.generators() else { continue };
        if seen.collecting(collection.output()).is_none() {
            filters[iteration as usize] = count_filter(facts, indices, collection, iteration);
        }
    }
    filters
}

fn count_filter(
    facts: &NativeProgramFacts<'_>, indices: &Indices,
    collection: &mech_engine::native_artifact::NativeProgramCollection, iteration: u32,
) -> Option<CountFilter> {
    let plan = facts.plan();
    let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else { return None };
    let Source::Value(labels) = generator.source() else { return None };
    let label = generator.element()?;
    if collection.kind() != ComprehensionKind::Set
        || !word_set(plan.values()[labels.get() as usize].definition().body())
        || indices.view(*labels).is_some()
        || after(plan, collection.begin())? != generator.initialize()
        || after(plan, generator.initialize())? != generator.header()
        || after(plan, generator.latch())? != generator.header()
        || after(plan, generator.exit())? != collection.finish()
        || after(plan, collection.push())? != generator.latch()
        || !matches!(plan.blocks()[collection.push() as usize].action(), Action::CollectionPush { value, .. } if *value == label)
    {
        return None;
    }
    let index = plan.blocks().iter().enumerate().find_map(|(site, block)| {
        let Action::LibraryCall { output, .. } = block.action() else { return None };
        let query = indices.union_at(*output)?;
        if query.probe != label || projection_union(facts, generator.body(), *output)? != site as u32 {
            return None;
        }
        Some((site as u32, *output, query))
    })?;
    let (union, neighbors, index) = index;
    let size = after(plan, union)?;
    let Action::LibraryCall { template, operands, output: count } = plan.blocks()[size as usize].action() else {
        return None;
    };
    if template.primitive() != P::SetSize || operands.as_ref() != [neighbors]
        || facts.read_roles(neighbors).ok()? != [Read::Action(size)]
    {
        return None;
    }
    let comparison = after(plan, size)?;
    let Action::Scalar(Scalar::Primitive { op: NativeScalarOp::U64Lt, operands, output }) =
        plan.blocks()[comparison as usize].action()
    else {
        return None;
    };
    let &[lhs, limit] = operands.as_ref() else { return None };
    let Scope::Immutable { iteration: scope } = plan.value_scopes()[limit.get() as usize] else {
        return None;
    };
    let [definition] = facts.definition_sites(limit.get()).ok()? else { return None };
    let (no, yes) = facts.boolean_branch_edges(comparison, *output)?;
    if lhs != *count
        || facts.read_roles(*count).ok()? != [Read::Action(comparison)]
        || facts.read_roles(*output).ok()? != [Read::Terminator(comparison)]
        || !facts.lexical_ancestor(scope, generator.parent())
        || definition.site().is_some_and(|site| facts.strictly_dominates(site, generator.initialize()) != Ok(true))
        || !reaches(plan, yes, collection.push())
        || !reaches(plan, no, generator.latch())
    {
        return None;
    }
    Some(CountFilter { labels: *labels, index, limit, neighbors })
}

impl Flow<'_, '_, '_> {
    pub(super) fn filter_pair_counts(&mut self, filter: CountFilter, output: Id) -> Result<()> {
        let index = self.pair_indices.handles[filter.index.row.get() as usize][filter.index.column]
            .ok_or_else(|| backend("missing thin pair index"))?;
        let labels = self.word(filter.labels)?;
        let limit = self.word(filter.limit)?;
        let target = self.buffer(output)?;
        let status = self.call("mech_thin_flow_filter_pair_counts", &[target, labels, index, limit])?;
        self.check_status(status);
        Ok(())
    }
}
