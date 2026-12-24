//! Prove that a pure batch projects selected pairs from a min-plus closure.
//! The only varying capture must supply a filtered column of weights. None of
//! the endpoints, loop bounds or other outputs may depend on that capture.
//! Thus the entire topology is invariant as long as the filter bits agree.
use super::super::Scope;
use super::{
    Action, Cursor, End, Id, Loop, NativeProgramFacts, Op, P, Read, S, Source, Term, U64,
    ValueData, after, generator, prove, shapes,
};

#[derive(Clone, Copy, Debug)]
pub(in super::super) struct Projection {
    pub(in super::super) input: Id,
    pub(in super::super) prefix: Id,
    pub(in super::super) edges: Id,
    pub(in super::super) vertices: Id,
    pub(in super::super) selected: Id,
    pub(in super::super) count: u64,
    pub(in super::super) cap: Id,
    pub(in super::super) start: u32,
    pub(in super::super) latch: u32,
}

impl Cursor<'_> {
    fn inclusive(&mut self, id: u32, begin: u64) -> Option<(Id, Id)> {
        let Loop::Collection(g) = &self.plan.iterations()[id as usize] else {
            return None;
        };
        let Source::U64Range(r) = g.source() else {
            return None;
        };
        let &[first, last] = r.operands();
        self.number(first, begin)?;
        if r.template().primitive() != P::RangeInclusive
            || r.prepare() != self.site
            || !matches!(self.next()?,Action::PrepareU64Range{iteration} if *iteration==id)
            || self.site != g.initialize()
        {
            return None;
        }
        self.site = after(self.plan, g.body())?;
        Some((g.element()?, last))
    }
}

pub(in super::super) fn project(
    facts: &NativeProgramFacts<'_>,
    outer: u32,
    captures: &[Id],
) -> Option<Projection> {
    let p = facts.plan();
    let stable =
        |v: Id| p.value_scopes()[v.get() as usize] == (Scope::Immutable { iteration: None });
    let mut changing = captures.iter().copied().filter(|&v| !stable(v));
    let input = changing.next()?;
    let body = |v: Id| p.values()[v.get() as usize].definition().body();
    if changing.next().is_some()
        || !matches!(body(input),S::Matrix{element,..} if element.as_ref()==&U64)
    {
        return None;
    }
    let Loop::Collection(batch) = &p.iterations()[outer as usize] else {
        return None;
    };
    let out = &p.collections()[batch.collection() as usize];
    let &[_, gather] = out.generators() else {
        return None;
    };
    let Loop::Collection(flat) = &p.iterations()[gather as usize] else {
        return None;
    };
    let Source::Value(result) = *flat.source() else {
        return None;
    };
    let (ci, proj) = p
        .collections()
        .iter()
        .enumerate()
        .find(|(_, c)| c.output() == result)?;
    let &[a, b] = proj.generators() else {
        return None;
    };
    let Loop::Collection(src) = &p.iterations()[a as usize] else {
        return None;
    };
    let Loop::Collection(dst) = &p.iterations()[b as usize] else {
        return None;
    };
    let act = |s: u32| p.blocks()[s as usize].action();
    let next = |s| after(p, s);
    let pushes = |site: u32, val: Id, c: u32| matches!(act(site),Action::CollectionPush{collection,value} if *collection==c && *value==val);
    if proj.parent() != Some(outer)
        || !shapes::single_dynamic_row(facts, ci as u32)
        || next(proj.finish())? != flat.initialize()
        || next(flat.body())? != out.push()
        || !pushes(out.push(), flat.element()?, batch.collection())
        || next(out.push())? != flat.latch()
        || next(flat.exit())? != batch.latch()
        || next(src.exit())? != proj.finish()
        || next(dst.exit())? != src.latch()
        || next(proj.push())? != dst.latch()
        || facts.read_roles(result).ok()? != [Read::CollectionSource(gather)]
    {
        return None;
    }
    let mut path = Cursor {
        plan: p,
        site: next(proj.begin())?,
    };
    let (i, n) = path.inclusive(a, 0)?;
    let ValueData::U64(count) = *path.constant(n)? else {
        return None;
    };
    if !(2..=64).contains(&count) {
        return None;
    }
    let Source::U64Range(r) = src.source() else {
        return None;
    };
    let zero = r.operands()[0];
    if path.guard(Op::U64Gt, [i, zero])?.site != src.latch() {
        return None;
    }
    let Action::LibraryCall { operands, .. } = path.action()? else {
        return None;
    };
    let selected = *operands.first()?;
    let start = path.call(P::MatrixScalarAccess, &[selected, i])?;
    let len = path.call(P::SequenceLength, &[selected])?;
    if path.guard(Op::U64Lt, [i, len])?.site != src.latch() {
        return None;
    }
    let Action::CollectionBegin { collection } = path.next()? else {
        return None;
    };
    let uniform = &p.collections()[*collection as usize];
    let (fill, fill_loop) = generator(p, *collection)?;
    let (_, vertices) = path.inclusive(fill, 1)?;
    if path.site != uniform.push() {
        return None;
    }
    let Action::CollectionPush { value, .. } = act(uniform.push()) else {
        return None;
    };
    let cap = *value;
    if next(uniform.push())? != fill_loop.latch() || !stable(cap) {
        return None;
    }
    path.site = next(uniform.finish())?;
    let seed = path.call(P::MatrixIndexedReplace, &[uniform.output(), zero, start])?;
    let Action::LibraryCall { operands, .. } = path.action()? else {
        return None;
    };
    let edges = *operands.first()?;
    let state = path.call(P::CompositePack(2), &[edges, seed])?;
    let Action::Initialize { iteration } = path.action()? else {
        return None;
    };
    let Loop::Tail(tail) = &p.iterations()[*iteration as usize] else {
        return None;
    };
    let witness = prove(facts, *iteration, tail)?;
    if tail.seed() != state
        || witness.edges != edges
        || witness.cap != cap
        || witness.seed != seed
        || !witness.bounded_seed
    {
        return None;
    }
    path.site = tail.exit();
    if path.copy(tail.returned())? != tail.result() {
        return None;
    }
    let (j, m) = path.inclusive(b, 0)?;
    if m != n || path.guard(Op::U64Gt, [j, zero])?.site != dst.latch() {
        return None;
    }
    let finish = path.call(P::MatrixScalarAccess, &[selected, j])?;
    if path.guard(Op::U64Gt, [j, i])?.site != dst.latch() {
        return None;
    }
    let value = path.call(P::MatrixScalarAccess, &[tail.result(), finish])?;
    if path.site != proj.push() || !pushes(proj.push(), value, ci as u32) {
        return None;
    }

    // Follow the unique data flow from the changing input to the third
    // field. Replacing each live weight by its ordinal must preserve every
    // branch taken by the rest of the generator.
    let only = |v: Id| -> Option<u32> {
        let [d] = facts.definition_sites(v.get()).ok()? else {
            return None;
        };
        d.site()
    };
    // A projection can only be hoisted over the source and target
    // generators when all of its dimensions are already available.
    for value in [vertices, selected, edges] {
        if path.constant(value).is_none()
            && !facts.definition_sites(value.get()).ok()?.iter().all(|d| {
                d.site()
                    .is_some_and(|site| facts.strictly_dominates(site, proj.begin()) == Ok(true))
            })
        {
            return None;
        }
    }
    let concat = only(edges)?;
    let Action::LibraryCall {
        template, operands, ..
    } = act(concat)
    else {
        return None;
    };
    let &[prefix, suffix] = operands.as_ref() else {
        return None;
    };
    if !matches!(template.primitive(), P::MatrixHorizontal(_))
        || !stable(suffix)
        || facts.read_roles(edges).ok()? != [Read::Action(only(state)?)]
        || facts.read_roles(prefix).ok()? != [Read::Action(concat)]
    {
        return None;
    }
    let (pc, part) = p
        .collections()
        .iter()
        .enumerate()
        .find(|(_, c)| c.output() == prefix)?;
    if !shapes::single_dynamic_row(facts, pc as u32)
        || part.parent() != Some(outer)
        || !matches!(act(part.push()),Action::CollectionPush{collection,..} if *collection==pc as u32)
    {
        return None;
    }
    let Action::CollectionPush { value: triple, .. } = act(part.push()) else {
        return None;
    };
    let pack = only(*triple)?;
    let Action::LibraryCall {
        template, operands, ..
    } = act(pack)
    else {
        return None;
    };
    let &[x, y, cost] = operands.as_ref() else {
        return None;
    };
    if x == cost
        || y == cost
        || template.primitive() != P::CompositePack(3)
        || facts.read_roles(*triple).ok()? != [Read::Action(part.push())]
    {
        return None;
    }
    let lookup = only(cost)?;
    let Action::LibraryCall {
        template, operands, ..
    } = act(lookup)
    else {
        return None;
    };
    if template.primitive() != P::MatrixScalarAccess || operands[0] != input || operands[1] == input
    {
        return None;
    }
    let check = next(lookup)?;
    let Action::Scalar(super::Scalar::Primitive {
        op: Op::U64Lt,
        operands,
        output,
    }) = act(check)
    else {
        return None;
    };
    let guarded = matches!(p.blocks()[check as usize].terminator(),
        Term::Scalar(End::Branch{condition,..}) if condition==*output);
    let other_reads_outside = facts.read_roles(input).ok()?.iter().all(|read| {
        matches!(read, Read::Action(site) if *site==lookup
            || *site<batch.initialize() || *site>=batch.exit())
    });
    if operands.as_ref() != [cost, cap]
        || facts.read_roles(cost).ok()? != [Read::Action(check), Read::Action(pack)]
        || facts.read_roles(*output).ok()? != [Read::Terminator(check)]
        || !guarded
        || !other_reads_outside
    {
        return None;
    }
    Some(Projection {
        input,
        prefix,
        edges,
        vertices,
        selected,
        count,
        cap,
        start: proj.begin(),
        latch: batch.latch(),
    })
}
