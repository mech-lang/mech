//! Recognize a fixed point of deflationary, symmetric min-plus updates.
//! The proof follows the selected primitive operations, both fold transfers,
//! the exact comparison domain and the return. No source identifiers or
//! particular graph, input sizes, vertex ordering or caller are assumed.
use super::{
    Action, CountKeyKind, End, Id, Loop, NativeStructuralObservation as Obs,
    NativeStructuralStep as Step, P, Plan, Read, S, Scalar, Source, Term, U64, ValueData,
    aggregate_buffer, layer_search, shapes, unrestricted_row,
};
use crate::native_artifact::program::prepare::collection_reductions::{after, generator};
use mech_engine::native_artifact::{NativeProgramFacts, NativeScalarOp as Op, NativeTailLoop};

#[path = "flow_certificate.rs"]
pub(super) mod certificate;
#[path = "flow_relaxation_codegen.rs"]
mod codegen;
pub(super) use codegen::Schedules;

#[derive(Clone, Copy, Debug)]
struct Relaxation {
    edges: Id,
    seed: Id,
    cap: Id,
    bounded_seed: bool,
}

#[derive(Clone, Copy)]
struct Cursor<'p> {
    plan: &'p Plan,
    site: u32,
}

impl<'p> Cursor<'p> {
    fn constant(self, id: Id) -> Option<&'p ValueData> {
        self.plan
            .constants()
            .iter()
            .find(|c| c.value() == id)
            .map(|c| c.constant().data())
    }

    fn number(self, id: Id, n: u64) -> Option<()> {
        matches!(self.constant(id), Some(ValueData::U64(value)) if *value == n).then_some(())
    }

    fn action(self) -> Option<&'p Action> {
        Some(self.plan.blocks().get(self.site as usize)?.action())
    }

    fn next(&mut self) -> Option<&'p Action> {
        let a = self.action()?;
        self.site = after(self.plan, self.site)?;
        Some(a)
    }

    fn bridge(self, site: u32) -> Option<Self> {
        let mut path = Self { site, ..self };
        if matches!(path.action()?, Action::Scalar(Scalar::None))
            && matches!(
                self.plan.blocks()[site as usize].terminator(),
                Term::Scalar(End::Jump(_))
            )
        {
            path.next()?;
        }
        Some(path)
    }

    fn project(&mut self, carrier: Id, field: u32) -> Option<Id> {
        let Action::Structural {
            source,
            path,
            observation: Obs::U64 | Obs::CanonicalValue,
            output,
        } = self.next()?
        else {
            return None;
        };
        (*source == carrier
            && matches!(path.as_ref(), [Step::TupleItem { ordinal }] if *ordinal == field))
        .then_some(*output)
    }

    fn copy(&mut self, from: Id) -> Option<Id> {
        let Action::Scalar(Scalar::Copy { source, output }) = self.next()? else {
            return None;
        };
        (*source == from).then_some(*output)
    }

    fn call(&mut self, operation: P, args: &[Id]) -> Option<Id> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.next()?
        else {
            return None;
        };
        (template.primitive() == operation && operands.as_ref() == args).then_some(*output)
    }

    fn binary(&mut self, operation: Op, args: [Id; 2]) -> Option<Id> {
        let Action::Scalar(Scalar::Primitive {
            op,
            operands,
            output,
        }) = self.next()?
        else {
            return None;
        };
        (*op == operation && operands.as_ref() == args).then_some(*output)
    }

    // A comprehension guard (or a fold exit) branches in the comparison block.
    fn guard(&mut self, operation: Op, args: [Id; 2]) -> Option<Self> {
        let Action::Scalar(Scalar::Primitive {
            op,
            operands,
            output,
        }) = self.action()?
        else {
            return None;
        };
        let Term::Scalar(End::Branch { condition, yes, no }) =
            self.plan.blocks()[self.site as usize].terminator()
        else {
            return None;
        };
        if *op != operation || operands.as_ref() != args || condition != *output {
            return None;
        }
        *self = self.bridge(yes)?;
        self.bridge(no)
    }

    fn arms(self, predicate: Id) -> Option<(Self, Self)> {
        let block = self.plan.blocks().get(self.site as usize)?;
        if !matches!(block.action(), Action::Scalar(Scalar::None)) {
            return None;
        }
        let (yes, no) = match block.terminator() {
            Term::Scalar(End::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) if left == predicate => match self.constant(right)? {
                ValueData::Bool(true) => (yes, no),
                ValueData::Bool(false) => (no, yes),
                _ => return None,
            },
            Term::Scalar(End::Branch { condition, yes, no }) if condition == predicate => (yes, no),
            _ => return None,
        };
        Some((self.bridge(yes)?, self.bridge(no)?))
    }

    fn minimum(&mut self, x: Id, y: Id) -> Option<Id> {
        let test = self.binary(Op::U64Lt, [x, y])?;
        let (mut yes, mut no) = self.arms(test)?;
        let result = yes.copy(x)?;
        if no.copy(y)? != result || yes.site != no.site {
            return None;
        }
        *self = yes;
        Some(result)
    }

    // Both proposals must read the previous version. The second write must
    // preserve the first, even when both endpoints denote the same cell.
    fn lower_cell(&mut self, old: Id, dest: Id, x: Id, y: Id, weight: Id) -> Option<Id> {
        let a = self.call(P::MatrixScalarAccess, &[old, x])?;
        let b = self.call(P::MatrixScalarAccess, &[old, y])?;
        let via = self.binary(Op::U64Add, [b, weight])?;
        let min = self.minimum(a, via)?;
        self.call(P::MatrixIndexedReplace, &[dest, min, x])
    }

    fn fold(&mut self, owner: u32, edges: Id, old: Id) -> Option<(Id, Id)> {
        let length = self.call(P::SequenceLength, &[edges])?;
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.next()?
        else {
            return None;
        };
        let &[start, one] = operands.as_ref() else {
            return None;
        };
        self.number(one, 1)?;
        let Action::Initialize { iteration } = self.action()? else {
            return None;
        };
        let Loop::Tail(fold) = self.plan.iterations().get(*iteration as usize)? else {
            return None;
        };
        if template.primitive() != P::CompositePack(2)
            || start != old
            || *output != fold.seed()
            || fold.parent() != Some(owner)
            || fold.initialize() != self.site
        {
            return None;
        }
        let mut inner = self.bridge(fold.body())?;
        let row = inner.project(fold.carrier(), 0)?;
        let index = inner.project(fold.carrier(), 1)?;
        let mut exit = inner.guard(Op::U64Le, [index, length])?;
        let edge = inner.call(P::MatrixScalarAccess, &[edges, index])?;
        let a = inner.project(edge, 0)?;
        let b = inner.project(edge, 1)?;
        let raw = inner.project(edge, 2)?;
        let Action::Scalar(Scalar::Primitive { operands, .. }) = inner.action()? else {
            return None;
        };
        let &[_, cap] = operands.as_ref() else {
            return None;
        };
        let weight = inner.minimum(raw, cap)?;
        let first = inner.lower_cell(row, row, a, b, weight)?;
        let both = inner.lower_cell(row, first, b, a, weight)?;
        let next = inner.binary(Op::U64Add, [index, one])?;
        let pair = inner.call(P::CompositePack(2), &[both, next])?;
        if inner.copy(pair)? != fold.next() || inner.site != fold.latch() {
            return None;
        }
        let value = exit.project(fold.carrier(), 0)?;
        exit.project(fold.carrier(), 1)?;
        if exit.copy(value)? != fold.returned()
            || exit.site != fold.exit()
            || exit.copy(fold.returned())? != fold.result()
        {
            return None;
        }
        *self = exit;
        Some((fold.result(), cap))
    }

    // Prove the predicate enumerates every cell exactly once and counts just
    // strict improvements. Intermediate counts cannot exceed the row length.
    fn improved(&mut self, facts: &NativeProgramFacts<'_>, old: Id, row: Id) -> Option<Id> {
        let Action::CollectionBegin { collection } = self.next()? else {
            return None;
        };
        let c = self.plan.collections().get(*collection as usize)?;
        let (iteration, g) = generator(self.plan, *collection)?;
        let Source::U64Range(range) = g.source() else {
            return None;
        };
        let &[zero, end] = range.operands();
        self.number(zero, 0)?;
        if !shapes::single_dynamic_row(facts, *collection)
            || range.template().primitive() != P::RangeInclusive
            || self.call(P::SequenceLength, &[row])? != end
            || self.site != range.prepare()
            || !matches!(self.next()?, Action::PrepareU64Range{iteration:i} if *i==iteration)
            || self.site != g.initialize()
        {
            return None;
        }
        let i = g.element()?;
        let mut body = self.bridge(after(self.plan, g.body())?)?;
        if body.guard(Op::U64Gt, [i, zero])?.site != g.latch() {
            return None;
        }
        let v = body.call(P::MatrixScalarAccess, &[row, i])?;
        let prior = body.call(P::MatrixScalarAccess, &[old, i])?;
        if body.guard(Op::U64Lt, [v, prior])?.site != g.latch() || body.site != c.push() {
            return None;
        }
        let Action::CollectionPush { value, .. } = body.action()? else {
            return None;
        };
        if !matches!(
            body.constant(*value)?,
            ValueData::U64(_) | ValueData::I64(_) | ValueData::F64(_) | ValueData::Bool(_)
        ) {
            return None;
        }
        self.site = after(self.plan, c.finish())?;
        if facts.read_roles(c.output()).ok()? != [Read::Action(self.site)] {
            return None;
        }
        let count = self.call(P::SequenceLength, &[c.output()])?;
        self.binary(Op::U64Gt, [count, zero])
    }
}

// A uniform unsigned row followed by one zero replacement is still
// bounded by the fill value. The checked replacement executes normally.
fn bounded_seed(facts: &NativeProgramFacts<'_>, seed: Id, cap: Id) -> Option<()> {
    let plan = facts.plan();
    let [definition] = facts.definition_sites(seed.get()).ok()? else {
        return None;
    };
    let cursor = Cursor {
        plan,
        site: definition.site()?,
    };
    let Action::LibraryCall {
        template,
        operands,
        output,
    } = cursor.action()?
    else {
        return None;
    };
    let &[row, value, _] = operands.as_ref() else {
        return None;
    };
    cursor.number(value, 0)?;
    if seed != *output || template.primitive() != P::MatrixIndexedReplace {
        return None;
    }
    for uniform in facts.uniform_unsigned_collections() {
        let Loop::Collection(g) = &plan.iterations()[uniform.iteration() as usize] else {
            continue;
        };
        if !uniform.filtered()
            && uniform.word() == cap
            && plan.collections()[g.collection() as usize].output() == row
            && shapes::single_dynamic_row(facts, g.collection())
        {
            return Some(());
        }
    }
    None
}

fn prove(
    facts: &NativeProgramFacts<'_>,
    iteration: u32,
    tail: &NativeTailLoop,
) -> Option<Relaxation> {
    let plan = facts.plan();
    let &[edges, seed] = layer_search::seed_operands(facts, tail, 2)? else {
        return None;
    };
    let schema = |id: Id| plan.values()[id.get() as usize].definition();
    let kind = schema(edges).body();
    if !aggregate_buffer(kind)
        || !matches!(kind,S::Matrix { element,.. }
        if matches!(element.as_ref(), S::Tuple(fields) if fields.as_ref() == [U64,U64,U64]))
        || !unrestricted_row(schema(seed), CountKeyKind::U64)
    {
        return None;
    }
    let mut path = Cursor {
        plan,
        site: tail.body(),
    }
    .bridge(tail.body())?;
    let graph = path.project(tail.carrier(), 0)?;
    let old = path.project(tail.carrier(), 1)?;
    let (row, cap) = path.fold(iteration, graph, old)?;
    // A changing or edge-dependent cap could turn a previously infallible
    // addition into a checked failure on a reordered visit.
    if path.constant(cap).is_none() {
        let [definition] = facts.definition_sites(cap.get()).ok()? else {
            return None;
        };
        if !facts
            .strictly_dominates(definition.site()?, tail.initialize())
            .ok()?
        {
            return None;
        }
    }
    let improved = path.improved(facts, old, row)?;
    let (mut again, mut done) = path.arms(improved)?;
    let pair = again.call(P::CompositePack(2), &[graph, row])?;
    if again.copy(pair)? != tail.next() || again.site != tail.latch() {
        return None;
    }
    let result = done.copy(row)?;
    if done.copy(result)? != tail.returned()
        || done.site != tail.exit()
        || !matches!(done.action()?,Action::Scalar(Scalar::Copy{source,output})
            if *source==tail.returned() && *output==tail.result())
    {
        return None;
    }
    Some(Relaxation {
        edges,
        seed,
        cap,
        bounded_seed: bounded_seed(facts, seed, cap).is_some(),
    })
}

#[cfg(test)]
#[path = "flow_relaxation_tests.rs"]
mod tests;
