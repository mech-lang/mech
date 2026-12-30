//! Close a readonly floating fold over admitted indexed inputs.
mod fixed_inputs;
mod gather_cycle;
mod paired;
mod ranges;

use super::super::layout::fixed_input_shape;
use super::{
    ARRAY_WORDS, Analysis, INDEX, Layout, LayoutKind, Op, Path, Pattern, Run, SourceValue, State,
    Tail, Type, Word, Words, Work, cell_pointer, span, upper_bound,
};
use crate::native_artifact::{
    compiler::{f64_comparison, primitive},
    program::prepare::numeric_maps::immutable_before,
};
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use std::collections::BTreeMap;

pub(super) const FLOAT: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: true,
};
const MAX_ACCUMULATORS: usize = 4;
const MAX_READS: usize = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Limit {
    Constant(u64),
    Carried(usize),
    External(SourceValue),
}

impl Limit {
    fn from_word(word: Word) -> Option<Self> {
        Some(match word {
            Word::Bits(bits) => Self::Constant(bits),
            Word::Carrier(lane) => Self::Carried(lane),
            Word::FoldExternal(value) => Self::External(value),
            _ => return None,
        })
    }

    fn emit(self, b: &mut FunctionBuilder<'_>, words: &Words, kernel: &Kernel) -> Value {
        match self {
            Self::Constant(bits) => b.ins().iconst(types::I64, bits as i64),
            Self::Carried(lane) => words.read(b, kernel.base + lane),
            Self::External(source) => words.read(b, kernel.captures[&source.get()]),
        }
    }

    fn external(self) -> Option<SourceValue> {
        match self {
            Self::External(source) => Some(source),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Address {
    Cursor,
    Fixed(Limit),
    Indirect,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Read {
    source: SourceValue,
    address: Address,
}

impl Read {
    fn fixed(self) -> Option<Limit> {
        match self.address {
            Address::Fixed(index) => Some(index),
            _ => None,
        }
    }
}

/// A row of zero-based keys reached through (row - 1) * stride + cursor.
/// All occurrences must name the same checked address calculation and stream.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Gather {
    row: Limit,
    stride: u64,
    table: SourceValue,
}

#[derive(Default)]
struct GatherTrace {
    row: Option<Limit>,
    stride: Option<u64>,
    table: Option<SourceValue>,
}

fn agree<T: Copy + Eq>(slot: &mut Option<T>, value: T) -> Option<()> {
    (*slot.get_or_insert(value) == value).then_some(())
}

impl GatherTrace {
    fn address(&mut self, op: Op, inputs: &[Word]) -> Option<Word> {
        use Word::*;
        Some(match (op, inputs) {
            (Op::U64Sub, [row, Bits(1)]) => {
                agree(&mut self.row, Limit::from_word(*row)?)?;
                FoldRowOrdinal
            }
            (Op::U64Mul, [FoldRowOrdinal, Bits(stride)] | [Bits(stride), FoldRowOrdinal]) => {
                agree(&mut self.stride, *stride)?;
                FoldRowBase
            }
            (Op::U64Add, [FoldRowBase, Cursor] | [Cursor, FoldRowBase]) => FoldKeySlot,
            (Op::U64Add, [FoldKey, Bits(1)] | [Bits(1), FoldKey]) => FoldOneBased,
            _ => return None,
        })
    }

    fn finish(&self, reads: &[Read]) -> Option<Option<Gather>> {
        let indirect = reads.iter().any(|read| read.address == Address::Indirect);
        // Even an otherwise dead partial chain can fail in checked arithmetic.
        match (self.row, self.stride, self.table, indirect) {
            (None, None, None, false) => Some(None),
            (Some(row), Some(stride), Some(table), true) => {
                Some(Some(Gather { row, stride, table }))
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Expression {
    checked: bool,
    op: Op,
    inputs: Vec<Word>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Branch {
    expression: usize,
    prefix: usize,
}

fn comparison(op: Op) -> bool {
    matches!(
        op,
        Op::F64Eq | Op::F64Ne | Op::F64Lt | Op::F64Le | Op::F64Gt | Op::F64Ge
    )
}

fn boolean(op: Op) -> bool {
    comparison(op) || matches!(op, Op::BoolAnd | Op::BoolOr | Op::BoolNot)
}

fn float_word(word: Word) -> bool {
    matches!(
        word,
        Word::Bits(_)
            | Word::Carrier(_)
            | Word::FoldExternal(_)
            | Word::FoldCell(_)
            | Word::FoldExpression(_)
    )
}

#[derive(Default)]
pub(super) struct Visit {
    limit: Option<Limit>,
    gather: GatherTrace,
    control: Option<ranges::Control>,
    reads: Vec<Read>,
    ops: Vec<Expression>,
    branch: Option<Branch>,
    accumulators: Vec<usize>,
    outputs: Vec<Word>,
}

impl Visit {
    pub(super) fn external(&self, layout: &Layout, value: SourceValue) -> Option<Vec<Word>> {
        let kind = &layout.ty(value.get()).kind;
        if *kind == INDEX || *kind == FLOAT {
            return Some(vec![Word::FoldExternal(value)]);
        }
        let LayoutKind::Array { element } = kind else {
            return None;
        };
        (element.kind == FLOAT || element.kind == INDEX).then(|| {
            (0..ARRAY_WORDS)
                .map(|lane| Word::FoldArray(value, lane))
                .collect()
        })
    }

    pub(super) fn primitive(&mut self, op: Op, inputs: &[Word]) -> Option<Word> {
        use Word::*;
        if let Some(control) = &mut self.control
            && self.limit.is_some()
        {
            return control.primitive(op, inputs);
        }
        // A checked arithmetic edge preserves the original bits. Only attach
        // it to a producer in this arm, never a shared prefix or a capture.
        if let (Op::F64RequireFinite, &[FoldExpression(index)]) = (op, inputs) {
            if self.branch.is_some_and(|branch| index < branch.prefix) {
                return None;
            }
            let expression = self.ops.get_mut(index)?;
            if boolean(expression.op) {
                return None;
            }
            expression.checked = true;
            return Some(FoldExpression(index));
        }
        if let Some((last, active_when_true)) = upper_bound(op, inputs, Cursor) {
            return Some(FoldThrough {
                limit: Limit::Constant(last.checked_add(1)?),
                active_when_true,
            });
        }
        Some(match (op, inputs) {
            (Op::U64Add, [Cursor, Bits(1)] | [Bits(1), Cursor]) if self.control.is_none() => Next,
            (Op::U64Lt | Op::U64Ge, [Cursor, other]) | (Op::U64Gt | Op::U64Le, [other, Cursor]) => {
                FoldThrough {
                    limit: Limit::from_word(*other)?,
                    active_when_true: matches!(op, Op::U64Lt | Op::U64Gt),
                }
            }
            _ if self.control.is_some() => return None,
            _ if boolean(op)
                || matches!(
                    op,
                    Op::F64Add | Op::F64Sub | Op::F64Mul | Op::F64Div | Op::F64Neg | Op::F64Sqrt
                ) =>
            {
                let arity = if matches!(op, Op::F64Neg | Op::F64Sqrt | Op::BoolNot) {
                    1
                } else {
                    2
                };
                if inputs.len() != arity || !inputs.iter().copied().all(float_word) {
                    return None;
                }
                let expression = self.ops.len();
                self.ops.push(Expression {
                    checked: false,
                    op,
                    inputs: inputs.to_vec(),
                });
                FoldExpression(expression)
            }
            _ if self.limit.is_some() => self.gather.address(op, inputs)?,
            _ => return None,
        })
    }

    pub(super) fn set_limit(&mut self, limit: Limit, active: bool) -> Option<bool> {
        self.limit.replace(limit).is_none().then_some(())?;
        Some(
            active
                ^ self
                    .control
                    .as_ref()
                    .is_some_and(|control| control.returning),
        )
    }

    pub(super) fn branch(&mut self, expression: usize, choice: bool) -> Option<bool> {
        if let Some(control) = &mut self.control {
            return control.branch(expression, choice);
        }
        if self.limit.is_none() || !boolean(self.ops.get(expression)?.op) {
            return None;
        }
        match self.branch {
            Some(branch) if branch.expression != expression => return None,
            Some(_) => {}
            None => {
                self.branch = Some(Branch {
                    expression,
                    prefix: self.ops.len(),
                })
            }
        }
        Some(choice)
    }

    pub(super) fn read(&mut self, view: &[Word], index: Word, kind: &LayoutKind) -> Option<Word> {
        let Word::FoldArray(source, 0) = *view.first()? else {
            return None;
        };
        if view != std::array::from_fn::<_, ARRAY_WORDS, _>(|lane| Word::FoldArray(source, lane)) {
            return None;
        }
        if let Some(control) = &mut self.control {
            (*kind == INDEX).then_some(())?;
            return control.read(source, index);
        }
        if *kind == INDEX && index == Word::FoldKeySlot {
            agree(&mut self.gather.table, source)?;
            return Some(Word::FoldKey);
        }
        (*kind == FLOAT).then_some(())?;
        let address = match index {
            Word::Cursor => Address::Cursor,
            Word::FoldOneBased => Address::Indirect,
            other => Address::Fixed(Limit::from_word(other)?),
        };
        let read = Read { source, address };
        if !self.reads.contains(&read) {
            if self.reads.len() == MAX_READS {
                return None;
            }
            self.reads.push(read);
        }
        Some(Word::FoldCell(read))
    }

    pub(super) fn finish(
        &mut self,
        lanes: Vec<usize>,
        basis: &[Word],
        reached: &[Word],
    ) -> Option<()> {
        if !self.reads.iter().any(|read| read.fixed().is_none())
            || reached.len() != basis.len()
            || reached
                .iter()
                .zip(basis)
                .enumerate()
                .any(|(lane, (a, b))| a != b && !lanes.contains(&lane))
        {
            return None;
        }
        let outputs = lanes.iter().map(|&lane| reached[lane]).collect::<Vec<_>>();
        outputs.iter().copied().all(float_word).then_some(())?;
        self.outputs = outputs;
        self.accumulators = lanes;
        Some(())
    }
}

pub(super) fn accumulator_lanes(ty: &Type, state: State) -> Option<Vec<usize>> {
    let ty = match (&ty.kind, state.tag) {
        (LayoutKind::Tagged(variants), Some(tag)) => variants.get(tag as usize)?.ty.as_deref()?,
        (LayoutKind::Product(_), None) => ty,
        _ => return None,
    };
    Some(
        ty.fields()
            .ok()?
            .iter()
            .filter(|field| field.ty.kind == FLOAT)
            .map(|field| state.payload + field.offset)
            .collect(),
    )
}

pub(super) fn derive(
    analysis: &Analysis<'_>,
    tail: &Tail,
    tag: Option<u64>,
    offset: usize,
    ty: &Type,
) -> Option<Run> {
    let fields = ty.fields().ok()?;
    let float_count = fields.iter().filter(|field| field.ty.kind == FLOAT).count();
    if !(1..=MAX_ACCUMULATORS).contains(&float_count) {
        return None;
    }
    let square = analysis.square_folds.get(&(tail.header() as usize));
    let base = analysis.layout.slot(tail.carrier().get());
    for cursor in fields
        .iter()
        .filter(|field| field.ty.kind == INDEX)
        .map(|f| offset + f.offset)
    {
        // The selected square kernel already consumes this whole recurrence
        // at the header. Its checked decline continues in the source body.
        if square.is_some_and(|fold| fold.covers_cursor(tag, base + cursor)) {
            continue;
        }
        let state = State {
            tag,
            payload: offset,
            payload_words: ty.words,
            buffers: None,
            cursor,
            pattern: Pattern::FloatFold,
        };
        if let Some(run) = prove(analysis, tail, state, ty) {
            return Some(run);
        }
    }
    None
}

fn prove(analysis: &Analysis<'_>, tail: &Tail, state: State, ty: &Type) -> Option<Run> {
    let no = analysis.trace(tail, state, false, None)?;
    let first = no.fold.as_ref()?;
    let yes = if first.branch.is_some() {
        Some(analysis.trace(tail, state, true, None)?)
    } else {
        None
    };
    let paths = std::iter::once(&no).chain(yes.as_ref()).collect::<Vec<_>>();
    let mut kernel = Kernel::prove(analysis, tail, state, &paths)?;
    kernel.cycle = gather_cycle::Cycle::derive(analysis, tail, state, &no, &kernel).map(Box::new);
    let mut run = analysis.finish(tail, state, ty, &paths, Work::FloatFold(kernel))?;
    if let Work::FloatFold(kernel) = &run.work
        && let Some(outer) = &kernel.outer
    {
        run.entry = outer.entry;
        run.guard = outer.guard;
        run.tag = Some((kernel.base, outer.tag));
        run.cursor = kernel.base + outer.cursor;
    }
    Some(run)
}

struct Arm {
    ops: Vec<Expression>,
    outputs: Vec<Word>,
}

/// A tree of just comparisons joined by a single boolean connective can
/// branch at the first decisive leaf. Inputs are loaded and checked before
/// this point. Never discard arithmetic, a shared result or a partial read.
fn comparison_chain(prefix: &[Expression], branch: Option<Branch>, arms: &[Arm]) -> Option<Op> {
    let root = branch?.expression;
    let join = prefix.get(root)?.op;
    if !matches!(join, Op::BoolAnd | Op::BoolOr) {
        return None;
    }
    let mut needed = vec![false; prefix.len()];
    needed[root] = true;
    for (index, term) in prefix.iter().enumerate().rev() {
        if !needed[index] {
            return None;
        }
        if term.op == join {
            for &arg in &term.inputs {
                let Word::FoldExpression(child) = arg else {
                    return None;
                };
                if child >= index || needed[child] {
                    return None;
                }
                needed[child] = true;
            }
        } else if !comparison(term.op)
            || term
                .inputs
                .iter()
                .any(|w| matches!(w, Word::FoldExpression(_)))
        {
            return None;
        }
    }
    for arm in arms {
        let uses = arm
            .ops
            .iter()
            .flat_map(|term| &term.inputs)
            .chain(&arm.outputs);
        for &word in uses {
            if matches!(word, Word::FoldExpression(index) if index < prefix.len()) {
                return None;
            }
        }
    }
    Some(join)
}

pub(super) struct Kernel {
    base: usize,
    outer: Option<Box<ranges::Plan>>,
    limit: Limit,
    gather: Option<Gather>,
    pub(super) key_extent: Option<u64>,
    admission: Option<fixed_inputs::Admission>,
    cycle: Option<Box<gather_cycle::Cycle>>,
    accumulators: Vec<usize>,
    streams: BTreeMap<u32, usize>,
    captures: BTreeMap<u32, usize>,
    reads: Vec<Read>,
    branch: Option<Branch>,
    prefix: Vec<Expression>,
    comparison_join: Option<Op>,
    arms: Vec<Arm>,
}

impl Kernel {
    fn prove(analysis: &Analysis<'_>, tail: &Tail, state: State, paths: &[&Path]) -> Option<Self> {
        let primary = paths.first()?;
        let first = primary.fold.as_ref()?;
        let limit = first.limit?;
        let gather = first.gather.finish(&first.reads)?;
        // Carried owners may cross an indexed fold only when every other
        // lane is invariant and Analysis::finish proves the full owner cycle.
        if gather.is_none() && !analysis.layout.ty(tail.carrier().get()).owners.is_empty() {
            return None;
        }
        let prefix = first.branch.map_or(0, |branch| branch.prefix);
        let mut reads = Vec::new();
        let mut captures = Vec::new();
        let mut arms = Vec::new();
        for path in paths {
            let fold = path.fold.as_ref()?;
            if fold.limit != Some(limit)
                || fold.gather.finish(&fold.reads)? != gather
                || (gather.is_some() && fold.branch.is_some())
                || fold.branch != first.branch
                || fold.ops.get(..prefix)? != &first.ops[..prefix]
                || fold.accumulators != first.accumulators
            {
                return None;
            }
            for &read in &fold.reads {
                if !reads.contains(&read) {
                    reads.push(read);
                }
            }
            let operands = fold
                .ops
                .iter()
                .flat_map(|expression| &expression.inputs)
                .chain(&fold.outputs);
            for &word in operands {
                match word {
                    Word::FoldExternal(source) => captures.push(source),
                    Word::Carrier(lane) if !fold.accumulators.contains(&lane) => return None,
                    _ => {}
                }
            }
            arms.push(Arm {
                ops: fold.ops[prefix..].to_vec(),
                outputs: fold.outputs.clone(),
            });
        }
        if reads.len() > MAX_READS {
            return None;
        }
        captures.extend(limit.external());
        captures.extend(reads.iter().filter_map(|read| read.fixed()?.external()));
        let mut arrays = reads.iter().map(|read| read.source).collect::<Vec<_>>();
        if let Some(gather) = gather {
            captures.extend(gather.row.external());
            arrays.push(gather.table);
        }
        let facts = analysis.plan.facts();
        let iteration = analysis.plan.blocks()[tail.header() as usize].iteration();
        for &value in captures.iter().chain(&arrays) {
            if !immutable_before(&facts, value, primary.cursor_entry as u32, iteration).ok()?
                || paths
                    .iter()
                    .flat_map(|path| &path.sites)
                    .any(|&site| analysis.flow.defs[site].contains(&value.get()))
            {
                return None;
            }
        }
        // A single bound covers every read through the same key. A dynamic
        // schema keeps the runtime minimum of initialized lengths instead.
        let key_extent = gather.and_then(|_| {
            reads
                .iter()
                .filter(|read| read.address == Address::Indirect)
                .try_fold(u64::MAX, |limit, read| {
                    let [rows, cols] = fixed_input_shape(analysis.plan, read.source.get())?;
                    Some(limit.min(rows.checked_mul(cols)?))
                })
                .filter(|&n| n > 0 && n <= (isize::MAX / 8) as u64)
        });
        let outer = if gather.is_none() {
            ranges::Plan::prove(analysis, tail, state, paths, &arrays, &captures).map(Box::new)
        } else {
            None
        };
        let slots = |values: Vec<SourceValue>| {
            values
                .into_iter()
                .map(|value| (value.get(), analysis.layout.slot(value.get())))
                .collect()
        };
        Some(Self {
            base: analysis.layout.slot(tail.carrier().get()),
            outer,
            limit,
            gather,
            key_extent,
            admission: None,
            cycle: None,
            accumulators: first.accumulators.clone(),
            streams: slots(arrays),
            captures: slots(captures),
            reads,
            branch: first.branch,
            prefix: first.ops[..prefix].to_vec(),
            comparison_join: comparison_chain(&first.ops[..prefix], first.branch, &arms),
            arms,
        })
    }

    pub(super) fn array_slots(&self) -> impl Iterator<Item = usize> + '_ {
        self.streams.values().copied()
    }

    pub(super) fn accumulators(&self) -> usize {
        self.accumulators.len()
    }

    pub(super) fn private_row_cycle(&self) -> Option<serde_json::Value> {
        self.cycle.as_ref().map(|cycle| cycle.summary())
    }

    pub(super) fn indexed_stride(&self) -> Option<u64> {
        self.gather.map(|gather| gather.stride)
    }

    pub(super) fn direct_comparisons(&self) -> usize {
        self.comparison_join.map_or(0, |_| {
            self.prefix
                .iter()
                .filter(|term| comparison(term.op))
                .count()
        })
    }

    pub(super) fn clipped_rank(&self) -> Option<usize> {
        self.outer.as_ref().and_then(|outer| outer.clipped_rank())
    }

    pub(super) fn schedule_capacity(&self) -> Option<u32> {
        self.outer
            .as_ref()
            .and_then(|outer| outer.schedule_capacity())
    }

    pub(super) fn packed_span_bytes(&self) -> Option<u32> {
        self.outer.as_ref()?.packed_span_bytes()
    }

    pub(super) fn outer_trip_limit(&self) -> Option<u64> {
        self.outer.as_ref().map(|outer| outer.end)
    }

    pub(super) fn emit(&self, run: &Run, b: &mut FunctionBuilder<'_>, words: &Words) {
        if let Some(outer) = &self.outer {
            return outer.emit(self, run, b, words);
        }
        if let (Some(cycle), Some(admission)) = (&self.cycle, &self.admission) {
            cycle.emit(self, admission.valid, run, b, words);
        }
        let cursor = words.read(b, run.cursor);
        let end = self.limit.emit(b, words, self);
        let nonempty = b.ins().icmp(IntCC::UnsignedLessThan, cursor, end);
        let check = b.create_block();
        let ordinary = b.create_block();
        // Empty visits take the original exit, before inspecting any input.
        b.ins().brif(nonempty, check, &[], ordinary, &[]);
        b.switch_to_block(check);
        b.seal_block(check);
        let last = b.ins().iadd_imm(end, -1);
        let mut valid = b.ins().icmp_imm(IntCC::NotEqual, cursor, 0);
        let zero = b.ins().iconst(types::I64, 0);
        let mut source_ptrs = BTreeMap::new();
        let fixed: Vec<_> = self
            .reads
            .iter()
            .map(|read| read.fixed().map(|index| index.emit(b, words, self)))
            .collect();
        let row = self.gather.map(|gather| {
            let index = gather.row.emit(b, words, self);
            if let Some(admission) = &self.admission {
                // Unsigned comparison also rejects a zero row after subtraction.
                let ordinal = b.ins().iadd_imm(index, -1);
                let fits = b.ins().icmp_imm(
                    IntCC::UnsignedLessThanOrEqual,
                    ordinal,
                    admission.last_ordinal as i64,
                );
                valid = b.ins().band(valid, admission.valid);
                valid = b.ins().band(valid, fits);
                let base = b.ins().imul_imm(ordinal, gather.stride as i64);
                return (gather.table.get(), base, None);
            }
            let one_based = b.ins().icmp_imm(IntCC::NotEqual, index, 0);
            let ordinal = b.ins().iadd_imm(index, -1);
            let stride = b.ins().iconst(types::I64, gather.stride as i64);
            let (base, mul_overflow) = b.ins().umul_overflow(ordinal, stride);
            let (through, add_overflow) = b.ins().uadd_overflow(base, last);
            let overflow = b.ins().bor(mul_overflow, add_overflow);
            let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            valid = b.ins().band(valid, one_based);
            valid = b.ins().band(valid, fits);
            (gather.table.get(), base, Some(through))
        });
        let fixed_limit = self
            .key_extent
            .map(|n| b.ins().iconst(types::I64, n as i64));
        let mut key_limit = fixed_limit;
        for (&source, &slot) in &self.streams {
            if self.admission.is_some() {
                source_ptrs.insert(source, words.read(b, slot));
                continue;
            }
            let mut needed = match row {
                Some((table, _, Some(through))) if table == source => through,
                _ => zero,
            };
            for (&read, &index) in self
                .reads
                .iter()
                .zip(&fixed)
                .filter(|(read, _)| read.source.get() == source)
            {
                let through = match read.address {
                    Address::Fixed(_) => {
                        let index = index.expect("fixed read");
                        let one_based = b.ins().icmp_imm(IntCC::NotEqual, index, 0);
                        valid = b.ins().band(valid, one_based);
                        index
                    }
                    Address::Cursor => last,
                    // span() checks this extent against the actual initialized
                    // length of each stream before any indirect access.
                    Address::Indirect => match fixed_limit {
                        Some(bound) => bound,
                        None => {
                            let length = words.read(b, slot + 1);
                            key_limit = Some(match key_limit {
                                None => length,
                                Some(previous) => b.ins().umin(previous, length),
                            });
                            length
                        }
                    },
                };
                needed = b.ins().umax(needed, through);
            }
            let bounded = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                needed,
                (isize::MAX / 8) as i64,
            );
            let bytes = b.ins().ishl_imm(needed, 3);
            let view = span(b, words, slot, zero, bytes, needed);
            let admitted = b.ins().band(bounded, view.valid);
            valid = b.ins().band(valid, admitted);
            source_ptrs.insert(source, view.data);
        }
        if let Some((slot, tag)) = run.tag {
            let actual = words.read(b, slot);
            let matches = b.ins().icmp_imm(IntCC::Equal, actual, tag as i64);
            valid = b.ins().band(valid, matches);
        }
        let load_fixed = b.create_block();
        b.ins().brif(valid, load_fixed, &[], ordinary, &[]);
        b.switch_to_block(load_fixed);
        b.seal_block(load_fixed);

        let flags = MemFlags::new();
        let stable = self
            .reads
            .iter()
            .zip(fixed)
            .map(|(read, index)| {
                index.map(|index| {
                    let ptr = cell_pointer(b, source_ptrs[&read.source.get()], index);
                    let value = b.ins().load(types::F64, flags, ptr, 0);
                    b.ins().bitcast(types::I64, flags, value)
                })
            })
            .collect::<Vec<_>>();
        let external = self
            .captures
            .iter()
            .map(|(&id, &slot)| (id, words.read(b, slot)))
            .collect();
        let keys = row.map(|(table, base, _)| {
            let byte_offset = b.ins().ishl_imm(base, 3);
            b.ins().iadd(source_ptrs[&table], byte_offset)
        });
        let seeds = self
            .accumulators
            .iter()
            .map(|&lane| {
                let raw = words.read(b, self.base + lane);
                b.ins().bitcast(types::F64, flags, raw)
            })
            .collect::<Vec<_>>();
        let inputs = Inputs {
            pointers: source_ptrs,
            stable,
            external,
            keys,
            key_limit,
        };
        let carried = if let Some(plan) = paired::Plan::prove(self) {
            plan.reduce(self, b, cursor..end, &seeds, &inputs, ordinary)
        } else {
            self.reduce(b, cursor, end, &seeds, &inputs, ordinary)
        };
        for (&lane, value) in self.accumulators.iter().zip(carried) {
            let raw = b.ins().bitcast(types::I64, flags, value);
            words.write(b, self.base + lane, raw);
        }
        words.write(b, run.cursor, end);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }

    /// The caller has proved a nonempty, initialized span. A failed
    /// indirect read resumes at the untouched source state.
    fn reduce(
        &self,
        b: &mut FunctionBuilder<'_>,
        cursor: Value,
        end: Value,
        seeds: &[Value],
        inputs: &Inputs,
        ordinary: Block,
    ) -> Vec<Value> {
        let flags = MemFlags::new();
        let body = b.create_block();
        let latch = b.create_block();
        let done = b.create_block();
        b.append_block_param(body, types::I64);
        for _ in &self.accumulators {
            b.append_block_param(body, types::F64);
            b.append_block_param(latch, types::F64);
        }
        // Gather admission proved 0 < cursor < end. Carry the zero-based
        // ordinal used by the key table and any parallel contiguous reads.
        // The source cursor is published only on success, by the caller.
        let (cursor, end) = if inputs.keys.is_some() {
            (b.ins().iadd_imm(cursor, -1), b.ins().iadd_imm(end, -1))
        } else {
            (cursor, end)
        };
        let mut initial = vec![cursor.into()];
        initial.extend(seeds.iter().copied().map(BlockArg::Value));
        b.ins().jump(body, &initial);
        b.switch_to_block(body);
        let args = b.block_params(body).to_vec();
        let cursor = args[0];
        let ordinal_bytes = inputs.keys.map(|_| b.ins().ishl_imm(cursor, 3));
        let key_bytes = inputs.keys.zip(ordinal_bytes).map(|(keys, offset)| {
            let ptr = b.ins().iadd(keys, offset);
            let key = b.ins().load(types::I64, flags, ptr, 0);
            // One check covers key + 1 and every gathered stream. The
            // original carrier is untouched until the last term succeeds,
            // so a late bad key replays with its precise source failure.
            let in_bounds = b.ins().icmp(
                IntCC::UnsignedLessThan,
                key,
                inputs.key_limit.expect("gathered stream"),
            );
            let admitted = b.create_block();
            b.ins().brif(in_bounds, admitted, &[], ordinary, &[]);
            b.switch_to_block(admitted);
            b.seal_block(admitted);
            b.ins().ishl_imm(key, 3)
        });
        let cells = self
            .reads
            .iter()
            .zip(inputs.stable.iter().copied())
            .map(|(read, value)| {
                value.unwrap_or_else(|| {
                    let base = inputs.pointers[&read.source.get()];
                    let ptr = match read.address {
                        Address::Indirect => b.ins().iadd(base, key_bytes.expect("proved gather")),
                        Address::Cursor => match ordinal_bytes {
                            Some(offset) => b.ins().iadd(base, offset),
                            None => cell_pointer(b, base, cursor),
                        },
                        Address::Fixed(_) => unreachable!("loaded before the loop"),
                    };
                    // The span proof admits only F64 data. Keep the memory
                    // operation typed even when the ABI transports raw words.
                    let value = b.ins().load(types::F64, flags, ptr, 0);
                    b.ins().bitcast(types::I64, flags, value)
                })
            })
            .collect::<Vec<_>>();
        let carry = self
            .accumulators
            .iter()
            .zip(&args[1..])
            .map(|(&lane, &value)| (lane, b.ins().bitcast(types::I64, flags, value)))
            .collect();
        let operands = Operands {
            cells: &cells,
            reads: &self.reads,
            carry,
            external: &inputs.external,
            first_expression: if self.comparison_join.is_some() {
                self.prefix.len()
            } else {
                0
            },
        };
        let mut prefix = Vec::new();
        if self.comparison_join.is_none() {
            operands.emit(b, &self.prefix, &mut prefix, ordinary);
        }
        let next = b.ins().iadd_imm(cursor, 1);
        if let Some(branch) = self.branch {
            let no = b.create_block();
            let yes = b.create_block();
            if let Some(join) = self.comparison_join {
                operands.branch_on_comparisons(b, &self.prefix, join, yes, no);
            } else {
                b.ins().brif(prefix[branch.expression], yes, &[], no, &[]);
            }
            for (block, arm) in [no, yes].into_iter().zip(&self.arms) {
                b.switch_to_block(block);
                b.seal_block(block);
                operands.emit_arm(b, arm, prefix.clone(), ordinary, latch);
            }
        } else {
            operands.emit_arm(b, &self.arms[0], prefix, ordinary, latch);
        }
        b.switch_to_block(latch);
        b.seal_block(latch);
        let carried = b.block_params(latch).to_vec();
        let mut advance = vec![next.into()];
        advance.extend(carried.iter().copied().map(BlockArg::Value));
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins().brif(more, body, &advance, done, &[]);
        b.seal_block(body);
        b.switch_to_block(done);
        b.seal_block(done);
        carried
    }
}

struct Inputs {
    pointers: BTreeMap<u32, Value>,
    stable: Vec<Option<Value>>,
    external: BTreeMap<u32, Value>,
    keys: Option<Value>,
    key_limit: Option<Value>,
}

// Replay from the unchanged carrier so the checked source reports the
// precise first failure, including any earlier failed read.
fn require_finite(b: &mut FunctionBuilder<'_>, bits: Value, retry: Block) {
    let mask = 0x7ff0_0000_0000_0000_i64;
    let exponent = b.ins().band_imm(bits, mask);
    let valid = b.ins().icmp_imm(IntCC::NotEqual, exponent, mask);
    let next = b.create_block();
    b.ins().brif(valid, next, &[], retry, &[]);
    b.switch_to_block(next);
    b.seal_block(next);
}

struct Operands<'a> {
    // Branch-only prefix expressions have no values in the arm.
    first_expression: usize,
    cells: &'a [Value],
    reads: &'a [Read],
    carry: BTreeMap<usize, Value>,
    external: &'a BTreeMap<u32, Value>,
}
impl Operands<'_> {
    fn get(&self, b: &mut FunctionBuilder<'_>, word: Word, values: &[Value]) -> Value {
        match word {
            Word::Bits(bits) => b.ins().iconst(types::I64, bits as i64),
            Word::Carrier(lane) => self.carry[&lane],
            Word::FoldExternal(input) => self.external[&input.get()],
            Word::FoldExpression(expression) => values[expression - self.first_expression],
            Word::FoldCell(read) => {
                self.cells[self
                    .reads
                    .iter()
                    .position(|item| *item == read)
                    .expect("proved read")]
            }
            _ => unreachable!("proved floating fold operand"),
        }
    }

    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        ops: &[Expression],
        values: &mut Vec<Value>,
        ordinary: Block,
    ) {
        for operation in ops {
            let input = operation
                .inputs
                .iter()
                .map(|&word| self.get(b, word, values))
                .collect::<Vec<_>>();
            let result = primitive(b, operation.op, &input, ordinary);
            if operation.checked {
                require_finite(b, result, ordinary);
            }
            values.push(result);
        }
    }

    fn branch_on_comparisons(
        &self,
        b: &mut FunctionBuilder<'_>,
        prefix: &[Expression],
        join: Op,
        yes: Block,
        no: Block,
    ) {
        let all = join == Op::BoolAnd;
        let mut tests = prefix.iter().filter(|term| comparison(term.op)).peekable();
        while let Some(term) = tests.next() {
            let [left, right] = [term.inputs[0], term.inputs[1]].map(|word| {
                let bits = self.get(b, word, &[]);
                b.ins().bitcast(types::F64, MemFlags::new(), bits)
            });
            let condition = f64_comparison(b, term.op, left, right);
            if tests.peek().is_none() {
                b.ins().brif(condition, yes, &[], no, &[]);
                return;
            }
            let next = b.create_block();
            let (pass, fail) = if all { (next, no) } else { (yes, next) };
            b.ins().brif(condition, pass, &[], fail, &[]);
            b.switch_to_block(next);
            b.seal_block(next);
        }
        unreachable!("proved comparison leaves")
    }

    fn emit_arm(
        &self,
        b: &mut FunctionBuilder<'_>,
        arm: &Arm,
        mut values: Vec<Value>,
        ordinary: Block,
        latch: Block,
    ) {
        self.emit(b, &arm.ops, &mut values, ordinary);
        let args = arm
            .outputs
            .iter()
            .map(|&word| {
                let raw = self.get(b, word, &values);
                b.ins().bitcast(types::F64, MemFlags::new(), raw).into()
            })
            .collect::<Vec<_>>();
        b.ins().jump(latch, &args);
    }
}
