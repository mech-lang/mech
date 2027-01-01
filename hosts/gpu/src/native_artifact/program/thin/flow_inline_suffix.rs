//! Elide an invariant filter over an inline suffix. Each element is
//! produced before the guard, so evaluating a checked cell still happens
//! even when the prefix will be returned unchanged.
use super::{
    Action, End, Flow, Id, Loop, NativeScalarOp as Op, P, Read, Result, Scalar, Source, Term, library,
};
use crate::native_artifact::compiler::primitive;
use crate::native_artifact::program::prepare::collection_reductions::after;
use cranelift_codegen::ir::InstBuilder;
use mech_engine::native_artifact::NativeProgramFacts;

#[derive(Clone, Copy)]
struct Append {
    prefix: Id,
    output: Id,
    cells: u32,
    filter: u32,
    words: usize,
}

pub(super) struct Suffixes {
    steps: Vec<Option<Append>>,
    omitted: Vec<bool>,
    generators: Vec<bool>,
}

impl Suffixes {
    pub(super) fn derive(facts: &NativeProgramFacts<'_>) -> Self {
        let plan = facts.plan();
        let mut s = Self {
            steps: vec![None; plan.blocks().len()],
            omitted: vec![false; plan.blocks().len()],
            generators: vec![false; plan.iterations().len()],
        };
        for i in 0..plan.iterations().len() {
            s.select(facts, i as u32);
        }
        s
    }

    fn select(&mut self, facts: &NativeProgramFacts<'_>, i: u32) -> Option<()> {
        let plan = facts.plan();
        let Loop::Collection(g) = &plan.iterations()[i as usize] else { return None };
        let Source::Value(row) = g.source() else { return None };
        let c = &plan.collections()[g.collection() as usize];
        if c.kind() != mech_engine::ComprehensionKind::Matrix
            || c.generators() != [i]
            || !super::shapes::single_dynamic_row(facts, g.collection())
            || !matches!(plan.blocks()[g.body() as usize].action(), Action::CollectionElement { iteration } if *iteration == i)
            || facts.read_roles(*row).ok()? != [Read::CollectionSource(i)]
        {
            return None;
        }
        let [producer] = facts.definition_sites(row.get()).ok()? else { return None };
        let cells = producer.site()?;
        let Action::LibraryCall { template, operands, .. } = plan.blocks()[cells as usize].action() else {
            return None;
        };
        let elem = library::fixed_vector_lanes(plan, template, operands)?;
        if !matches!(template.primitive(), P::MatrixHorizontal(_))
            || !library::word_vector_concat(template)
            || elem.checked_mul(operands.len())? > 16
            || operands.iter().any(|id| {
                matches!(plan.values()[id.get() as usize].definition().body(), super::S::Matrix { .. })
            })
            || after(plan, cells)? != g.initialize()
            || after(plan, g.exit())? != c.finish()
        {
            return None;
        }
        let words = elem * operands.len();
        let filter = after(plan, g.body())?;
        let block = &plan.blocks()[filter as usize];
        let Action::Scalar(Scalar::Primitive { op, operands, output }) = block.action() else { return None };
        if !matches!(
            op,
            Op::I64Eq
                | Op::I64Ne
                | Op::I64Lt
                | Op::I64Le
                | Op::I64Gt
                | Op::I64Ge
                | Op::U64Eq
                | Op::U64Ne
                | Op::BoolEq
                | Op::BoolNe
        ) || operands.iter().any(|&x| Some(x) == g.element())
        {
            return None;
        }
        let Term::Scalar(End::Branch { condition, yes, no }) = block.terminator() else { return None };
        let push = if matches!(plan.blocks()[yes as usize].action(), Action::Scalar(Scalar::None)) {
            after(plan, yes)?
        } else {
            yes
        };
        if condition != *output
            || no != g.latch()
            || push != c.push()
            || after(plan, push)? != g.latch()
            || !matches!(plan.blocks()[push as usize].action(),Action::CollectionPush{collection,value}
                if *collection==g.collection() && Some(*value)==g.element())
        {
            return None;
        }
        let [Read::Action(concat)] = facts.read_roles(c.output()).ok()? else { return None };
        let Action::LibraryCall { template, operands, output } = plan.blocks()[*concat as usize].action()
        else {
            return None;
        };
        let &[prefix, suffix] = operands.as_ref() else { return None };
        if after(plan, c.finish())? != *concat
            || !facts.strictly_dominates(c.finish(), *concat).ok()?
            || suffix != c.output()
            || !matches!(template.primitive(), P::MatrixHorizontal(_))
            || !library::word_vector_concat(template)
            || !matches!(plan.values()[prefix.get() as usize].definition().body(), super::S::Matrix { .. })
            || library::fixed_vector_lanes(plan, template, operands).is_some()
        {
            return None;
        }
        self.steps[*concat as usize] = Some(Append { prefix, output: *output, cells, filter, words });
        self.generators[i as usize] = true;
        for step in [c.begin(), cells, c.finish()] {
            self.omitted[step as usize] = true;
        }
        Some(())
    }

    pub(super) fn omits(&self, site: usize) -> bool {
        self.omitted[site]
    }

    pub(super) fn words(&self, site: u32) -> Option<usize> {
        self.steps[site as usize].map(|append| append.words)
    }

    pub(super) fn skipped(&self, i: u32) -> bool {
        self.generators[i as usize]
    }
    pub(super) fn emit(&self, flow: &mut Flow<'_, '_, '_>, site: usize) -> Result<bool> {
        if self.omitted[site] {
            return Ok(true);
        }
        let Some(append) = self.steps[site] else { return Ok(false) };
        let Action::LibraryCall { operands: items, .. } = flow.plan.blocks()[append.cells as usize].action()
        else {
            unreachable!()
        };
        let Action::Scalar(Scalar::Primitive { op, operands, .. }) =
            flow.plan.blocks()[append.filter as usize].action()
        else {
            unreachable!()
        };
        let args = operands.iter().map(|&id| flow.word(id)).collect::<Result<Vec<_>>>()?;
        let guard = primitive(&mut flow.body.b, *op, &args, flow.arithmetic_error);
        let mut cells = Vec::new();
        for &item in items {
            cells.extend(flow.get(item));
        }
        if flow.bank_append(append.output, &cells, Some(guard))? {
            return Ok(true);
        }
        let (data, count) = flow.body.array(&cells)?;
        let zero = flow.iconst(0);
        let count = flow.body.b.ins().select(guard, count, zero);
        let target = flow.buffer(append.output)?;
        let source = flow.word(append.prefix)?;
        let take = flow.iconst(u64::from(flow.can_take_prefix(append.prefix, append.output).is_some()));
        let status = flow.call("mech_thin_flow_extend_words", &[target, source, data, count, take])?;
        flow.check_status(status);
        flow.write(append.output, &[target])?;
        Ok(true)
    }
}
