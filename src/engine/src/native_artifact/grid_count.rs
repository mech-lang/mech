//! Prove typed grid traversals before replacing any operations.
use super::{
    NativeCollectionLoop, NativeCollectionPrimitive as P, NativeCollectionResult,
    NativeCollectionSource, NativeControlLoop, NativeIterationAction as A, NativeIterationBlock,
    NativeIterationTerminator as T, NativeMatchAction as Scalar, NativeMatchTerminator as End,
    NativeMatchValue as V, NativeProgramArtifactPlan as Plan, NativeProgramFacts as Facts,
    NativeProgramReadRole as Read, NativeScalarOp as Op,
};
use crate::{
    ComprehensionKind,
    resident::collection_reductions::{CountKeyKind, unrestricted_row},
};
use mech_core::{IntegerWidth, SchemaBody, ValueData};

#[path = "rotated_grid_count.rs"]
mod rotated;
pub use rotated::NativeRotatedSquareCount;

fn u64_body() -> SchemaBody {
    SchemaBody::UnsignedInteger(IntegerWidth::W64)
}

fn length_consumer(plan: &Plan, facts: &Facts<'_>, producer: V) -> bool {
    length_site(plan, facts, producer).is_some()
}

fn length_site(plan: &Plan, facts: &Facts<'_>, producer: V) -> Option<u32> {
    let [Read::Action(consumer)] = facts.read_roles(producer).ok()? else {
        return None;
    };
    matches!(
        plan.blocks()[*consumer as usize].action(),
        A::LibraryCall { template, operands, .. }
            if template.primitive() == P::SequenceLength && operands.as_ref() == [producer]
    ).then_some(*consumer)
}

fn jump(plan: &Plan, site: u32) -> Option<u32> {
    match plan.blocks().get(site as usize)?.terminator() {
        T::Scalar(End::Jump(to)) => Some(to),
        _ => None,
    }
}
// Skip only empty unconditional bridges. A bounded walk declines cyclic CFGs.
fn after(plan: &Plan, site: u32) -> Option<u32> {
    let mut to = jump(plan, site)?;
    for _ in 0..8 {
        let block = plan.blocks().get(to as usize)?;
        if !matches!(block.action(), A::Scalar(Scalar::None))
            || !matches!(block.terminator(), T::Scalar(End::Jump(_)))
        {
            return Some(to);
        }
        to = jump(plan, to)?;
    }
    None
}
struct Cursor<'a> {
    plan: &'a Plan,
    at: u32,
}

impl<'a> Cursor<'a> {
    fn block(&self) -> Option<&'a NativeIterationBlock> {
        self.plan.blocks().get(self.at as usize)
    }

    fn advance(&mut self) -> Option<()> {
        self.at = after(self.plan, self.at)?;
        Some(())
    }

    fn primitive(&self, op: Op, expected: impl FnOnce(&[V]) -> bool) -> Option<V> {
        let A::Scalar(Scalar::Primitive {
            op: actual,
            operands,
            output,
        }) = self.block()?.action()
        else {
            return None;
        };
        (*actual == op && expected(operands)).then_some(*output)
    }

    fn scalar(&mut self, op: Op, operands: &[V]) -> Option<V> {
        let output = self.primitive(op, |actual| actual == operands)?;
        self.advance()?;
        Some(output)
    }

    fn increment(&mut self, value: V) -> Option<V> {
        let output = self.primitive(
            Op::U64Add,
            |operands| matches!(operands, [v, one] if *v == value && is_one(self.plan, *one)),
        )?;
        self.advance()?;
        Some(output)
    }

    fn library_call(&self, op: P, result: &SchemaBody) -> Option<(&'a [V], V)> {
        let A::LibraryCall {
            template,
            operands,
            output,
        } = self.block()?.action()
        else {
            return None;
        };
        (template.primitive() == op && template.output().body() == result)
            .then_some((operands.as_ref(), *output))
    }

    fn library(&mut self, op: P, result: &SchemaBody, operands: &[V]) -> Option<V> {
        let (actual, output) = self.library_call(op, result)?;
        if actual != operands {
            return None;
        }
        self.advance()?;
        Some(output)
    }

    fn guard(&mut self, condition: V, latch: u32) -> Option<()> {
        let T::Scalar(End::Branch {
            condition: pred,
            yes,
            no,
        }) = self.block()?.terminator()
        else {
            return None;
        };
        if pred != condition || no != latch {
            return None;
        }
        self.at = yes;
        if matches!(self.block()?.action(), A::Scalar(Scalar::None))
            && matches!(self.block()?.terminator(), T::Scalar(End::Jump(_)))
        {
            self.advance()?;
        }
        Some(())
    }

    fn within(&mut self, value: V, limit: V, latch: u32) -> Option<()> {
        self.compare(Op::U64Le, value, limit, latch)
    }

    fn compare(&mut self, op: Op, value: V, limit: V, latch: u32) -> Option<()> {
        let output = self.primitive(op, |operands| operands == [value, limit])?;
        self.guard(output, latch)
    }

    fn collection_loop(
        &self,
        id: u32,
        collection: u32,
        parent: Option<u32>,
    ) -> Option<&'a NativeCollectionLoop> {
        let NativeControlLoop::Collection(loop_) = self.plan.iterations().get(id as usize)? else {
            return None;
        };
        (loop_.collection() == collection && loop_.parent() == parent).then_some(loop_)
    }

    fn enter(&mut self, id: u32, g: &NativeCollectionLoop, exit_to: u32) -> Option<(V, u32)> {
        if self.at != g.initialize()
            || after(self.plan, g.initialize())? != g.header()
            || after(self.plan, g.latch())? != g.header()
            || after(self.plan, g.exit())? != exit_to
            || !matches!(self.plan.blocks()[g.initialize() as usize].action(), A::Initialize { iteration } if *iteration == id)
            || !matches!(self.plan.blocks()[g.latch() as usize].action(), A::Latch { iteration } if *iteration == id)
            || !matches!(
                self.plan.blocks()[g.header() as usize].action(),
                A::Scalar(Scalar::None)
            )
            || !matches!(
                self.plan.blocks()[g.exit() as usize].action(),
                A::Scalar(Scalar::None)
            )
            || self.plan.blocks()[g.header() as usize].terminator()
                != (T::Header {
                    iteration: id,
                    body: g.body(),
                    exit: g.exit(),
                })
            || !matches!(self.plan.blocks()[g.body() as usize].action(), A::CollectionElement { iteration } if *iteration == id)
        {
            return None;
        }
        self.at = after(self.plan, g.body())?;
        Some((g.element()?, g.latch()))
    }

    fn range(
        &mut self,
        id: u32,
        collection: u32,
        parent: Option<u32>,
        bounds: (Option<V>, V),
        exit_to: u32,
    ) -> Option<(V, u32)> {
        let g = self.collection_loop(id, collection, parent)?;
        let NativeCollectionSource::U64Range(range) = g.source() else {
            return None;
        };
        let [first, last] = *range.operands();
        let (start, limit) = bounds;
        let correct_start = match start {
            Some(value) => first == value,
            None => is_one(self.plan, first),
        };
        if range.before_collection_begin()
            || range.prepare() != self.at
            || range.template().primitive() != P::RangeInclusive
            || !unrestricted_row(range.template().output(), CountKeyKind::U64)
            || !correct_start
            || last != limit
            || !matches!(self.block()?.action(), A::PrepareU64Range { iteration } if *iteration == id)
        {
            return None;
        }
        self.advance()?;
        self.enter(id, g, exit_to)
    }

    fn corner(&mut self, row: V, col: V, latch: u32) -> Option<V> {
        let cell = self.library(P::StringScalarAccess, &SchemaBody::String, &[row, col])?;
        let ([first, second], pred) = self.library_call(P::StringEqual, &SchemaBody::Bool)? else {
            return None;
        };
        let key = if *first == cell {
            *second
        } else if *second == cell {
            *first
        } else {
            return None;
        };
        self.guard(pred, latch)?;
        Some(key)
    }
}

fn is_one(plan: &Plan, value: V) -> bool {
    plan.constants().iter().any(|constant| {
        constant.value() == value && matches!(constant.constant().data(), ValueData::U64(1))
    })
}

struct OuterLoop {
    rows: V,
    height: V,
    generator: u32,
    element: V,
    latch: u32,
}

struct Corners {
    top: V,
    bottom: V,
    left: V,
    right: V,
    latch: u32,
    height_use: [u32; 2],
}

fn by_side(
    path: &mut Cursor<'_>,
    collection: u32,
    outer: OuterLoop,
    row_pairs: u32,
    columns: u32,
) -> Option<Corners> {
    let side = outer.element;
    let guard = path.at;
    path.compare(Op::U64Lt, side, outer.height, outer.latch)?;
    let last = path.at;
    let last_top = path.scalar(Op::U64Sub, &[outer.height, side])?;
    let (upper, row_latch) = path.range(
        row_pairs,
        collection,
        Some(outer.generator),
        (None, last_top),
        outer.latch,
    )?;
    let top = path.library(
        P::MatrixScalarAccess,
        &SchemaBody::String,
        &[outer.rows, upper],
    )?;
    let lower = path.scalar(Op::U64Add, &[upper, side])?;
    let bottom = path.library(
        P::MatrixScalarAccess,
        &SchemaBody::String,
        &[outer.rows, lower],
    )?;
    let top_width = path.library(P::SequenceLength, &u64_body(), &[top])?;
    let bottom_width = path.library(P::SequenceLength, &u64_body(), &[bottom])?;
    let limit = path.increment(top_width)?;
    let (left, latch) = path.range(
        columns,
        collection,
        Some(row_pairs),
        (None, limit),
        row_latch,
    )?;
    let right = path.scalar(Op::U64Add, &[left, side])?;
    path.within(right, top_width, latch)?;
    path.within(right, bottom_width, latch)?;
    Some(Corners {
        top,
        bottom,
        left,
        right,
        latch,
        height_use: [guard, last],
    })
}

fn by_top_edge(
    path: &mut Cursor<'_>,
    collection: u32,
    outer: OuterLoop,
    lefts: u32,
    rights: u32,
) -> Option<Corners> {
    let upper = outer.element;
    let guard = path.at;
    path.within(upper, outer.height, outer.latch)?;
    let top = path.library(
        P::MatrixScalarAccess,
        &SchemaBody::String,
        &[outer.rows, upper],
    )?;
    let width = path.library(P::SequenceLength, &u64_body(), &[top])?;
    let limit = path.increment(width)?;
    let (left, left_latch) = path.range(
        lefts,
        collection,
        Some(outer.generator),
        (None, limit),
        outer.latch,
    )?;
    path.compare(Op::U64Lt, left, width, left_latch)?;
    let start = path.increment(left)?;
    let (right, latch) = path.range(
        rights,
        collection,
        Some(lefts),
        (Some(start), width),
        left_latch,
    )?;
    let side = path.scalar(Op::U64Sub, &[right, left])?;
    let lower = path.scalar(Op::U64Add, &[upper, side])?;
    let last = path.at;
    path.within(lower, outer.height, latch)?;
    let bottom = path.library(
        P::MatrixScalarAccess,
        &SchemaBody::String,
        &[outer.rows, lower],
    )?;
    let bottom_width = path.library(P::SequenceLength, &u64_body(), &[bottom])?;
    path.within(right, bottom_width, latch)?;
    Some(Corners {
        top,
        bottom,
        left,
        right,
        latch,
        height_use: [guard, last],
    })
}

pub struct NativeSquareCount {
    rows: V,
    needle: u8,
    by_top_edge: bool,
    elided_height: Option<u32>,
}

fn grid_height(path: &mut Cursor<'_>, facts: &Facts<'_>) -> Option<(V, V, Option<u32>)> {
    if let Some(([rows], height)) = path.library_call(P::SequenceLength, &u64_body()) {
        path.advance()?;
        return Some((*rows, height, None));
    }

    let A::Scalar(Scalar::Primitive {
        op: Op::U64Add,
        operands,
        ..
    }) = path.block()?.action()
    else {
        return None;
    };
    let [height, one] = operands.as_ref() else {
        return None;
    };
    if !is_one(path.plan, *one) {
        return None;
    }
    let [definition] = facts.definition_sites(height.get()).ok()? else {
        return None;
    };
    if definition.iteration().is_some() {
        return None;
    }
    let site = definition.site()?;
    let binding = Cursor {
        plan: path.plan,
        at: site,
    };
    let ([rows], output) = binding.library_call(P::SequenceLength, &u64_body())? else {
        return None;
    };
    (output == *height).then_some((*rows, *height, Some(site)))
}

impl NativeSquareCount {
    /// Screens out comprehensions without the three local range generators.
    pub fn has_candidate(artifact: &crate::ProgramArtifact) -> bool {
        use crate::{ComprehensionStep, ComprehensionValue, ExecutableNodeBody};

        artifact.nodes().iter().any(|node| {
            let ExecutableNodeBody::Comprehension(control) = &node.body else {
                return false;
            };
            control.kind == ComprehensionKind::Matrix
                && control.steps.len() >= 18
                && control
                    .steps
                    .iter()
                    .filter(|step| matches!(step, ComprehensionStep::Generator { .. }))
                    .count()
                    == 3
                && control.steps.iter().all(|step| match step {
                    ComprehensionStep::Generator { source, .. } => {
                        matches!(source, ComprehensionValue::Local(_))
                    }
                    _ => true,
                })
        })
    }

    pub fn by_top_edge(&self) -> bool {
        self.by_top_edge
    }

    pub fn rows(&self) -> V {
        self.rows
    }
    pub fn needle(&self) -> u8 {
        self.needle
    }
    pub fn elided_height(&self) -> Option<u32> {
        self.elided_height
    }

    pub fn prove(plan: &Plan, facts: &Facts<'_>, id: u32) -> Option<Self> {
        let c = plan.collections().get(id as usize)?;
        let &[first, second, third] = c.generators() else {
            return None;
        };
        if c.kind() != ComprehensionKind::Matrix
            || !matches!(c.result(), NativeCollectionResult::Materialized)
            || !length_consumer(plan, facts, c.output())
        {
            return None;
        }
        let mut path = Cursor {
            plan,
            at: after(plan, c.begin())?,
        };
        let (rows, height, height_site) = grid_height(&mut path, facts)?;
        let limit_site = path.at;
        let limit = path.increment(height)?;
        let (element, latch) = path.range(first, id, None, (None, limit), c.finish())?;
        let outer = OuterLoop {
            rows,
            height,
            generator: first,
            element,
            latch,
        };
        let by_top_edge = path
            .primitive(Op::U64Lt, |args| args == [element, height])
            .is_none();
        let Corners {
            top,
            bottom,
            left,
            right,
            latch,
            height_use,
        } = if by_top_edge {
            self::by_top_edge(&mut path, id, outer, second, third)?
        } else {
            by_side(&mut path, id, outer, second, third)?
        };
        let needle = path.corner(top, left, latch)?;
        for (row, col) in [(top, right), (bottom, left), (bottom, right)] {
            if path.corner(row, col, latch)? != needle {
                return None;
            }
        }
        if path.at != c.push()
            || !matches!(path.block()?.action(), A::CollectionPush { collection, value } if *collection == id && *value == left)
            || after(plan, path.at)? != latch
        {
            return None;
        }
        let constant = plan
            .constants()
            .iter()
            .find(|constant| constant.value() == needle)?;
        let ValueData::String(text) = constant.constant().data() else {
            return None;
        };
        let &[byte] = text.as_bytes() else {
            return None;
        };
        let elided_height = height_site.filter(|_| {
        // All three height reads are consumed by the proven reduction. A
        // shared height remains available to any surrounding operations.
        facts.read_roles(height).is_ok_and(|roles| {
            roles.iter().all(|role| {
                matches!(role, Read::Action(site) if *site == limit_site || height_use.contains(site))
            })
        })
    });
        byte.is_ascii().then_some(Self {
            rows,
            needle: byte,
            by_top_edge,
            elided_height,
        })
    }
}
