//! Derive a finite, side-effect-free integer window from the sealed source CFG.
//! Only the checked ordinary route can report a source failure.
use super::super::{layout::Layout, owner_flow::OwnerFlow, recipes::Recipe};
use crate::native_artifact::program::prepare::numeric_maps::immutable_before;
use mech_core::{DimensionExpr, SchemaBody, ValueData};
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeCollectionSource as Source,
    NativeControlLoop as Control, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Value, NativeProgramArtifactPlan as Plan,
    NativeScalarAggregateAction as Aggregate, NativeScalarKind as Kind, NativeScalarOp as Op,
    NativeTailLoop,
};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

// Bound compiler work even for a local machine whose static route never exits.
const MAX_VISITS: usize = 1024;
const MAX_OPERATIONS: usize = 128;
const MAX_AXES: usize = 4;
const MAX_INPUTS: usize = 8;
const MAX_PACKED_BYTES: u64 = 1024 * 1024;
const LOCAL_PACKED_BYTES: u64 = 8 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Index {
    Literal(u64),
    Offset(i64),
}

impl Index {
    fn extent(self, first: u64, last: u64) -> Option<Range<u64>> {
        match self {
            Self::Literal(at) => Some(at..at.checked_add(1)?),
            Self::Offset(offset) => Some(
                first.checked_add_signed(offset)?
                    ..last.checked_add_signed(offset)?.checked_add(1)?,
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Cell {
    Literal(i64),
    Load(Value, Index),
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
}

pub(super) struct Expression {
    pub cells: Vec<Cell>,
    pub result: usize,
}

#[derive(Clone, Copy)]
enum SumOrder {
    Balanced,
    ProductChains,
}

impl Expression {
    fn collect_sum(
        &self,
        index: usize,
        uses: &[usize],
        terms: &mut Vec<usize>,
        interior: &mut Vec<usize>,
    ) -> u32 {
        if let Cell::Add(a, b) = self.cells[index]
            && uses[index] == 1
        {
            interior.push(index);
            let left = self.collect_sum(a, uses, terms, interior);
            let right = self.collect_sum(b, uses, terms, interior);
            return 1 + left.max(right);
        }
        terms.push(index);
        0
    }

    fn regroup_additions(self, magnitude: i64, order: SumOrder) -> Self {
        let mut uses = vec![0; self.cells.len()];
        uses[self.result] = 1;
        for &cell in &self.cells {
            if let Cell::Add(a, b) | Cell::Sub(a, b) | Cell::Mul(a, b) = cell {
                uses[a] += 1;
                uses[b] += 1;
            }
        }

        let mut folded = vec![false; self.cells.len()];
        let mut groups = BTreeMap::new();
        for (index, &cell) in self.cells.iter().enumerate().rev() {
            let Cell::Add(a, b) = cell else { continue };
            if folded[index] {
                continue;
            }
            let mut terms = Vec::new();
            let mut interior = Vec::new();
            let left = self.collect_sum(a, &uses, &mut terms, &mut interior);
            let right = self.collect_sum(b, &uses, &mut terms, &mut interior);
            let depth = 1 + left.max(right);
            let shorter = match order {
                SumOrder::Balanced => depth > (terms.len() - 1).ilog2() + 1,
                // Splitting a long multiply-accumulate chain costs one
                // vector add. Keep at least three products per chain and
                // require a strictly shorter dependency path.
                SumOrder::ProductChains => {
                    terms.len() >= 6
                        && depth as usize > terms.len().div_ceil(2)
                        && terms
                            .iter()
                            .all(|&i| matches!(self.cells[i], Cell::Mul(..)))
                }
            };
            if shorter {
                for node in interior {
                    folded[node] = true;
                }
                groups.insert(index, terms);
            }
        }
        if groups.is_empty() {
            return self;
        }

        let mut cells = Vec::with_capacity(self.cells.len());
        let mut remapped = vec![None; self.cells.len()];
        for (index, &cell) in self.cells.iter().enumerate() {
            if folded[index] {
                continue;
            }
            let previous = |i: usize| remapped[i].expect("earlier sum input");
            let result = if let Some(terms) = groups.get(&index) {
                let terms: Vec<_> = terms.iter().map(|&i| previous(i)).collect();
                match order {
                    SumOrder::Balanced => balanced_sum(&mut cells, &terms),
                    SumOrder::ProductChains => {
                        let (left, right) = terms.split_at(terms.len() / 2);
                        let mut chain = |terms: &[usize]| {
                            terms[1..].iter().fold(terms[0], |sum, &term| {
                                cells.push(Cell::Add(sum, term));
                                cells.len() - 1
                            })
                        };
                        let a = chain(left);
                        let b = chain(right);
                        cells.push(Cell::Add(a, b));
                        cells.len() - 1
                    }
                }
            } else {
                let result = cells.len();
                cells.push(match cell {
                    Cell::Add(a, b) => Cell::Add(previous(a), previous(b)),
                    Cell::Sub(a, b) => Cell::Sub(previous(a), previous(b)),
                    Cell::Mul(a, b) => Cell::Mul(previous(a), previous(b)),
                    _ => cell,
                });
                result
            };
            remapped[index] = Some(result);
        }
        // The original expression already fits at this bound. Keep it if
        // any newly grouped partial sum would need a narrower admission.
        if fits_signed_lanes(&cells, magnitude) {
            Self {
                cells,
                result: remapped[self.result].expect("emitted expression result"),
            }
        } else {
            self
        }
    }
}

fn balanced_sum(cells: &mut Vec<Cell>, terms: &[usize]) -> usize {
    if let [only] = terms {
        return *only;
    }
    let (left, right) = terms.split_at(terms.len() / 2);
    let left = balanced_sum(cells, left);
    let right = balanced_sum(cells, right);
    let result = cells.len();
    cells.push(Cell::Add(left, right));
    result
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Axis {
    stride: u64,
    modulo: Option<u64>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Test {
    axis: Axis,
    valid: Range<u64>,
}

#[derive(Clone, Debug)]
pub(super) struct Extent {
    pub stride: u64,
    pub size: u64,
    pub valid: Range<u64>,
}

pub(in crate::native_artifact::program::compact) struct Input {
    pub value: Value,
    pub end: u64,
    pub scan: Option<Range<u64>>,
    pub(super) packed_offset: Option<u64>,
}

pub(in crate::native_artifact::program::compact) struct Window {
    pub collection: u32,
    pub first: u64,
    pub count: u64,
    pub(super) axes: Vec<Extent>,
    pub inputs: Vec<Input>,
    pub(super) packing: Packing,
    pub(super) lane: Lane,
    pub(super) interior: Expression,
    pub(super) edge: Cell,
    pub(super) magnitude: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Word {
    Bits(u64),
    At(i64),
    Axis(Axis),
    Condition(usize),
    Cell(usize),
}
impl Word {
    fn bits(self) -> Option<u64> {
        match self {
            Self::Bits(bits) => Some(bits),
            _ => None,
        }
    }

    fn boolean(self) -> Option<bool> {
        match self {
            Self::Bits(0) => Some(false),
            Self::Bits(1) => Some(true),
            _ => None,
        }
    }

    fn index(self) -> Option<Index> {
        match self {
            Self::Bits(bits) => Some(Index::Literal(bits.checked_sub(1)?)),
            Self::At(offset) => Some(Index::Offset(offset.checked_sub(1)?)),
            _ => None,
        }
    }
}

struct Visit<'a> {
    plan: &'a Plan,
    layout: &'a Layout,
    recipes: &'a [Recipe],
    values: BTreeMap<u32, Vec<Word>>,
    definitions: BTreeMap<u32, Value>,
    sites: BTreeSet<u32>,
    cells: Vec<Cell>,
    indices: Vec<i64>,
    tests: Vec<Vec<Test>>,
    decision: Option<usize>,
    take: bool,
}
impl Visit<'_> {
    fn words(&self, value: Value) -> Option<Vec<Word>> {
        if let Some(words) = self.values.get(&value.get()) {
            return Some(words.clone());
        }
        let constant = self.plan.constants().iter().find(|c| c.value() == value)?;
        let bits = match constant.constant().data() {
            ValueData::U64(bits) => *bits,
            ValueData::I64(bits) => *bits as u64,
            ValueData::Bool(value) => u64::from(*value),
            _ => return None,
        };
        Some(vec![Word::Bits(bits)])
    }

    fn word(&self, value: Value) -> Option<Word> {
        match self.words(value)?.as_slice() {
            [word] => Some(*word),
            _ => None,
        }
    }

    fn bind(&mut self, value: Value, words: Vec<Word>) -> Option<()> {
        let ty = self.layout.ty(value.get());
        if !ty.owners.is_empty() || ty.words != words.len() {
            return None;
        }
        self.definitions.insert(value.get(), value);
        self.values.insert(value.get(), words);
        Some(())
    }

    fn copy(&mut self, source: Value, destination: Value) -> Option<()> {
        self.bind(destination, self.words(source)?)
    }

    fn node(&mut self, cell: Cell) -> Option<Word> {
        if let Some(at) = self.cells.iter().position(|existing| *existing == cell) {
            return Some(Word::Cell(at));
        }
        if self.cells.len() == MAX_OPERATIONS {
            return None;
        }
        let at = self.cells.len();
        self.cells.push(cell);
        Some(Word::Cell(at))
    }

    fn signed(&mut self, word: Word) -> Option<usize> {
        match word {
            Word::Cell(at) => Some(at),
            Word::Bits(bits) => match self.node(Cell::Literal(bits as i64))? {
                Word::Cell(at) => Some(at),
                _ => unreachable!(),
            },
            _ => None,
        }
    }

    fn at(&mut self, offset: i64) -> Word {
        self.indices.push(offset);
        Word::At(offset)
    }

    fn test(&mut self, tests: Vec<Test>) -> Word {
        if let Some(at) = self.tests.iter().position(|existing| *existing == tests) {
            return Word::Condition(at);
        }
        let at = self.tests.len();
        self.tests.push(tests);
        Word::Condition(at)
    }

    fn compare(&mut self, op: Op, axis: Axis, bits: u64) -> Option<Word> {
        let valid = match op {
            Op::U64Eq => bits..bits.checked_add(1)?,
            Op::U64Lt => 0..bits,
            Op::U64Le => 0..bits.saturating_add(1),
            Op::U64Gt => bits.checked_add(1)?..u64::MAX,
            Op::U64Ge => bits..u64::MAX,
            _ => return None,
        };
        Some(self.test(vec![Test { axis, valid }]))
    }

    fn primitive(&mut self, op: Op, operands: &[Value]) -> Option<Word> {
        use Op::*;
        use Word::*;
        let [left, right] = operands else {
            return None;
        };
        let (a, b) = (self.word(*left)?, self.word(*right)?);
        if matches!(op, I64Add | I64Sub | I64Mul) {
            let (a, b) = (self.signed(a)?, self.signed(b)?);
            if op == I64Add && self.cells[a] == self::Cell::Literal(0) {
                return Some(Cell(b));
            }
            return self.node(match op {
                I64Add => self::Cell::Add(a, b),
                I64Sub => self::Cell::Sub(a, b),
                I64Mul => self::Cell::Mul(a, b),
                _ => unreachable!(),
            });
        }
        Some(match (op, a, b) {
            (U64Add, Bits(a), Bits(b)) => Bits(a.checked_add(b)?),
            (U64Sub, Bits(a), Bits(b)) => Bits(a.checked_sub(b)?),
            (U64Mul, Bits(a), Bits(b)) => Bits(a.checked_mul(b)?),
            (U64Div, Bits(a), Bits(b)) => Bits(a.checked_div(b)?),
            (U64Rem, Bits(a), Bits(b)) => Bits(a.checked_rem(b)?),
            (U64Eq, Bits(a), Bits(b)) => Bits(u64::from(a == b)),
            (U64Lt, Bits(a), Bits(b)) => Bits(u64::from(a < b)),
            (U64Le, Bits(a), Bits(b)) => Bits(u64::from(a <= b)),
            (U64Gt, Bits(a), Bits(b)) => Bits(u64::from(a > b)),
            (U64Ge, Bits(a), Bits(b)) => Bits(u64::from(a >= b)),
            (U64Add, At(a), Bits(b)) | (U64Add, Bits(b), At(a)) => {
                self.at(a.checked_add(i64::try_from(b).ok()?)?)
            }
            (U64Sub, At(a), Bits(b)) => self.at(a.checked_sub(i64::try_from(b).ok()?)?),
            (U64Div, At(0), Bits(stride @ 1..)) => Axis(self::Axis {
                stride,
                modulo: None,
            }),
            (U64Rem, At(0), Bits(size @ 1..)) => Axis(self::Axis {
                stride: 1,
                modulo: Some(size),
            }),
            (
                U64Div,
                Axis(self::Axis {
                    stride,
                    modulo: None,
                }),
                Bits(n @ 1..),
            ) => Axis(self::Axis {
                stride: stride.checked_mul(n)?,
                modulo: None,
            }),
            (
                U64Rem,
                Axis(self::Axis {
                    stride,
                    modulo: None,
                }),
                Bits(n @ 1..),
            ) => Axis(self::Axis {
                stride,
                modulo: Some(n),
            }),
            (BoolAnd, Condition(a), Condition(b)) => {
                let mut tests = self.tests[a].clone();
                tests.extend(self.tests[b].iter().cloned());
                if tests.len() > 2 * MAX_AXES {
                    return None;
                }
                self.test(tests)
            }
            (BoolAnd, Bits(0), _) | (BoolAnd, _, Bits(0)) => Bits(0),
            (BoolAnd, Bits(1), value) | (BoolAnd, value, Bits(1)) => value,
            (op, Axis(axis), Bits(bits)) => self.compare(op, axis, bits)?,
            (op, Bits(bits), Axis(axis)) => {
                let reverse = match op {
                    U64Eq => U64Eq,
                    U64Lt => U64Gt,
                    U64Le => U64Ge,
                    U64Gt => U64Lt,
                    U64Ge => U64Le,
                    _ => return None,
                };
                self.compare(reverse, axis, bits)?
            }
            _ => return None,
        })
    }

    fn condition(&mut self, word: Word) -> Option<bool> {
        if let Word::Condition(at) = word {
            if self.decision.is_some_and(|prior| prior != at) {
                // One conjunction describes the rectangular interior. A
                // different data path stays in the ordinary checked map.
                return None;
            }
            self.decision = Some(at);
            Some(self.take)
        } else {
            word.boolean()
        }
    }

    fn aggregate(&mut self, action: &Aggregate) -> Option<()> {
        let (value, words) = super::super::checked_maps::aggregate(
            self.layout,
            action,
            Word::Bits,
            Word::bits,
            |value| self.words(value),
        )?;
        self.bind(value, words)
    }

    fn tail(&self, iteration: u32) -> Option<&NativeTailLoop> {
        match self.plan.iterations().get(iteration as usize)? {
            Control::Tail(tail) => Some(tail),
            _ => None,
        }
    }

    fn action(&mut self, site: u32, root: u32, element: Value, first: i64) -> Option<()> {
        let block = self.plan.blocks().get(site as usize)?;
        match self.recipes.get(site as usize)? {
            Recipe::Aggregate(action) => self.aggregate(action),
            Recipe::Read {
                source,
                index,
                column: None,
                output,
            } => {
                if self.plan.values()[output.get() as usize].scalar_kind() != Some(Kind::I64) {
                    return None;
                }
                let SchemaBody::Matrix {
                    dimensions,
                    element,
                } = self.plan.values()[source.get() as usize]
                    .definition()
                    .body()
                else {
                    return None;
                };
                // Only unit-axis inputs have the same logical and physical
                // ordinal under canonical column-first linear indexing.
                if dimensions.len() != 2
                    || !dimensions
                        .iter()
                        .any(|d| matches!(d, DimensionExpr::Constant(1)))
                    || Kind::from_schema_body(element) != Some(Kind::I64)
                {
                    return None;
                }
                let index = self.word(*index)?.index()?;
                let value = self.node(Cell::Load(*source, index))?;
                self.bind(*output, vec![value])
            }
            Recipe::None => match block.action() {
                Action::Scalar(Scalar::None) => Some(()),
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let value = self.primitive(*op, operands)?;
                    self.bind(*output, vec![value])
                }
                Action::CollectionElement { iteration } if *iteration == root => {
                    self.bind(element, vec![Word::At(first)])
                }
                Action::Initialize { iteration } | Action::Latch { iteration } => {
                    let tail = self.tail(*iteration)?;
                    let input = if site == tail.initialize() {
                        tail.seed()
                    } else if site == tail.latch() {
                        tail.next()
                    } else {
                        return None;
                    };
                    self.copy(input, tail.carrier())
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn successor(&mut self, term: Term, site: u32) -> Option<u32> {
        Some(match term {
            Term::TailHeader { iteration, body } if self.tail(iteration)?.header() == site => body,
            Term::Scalar(Branch::Jump(to)) => to,
            Term::Scalar(Branch::Branch { condition, yes, no }) => {
                if self.condition(self.word(condition)?)? {
                    yes
                } else {
                    no
                }
            }
            Term::Scalar(Branch::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                let same = match (self.word(left)?, self.word(right)?) {
                    (Word::Bits(a), Word::Bits(b)) => a == b,
                    (pred @ Word::Condition(_), literal) | (literal, pred @ Word::Condition(_)) => {
                        self.condition(pred)? == literal.boolean()?
                    }
                    _ => return None,
                };
                if same { yes } else { no }
            }
            _ => return None,
        })
    }
}

fn inside(plan: &Plan, site: u32, root: u32) -> bool {
    let mut parent = plan
        .blocks()
        .get(site as usize)
        .and_then(|block| block.iteration());
    while let Some(id) = parent {
        if id == root {
            return true;
        }
        let Some(Control::Tail(tail)) = plan.iterations().get(id as usize) else {
            return false;
        };
        parent = tail.parent();
    }
    false
}

struct Trace {
    expression: Expression,
    decision: Option<Vec<Test>>,
    offsets: Vec<i64>,
    defined: BTreeMap<u32, Value>,
    sites: BTreeSet<u32>,
}

fn trace(
    mut visit: Visit<'_>,
    cursor: &mech_engine::native_artifact::NativeCollectionLoop,
    root: u32,
    first: i64,
    push: u32,
    owns: &impl Fn(usize) -> bool,
    owners: &OwnerFlow,
) -> Option<Trace> {
    let plan = visit.plan;
    let element = cursor.element()?;
    let mut site = cursor.body();
    for _ in 0..MAX_VISITS {
        if !inside(plan, site, root)
            || !owns(site as usize)
            || plan.activation_boundary() == Some(site)
            || !owners.retire_after(site as usize).is_empty()
        {
            return None;
        }
        visit.sites.insert(site);
        let block = plan.blocks().get(site as usize)?;
        if let Action::CollectionPush { collection, value } = block.action() {
            if site != push
                || *collection != cursor.collection()
                || plan.values()[value.get() as usize].scalar_kind() != Some(Kind::I64)
                || block.terminator() != Term::Scalar(Branch::Jump(cursor.latch()))
                || !owners
                    .retire_on_edge(site as usize, cursor.latch() as usize)
                    .is_empty()
            {
                return None;
            }
            let result = visit.signed(visit.word(*value)?)?;
            return Some(Trace {
                expression: Expression {
                    cells: visit.cells,
                    result,
                },
                decision: visit.decision.map(|id| visit.tests[id].clone()),
                offsets: visit.indices,
                defined: visit.definitions,
                sites: visit.sites,
            });
        }
        visit.action(site, root, element, first)?;
        let to = visit.successor(block.terminator(), site)?;
        if !owners.retire_on_edge(site as usize, to as usize).is_empty() {
            return None;
        }
        site = to;
    }
    None
}

fn axes(count: u64, tests: &[Test]) -> Option<Vec<Extent>> {
    let mut stops = BTreeSet::from([1, count]);
    for test in tests {
        stops.insert(test.axis.stride);
        if let Some(modulo) = test.axis.modulo {
            stops.insert(test.axis.stride.checked_mul(modulo)?);
        }
    }
    if stops.len() > MAX_AXES + 1 || stops.last() != Some(&count) {
        return None;
    }
    let mut axes = stops
        .iter()
        .zip(stops.iter().skip(1))
        .map(|(&stride, &next)| {
            (next % stride == 0).then(|| {
                let size = next / stride;
                Extent {
                    stride,
                    size,
                    valid: 0..size,
                }
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let last = axes.last()?.stride;
    for test in tests {
        let axis = axes
            .iter_mut()
            .find(|axis| axis.stride == test.axis.stride)?;
        if !test
            .axis
            .modulo
            .map_or(axis.stride == last, |size| size == axis.size)
        {
            return None;
        }
        axis.valid.start = axis.valid.start.max(test.valid.start);
        axis.valid.end = axis.valid.end.min(test.valid.end);
        if axis.valid.is_empty() {
            return None;
        }
    }
    Some(axes)
}

fn cell_span(
    cells: &[Cell],
    offsets: &[i64],
    first: u64,
    last: u64,
) -> Option<BTreeMap<u32, Range<u64>>> {
    for &offset in offsets {
        // All checked address arithmetic along this path must be valid,
        // including intermediate words discarded before the final load.
        first.checked_add_signed(offset)?;
        last.checked_add_signed(offset)?;
    }
    let mut spans: BTreeMap<u32, Range<u64>> = BTreeMap::new();
    for cell in cells {
        if let Cell::Load(array, index) = *cell {
            let range = index.extent(first, last)?;
            if range.end > (isize::MAX / 8) as u64 {
                return None;
            }
            spans
                .entry(array.get())
                .and_modify(|span| {
                    span.start = span.start.min(range.start);
                    span.end = span.end.max(range.end);
                })
                .or_insert(range);
        }
    }
    Some(spans)
}

fn fits_signed_lanes(cells: &[Cell], magnitude: i64) -> bool {
    let mut ranges: Vec<(i64, i64)> = Vec::with_capacity(cells.len());
    for cell in cells {
        // Previous results fit i32, so these host calculations fit i64.
        let (lo, hi) = match *cell {
            Cell::Literal(value) => (value, value),
            Cell::Load(..) => (-magnitude, magnitude),
            Cell::Add(a, b) => (ranges[a].0 + ranges[b].0, ranges[a].1 + ranges[b].1),
            Cell::Sub(a, b) => (ranges[a].0 - ranges[b].1, ranges[a].1 - ranges[b].0),
            Cell::Mul(a, b) => {
                let (x, y) = (ranges[a], ranges[b]);
                let products = [x.0 * y.0, x.0 * y.1, x.1 * y.0, x.1 * y.1];
                (
                    *products.iter().min().unwrap(),
                    *products.iter().max().unwrap(),
                )
            }
        };
        if lo < i64::from(i32::MIN) || hi > i64::from(i32::MAX) {
            return false;
        }
        ranges.push((lo, hi));
    }
    true
}

fn magnitude(cells: &[Cell]) -> Option<i64> {
    if !fits_signed_lanes(cells, 1) {
        return None;
    }
    let mut good = 1;
    let mut bad = 1 + i64::from(i32::MAX);
    while good + 1 < bad {
        let mid = (good + bad) / 2;
        if fits_signed_lanes(cells, mid) {
            good = mid;
        } else {
            bad = mid;
        }
    }
    Some(good)
}

pub(super) fn fixed_range<'a>(
    plan: &'a Plan,
    layout: &Layout,
    iteration: u32,
) -> Option<(
    &'a mech_engine::native_artifact::NativeCollectionLoop,
    u64,
    u64,
    u32,
)> {
    let Control::Collection(cursor) = plan.iterations().get(iteration as usize)? else {
        return None;
    };
    let collection = plan.collections().get(cursor.collection() as usize)?;
    if collection.kind() != ComprehensionKind::Matrix || collection.generators() != [iteration] {
        return None;
    }
    let element = layout.ty(collection.output().get()).element().ok()?;
    if element.packed_bytes != Some(8) || !element.owners.is_empty() {
        return None;
    }
    let Source::U64Range(range) = cursor.source() else {
        return None;
    };
    let [first, last] = range.operands().map(|v| {
        let c = plan.constants().iter().find(|c| c.value() == v)?;
        match c.constant().data() {
            ValueData::U64(bits) => Some(*bits),
            _ => None,
        }
    });
    let (first, last) = (first?, last?);
    let mut count = last.checked_sub(first)?;
    match range.template().primitive() {
        Primitive::RangeInclusive => count = count.checked_add(1)?,
        Primitive::RangeExclusive => {}
        _ => return None,
    }
    if count < 128 || count > (isize::MAX / 8) as u64 {
        return None;
    }
    Some((cursor, first, count, collection.push()))
}

// Only the input bank changes width. Every intermediate still uses the
// original checked i32 range proof, including products and partial sums.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Lane {
    I32,
    I16,
}

impl Lane {
    pub(super) fn bytes(self) -> u64 {
        match self {
            Self::I32 => 4,
            Self::I16 => 2,
        }
    }

    fn select(cells: &[Cell], width: u64, bound: i64, packed: impl Fn(u32) -> bool) -> Self {
        // Saturating either end of the conversion must always fail the
        // unsigned magnitude test. Require eight contiguous interior cells
        // and direct products. A product of a partial sum needs separate
        // extensions and cannot use the widening multiply instruction.
        let leaf = |i: usize| matches!(cells[i], Cell::Load(..) | Cell::Literal(_));
        if cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && width >= 8
            && bound < i64::from(i16::MAX)
            && cells.iter().all(|cell| match *cell {
                Cell::Load(input, Index::Offset(_)) => packed(input.get()),
                Cell::Literal(n) => i16::try_from(n).is_ok(),
                Cell::Mul(a, b) => leaf(a) && leaf(b),
                _ => true,
            })
            && cells.iter().any(|cell| matches!(*cell, Cell::Mul(..)))
        {
            Self::I16
        } else {
            Self::I32
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Packing {
    None,
    Output { offset: u64 },
    Stack { bytes: u32 },
    Heap { bytes: u64 },
}

impl Packing {
    fn plan(count: u64, axes: &[Extent], bytes: u64, lane: Lane) -> Self {
        if bytes == 0 {
            return Self::None;
        }
        // Paired halfword transfers fill two vectors at once. For banks
        // within the local budget, keep those stores on a 16-byte-aligned
        // slot independent of the progressing result writes.
        if lane == Lane::I16 && bytes <= LOCAL_PACKED_BYTES {
            return Self::Stack {
                bytes: bytes as u32,
            };
        }
        // When disjoint bands of interior rows are separated by edge-only
        // rows, keep a large packed input independent of the output sweep.
        // Reusing the result still removes a local frame for small banks.
        if bytes > LOCAL_PACKED_BYTES && !contiguous_rows(axes) {
            return Self::Heap { bytes };
        }
        if let Some(offset) = output_offset(count, axes, bytes, lane) {
            return Self::Output { offset };
        }
        if bytes <= LOCAL_PACKED_BYTES {
            Self::Stack {
                bytes: bytes as u32,
            }
        } else {
            Self::Heap { bytes }
        }
    }
}

// In a rectangular domain the rows are contiguous exactly when the number
// of rows equals the distance from the first through the last, inclusive.
fn contiguous_rows(axes: &[Extent]) -> bool {
    let Some((columns, outer)) = axes.split_first() else {
        return false;
    };
    let rows: u64 = outer
        .iter()
        .map(|axis| axis.valid.end - axis.valid.start)
        .product();
    let distance: u64 = outer
        .iter()
        .map(|axis| (axis.valid.end - axis.valid.start - 1) * axis.stride)
        .sum();
    distance == (rows - 1) * columns.size
}

// The packed banks are filled before the first result store. At each row
// allow *all* its stores, including the edges, to precede any interior read.
// The two-dimensional emitter may process adjacent rows as a single batch.
// Edge expressions load the original input directly.
//
// A load at a fixed displacement advances one packed lane per cell
// since the first interior row. Every bank starts at or after the scratch
// base, and the first such load is within its bank. The output advances
// eight bytes per cell, so the final batch has the least separation. Bound
// even a single final row as a pair when pairing is possible. The emitter
// may add a third row only if the batch ends at least one row earlier
// (see RowBatch::bulk_rows).
fn output_offset(count: u64, axes: &[Extent], bytes: u64, lane: Lane) -> Option<u64> {
    let (columns, outer) = axes.split_first()?;
    let first: u64 = outer
        .iter()
        .map(|axis| axis.stride * axis.valid.start)
        .sum();
    let last: u64 = outer
        .iter()
        .map(|axis| axis.stride * (axis.valid.end - 1))
        .sum();
    let batch_start = match outer {
        [rows] if rows.valid.end - rows.valid.start >= 2 => last.checked_sub(columns.size)?,
        _ => last,
    };
    let offset = (count * 8).checked_sub(bytes)?;
    let first_read = offset + lane.bytes() * batch_start.checked_sub(first)?;
    let written_end = (last + columns.size) * 8;
    (written_end <= first_read).then_some(offset)
}

// An edge copy already present among the shifted operands can use
// the exact sign-extended lane from the same packed load as the interior.
// The extra arithmetic lanes are private and their values are discarded.
pub(super) struct FullRow {
    pub edge_cell: usize,
    left: u64,
    right: u64,
    pub output_offset: Option<u64>,
}

impl FullRow {
    pub(super) fn expanded(&self, scan: &Range<u64>, end: u64) -> Option<Range<u64>> {
        let from = scan.start.checked_sub(self.left)?;
        let to = scan.end.checked_add(self.right)?;
        // Stay within the already admitted input and the individual
        // four-byte bank, including when multiple inputs share storage.
        if to > end || to - from > (scan.end - scan.start).checked_mul(2)? {
            return None;
        }
        Some(from..to)
    }
}

pub(super) struct HalfwordSums {
    pub magnitude: i64,
    pub additions: Vec<bool>,
    pub full_row: Option<FullRow>,
}

impl HalfwordSums {
    fn prove(cells: &[Cell], admitted_magnitude: i64) -> Option<Self> {
        let mut terms: Vec<i64> = Vec::with_capacity(cells.len());
        for cell in cells {
            let count = match *cell {
                Cell::Load(..) | Cell::Literal(_) => 1,
                Cell::Add(a, b) if terms[a] != 0 && terms[b] != 0 => {
                    terms[a].saturating_add(terms[b])
                }
                _ => 0,
            };
            terms.push(count);
        }
        let longest = terms.iter().copied().max()?;
        if longest < 3 {
            return None;
        }
        // Bound every partial sum by the triangle inequality. A repeated
        // operand counts each time it is used. The original i32 proof
        // still covers the products and the rest of the expression.
        let magnitude = admitted_magnitude.min((i64::from(i16::MAX) - 1) / longest);
        if magnitude < 1
            || cells.iter().any(|cell| {
                matches!(*cell, Cell::Literal(word) if !(-magnitude..=magnitude).contains(&word))
            })
        {
            return None;
        }
        let additions = terms.into_iter().map(|count| count > 1).collect();
        Some(Self {
            magnitude,
            additions,
            full_row: None,
        })
    }
}

impl Window {
    fn full_row(&self) -> Option<FullRow> {
        let columns = self.axes.first()?;
        let left = columns.valid.start;
        let right = columns.size.checked_sub(columns.valid.end)?;
        // No additional vector groups. Blend the boundary into lanes
        // which otherwise overlap the previous group or require a tail.
        if !columns.size.is_multiple_of(8)
            || !(1..8).contains(&left.checked_add(right)?)
            || !matches!(self.edge, Cell::Load(_, Index::Offset(_)))
        {
            return None;
        }
        let mut row = FullRow {
            edge_cell: self
                .interior
                .cells
                .iter()
                .position(|&cell| cell == self.edge)?,
            left,
            right,
            output_offset: None,
        };
        let mut bytes = 0;
        for input in &self.inputs {
            if let Some(offset) = input.packed_offset {
                let span = row.expanded(input.scan.as_ref()?, input.end)?;
                let used = (span.end - span.start)
                    .checked_mul(2)?
                    .checked_next_multiple_of(16)?;
                bytes = bytes.max(offset.checked_add(used)?);
            }
        }
        if matches!(self.packing, Packing::Output { .. }) {
            // The first packed load is now at the start of the row.
            // Re-prove that even its last row survives earlier stores.
            row.output_offset = Some(output_offset(self.count, &self.axes, bytes, Lane::I16)?);
        }
        Some(row)
    }

    pub(super) fn halfword_sums(&self) -> Option<HalfwordSums> {
        // A failed narrow scan must still have the original word
        // schedule and its full private reservation available.
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || self.lane != Lane::I32
            || self.axes.len() < 3
            || self.packing == Packing::None
        {
            return None;
        }
        let cells = &self.interior.cells;
        if !cells.iter().all(|cell| match *cell {
            Cell::Load(value, Index::Offset(_)) => self
                .inputs
                .iter()
                .any(|input| input.value == value && input.packed_offset.is_some()),
            _ => true,
        }) {
            return None;
        }
        let mut sums = HalfwordSums::prove(cells, self.magnitude)?;
        sums.full_row = self.full_row();
        if sums.full_row.is_none()
            && (self.axes[0].valid.end - self.axes[0].valid.start < 8
                || matches!(self.packing, Packing::Output { .. }))
        {
            return None;
        }
        Some(sums)
    }

    pub(in crate::native_artifact::program::compact) fn heap_scratch_bytes(&self) -> Option<u64> {
        match self.packing {
            Packing::Heap { bytes } => Some(bytes),
            _ => None,
        }
    }

    pub(in crate::native_artifact::program::compact) fn derive(
        plan: &Plan,
        layout: &Layout,
        recipes: &[Recipe],
        owners: &OwnerFlow,
        owns: &impl Fn(usize) -> bool,
        iteration: u32,
    ) -> Option<Self> {
        let (cursor, first, count, push) = fixed_range(plan, layout, iteration)?;

        let follow = |take| {
            trace(
                Visit {
                    plan,
                    layout,
                    recipes,
                    take,
                    values: BTreeMap::new(),
                    definitions: BTreeMap::new(),
                    sites: BTreeSet::new(),
                    cells: Vec::new(),
                    indices: Vec::new(),
                    tests: Vec::new(),
                    decision: None,
                },
                cursor,
                iteration,
                i64::try_from(first).ok()?,
                push,
                owns,
                owners,
            )
        };
        let (interior, edge) = (follow(true)?, follow(false)?);
        let tests = interior.decision.as_ref()?;
        if edge.decision.as_ref() != Some(tests) {
            return None;
        }
        let axes = axes(count, tests)?;
        let box_cells = axes
            .iter()
            .map(|axis| axis.valid.end - axis.valid.start)
            .product::<u64>();
        if axes[0].valid.end - axes[0].valid.start < 4 || box_cells < count / 4 {
            return None;
        }
        let cells = &interior.expression.cells;
        // Multiple shifted reads amortize the validation traversal. Plain
        // contiguous or tiny arithmetic maps retain the usual scalar leaf.
        if cells
            .iter()
            .filter(|cell| matches!(cell, Cell::Load(_, Index::Offset(_))))
            .count()
            < 3
            || !cells.iter().any(|cell| matches!(cell, Cell::Mul(..)))
        {
            return None;
        }
        let edge_cell = edge.expression.cells[edge.expression.result];
        if !matches!(edge_cell, Cell::Literal(_) | Cell::Load(..))
            || !edge
                .expression
                .cells
                .iter()
                .all(|cell| matches!(cell, Cell::Literal(_) | Cell::Load(..)))
        {
            return None;
        }
        let facts = plan.facts();
        super::super::checked_maps::closed(
            plan,
            interior
                .defined
                .values()
                .chain(edge.defined.values())
                .copied(),
            |site| interior.sites.contains(&site) || edge.sites.contains(&site),
        )?;
        let min = axes.iter().map(|a| a.stride * a.valid.start).sum();
        let max = axes.iter().map(|a| a.stride * (a.valid.end - 1)).sum();
        let inside = cell_span(cells, &interior.offsets, min, max)?;
        let outside = cell_span(&edge.expression.cells, &edge.offsets, 0, count - 1)?;
        let arrays: BTreeMap<_, _> = cells
            .iter()
            .chain(&edge.expression.cells)
            .filter_map(|cell| match *cell {
                Cell::Load(array, _) => Some((array.get(), array)),
                _ => None,
            })
            .collect();
        if arrays.len() > MAX_INPUTS {
            return None;
        }
        let mut packed_bytes = 0;
        let mut inputs = arrays
            .iter()
            .map(|(&id, &value)| {
                if !immutable_before(&facts, value, cursor.initialize(), cursor.parent()).ok()? {
                    return None;
                }
                let scan = inside.get(&id).cloned();
                let end = scan
                    .iter()
                    .chain(outside.get(&id))
                    .map(|range| range.end)
                    .max()?;
                let packed_offset = scan.as_ref().and_then(|span| {
                    let cells_read = (span.end - span.start) as u128;
                    let streams = cells.iter().filter(|cell| {
                        matches!(cell, Cell::Load(input, Index::Offset(_)) if *input == value)
                    }).count() as u128;
                    // Amortize conversion and scratch traffic using the
                    // actual interior and its repeated consecutive reads.
                    if streams < 3 || streams * u128::from(box_cells) < cells_read * 2 {
                        return None;
                    }
                    let bytes = (cells_read * 4).next_multiple_of(16);
                    let next = u128::from(packed_bytes) + bytes;
                    if next > u128::from(MAX_PACKED_BYTES) {
                        return None;
                    }
                    let offset = packed_bytes;
                    packed_bytes = next as u64;
                    Some(offset)
                });
                Some(Input {
                    value,
                    end,
                    scan,
                    packed_offset,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        let magnitude = magnitude(cells)?;
        let lane = Lane::select(
            cells,
            axes[0].valid.end - axes[0].valid.start,
            magnitude,
            |id| {
                inputs
                    .iter()
                    .any(|input| input.value.get() == id && input.packed_offset.is_some())
            },
        );
        // Reuse admission of the four-byte spans, then size only the
        // storage that will actually be written. Keep each bank aligned.
        if lane == Lane::I16 {
            packed_bytes = 0;
            for input in &mut inputs {
                if let Some(offset) = &mut input.packed_offset {
                    let span = input.scan.as_ref()?;
                    *offset = packed_bytes;
                    packed_bytes += ((span.end - span.start) * lane.bytes()).next_multiple_of(16);
                }
            }
        }
        // The rectangular slab emitter does not use the row carries of
        // planar windows. Shorten its sum dependencies after proving the
        // original ranges, keeping the original range guard and fees.
        let expression = if axes.len() >= 3 {
            interior
                .expression
                .regroup_additions(magnitude, SumOrder::Balanced)
        } else if cfg!(target_arch = "aarch64") && axes.len() == 2 && lane == Lane::I16 {
            // Keep widening multiplies available to instruction selection
            // on planar windows. A fully balanced tree breaks those chains.
            interior
                .expression
                .regroup_additions(magnitude, SumOrder::ProductChains)
        } else {
            interior.expression
        };
        Some(Self {
            collection: cursor.collection(),
            first,
            count,
            packing: Packing::plan(count, &axes, packed_bytes, lane),
            lane,
            axes,
            inputs,
            interior: expression,
            edge: edge_cell,
            magnitude,
        })
    }
}

#[test]
fn balanced_additions_keep_shared_terms_and_the_original_checked_range() {
    let cells = vec![
        Cell::Literal(1),
        Cell::Literal(2),
        Cell::Literal(3),
        Cell::Literal(4),
        Cell::Literal(5),
        Cell::Add(0, 1),
        Cell::Add(5, 2),
        Cell::Add(6, 3),
        Cell::Add(7, 4),
        Cell::Mul(8, 5),
    ];
    let balanced = Expression { cells, result: 9 }.regroup_additions(5, SumOrder::Balanced);
    assert_eq!(
        &balanced.cells[5..],
        &[
            Cell::Add(0, 1),
            Cell::Add(5, 2),
            Cell::Add(3, 4),
            Cell::Add(6, 7),
            Cell::Mul(8, 5),
        ]
    );
    assert_eq!(balanced.result, 9);

    let max = i64::from(i32::MAX);
    let cells = vec![
        Cell::Literal(-max),
        Cell::Literal(0),
        Cell::Literal(max),
        Cell::Literal(max),
        Cell::Add(0, 1),
        Cell::Add(4, 2),
        Cell::Add(5, 3),
    ];
    let original = cells.clone();
    assert!(fits_signed_lanes(&cells, 1));
    let result = Expression { cells, result: 6 }.regroup_additions(1, SumOrder::Balanced);
    assert_eq!(result.cells, original);
}

#[test]
fn packed_banks_fit_only_above_every_unfinished_row() {
    let axis = |stride, size, valid| Extent {
        stride,
        size,
        valid,
    };
    let rows = [axis(1, 8, 0..6), axis(8, 16, 0..14)];
    assert_eq!(
        Packing::plan(128, &rows, 512, Lane::I32),
        Packing::Output { offset: 512 }
    );
    assert_eq!(
        Packing::plan(128, &rows, 528, Lane::I32),
        Packing::Stack { bytes: 528 }
    );
    assert_eq!(Packing::plan(128, &rows, 0, Lane::I32), Packing::None);
    // At the first interior row the packed banks have not advanced at all.
    // The low edge is written before that row is read.
    let inset = [axis(1, 8, 1..7), axis(8, 16, 12..14)];
    assert_eq!(output_offset(128, &inset, 128, Lane::I32), Some(896));
    assert_eq!(output_offset(128, &inset, 144, Lane::I32), None);
    // With one interior row the pair schedule cannot run.
    let single = [axis(1, 8, 1..7), axis(8, 16, 13..14)];
    assert_eq!(output_offset(128, &single, 128, Lane::I32), Some(896));
    // Narrowing the packed bank halves its advance as well as its size.
    assert_eq!(output_offset(128, &rows, 320, Lane::I16), Some(704));
    assert_eq!(output_offset(128, &rows, 336, Lane::I16), None);
    assert_eq!(
        Packing::plan(128, &rows, 320, Lane::I16),
        Packing::Stack { bytes: 320 }
    );
    assert_eq!(Packing::plan(128, &rows, 0, Lane::I16), Packing::None);
    let wide = [axis(1, 128, 0..126), axis(128, 64, 0..62)];
    assert_eq!(
        Packing::plan(8192, &wide, LOCAL_PACKED_BYTES, Lane::I16),
        Packing::Stack {
            bytes: LOCAL_PACKED_BYTES as u32
        }
    );
    assert!(matches!(
        Packing::plan(8192, &wide, LOCAL_PACKED_BYTES + 16, Lane::I16),
        Packing::Output { .. }
    ));
    let volume = [
        axis(1, 12, 1..11),
        axis(12, 15, 1..14),
        axis(180, 21, 1..20),
    ];
    let bytes = 3780 * 4;
    assert_eq!(
        Packing::plan(3780, &volume, bytes, Lane::I32),
        Packing::Heap { bytes }
    );
    assert_eq!(
        output_offset(3780, &volume, bytes - 48, Lane::I32),
        Some(bytes + 48)
    );
    assert_eq!(
        output_offset(3780, &volume, 2 * bytes + 16, Lane::I32),
        None
    );
}

#[test]
fn separate_long_bands_keep_independent_storage() {
    let axis = |stride, size, valid| Extent {
        stride,
        size,
        valid,
    };
    let mut axes = [
        axis(1, 20, 1..19),
        axis(20, 18, 1..17),
        axis(360, 12, 1..11),
    ];
    assert!(!contiguous_rows(&axes));
    // All three placements are geometrically safe. The plan also considers
    // the previous storage class and the number of separated row bands.
    assert!(output_offset(4320, &axes, 12288, Lane::I32).is_some());
    assert_eq!(
        Packing::plan(4320, &axes, 12288, Lane::I32),
        Packing::Heap { bytes: 12288 }
    );
    assert_eq!(
        Packing::plan(4320, &axes, 8192, Lane::I32),
        Packing::Output { offset: 26368 }
    );
    axes[2].valid = 4..5;
    assert!(contiguous_rows(&axes));
    axes[2].valid = 1..11;
    axes[1].valid = 0..18;
    assert!(contiguous_rows(&axes));
    assert_eq!(
        Packing::plan(4320, &axes, 12288, Lane::I32),
        Packing::Output { offset: 22272 }
    );
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn widening_products_require_a_strict_input_bound_and_full_groups() {
    let one = Cell::Literal(1);
    let product = Cell::Mul(0, 1);
    let choose =
        |n, width, bound| Lane::select(&[one, Cell::Literal(n), product], width, bound, |_| true);
    assert_eq!(choose(-32768, 8, 32766), Lane::I16);
    assert_eq!(choose(32767, 8, 32767), Lane::I32);
    assert_eq!(choose(-32769, 8, 100), Lane::I32);
    assert_eq!(choose(32768, 8, 100), Lane::I32);
    assert_eq!(choose(2, 7, 100), Lane::I32);
    assert_eq!(
        Lane::select(&[one, one, Cell::Add(0, 1), Cell::Mul(0, 2)], 8, 50, |_| {
            true
        }),
        Lane::I32
    );
}

#[test]
fn halfword_sums_count_repeated_inputs_and_leave_products_wide() {
    let cells = [
        Cell::Literal(1),
        Cell::Literal(-1),
        Cell::Add(0, 1),
        Cell::Add(2, 2),
        Cell::Mul(3, 0),
        Cell::Add(4, 1),
    ];
    let proof = HalfwordSums::prove(&cells, 30_000).unwrap();
    assert_eq!(proof.magnitude, 8_191);
    assert_eq!(proof.additions, [false, false, true, true, false, false]);
    assert_eq!(HalfwordSums::prove(&cells, 1_000).unwrap().magnitude, 1_000);
    let mut larger_literal = cells;
    larger_literal[0] = Cell::Literal(i16::MIN.into());
    assert!(HalfwordSums::prove(&larger_literal, 30_000).is_none());
    assert!(HalfwordSums::prove(&cells[..3], 30_000).is_none());
}

#[test]
fn whole_row_lanes_cannot_overrun_inputs_or_the_reserved_bank() {
    let row = FullRow {
        edge_cell: 0,
        left: 1,
        right: 2,
        output_offset: None,
    };
    assert_eq!(row.expanded(&(1..4), 6), Some(0..6));
    assert_eq!(row.expanded(&(1..4), 5), None);
    assert_eq!(row.expanded(&(0..4), 6), None);
    assert_eq!(row.expanded(&(1..3), 5), None);
    assert_eq!(row.expanded(&(1..u64::MAX), u64::MAX), None);
    let axes = [
        Extent {
            stride: 1,
            size: 8,
            valid: 1..7,
        },
        Extent {
            stride: 8,
            size: 7,
            valid: 1..6,
        },
        Extent {
            stride: 56,
            size: 5,
            valid: 1..4,
        },
    ];
    assert_eq!(output_offset(280, &axes, 1056, Lane::I16), None);
    assert_eq!(output_offset(280, &axes, 528, Lane::I16), Some(1712));
}

#[test]
fn split_window_products_keep_both_partial_chains_in_the_original_range() {
    let make = |terms: &[i64]| {
        let mut cells = vec![Cell::Literal(1)];
        for &term in terms {
            cells.push(Cell::Literal(term));
            cells.push(Cell::Mul(cells.len() - 1, 0));
        }
        let mut result = 2;
        for term in 1..terms.len() {
            cells.push(Cell::Add(result, 2 * term + 2));
            result = cells.len() - 1;
        }
        Expression { cells, result }
    };
    for count in 3..=15 {
        let expression = make(&vec![1; count]);
        let prior = expression.cells.clone();
        let result = expression.regroup_additions(1, SumOrder::ProductChains);
        if count < 6 {
            assert_eq!(result.cells, prior);
            continue;
        }
        let Cell::Add(a, b) = result.cells[result.result] else {
            panic!()
        };
        let chain = |mut root: usize| {
            let mut terms = Vec::new();
            while let Cell::Add(left, right) = result.cells[root] {
                terms.push(right);
                root = left;
            }
            terms.push(root);
            terms.reverse();
            terms
        };
        assert_eq!(chain(a).len(), count / 2);
        assert_eq!(chain(b).len(), count.div_ceil(2));
        assert_eq!(
            [chain(a), chain(b)].concat(),
            (1..=count).map(|i| 2 * i).collect::<Vec<_>>()
        );
    }
    // Every source prefix fits. The proposed second partial sum overflows.
    let max = i64::from(i32::MAX);
    let expr = make(&[-max, 0, 0, max, max, 0]);
    assert!(fits_signed_lanes(&expr.cells, 1));
    let original = expr.cells.clone();
    assert_eq!(
        expr.regroup_additions(1, SumOrder::ProductChains).cells,
        original
    );
}
