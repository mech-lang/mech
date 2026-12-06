//! Index repeated equality projections of an immutable row of unsigned pairs.
use super::{
    Action, End, Flow, Helper, Id, Loop, NativeCollectionResult, NativeStructuralObservation,
    NativeStructuralStep, P, Plan, Read, Result, S, Scalar, Scope, Source, Term, U64, Value,
    Variable, aggregate_buffer, backend, types, word_set_cardinality,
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
}

impl Indices {
    pub(super) fn derive(plan: &Plan, builder: &mut FunctionBuilder<'_>) -> Self {
        let facts = plan.facts();
        let values = plan.values().len();
        let mut queries = vec![None; plan.iterations().len()];
        let mut results = vec![None; values];
        for (id, item) in plan.collections().iter().enumerate() {
            let &[iteration] = item.generators() else {
                continue;
            };
            let found = query(plan, &facts, id as u32, iteration);
            queries[iteration as usize] = found;
            results[item.output().get() as usize] = found;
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
        let appends = plan.iterations().iter().map(|iteration| {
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
        Self {
            queries,
            unions,
            discarded,
            views,
            appends,
            handles: vec![[None; 3]; values],
            index_data,
            active,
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
        || generator.parent().is_none()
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
                let mode = self.iconst(column as u64);
                let status = self.call("mech_thin_flow_index_pairs", &[index, handle, mode])?;
                self.check_status(status);
                if let Some(data) = self.pair_indices.index_data[value.get() as usize][column] {
                    let pointer = self.body.handle(Helper::Data, &[index])?;
                    self.body.b.def_var(data, pointer);
                }
            }
        }
        Ok(())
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
            let (data, count) = self.pair_range(index, handle, probe)?;
            self.body.b.def_var(pointer, data);
            self.body.b.def_var(length, count);
        } else {
            let target = self.buffer(output)?;
            let status = self.call("mech_thin_flow_query_pairs", &[target, handle, probe])?;
            self.check_status(status);
        }
        Ok(())
    }

    fn pair_range(&mut self, index: Value, handle: Value, key: Value) -> Result<(Value, Value)> {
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
