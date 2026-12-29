//! A matrix comprehension of ordered folds over contiguous segments.
//! Prove the seed, one arbitrary update, the empty / finished path and
//! the final push. Only the private result escapes the numerical leaf.
mod kernel;
#[cfg(all(test, target_arch = "aarch64"))]
mod tests;

use super::{
    checked_maps,
    collections::one_based_end,
    layout::{Layout, LayoutKind},
    owner_flow::OwnerFlow,
    recipes::Recipe,
};
use crate::native_artifact::program::prepare::numeric_maps::immutable_before;
use mech_core::{DimensionExpr, SchemaBody, ValueData};
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::{
    NativeControlLoop as Control, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Value, NativeProgramArtifactPlan as Plan,
    NativeScalarKind as Kind, NativeScalarOp as Op, NativeScalarValue, NativeTailLoop as Tail,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_VISITS: usize = 256;
const MAX_CELLS: u64 = (isize::MAX / 8) as u64;
const INDEX: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: false,
};
const FLOAT: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: true,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Segments {
    Fixed(u64),
    Offsets(Value),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Word {
    Bits(u64),
    Row,
    NextRow,
    Ordinal,
    Base(u64),
    Start(Segments),
    Stop(Segments),
    Index,
    Next,
    Active(bool),
    Key(Value),
    OneBased(Value),
    Direct(Value),
    Indirect(Value, Value),
    Product(Value, Value, Value),
    Sum,
    Updated(Value, Value, Value),
}

impl Word {
    fn bits(self) -> Option<u64> {
        if let Self::Bits(bits) = self {
            Some(bits)
        } else {
            None
        }
    }
}

struct Recurrence {
    segments: Segments,
    seed: u64,
    index: usize,
    sum: usize,
    current: Vec<Word>,
}

impl Recurrence {
    fn derive(layout: &Layout, tail: &Tail, mut current: Vec<Word>) -> Option<Self> {
        let ty = layout.ty(tail.carrier().get());
        if !ty.owners.is_empty() || ty.words != current.len() {
            return None;
        }
        let (base, payload) = match &ty.kind {
            LayoutKind::Tagged(variants) => {
                let v = variants.get(usize::try_from(current.first()?.bits()?).ok()?)?;
                (v.offset, v.ty.as_deref()?)
            }
            LayoutKind::Product(_) => (0, ty.as_ref()),
            _ => return None,
        };
        let [a, b] = payload.fields().ok()? else {
            return None;
        };
        let (index, sum) = match (&a.ty.kind, &b.ty.kind) {
            (&INDEX, &FLOAT) => (base + a.offset, base + b.offset),
            (&FLOAT, &INDEX) => (base + b.offset, base + a.offset),
            _ => return None,
        };
        let Word::Start(segments) = *current.get(index)? else {
            return None;
        };
        let seed = current.get(sum)?.bits()?;
        current[index] = Word::Index;
        current[sum] = Word::Sum;
        Some(Self {
            segments,
            seed,
            index,
            sum,
            current,
        })
    }

    fn verify(&self, mut next: Vec<Word>) -> Option<[Value; 3]> {
        let Word::Updated(weights, keys, values) = *next.get(self.sum)? else {
            return None;
        };
        if next.get(self.index) != Some(&Word::Next) {
            return None;
        }
        next[self.index] = Word::Index;
        next[self.sum] = Word::Sum;
        (next == self.current).then_some([weights, keys, values])
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Seed,
    Update,
    Exit,
    Returned,
}

struct Visit<'a> {
    plan: &'a Plan,
    layout: &'a Layout,
    count: u64,
    phase: Phase,
    values: BTreeMap<u32, Vec<Word>>,
    defined: BTreeMap<u32, Value>,
    recurrence: Option<Recurrence>,
    guarded: bool,
    offsets: Option<Value>,
    reads: usize,
    checked: bool,
}

impl Visit<'_> {
    fn words(&self, value: Value) -> Option<Vec<Word>> {
        if let Some(words) = self.values.get(&value.get()) {
            return Some(words.clone());
        }
        let constant = self.plan.constants().iter().find(|c| c.value() == value)?;
        Some(vec![Word::Bits(match constant.constant().data() {
            ValueData::U64(bits) => *bits,
            ValueData::F64(v) => NativeScalarValue::F64(*v).to_bits(),
            ValueData::Bool(value) => u64::from(*value),
            _ => return None,
        })])
    }

    fn word(&self, value: Value) -> Option<Word> {
        let [word] = self.words(value)?[..] else {
            return None;
        };
        Some(word)
    }

    fn bind(&mut self, value: Value, words: Vec<Word>) -> Option<()> {
        let ty = self.layout.ty(value.get());
        if !ty.owners.is_empty() || ty.words != words.len() {
            return None;
        }
        self.defined.insert(value.get(), value);
        self.values.insert(value.get(), words);
        Some(())
    }

    fn primitive(&self, op: Op, left: Word, right: Word) -> Option<Word> {
        use Word::*;
        let updating = self.phase == Phase::Update && self.guarded;
        Some(match (op, left, right) {
            (Op::U64Sub, Row, Bits(1)) => Ordinal,
            (Op::U64Add, Row, Bits(1)) | (Op::U64Add, Bits(1), Row) => NextRow,
            (Op::U64Mul, Ordinal, Bits(n)) | (Op::U64Mul, Bits(n), Ordinal)
                if n != 0 && self.count.checked_mul(n)? <= MAX_CELLS =>
            {
                Base(n)
            }
            (Op::U64Add, Base(n), Bits(1)) | (Op::U64Add, Bits(1), Base(n)) => {
                Start(Segments::Fixed(n))
            }
            (Op::U64Add, Start(Segments::Fixed(n)), Bits(width))
            | (Op::U64Add, Bits(width), Start(Segments::Fixed(n)))
                if width == n =>
            {
                Stop(Segments::Fixed(n))
            }
            (Op::U64Lt | Op::U64Ge, Index, Stop(seg))
            | (Op::U64Gt | Op::U64Le, Stop(seg), Index)
                if self.recurrence.as_ref()?.segments == seg =>
            {
                Active(matches!(op, Op::U64Lt | Op::U64Gt))
            }
            (Op::U64Add, Index, Bits(1)) | (Op::U64Add, Bits(1), Index) if updating => Next,
            (Op::U64Add, Key(keys), Bits(1)) | (Op::U64Add, Bits(1), Key(keys)) if updating => {
                OneBased(keys)
            }
            (Op::F64Mul, Direct(weights), Indirect(keys, values)) if updating => {
                Product(weights, keys, values)
            }
            (Op::F64Add, Sum, Product(weights, keys, values)) if updating => {
                Updated(weights, keys, values)
            }
            _ => return None,
        })
    }

    fn read(&mut self, source: Value, index: Word, output: Value) -> Option<Word> {
        let kind = self.plan.values()[output.get() as usize].scalar_kind()?;
        if self.phase == Phase::Seed && kind == Kind::U64 {
            if self
                .offsets
                .replace(source)
                .is_some_and(|prior| prior != source)
            {
                return None;
            }
            return Some(match index {
                Word::Row => Word::Start(Segments::Offsets(source)),
                Word::NextRow => Word::Stop(Segments::Offsets(source)),
                _ => return None,
            });
        }
        if self.phase != Phase::Update || !self.guarded {
            return None;
        }
        let cursor = match self.recurrence.as_ref()?.segments {
            Segments::Fixed(_) => Word::Index,
            Segments::Offsets(_) => Word::Next,
        };
        self.reads += 1;
        Some(match (kind, index) {
            (Kind::U64, at) if at == cursor => Word::Key(source),
            (Kind::F64, at) if at == cursor => Word::Direct(source),
            (Kind::F64, Word::OneBased(keys)) => Word::Indirect(keys, source),
            _ => return None,
        })
    }

    fn step(&mut self, recipe: &Recipe, action: &Action) -> Option<()> {
        let (output, words) = match recipe {
            Recipe::Aggregate(action) => {
                checked_maps::aggregate(self.layout, action, Word::Bits, Word::bits, |v| {
                    self.words(v)
                })?
            }
            Recipe::Read {
                source,
                index,
                column: None,
                output,
            } => {
                let read = self.read(*source, self.word(*index)?, *output)?;
                (*output, vec![read])
            }
            Recipe::None => match action {
                Action::Scalar(Scalar::None) => return Some(()),
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let result = match operands.as_ref() {
                        &[value] if *op == Op::F64RequireFinite => {
                            let word = self.word(value)?;
                            if !matches!(word, Word::Product(..) | Word::Updated(..) | Word::Sum) {
                                return None;
                            }
                            self.checked = true;
                            word
                        }
                        &[a, b] => self.primitive(*op, self.word(a)?, self.word(b)?)?,
                        _ => return None,
                    };
                    (*output, vec![result])
                }
                _ => return None,
            },
            _ => return None,
        };
        self.bind(output, words)
    }

    fn successor(&mut self, term: Term, inner: Option<u32>) -> Option<u32> {
        Some(match term {
            Term::TailHeader { iteration, body } if Some(iteration) == inner => body,
            Term::Scalar(Branch::Jump(to)) => to,
            Term::Scalar(Branch::Branch { condition, yes, no }) => {
                let take = match self.word(condition)? {
                    Word::Bits(0) => false,
                    Word::Bits(1) => true,
                    Word::Active(more)
                        if !self.guarded && matches!(self.phase, Phase::Update | Phase::Exit) =>
                    {
                        self.guarded = true;
                        more == (self.phase == Phase::Update)
                    }
                    _ => return None,
                };
                if take { yes } else { no }
            }
            Term::Scalar(Branch::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                if self.word(left)?.bits()? == self.word(right)?.bits()? {
                    yes
                } else {
                    no
                }
            }
            _ => return None,
        })
    }
}

pub(super) struct Fold {
    pub collection: u32,
    pub count: u64,
    segments: Segments,
    seed: u64,
    weights: Value,
    keys: Value,
    values: Value,
    terms: u64,
    length: u64,
    checked: bool,
}

fn vector(plan: &Plan, source: Value, kind: Kind) -> Option<u64> {
    let SchemaBody::Matrix {
        dimensions,
        element,
    } = plan.values()[source.get() as usize].definition().body()
    else {
        return None;
    };
    let [
        DimensionExpr::Constant(rows),
        DimensionExpr::Constant(columns),
    ] = dimensions.as_ref()
    else {
        return None;
    };
    let length = rows.checked_mul(*columns)?;
    ((*rows == 1 || *columns == 1)
        && (1..=MAX_CELLS).contains(&length)
        && Kind::from_schema_body(element) == Some(kind))
    .then_some(length)
}

impl Fold {
    pub(super) fn inputs(&self) -> Vec<(Value, u64)> {
        let mut inputs = vec![
            (self.weights, self.terms),
            (self.keys, self.terms),
            (self.values, self.length),
        ];
        if let Segments::Offsets(offsets) = self.segments {
            inputs.push((offsets, self.count + 1));
        }
        inputs
    }

    pub(super) fn derive(
        plan: &Plan,
        layout: &Layout,
        recipes: &[Recipe],
        owners: &OwnerFlow,
        owns: &impl Fn(usize) -> bool,
        iteration: u32,
    ) -> Option<Self> {
        let Control::Collection(cursor) = plan.iterations().get(iteration as usize)? else {
            return None;
        };
        let collection = plan.collections().get(cursor.collection() as usize)?;
        if collection.kind() != ComprehensionKind::Matrix
            || collection.generators() != [iteration]
            || layout.ty(collection.output().get()).element().ok()?.kind != FLOAT
        {
            return None;
        }
        let end = one_based_end(plan, cursor)?;
        let ValueData::U64(count) = plan
            .constants()
            .iter()
            .find(|c| c.value().get() == end)?
            .constant()
            .data()
        else {
            return None;
        };
        let count = *count;
        if !(1..MAX_CELLS).contains(&count) {
            return None;
        }
        let mut visit = Visit {
            plan,
            layout,
            count,
            phase: Phase::Seed,
            values: BTreeMap::new(),
            defined: BTreeMap::new(),
            recurrence: None,
            guarded: false,
            offsets: None,
            reads: 0,
            checked: false,
        };
        let mut sites = BTreeSet::new();
        let mut inner = None;
        let mut initial = None;
        let mut streams = None;
        let mut site = cursor.body();
        for _ in 0..MAX_VISITS {
            let block = plan.blocks().get(site as usize)?;
            if !owns(site as usize)
                || plan.activation_boundary() == Some(site)
                || !owners.retire_after(site as usize).is_empty()
                || !(block.iteration() == Some(iteration)
                    || (inner.is_some() && block.iteration() == inner))
            {
                return None;
            }
            sites.insert(site);
            match block.action() {
                Action::CollectionElement { iteration: at }
                    if *at == iteration && visit.phase == Phase::Seed =>
                {
                    visit.bind(cursor.element()?, vec![Word::Row])?;
                }
                Action::Initialize { iteration: at } if visit.phase == Phase::Seed => {
                    let Control::Tail(tail) = plan.iterations().get(*at as usize)? else {
                        return None;
                    };
                    if tail.parent() != Some(iteration) || tail.initialize() != site {
                        return None;
                    }
                    let recurrence = Recurrence::derive(layout, tail, visit.words(tail.seed())?)?;
                    visit.bind(tail.carrier(), recurrence.current.clone())?;
                    initial = Some(visit.values.clone());
                    visit.recurrence = Some(recurrence);
                    inner = Some(*at);
                    visit.phase = Phase::Update;
                }
                Action::Latch { iteration: at } if Some(*at) == inner && visit.guarded => {
                    let Control::Tail(tail) = plan.iterations().get(*at as usize)? else {
                        return None;
                    };
                    if site != tail.latch()
                        || block.terminator() != Term::Scalar(Branch::Jump(tail.header()))
                    {
                        return None;
                    }
                    match visit.phase {
                        Phase::Update => {
                            // Prove induction, then trace the same header with
                            // the guard false, including empty segments.
                            streams = Some(
                                visit
                                    .recurrence
                                    .as_ref()?
                                    .verify(visit.words(tail.next())?)?,
                            );
                            visit.values = initial.take()?;
                            visit.phase = Phase::Exit;
                            visit.guarded = false;
                        }
                        Phase::Exit => {
                            visit.bind(tail.carrier(), visit.words(tail.next())?)?;
                            visit.phase = Phase::Returned;
                        }
                        _ => return None,
                    }
                }
                Action::CollectionPush {
                    collection: id,
                    value,
                } => {
                    if *id != cursor.collection()
                        || site != collection.push()
                        || !visit.guarded
                        || visit.word(*value)? != Word::Sum
                        || visit.reads != 3
                        || block.terminator() != Term::Scalar(Branch::Jump(cursor.latch()))
                        || !owners
                            .retire_on_edge(site as usize, cursor.latch() as usize)
                            .is_empty()
                    {
                        return None;
                    }
                    checked_maps::closed(plan, visit.defined.values().copied(), |site| {
                        sites.contains(&site)
                    })?;
                    let [weights, keys, values] = streams?;
                    let recurrence = visit.recurrence?;
                    let available =
                        vector(plan, weights, Kind::F64)?.min(vector(plan, keys, Kind::U64)?);
                    let terms = match recurrence.segments {
                        Segments::Fixed(width) if visit.offsets.is_none() => {
                            let needed = count.checked_mul(width)?;
                            if needed > available {
                                return None;
                            }
                            needed
                        }
                        Segments::Offsets(table)
                            if visit.offsets == Some(table)
                                && vector(plan, table, Kind::U64)? > count =>
                        {
                            available
                        }
                        _ => return None,
                    };
                    let fold = Self {
                        collection: cursor.collection(),
                        count,
                        segments: recurrence.segments,
                        seed: recurrence.seed,
                        weights,
                        keys,
                        values,
                        terms,
                        length: vector(plan, values, Kind::F64)?,
                        checked: visit.checked,
                    };
                    let facts = plan.facts();
                    for (input, _) in fold.inputs() {
                        if !immutable_before(&facts, input, cursor.initialize(), cursor.parent())
                            .ok()?
                        {
                            return None;
                        }
                    }
                    return Some(fold);
                }
                _ => visit.step(&recipes[site as usize], block.action())?,
            }
            let to = visit.successor(block.terminator(), inner)?;
            if !owners.retire_on_edge(site as usize, to as usize).is_empty() {
                return None;
            }
            site = to;
        }
        None
    }
}
