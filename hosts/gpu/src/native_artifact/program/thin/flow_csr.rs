//! Recognize compressed adjacency constructed by symmetrizing a pair row.
//! The packed representation remains private to the generated entry.
use super::{
    Action, D, End, Flow, Helper, Id, Loop, NativeCollectionResult, NativeStructuralObservation,
    NativeStructuralStep, P, Plan, Read, Result, S, Scalar, Source, Term, U64, Value, ValueData,
    word_set_cardinality,
};
use crate::native_artifact::program::prepare::collection_reductions::after;
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::{
    NativeCollectionLoop, NativeProgramCollection, NativeProgramFacts, NativeScalarOp as Op,
};

#[path = "flow_csr_codegen.rs"]
mod codegen;

#[derive(Clone, Copy)]
enum GraphInput {
    Edges(Id),
    Text(super::pair_text::GraphText),
}

#[derive(Clone, Copy)]
pub(super) struct Graph {
    input: GraphInput,
    output: Id,
    continuation: u32,
    cache_coordinates: bool,
}

#[derive(Clone, Copy)]
pub(super) struct CoordinateIndex {
    width: Value,
    height: Value,
    order: Value,
    ranks: Value,
}

struct Pattern<'a, 'p> {
    facts: &'a NativeProgramFacts<'p>,
}

impl<'p> Pattern<'_, 'p> {
    fn plan(&self) -> &'p Plan {
        self.facts.plan()
    }

    fn library(&self, site: u32, op: P) -> Option<(&'p [Id], Id)> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.plan().blocks().get(site as usize)?.action()
        else {
            return None;
        };
        (template.primitive() == op).then_some((operands, *output))
    }

    fn scalar(&self, site: u32, op: Op) -> Option<(&'p [Id], Id)> {
        let Action::Scalar(Scalar::Primitive {
            op: actual,
            operands,
            output,
        }) = self.plan().blocks().get(site as usize)?.action()
        else {
            return None;
        };
        (*actual == op).then_some((operands, *output))
    }

    fn after(&self, site: u32) -> Option<u32> {
        after(self.plan(), site)
    }

    fn one(&self, word: Id) -> bool {
        self.plan().constants().iter().any(|constant| {
            constant.value() == word && matches!(constant.constant().data(), ValueData::U64(1))
        })
    }

    fn field(&self, site: u32, pair: Id, index: u32) -> Option<Id> {
        let Action::Structural {
            source,
            path,
            observation,
            output,
        } = self.plan().blocks().get(site as usize)?.action()
        else {
            return None;
        };
        (*source == pair && *observation == NativeStructuralObservation::U64
            && matches!(path.as_ref(), [NativeStructuralStep::TupleItem { ordinal }] if *ordinal == index))
            .then_some(*output)
    }

    fn row_is_open(&self, value: Id) -> bool {
        let schema = self.plan().values()[value.get() as usize].definition();
        let S::Matrix { dimensions, .. } = schema.body() else {
            return false;
        };
        let [D::Constant(1), D::Parameter(id)] = dimensions.as_ref() else {
            return false;
        };
        matches!(schema.dimension_parameters().get(id.get() as usize), Some(parameter)
            if parameter.lifetime() == mech_core::DimensionLifetime::Turn
                && parameter.lower_bound() == &D::Constant(0)
                && parameter.upper_bound().is_none())
    }

    fn collection(
        &self,
        begin: u32,
        kind: ComprehensionKind,
    ) -> Option<(&'p NativeProgramCollection, &'p NativeCollectionLoop)> {
        let Action::CollectionBegin { collection } =
            self.plan().blocks().get(begin as usize)?.action()
        else {
            return None;
        };
        let region = self.plan().collections().get(*collection as usize)?;
        let [iteration] = region.generators() else {
            return None;
        };
        let Loop::Collection(generator) = self.plan().iterations().get(*iteration as usize)? else {
            return None;
        };
        if region.begin() != begin
            || region.parent().is_some()
            || region.kind() != kind
            || !matches!(region.result(), NativeCollectionResult::Materialized)
            || (kind == ComprehensionKind::Matrix && !self.row_is_open(region.output()))
            || generator.collection() != *collection
            || generator.parent().is_some()
            || self.after(generator.initialize())? != generator.header()
            || self.after(generator.latch())? != generator.header()
            || self.after(generator.exit())? != region.finish()
            || self.after(region.push())? != generator.latch()
        {
            return None;
        }
        Some((region, generator))
    }

    fn pushes(
        &self,
        site: u32,
        region: &NativeProgramCollection,
        generator: &NativeCollectionLoop,
        value: Id,
    ) -> Option<()> {
        if site != region.push() {
            return None;
        }
        matches!(self.plan().blocks()[site as usize].action(), Action::CollectionPush { collection, value: item }
            if *collection == generator.collection() && *item == value).then_some(())
    }

    fn pairs(&self, begin: u32, reversed: bool) -> Option<(Id, Id, u32)> {
        let (region, generator) = self.collection(begin, ComprehensionKind::Set)?;
        let Source::Value(edges) = generator.source() else {
            return None;
        };
        let edge_type = self.plan().values()[edges.get() as usize]
            .definition()
            .body();
        if !super::aggregate_buffer(edge_type)
            || !matches!(edge_type, S::Matrix { element, .. }
                if matches!(element.as_ref(), S::Tuple(fields) if fields.as_ref() == [U64, U64]))
            || self.after(begin)? != generator.initialize()
            || word_set_cardinality(
                self.plan().values()[region.output().get() as usize].definition(),
            )
            .ok()?
            .is_some()
        {
            return None;
        }
        let [left, right] = [0, 1];
        let pair = generator.element()?;
        let a_site = self.after(generator.body())?;
        let a = self.field(a_site, pair, left)?;
        let b_site = self.after(a_site)?;
        let b = self.field(b_site, pair, right)?;
        let pack = self.after(b_site)?;
        let (items, output) = self.library(pack, P::CompositePack(2))?;
        if items != if reversed { [b, a] } else { [a, b] } {
            return None;
        }
        self.pushes(self.after(pack)?, region, generator, output)?;
        Some((*edges, region.output(), self.after(region.finish())?))
    }

    fn projection(&self, begin: u32, arcs: Id, ordinal: u32) -> Option<(Id, u32)> {
        let (region, generator) = self.collection(begin, ComprehensionKind::Matrix)?;
        if !matches!(generator.source(), Source::Value(row) if *row == arcs)
            || self.after(begin)? != generator.initialize()
        {
            return None;
        }
        let pair = generator.element()?;
        let a_site = self.after(generator.body())?;
        let a = self.field(a_site, pair, 0)?;
        let b_site = self.after(a_site)?;
        let b = self.field(b_site, pair, 1)?;
        self.pushes(
            self.after(b_site)?,
            region,
            generator,
            [a, b][ordinal as usize],
        )?;
        Some((region.output(), self.after(region.finish())?))
    }

    fn length(&self, site: u32, row: Id) -> Option<Id> {
        let (args, output) = self.library(site, P::SequenceLength)?;
        (args == [row]).then_some(output)
    }

    fn access(&self, site: u32, row: Id, index: Id) -> Option<Id> {
        let (args, output) = self.library(site, P::MatrixScalarAccess)?;
        (args == [row, index]).then_some(output)
    }

    fn with_one(&self, site: u32, op: Op, value: Id) -> Option<Id> {
        let ([a, b], output) = self.scalar(site, op)? else {
            return None;
        };
        (*a == value && self.one(*b)).then_some(output)
    }

    fn branch(&self, site: u32, condition: Id) -> Option<(u32, u32)> {
        let (no, yes) = self.facts.boolean_branch_edges(site, condition)?;
        Some((yes, no))
    }

    fn range(&self, site: u32, generator: &NativeCollectionLoop, end: Id) -> Option<()> {
        let Source::U64Range(cursor) = generator.source() else {
            return None;
        };
        let [start, limit] = cursor.operands();
        (cursor.template().primitive() == P::RangeInclusive
            && cursor.prepare() == site
            && *limit == end
            && self.one(*start)
            && self.after(site)? == generator.initialize())
        .then_some(())
    }

    fn starts(&self, begin: u32, sources: Id, end: Id) -> Option<(Id, u32)> {
        let (region, generator) = self.collection(begin, ComprehensionKind::Matrix)?;
        self.range(self.after(begin)?, generator, end)?;
        let index = generator.element()?;
        let first_site = self.after(generator.body())?;
        let first = self.with_one(first_site, Op::U64Eq, index)?;
        let last_site = self.after(first_site)?;
        let (args, last) = self.scalar(last_site, Op::U64Eq)?;
        if args != [index, end] {
            return None;
        }
        let either_site = self.after(last_site)?;
        let (args, either) = self.scalar(either_site, Op::BoolOr)?;
        if args != [first, last] {
            return None;
        }
        let (sentinel, mut interior) = self.cursor(self.after(either_site)?).boolean(either)?;
        let here = interior.library(P::MatrixScalarAccess, &[sources, index])?;
        let before = interior.one(Op::U64Sub, index)?;
        let prior = interior.library(P::MatrixScalarAccess, &[sources, before])?;
        let difference = interior.scalar(Op::U64Ne, &[here, prior])?;
        let (different, join) = interior.copy(difference)?;
        if !sentinel.copy_constant(different, join, |v| matches!(v, ValueData::Bool(true)))? {
            return None;
        }
        let (yes, no) = self.branch(join, different)?;
        if no != generator.latch() {
            return None;
        }
        self.pushes(
            Self::skip_bridge(self.plan(), yes)?,
            region,
            generator,
            index,
        )?;
        Some((region.output(), self.after(region.finish())?))
    }

    fn ids(&self, begin: u32, starts: Id, sources: Id) -> Option<(Id, u32)> {
        let (region, generator) = self.collection(begin, ComprehensionKind::Matrix)?;
        let len_site = self.after(begin)?;
        let end = self.length(len_site, starts)?;
        self.range(self.after(len_site)?, generator, end)?;
        let index = generator.element()?;
        let test = self.after(generator.body())?;
        let limit = self.length(test, starts)?;
        let comparison = self.after(test)?;
        let (args, inside) = self.scalar(comparison, Op::U64Lt)?;
        let (yes, no) = self.branch(comparison, inside)?;
        if args != [index, limit] || no != generator.latch() {
            return None;
        }
        let position_site = Self::skip_bridge(self.plan(), yes)?;
        let position = self.access(position_site, starts, index)?;
        let id_site = self.after(position_site)?;
        let id = self.access(id_site, sources, position)?;
        self.pushes(self.after(id_site)?, region, generator, id)?;
        Some((region.output(), self.after(region.finish())?))
    }

    fn skip_bridge(plan: &Plan, at: u32) -> Option<u32> {
        if matches!(
            plan.blocks().get(at as usize)?.action(),
            Action::Scalar(Scalar::None)
        ) {
            after(plan, at)
        } else {
            Some(at)
        }
    }

    fn copy_value(&self, site: u32) -> Option<(Id, Id)> {
        let Action::Scalar(Scalar::Copy { source, output }) =
            self.plan().blocks().get(site as usize)?.action()
        else {
            return None;
        };
        Some((*source, *output))
    }

    fn private(&self, start: u32, after: u32, result: Id) -> Option<()> {
        let plan = self.plan();
        let inside = |site: u32| (start..after).contains(&site);
        let region = plan.blocks().get(start as usize..after as usize)?;
        if region.is_empty() || plan.activation_boundary().is_some_and(inside) {
            return None;
        }
        // An optimizer may replace this region only at its single entry.
        for site in 0..plan.blocks().len() as u32 {
            if self
                .facts
                .successors(site)
                .ok()?
                .iter()
                .flatten()
                .any(|&to| {
                    if inside(site) {
                        to != after && !inside(to)
                    } else {
                        to != start && inside(to)
                    }
                })
            {
                return None;
            }
        }
        for block in region {
            let id = match block.action() {
                Action::Scalar(Scalar::Primitive { output, .. } | Scalar::Copy { output, .. })
                | Action::LibraryCall { output, .. }
                | Action::Structural { output, .. } => *output,
                Action::CollectionBegin { collection }
                | Action::CollectionFinish { collection } => {
                    plan.collections()[*collection as usize].output()
                }
                Action::CollectionElement { iteration } => {
                    let Loop::Collection(generator) = &plan.iterations()[*iteration as usize]
                    else {
                        return None;
                    };
                    generator.element()?
                }
                Action::PrepareU64Range { iteration } => {
                    let Loop::Collection(generator) = &plan.iterations()[*iteration as usize]
                    else {
                        return None;
                    };
                    generator.source().semantic_value()
                }
                Action::Scalar(Scalar::None)
                | Action::CollectionPush { .. }
                | Action::Initialize { .. }
                | Action::Latch { .. } => continue,
                _ => return None,
            };
            if id == result {
                continue;
            }
            if !self.facts.read_roles(id).ok()?.iter().all(|read| match *read {
                Read::Action(site) | Read::Terminator(site) => inside(site),
                Read::CollectionSource(i) => matches!(&plan.iterations()[i as usize], Loop::Collection(g) if inside(g.initialize())),
                _ => false,
            }) {
                return None;
            }
        }
        Some(())
    }

    fn graph(&self, start: u32) -> Option<Graph> {
        let (edges, forward, next) = self.pairs(start, false)?;
        let (same, reverse, union) = self.pairs(next, true)?;
        let (args, arcs) = self.library(union, P::SetUnion)?;
        if edges != same || args != [forward, reverse] {
            return None;
        }
        let (sources, next) = self.projection(self.after(union)?, arcs, 0)?;
        let (targets, length) = self.projection(next, arcs, 1)?;
        let len = self.length(length, sources)?;
        let end_site = self.after(length)?;
        let end = self.with_one(end_site, Op::U64Add, len)?;
        let (starts, ids) = self.starts(self.after(end_site)?, sources, end)?;
        let (ids, pack) = self.ids(ids, starts, sources)?;
        let (args, output) = self.library(pack, P::CompositePack(3))?;
        if args != [ids, starts, targets] {
            return None;
        }
        let continuation = self.after(pack)?;
        self.private(start, continuation, output)?;
        Some(Graph {
            input: GraphInput::Edges(edges),
            output,
            continuation,
            cache_coordinates: false,
        })
    }
}

// Reuse the canonical Bool match validation used by the layer search.
use super::layer_search::boolean_arms as flow_boolean_arms;

pub(super) fn graphs(facts: &NativeProgramFacts<'_>) -> Vec<Option<Graph>> {
    let plan = facts.plan();
    let pattern = Pattern { facts };
    let mut graphs = vec![None; plan.blocks().len()];
    if cfg!(feature = "thin-general") {
        return graphs;
    }
    for collection in plan
        .collections()
        .iter()
        .filter(|c| c.kind() == ComprehensionKind::Set && c.parent().is_none())
    {
        let start = collection.begin();
        graphs[start as usize] = pattern.graph(start);
    }
    graphs
}

impl Graph {
    pub(super) fn reads_text(self) -> bool {
        matches!(self.input, GraphInput::Text(_))
    }
}

// The native search may skip the source's lookup and frontier loops only
// after proving the complete compressed-row lookup and layer transition.
struct Cursor<'a, 'p> {
    pattern: &'a Pattern<'a, 'p>,
    site: u32,
}

impl<'p> Pattern<'_, 'p> {
    fn cursor(&self, site: u32) -> Cursor<'_, 'p> {
        Cursor {
            pattern: self,
            site,
        }
    }

    fn constant(&self, id: Id) -> Option<&'p ValueData> {
        self.plan()
            .constants()
            .iter()
            .find(|constant| constant.value() == id)
            .map(|constant| constant.constant().data())
    }

    // Understand the exhaustive dispatch on two booleans without depending
    // on the order of its cases or the identities of the extracted fields.
    fn tuple_arm(&self, mut site: u32, input: Id, values: [bool; 2]) -> Option<u32> {
        for _ in 0..8 {
            site = Self::skip_bridge(self.plan(), site)?;
            let block = self.plan().blocks().get(site as usize)?;
            let Action::Structural {
                source,
                path,
                observation,
                output,
            } = block.action()
            else {
                return Some(site);
            };
            let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
                return None;
            };
            if *source != input || *observation != NativeStructuralObservation::CanonicalValue {
                return None;
            }
            let (yes, no) = self.branch(site, *output)?;
            site = if *values.get(*ordinal as usize)? {
                yes
            } else {
                no
            };
        }
        None
    }

    fn tail(&self, site: u32) -> Option<&'p mech_engine::native_artifact::NativeTailLoop> {
        let Action::Initialize { iteration } = self.plan().blocks().get(site as usize)?.action()
        else {
            return None;
        };
        let Loop::Tail(tail) = self.plan().iterations().get(*iteration as usize)? else {
            return None;
        };
        (tail.initialize() == site).then_some(tail)
    }

    fn bound(&self, cursor: &mut Cursor<'_, 'p>, ids: Id, key: Id, end: Id) -> Option<Id> {
        let (args, inputs) = cursor.library_operands(P::CompositePack(4))?;
        let [labels, light, first, last] = args else {
            return None;
        };
        if *labels != ids || *light != key || !self.one(*first) || *last != end {
            return None;
        }
        let captured = cursor.fields::<3>(inputs, 1)?;
        let seed = cursor.library(P::CompositePack(3), &captured)?;
        let tail = self.tail(cursor.site)?;
        if tail.seed() != seed {
            return None;
        }
        let mut body = self.cursor(self.after(tail.body())?);
        let [key, lo, hi] = body.fields::<3>(tail.carrier(), 0)?;
        let length = body.scalar(Op::U64Sub, &[hi, lo])?;
        let (args, half) = body.scalar_operands(Op::U64Div)?;
        let [a, two] = args else {
            return None;
        };
        if *a != length || !matches!(self.constant(*two), Some(ValueData::U64(2))) {
            return None;
        }
        let pivot = body.scalar(Op::U64Add, &[lo, half])?;
        let done = body.scalar(Op::U64Eq, &[lo, hi])?;
        let (mut hit, mut test) = body.boolean(done)?;
        let item = test.library(P::MatrixScalarAccess, &[ids, pivot])?;
        let less = test.scalar(Op::U64Lt, &[item, key])?;
        let (mut upper, mut lower) = test.boolean(less)?;
        let next = upper.one(Op::U64Add, pivot)?;
        let advanced = upper.library(P::CompositePack(3), &[key, next, hi])?;
        let narrowed = lower.library(P::CompositePack(3), &[key, lo, pivot])?;
        if !upper.copies_to(advanced, tail.next(), tail.latch())
            || !lower.copies_to(narrowed, tail.next(), tail.latch())
            || !hit.copies_to(lo, tail.returned(), tail.finish())
        {
            return None;
        }
        cursor.site = self.after(tail.exit())?;
        (self.copy_value(tail.exit())? == (tail.returned(), tail.result())).then_some(tail.result())
    }

    fn position(&self, cursor: &mut Cursor<'_, 'p>, ids: Id, key: Id) -> Option<Id> {
        let count = cursor.library(P::SequenceLength, &[ids])?;
        let empty = cursor.test_constant(Op::U64Eq, count, |v| matches!(v, ValueData::U64(0)))?;
        let (absent, mut lookup) = cursor.boolean(empty)?;
        let first = lookup.index_constant(ids, 1)?;
        let last = lookup.index_constant(ids, -1)?;
        let lower = lookup.scalar(Op::U64Ge, &[key, first])?;
        let upper = lookup.scalar(Op::U64Le, &[key, last])?;
        let present = lookup.scalar(Op::BoolAnd, &[lower, upper])?;
        let extent = lookup.scalar(Op::U64Sub, &[last, first])?;
        let span = lookup.one(Op::U64Sub, count)?;
        let dense = lookup.scalar(Op::U64Eq, &[extent, span])?;
        let flags = lookup.library(P::CompositePack(2), &[present, dense])?;
        let miss = self.tuple_arm(lookup.site, flags, [false, false])?;
        if self.tuple_arm(lookup.site, flags, [false, true])? != miss {
            return None;
        }
        let mut miss = self.cursor(miss);
        let mut direct = self.cursor(self.tuple_arm(lookup.site, flags, [true, true])?);
        let mut sparse = self.cursor(self.tuple_arm(lookup.site, flags, [true, false])?);
        let miss = miss.compute_one_copy(Op::U64Add, count)?;
        let offset = direct.scalar(Op::U64Sub, &[key, first])?;
        let direct = direct.compute_one_copy(Op::U64Add, offset)?;
        let end = sparse.one(Op::U64Add, count)?;
        let search = self.bound(&mut sparse, ids, key, end)?;
        let (position, join) = sparse.copy(search)?;
        if miss != (position, join) || direct != (position, join) {
            return None;
        }
        let (present_position, merge) = self.copy_value(join)?;
        if present_position != position {
            return None;
        }
        let next = self.after(join)?;
        let (one, output) = self.copy_value(absent.site)?;
        if !self.one(one) || absent.copy(one)? != (merge, next) || output != merge {
            return None;
        }
        cursor.site = next;
        Some(merge)
    }

    fn edge_span(&self, cursor: &mut Cursor<'_, 'p>, graph: Id, key: Id) -> Option<Id> {
        let [ids, starts, _] = cursor.fields::<3>(graph, 0)?;
        let position = self.position(cursor, ids, key)?;
        let count = cursor.library(P::SequenceLength, &[ids])?;
        let inside = cursor.scalar(Op::U64Le, &[position, count])?;
        let (mut yes, no) = cursor.boolean(inside)?;
        let read = yes.library(P::MatrixScalarAccess, &[ids, position])?;
        let equal = yes.scalar(Op::U64Eq, &[read, key])?;
        let (exists, join) = yes.copy(equal)?;
        if !no.copy_constant(exists, join, |x| matches!(x, ValueData::Bool(false)))? {
            return None;
        }
        cursor.site = join;
        let (mut yes, mut no) = cursor.boolean(exists)?;
        let first = yes.library(P::MatrixScalarAccess, &[starts, position])?;
        let next = yes.one(Op::U64Add, position)?;
        let last = yes.library(P::MatrixScalarAccess, &[starts, next])?;
        let found = yes.library(P::CompositePack(2), &[first, last])?;
        let (args, empty) = no.library_operands(P::CompositePack(2))?;
        if args.len() != 2 || !args.iter().all(|&arg| self.one(arg)) {
            return None;
        }
        let (span, join) = yes.copy(found)?;
        if no.copy(empty)? != (span, join) {
            return None;
        }
        cursor.site = join;
        Some(span)
    }

    fn layer(
        &self,
        cursor: &mut Cursor<'_, 'p>,
        graph: Id,
        frontier: Id,
        previous: Id,
    ) -> Option<Id> {
        let neighbors = cursor.field(graph, 2)?;
        let Action::CollectionBegin { collection } =
            self.plan().blocks().get(cursor.site as usize)?.action()
        else {
            return None;
        };
        let region = self.plan().collections().get(*collection as usize)?;
        let [outer, inner] = region.generators() else {
            return None;
        };
        let (Loop::Collection(outer_loop), Loop::Collection(inner_loop)) = (
            &self.plan().iterations()[*outer as usize],
            &self.plan().iterations()[*inner as usize],
        ) else {
            return None;
        };
        if region.kind() != ComprehensionKind::Set
            || !matches!(region.result(), NativeCollectionResult::Materialized)
            || !matches!(outer_loop.source(), Source::Value(row) if *row == frontier)
            || self.after(region.begin())? != outer_loop.initialize()
            || self.after(outer_loop.initialize())? != outer_loop.header()
            || self.after(outer_loop.latch())? != outer_loop.header()
            || self.after(outer_loop.exit())? != region.finish()
            || self.after(inner_loop.initialize())? != inner_loop.header()
            || self.after(inner_loop.latch())? != inner_loop.header()
            || self.after(inner_loop.exit())? != outer_loop.latch()
            || self.after(region.push())? != inner_loop.latch()
        {
            return None;
        }
        let mut lookup = self.cursor(self.after(outer_loop.body())?);
        let span = self.edge_span(&mut lookup, graph, outer_loop.element()?)?;
        let [first, last] = lookup.fields::<2>(span, 0)?;
        let range = lookup.library(P::RangeInclusive, &[first, last])?;
        if lookup.site != inner_loop.initialize()
            || !matches!(inner_loop.source(), Source::Value(row) if *row == range)
        {
            return None;
        }
        let index = inner_loop.element()?;
        let mut read = self.cursor(self.after(inner_loop.body())?);
        let last = read.field(span, 1)?;
        let (args, less) = self.scalar(read.site, Op::U64Lt)?;
        let (yes, no) = self.branch(read.site, less)?;
        if args != [index, last] || no != inner_loop.latch() {
            return None;
        }
        read.site = Self::skip_bridge(self.plan(), yes)?;
        let light = read.library(P::MatrixScalarAccess, &[neighbors, index])?;
        self.pushes(read.site, region, inner_loop, light)?;
        cursor.site = self.after(region.finish())?;
        let visited = cursor.library(P::SetUnion, &[frontier, previous])?;
        cursor.library(P::SetDifference, &[region.output(), visited])
    }
}

impl<'p> Cursor<'_, 'p> {
    fn library_operands(&mut self, op: P) -> Option<(&'p [Id], Id)> {
        let result = self.pattern.library(self.site, op)?;
        self.site = self.pattern.after(self.site)?;
        Some(result)
    }

    fn library(&mut self, op: P, expected: &[Id]) -> Option<Id> {
        let (operands, output) = self.library_operands(op)?;
        (operands == expected).then_some(output)
    }

    fn scalar_operands(&mut self, op: Op) -> Option<(&'p [Id], Id)> {
        let result = self.pattern.scalar(self.site, op)?;
        self.site = self.pattern.after(self.site)?;
        Some(result)
    }

    fn scalar(&mut self, op: Op, expected: &[Id]) -> Option<Id> {
        let (operands, output) = self.scalar_operands(op)?;
        (operands == expected).then_some(output)
    }

    fn one(&mut self, op: Op, value: Id) -> Option<Id> {
        let result = self.pattern.with_one(self.site, op, value)?;
        self.site = self.pattern.after(self.site)?;
        Some(result)
    }

    fn field(&mut self, input: Id, index: u32) -> Option<Id> {
        let Action::Structural {
            source,
            path,
            observation,
            output,
        } = self
            .pattern
            .plan()
            .blocks()
            .get(self.site as usize)?
            .action()
        else {
            return None;
        };
        if *source != input
            || !matches!(
                observation,
                NativeStructuralObservation::U64 | NativeStructuralObservation::CanonicalValue
            )
            || !matches!(path.as_ref(), [NativeStructuralStep::TupleItem { ordinal }] if *ordinal == index)
        {
            return None;
        }
        self.site = self.pattern.after(self.site)?;
        Some(*output)
    }

    fn fields<const N: usize>(&mut self, input: Id, first: u32) -> Option<[Id; N]> {
        let mut fields = [input; N];
        for (i, field) in fields.iter_mut().enumerate() {
            *field = self.field(input, first + i as u32)?;
        }
        Some(fields)
    }

    fn boolean(&self, condition: Id) -> Option<(Self, Self)> {
        let (yes, no) = flow_boolean_arms(self.pattern.plan(), self.site, condition)?;
        Some((
            self.pattern
                .cursor(Pattern::skip_bridge(self.pattern.plan(), yes)?),
            self.pattern
                .cursor(Pattern::skip_bridge(self.pattern.plan(), no)?),
        ))
    }

    fn copy(&self, value: Id) -> Option<(Id, u32)> {
        let (source, output) = self.pattern.copy_value(self.site)?;
        (source == value).then_some((output, self.pattern.after(self.site)?))
    }

    fn copies_to(&mut self, mut value: Id, result: Id, end: u32) -> bool {
        for _ in 0..8 {
            if self.site == end {
                return value == result;
            }
            let Some(block) = self.pattern.plan().blocks().get(self.site as usize) else {
                return false;
            };
            match block.action() {
                Action::Scalar(Scalar::None) => {}
                Action::Scalar(Scalar::Copy { source, output }) if *source == value => {
                    value = *output
                }
                _ => return false,
            }
            let Term::Scalar(End::Jump(next)) = block.terminator() else {
                return false;
            };
            self.site = next;
        }
        false
    }

    fn copy_constant(
        &self,
        output: Id,
        continuation: u32,
        test: impl FnOnce(&ValueData) -> bool,
    ) -> Option<bool> {
        let (source, _) = self.pattern.copy_value(self.site)?;
        Some(test(self.pattern.constant(source)?) && self.copy(source)? == (output, continuation))
    }

    fn compute_one_copy(&mut self, op: Op, value: Id) -> Option<(Id, u32)> {
        let result = self.one(op, value)?;
        self.copy(result)
    }

    fn test_constant(
        &mut self,
        op: Op,
        value: Id,
        test: impl FnOnce(&ValueData) -> bool,
    ) -> Option<Id> {
        let ([left, right], output) = self.scalar_operands(op)? else {
            return None;
        };
        (*left == value && test(self.pattern.constant(*right)?)).then_some(output)
    }

    fn index_constant(&mut self, row: Id, index: i64) -> Option<Id> {
        let ([source, at], output) = self.library_operands(P::MatrixScalarAccess)? else {
            return None;
        };
        let integer = match self.pattern.constant(*at)? {
            ValueData::I64(i) => *i,
            ValueData::U64(i) | ValueData::Index(i) => i64::try_from(*i).ok()?,
            ValueData::F64(i) if i.bits() == (index as f64).to_bits() => index,
            _ => return None,
        };
        (*source == row && integer == index).then_some(output)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Search {
    graph: Id,
    seeds: Id,
    probes: Option<Id>,
    continuation: u32,
}

impl<'p> Pattern<'_, 'p> {
    fn search(
        &self,
        tail: &mech_engine::native_artifact::NativeTailLoop,
        graphs: &[Option<Graph>],
        builders: &[Option<super::library::CanonicalSetBuilder>],
        unions: &[Option<super::library::TaggedSetUnion>],
    ) -> Option<Search> {
        let continuation = super::layer_search::root_continuation(self.plan(), tail)?;
        let graph_proven = |graph| {
            graphs.iter().flatten().any(|candidate| {
                candidate.output == graph
                    && self
                        .facts
                        .strictly_dominates(candidate.continuation, tail.initialize())
                        == Ok(true)
            })
        };
        let mut path = self.cursor(self.after(tail.body())?);
        if let Some([graph, seeds, previous]) =
            super::layer_search::seed_operands(&self.facts, tail, 3)
        {
            if !graph_proven(*graph) || seeds != previous || !self.open_word_set(tail.result()) {
                return None;
            }
            let [local, frontier, previous] = path.fields::<3>(tail.carrier(), 0)?;
            let next = self.layer(&mut path, local, frontier, previous)?;
            let empty = path.empty_test(next)?;
            let (mut done, mut advance) = path.boolean(empty)?;
            let seed = advance.library(P::CompositePack(3), &[local, next, frontier])?;
            if !done.copies_to(frontier, tail.returned(), tail.finish())
                || !advance.copies_to(seed, tail.next(), tail.latch())
            {
                return None;
            }
            return Some(Search {
                graph: *graph,
                seeds: *seeds,
                probes: None,
                continuation,
            });
        }

        let [graph, depth, seeds, previous, probes, prior] =
            super::layer_search::seed_operands(&self.facts, tail, 6)?
        else {
            return None;
        };
        let kind = |id: Id| self.plan().values()[id.get() as usize].definition().body();
        if !graph_proven(*graph)
            || !matches!(self.constant(*depth), Some(ValueData::U64(0)))
            || ![seeds, previous, probes]
                .iter()
                .all(|&&id| super::word_set(kind(id)))
            || !self.same_seed(*seeds, *previous)
            || !self.empty_set(*prior)
            || !super::pair_set(kind(tail.result()))
            || word_set_cardinality(self.plan().values()[tail.result().get() as usize].definition())
                .ok()?
                .is_some()
        {
            return None;
        }
        let [local, depth, frontier, previous, pending, prior] =
            path.fields::<6>(tail.carrier(), 0)?;
        let (measured, remaining, site) = super::layer_search::observe_probes(
            self.plan(),
            path.site,
            builders,
            unions,
            depth,
            frontier,
            pending,
            prior,
        )?;
        path.site = site;
        let next = self.layer(&mut path, local, frontier, previous)?;
        let no_next = path.empty_test(next)?;
        let no_probes = path.empty_test(remaining)?;
        let done = path.scalar(Op::BoolOr, &[no_next, no_probes])?;
        let (mut done, mut advance) = path.boolean(done)?;
        let depth = advance.one(Op::U64Add, depth)?;
        let seed = advance.library(
            P::CompositePack(6),
            &[local, depth, next, frontier, remaining, measured],
        )?;
        if !done.copies_to(measured, tail.returned(), tail.finish())
            || !advance.copies_to(seed, tail.next(), tail.latch())
        {
            return None;
        }
        Some(Search {
            graph: *graph,
            seeds: *seeds,
            probes: Some(*probes),
            continuation,
        })
    }

    fn open_word_set(&self, id: Id) -> bool {
        let schema = self.plan().values()[id.get() as usize].definition();
        super::word_set(schema.body()) && word_set_cardinality(schema).ok() == Some(None)
    }

    fn empty_set(&self, id: Id) -> bool {
        matches!(self.constant(id), Some(ValueData::Set(set)) if set.elements().is_empty())
    }

    fn same_seed(&self, left: Id, right: Id) -> bool {
        let singleton = |id: Id| {
            let [definition] = self.facts.definition_sites(id.get()).ok()? else {
                return None;
            };
            let ([word], output) = self.library(definition.site()?, P::SetPack(1))? else {
                return None;
            };
            (output == id).then_some(*word)
        };
        left == right || singleton(left).is_some_and(|item| singleton(right) == Some(item))
    }
}

impl Cursor<'_, '_> {
    fn empty_test(&mut self, value: Id) -> Option<Id> {
        let ([source, empty], output) = self.library_operands(P::SetSubset)? else {
            return None;
        };
        (*source == value && self.pattern.empty_set(*empty)).then_some(output)
    }
}

pub(super) fn searches(
    facts: &NativeProgramFacts<'_>,
    graphs: &[Option<Graph>],
    builders: &[Option<super::library::CanonicalSetBuilder>],
    unions: &[Option<super::library::TaggedSetUnion>],
) -> Vec<Option<Search>> {
    let plan = facts.plan();
    let pattern = Pattern { facts };
    plan.iterations()
        .iter()
        .map(|item| {
            let Loop::Tail(tail) = item else {
                return None;
            };
            pattern.search(tail, graphs, builders, unions)
        })
        .collect()
}

#[derive(Clone, Copy)]
pub(super) struct Degrees {
    graph: Id,
    output: Id,
    continuation: u32,
}

impl<'p> Pattern<'_, 'p> {
    fn degrees(&self, site: u32, graph: Id) -> Option<Degrees> {
        let mut path = self.cursor(site);
        let [ids, starts, _] = path.fields::<3>(graph, 0)?;
        let (collection, loop_) = self.collection(path.site, ComprehensionKind::Matrix)?;
        let len_site = self.after(collection.begin())?;
        let count = self.length(len_site, starts)?;
        self.range(self.after(len_site)?, loop_, count)?;
        let index = loop_.element()?;
        let mut item = self.cursor(self.after(loop_.body())?);
        let count = item.library(P::SequenceLength, &[starts])?;
        let (args, limit) = self.scalar(item.site, Op::U64Lt)?;
        let (yes, no) = self.branch(item.site, limit)?;
        if args != [index, count] || no != loop_.latch() {
            return None;
        }
        item.site = Self::skip_bridge(self.plan(), yes)?;
        let id = item.library(P::MatrixScalarAccess, &[ids, index])?;
        let next = item.one(Op::U64Add, index)?;
        let stop = item.library(P::MatrixScalarAccess, &[starts, next])?;
        let begin = item.library(P::MatrixScalarAccess, &[starts, index])?;
        let degree = item.scalar(Op::U64Sub, &[stop, begin])?;
        let pair = item.library(P::CompositePack(2), &[id, degree])?;
        self.pushes(item.site, collection, loop_, pair)?;
        let output = collection.output();
        let continuation = self.after(collection.finish())?;
        self.private(site, continuation, output)?;
        Some(Degrees {
            graph,
            output,
            continuation,
        })
    }

    fn native_readers(
        &self,
        graph: Graph,
        degrees: &[Option<Degrees>],
        searches: &[Option<Search>],
    ) -> Option<()> {
        let plan = self.plan();
        let permitted = |site| {
            if degrees.iter().enumerate().any(|(entry, degree)| {
                degree.is_some_and(|d| {
                    d.graph == graph.output && (entry as u32..d.continuation).contains(&site)
                })
            }) {
                return true;
            }
            let Some(block) = plan.blocks().get(site as usize) else {
                return false;
            };
            let Action::LibraryCall {
                template, output, ..
            } = block.action()
            else {
                return false;
            };
            if !matches!(template.primitive(), P::CompositePack(_)) {
                return false;
            }
            let Ok([Read::LoopSeed(iteration)]) = self.facts.read_roles(*output) else {
                return false;
            };
            searches[*iteration as usize].is_some_and(|search| search.graph == graph.output)
        };
        let uses = self.facts.read_roles(graph.output).ok()?;
        (!uses.is_empty()
            && uses
                .iter()
                .all(|read| matches!(*read, Read::Action(site) if permitted(site))))
        .then_some(())
    }
}

pub(super) fn degree_projections(facts: &NativeProgramFacts<'_>, graphs: &[Option<Graph>]) -> Vec<Option<Degrees>> {
    let plan = facts.plan();
    let pattern = Pattern { facts };
    let mut degrees = vec![None; plan.blocks().len()];
    for graph in graphs.iter().flatten() {
        let Ok(reads) = pattern.facts.read_roles(graph.output) else {
            continue;
        };
        for &read in reads {
            if let Read::Action(site) = read {
                degrees[site as usize] = pattern.degrees(site, graph.output);
            }
        }
    }
    degrees
}

pub(super) fn parse_private_graphs(
    facts: &NativeProgramFacts<'_>,
    graphs: &mut [Option<Graph>],
    degrees: &[Option<Degrees>],
    searches: &[Option<Search>],
    pairs: &super::pair_text::Batches,
) {
    let pattern = Pattern { facts };
    let candidates: Vec<_> = graphs
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(site, graph)| {
            let graph = graph?;
            pattern.native_readers(graph, degrees, searches)?;
            let GraphInput::Edges(edges) = graph.input else {
                return None;
            };
            let (start, text) = pairs.private_graph_input(facts, edges, site as u32)?;
            // Amortize the coordinate check only when the source reuses
            // the same index across multiple recognized searches.
            let cache_coordinates = searches
                .iter()
                .flatten()
                .filter(|search| search.graph == graph.output)
                .take(2)
                .count() == 2;
            Some((
                site,
                start,
                Graph {
                    input: GraphInput::Text(text),
                    cache_coordinates,
                    ..graph
                },
            ))
        })
        .collect();
    for (site, start, graph) in candidates {
        graphs[site] = None;
        graphs[start as usize] = Some(graph);
    }
}
