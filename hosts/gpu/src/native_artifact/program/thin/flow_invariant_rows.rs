//! A nested enumeration of a fixed root vector is invariant. Materialize
//! lazily so that an unreachable computation never raises a new error.
//! Only the generator's private input handle can observe this storage.
use super::{
    Action, D, End, Flow, Id, Loop, P, Read, S, Scalar, Scope, Source, Term, U64, ValueData,
    Variable, types,
};
use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
use cranelift_codegen::ir::InstBuilder;
use mech_engine::native_artifact::NativeScalarOp;

#[derive(Clone)]
pub(super) struct Cached {
    expansion: Option<Expansion>,
    ready: Variable,
    finish: u32,
}

impl Cached {
    pub(super) fn enter(&self, flow: &mut Flow<'_, '_, '_>) -> super::Result<bool> {
        if let Some(expansion) = &self.expansion {
            expansion.emit(flow)?;
            return Ok(true);
        }
        let ready = flow.body.b.use_var(self.ready);
        let build = flow.body.b.create_block();
        flow.body
            .b
            .ins()
            .brif(ready, flow.blocks[self.finish as usize], &[], build, &[]);
        flow.body.b.switch_to_block(build);
        let yes = flow.iconst(1);
        flow.body.b.def_var(self.ready, yes);
        Ok(false)
    }
}

fn enumeration(flow: &Flow<'_, '_, '_>, index: u32) -> Option<(u32, Id)> {
    let plan = flow.plan;
    let c = &plan.collections()[index as usize];
    let (_, g) = generator(plan, index)?;
    let Source::U64Range(range) = g.source() else {
        return None;
    };
    let output = c.output().get() as usize;
    let [Read::CollectionSource(consumer)] = flow.facts.read_roles(c.output()).ok()? else {
        return None;
    };
    let Loop::Collection(user) = &plan.iterations()[*consumer as usize] else {
        return None;
    };
    if c.parent().is_none()
        || !matches!(user.source(),Source::Value(row) if *row==c.output())
        || flow.buffers[output].is_none()
        || flow.rotating_buffers[output].is_some()
        || flow.row_batches[index as usize].is_some()
        || flow.full_row_writes[index as usize].is_some()
        || !range.before_collection_begin()
        || range.template().primitive() != P::RangeInclusive
        || after(plan, c.begin())? != g.initialize()
    {
        return None;
    }
    let literal = |id: Id| {
        plan.constants()
            .iter()
            .find(|c| c.value() == id)
            .map(|c| c.constant().data())
    };
    let &[zero, limit] = range.operands();
    let Some(ValueData::U64(n)) = literal(limit) else {
        return None;
    };
    if !matches!(literal(zero), Some(ValueData::U64(0))) {
        return None;
    }
    let i = g.element()?;
    let test = &plan.blocks()[after(plan, g.body())? as usize];
    let Action::Scalar(Scalar::Primitive {
        op: NativeScalarOp::U64Gt,
        operands,
        output,
    }) = test.action()
    else {
        return None;
    };
    let Term::Scalar(End::Branch { condition, yes, no }) = test.terminator() else {
        return None;
    };
    if operands.as_ref() != [i, zero]
        || *output != condition
        || no != g.latch()
        || !matches!(
            plan.blocks()[yes as usize].action(),
            Action::Scalar(Scalar::None)
        )
    {
        return None;
    }
    let access = after(plan, yes)?;
    let Action::LibraryCall {
        template,
        operands,
        output: cell,
    } = plan.blocks()[access as usize].action()
    else {
        return None;
    };
    let &[input, position] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != P::MatrixScalarAccess
        || position != i
        || plan.value_scopes()[input.get() as usize] != (Scope::Immutable { iteration: None })
        || !matches!(flow.schema(input).body(),S::Matrix{dimensions,element}
            if dimensions.as_ref()==[D::Constant(1),D::Constant(*n)]
            && matches!(element.as_ref(),S::Tuple(fields) if fields.iter().all(|f| f==&U64)))
    {
        return None;
    }
    let [definition] = flow.facts.definition_sites(input.get()).ok()? else {
        return None;
    };
    if !matches!(plan.blocks()[definition.site()? as usize].action(),
        Action::LibraryCall{template,..} if matches!(template.primitive(),P::MatrixHorizontal(_)))
    {
        return None;
    }
    let pack = after(plan, access)?;
    let Action::LibraryCall {
        template,
        operands,
        output: pair,
    } = plan.blocks()[pack as usize].action()
    else {
        return None;
    };
    (template.primitive() == P::CompositePack(2)
        && operands.as_ref() == [i, *cell]
        && after(plan, pack)? == c.push()
        && matches!(plan.blocks()[c.push() as usize].action(),
        Action::CollectionPush{value,..} if value==pair))
    .then_some((*consumer, input))
}

pub(super) fn reserve(flow: &mut Flow<'_, '_, '_>) -> Vec<Option<Cached>> {
    let mut rows = vec![None; flow.plan.blocks().len()];
    for (i, c) in flow.plan.collections().iter().enumerate() {
        if let Some((consumer, input)) = enumeration(flow, i as u32) {
            let ready = flow.body.b.declare_var(types::I64);
            let no = flow.iconst(0);
            flow.body.b.def_var(ready, no);
            rows[c.begin() as usize] = Some(Cached {
                expansion: expansion(flow, consumer, input, c.finish()),
                ready,
                finish: c.finish(),
            });
        }
    }
    rows
}
// For a small fixed tuple row, feed (ordinal, tuple) straight into the
// consumer. Only duplicate a short, linear body terminating in a row push.
// A rejected filter goes to the next tuple, exactly like the original latch.
#[derive(Clone)]
struct Expansion {
    items: Vec<Vec<Id>>,
    element: Id,
    sites: Vec<u32>,
    consumer: u32,
    exit: u32,
}

fn expansion(flow: &Flow<'_, '_, '_>, consumer: u32, input: Id, finish: u32) -> Option<Expansion> {
    let plan = flow.plan;
    let Loop::Collection(g) = &plan.iterations()[consumer as usize] else {
        return None;
    };
    if after(plan, finish)? != g.initialize()
        || flow.row_batches[g.collection() as usize].is_none()
        || !matches!(plan.blocks()[g.body() as usize].action(),Action::CollectionElement{iteration} if *iteration==consumer)
    {
        return None;
    }
    let [definition] = flow.facts.definition_sites(input.get()).ok()? else {
        return None;
    };
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[definition.site()? as usize].action()
    else {
        return None;
    };
    let S::Matrix {
        element,
        dimensions,
    } = flow.schema(input).body()
    else {
        return None;
    };
    if *output != input
        || !(1..=8).contains(&operands.len())
        || !matches!(template.primitive(), P::MatrixHorizontal(_))
        || dimensions[1] != D::Constant(operands.len() as u64)
        || !operands
            .iter()
            .all(|&v| flow.schema(v).body() == element.as_ref())
    {
        return None;
    }
    let mut sites = Vec::new();
    let mut site = after(plan, g.body())?;
    loop {
        let block = plan.blocks().get(site as usize)?;
        if sites.len() >= 24
            || block.iteration() != Some(consumer)
            || flow.indexed_join_selections[site as usize]
        {
            return None;
        }
        sites.push(site);
        match block.action() {
            Action::Scalar(Scalar::None | Scalar::Primitive { .. }) | Action::Structural { .. } => {
            }
            Action::LibraryCall { template, .. }
                if matches!(
                    template.primitive(),
                    P::CompositePack(_) | P::MatrixScalarAccess
                ) => {}
            Action::CollectionPush { collection, .. }
                if *collection == g.collection() && after(plan, site)? == g.latch() =>
            {
                break;
            }
            _ => return None,
        }
        site = match block.terminator() {
            Term::Scalar(End::Jump(to)) => to,
            Term::Scalar(End::Branch { yes, no, .. }) if no == g.latch() => yes,
            _ => return None,
        };
    }
    // Read the original constants, even when the consuming loop is
    // outlined and the enclosing tuple variables are not in the worker.
    let mut items = Vec::new();
    for v in operands {
        let [definition] = flow.facts.definition_sites(v.get()).ok()? else {
            return None;
        };
        let Action::LibraryCall {
            template, operands, ..
        } = plan.blocks()[definition.site()? as usize].action()
        else {
            return None;
        };
        if !matches!(template.primitive(), P::CompositePack(_))
            || !operands
                .iter()
                .all(|&id| matches!(flow.constant(id), Some(ValueData::U64(_))))
        {
            return None;
        }
        items.push(operands.to_vec());
    }
    Some(Expansion {
        items,
        element: g.element()?,
        sites,
        consumer,
        exit: g.exit(),
    })
}

impl Expansion {
    fn emit(&self, flow: &mut Flow<'_, '_, '_>) -> super::Result<()> {
        let plan = flow.plan;
        flow.start_collection_word_views(self.consumer)?;
        for (i, item) in self.items.iter().enumerate() {
            let mut fields = vec![flow.iconst(i as u64 + 1)];
            for &word in item {
                fields.push(flow.word(word)?);
            }
            flow.write(self.element, &fields)?;
            let next = flow.body.b.create_block();
            for &site in &self.sites {
                let block = &plan.blocks()[site as usize];
                flow.action(
                    block.action(),
                    block.iteration(),
                    None,
                    flow.scalar_proofs[site as usize],
                )?;
                if let Term::Scalar(End::Branch { condition, .. }) = block.terminator() {
                    let test = flow.word(condition)?;
                    flow.graph_guard(test, next);
                }
            }
            flow.graph_jump(next, &[]);
            flow.body.b.switch_to_block(next);
        }
        flow.graph_jump(flow.blocks[self.exit as usize], &[]);
        Ok(())
    }
}
