//! Close read-only scalar tail folds over provably contiguous F64 spans.
//! Replay the ordinary source at the original header with the folded carrier.
use super::{
    constants::Initial,
    flow::Flow,
    layout::{Layout, LayoutKind, Type},
    recipes::Recipe,
};
use crate::native_artifact::{
    NativeCompileError, codegen::common::ssa_words::Words, compiler::backend,
    program::codegen::emit_ordered_square_fold,
};
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeAggregateWord as Lane, NativeControlLoop as Loop, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as SourceValue,
    NativeProgramArtifactPlan as Plan, NativeScalarAggregateAction as Aggregate,
    NativeScalarOp as Op,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_VISITS: usize = 64;
const INDEX: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: false,
};
const SUM: LayoutKind = LayoutKind::Scalar {
    bytes: 8,
    signed: false,
    float: true,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Word {
    Bits(u64),
    Unchanged(usize),
    Index,
    Next,
    Offset,
    RowOffset(u64),
    ColumnOffset(u64),
    Row(u64),
    Column(u64),
    Through(u64),
    Sum,
    Cell,
    Square,
    Updated,
}

#[derive(Clone, Copy)]
enum Geometry {
    Vector,
    RowMajor { columns: u64 },
}

struct Visit<'a> {
    layout: &'a Layout,
    initial: &'a BTreeMap<usize, Initial>,
    values: BTreeMap<u32, Vec<Word>>,
    through: Option<u64>,
    input: Option<(SourceValue, Geometry)>,
}

impl Visit<'_> {
    fn words(&self, value: SourceValue) -> Option<Vec<Word>> {
        if let Some(words) = self.values.get(&value.get()) {
            return Some(words.clone());
        }
        let Initial::Bits(bits) = self.initial.get(&self.layout.slot(value.get()))? else {
            return None;
        };
        (self.layout.ty(value.get()).words == 1).then(|| vec![Word::Bits(*bits)])
    }

    fn word(&self, value: SourceValue) -> Option<Word> {
        let [word] = self.words(value)?[..] else {
            return None;
        };
        Some(word)
    }

    fn primitive(op: Op, operands: &[Word]) -> Option<Word> {
        use Word::*;
        Some(match (op, operands) {
            (Op::U64Le, [Index, Bits(end)]) => Through(*end),
            (Op::U64Lt, [Index, Bits(end)]) | (Op::U64Gt, [Bits(end), Index]) => {
                Through(end.checked_sub(1)?)
            }
            (Op::U64Ge, [Bits(end), Index]) => Through(*end),
            (Op::U64Add, [Index, Bits(1)] | [Bits(1), Index]) => Next,
            (Op::U64Sub, [Index, Bits(1)]) => Offset,
            (Op::U64Div, [Offset, Bits(n)]) if *n != 0 => RowOffset(*n),
            (Op::U64Rem, [Offset, Bits(n)]) if *n != 0 => ColumnOffset(*n),
            (Op::U64Add, [RowOffset(n), Bits(1)] | [Bits(1), RowOffset(n)]) => Row(*n),
            (Op::U64Add, [ColumnOffset(n), Bits(1)] | [Bits(1), ColumnOffset(n)]) => Column(*n),
            (Op::F64Mul, [Cell, Cell]) => Square,
            (Op::F64Add, [Sum, Square]) => Updated,
            _ => return None,
        })
    }

    fn projection(&self, source: SourceValue, guards: &[(usize, u32)]) -> Option<Vec<Word>> {
        let words = self.words(source)?;
        guards
            .iter()
            .all(|&(at, tag)| words.get(at) == Some(&Word::Bits(u64::from(tag))))
            .then_some(words)
    }

    fn step(&mut self, recipe: &Recipe, action: &Action) -> Option<()> {
        let (output, result) = match recipe {
            Recipe::Aggregate(Aggregate::Copy { source, output }) => {
                (*output, self.words(*source)?)
            }
            Recipe::Aggregate(Aggregate::Project {
                source,
                offset,
                guards,
                output,
            }) => {
                let words = self.projection(*source, guards)?;
                let width = self.layout.ty(output.get()).words;
                (
                    *output,
                    words.get(*offset..offset.checked_add(width)?)?.to_vec(),
                )
            }
            Recipe::Aggregate(Aggregate::Observe {
                source,
                offset,
                ordinal: Some(tag),
                guards,
                output,
            }) => {
                let words = self.projection(*source, guards)?;
                let Word::Bits(actual) = *words.get(*offset)? else {
                    return None;
                };
                (
                    *output,
                    vec![Word::Bits(u64::from(actual == u64::from(*tag)))],
                )
            }
            Recipe::Aggregate(Aggregate::Pack { output, words }) => {
                let result = words
                    .iter()
                    .map(|word| match *word {
                        Lane::Constant(value) => Some(Word::Bits(value)),
                        Lane::Scalar(value) => self.word(value),
                        Lane::Field(value, lane) => self.words(value)?.get(lane).copied(),
                    })
                    .collect::<Option<Vec<_>>>()?;
                (*output, result)
            }
            Recipe::Read {
                source,
                index,
                column,
                output,
            } => {
                let element = self.layout.ty(source.get()).element().ok()?;
                if self.input.is_some()
                    || element.kind != SUM
                    || self.values.contains_key(&source.get())
                {
                    return None;
                }
                let geometry = match (self.word(*index)?, *column) {
                    (Word::Index, None) => Geometry::Vector,
                    (Word::Row(columns), Some(column))
                        if self.word(column)? == Word::Column(columns) =>
                    {
                        Geometry::RowMajor { columns }
                    }
                    _ => return None,
                };
                self.input = Some((*source, geometry));
                (*output, vec![Word::Cell])
            }
            Recipe::None => match action {
                Action::Scalar(Scalar::None) => return Some(()),
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let operands = operands
                        .iter()
                        .map(|value| self.word(*value))
                        .collect::<Option<Vec<_>>>()?;
                    (*output, vec![Self::primitive(*op, &operands)?])
                }
                _ => return None,
            },
            _ => return None,
        };
        let ty = self.layout.ty(output.get());
        if !ty.owners.is_empty() || ty.words != result.len() {
            return None;
        }
        self.values.insert(output.get(), result);
        Some(())
    }

    fn successor(&mut self, terminator: Term) -> Option<usize> {
        Some(match terminator {
            Term::TailHeader { body, .. } | Term::Scalar(Branch::Jump(body)) => body,
            Term::Scalar(Branch::Branch { condition, yes, no }) => match self.word(condition)? {
                Word::Bits(1) => yes,
                Word::Bits(0) => no,
                Word::Through(last) if self.through.is_none_or(|bound| bound == last) => {
                    self.through = Some(last);
                    yes
                }
                _ => return None,
            },
            Term::Scalar(Branch::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                let (Word::Bits(left), Word::Bits(right)) = (self.word(left)?, self.word(right)?)
                else {
                    return None;
                };
                if left == right { yes } else { no }
            }
            _ => return None,
        } as usize)
    }
}

pub(super) struct Fold {
    base: usize,
    tag: Option<u64>,
    index: usize,
    sum: usize,
    constants: Vec<(usize, u64)>,
    input: u32,
    array: usize,
    geometry: Geometry,
    last: u64,
}

pub(super) fn derive(
    plan: &Plan,
    layout: &Layout,
    flow: &Flow,
    recipes: &[Recipe],
    initial: &BTreeMap<usize, Initial>,
) -> BTreeMap<usize, Fold> {
    let mut folds = BTreeMap::new();
    for (iteration, control) in plan.iterations().iter().enumerate() {
        let Loop::Tail(tail) = control else {
            continue;
        };
        let header = tail.header() as usize;
        let latch = tail.latch() as usize;
        let carrier = tail.carrier();
        let ty = layout.ty(carrier.get());
        if !flow.reachable[header]
            || flow.skip_action[latch]
            || !ty.owners.is_empty()
            || !matches!(plan.blocks()[latch].action(), Action::Latch { iteration: at } if *at as usize == iteration)
            || plan.blocks()[latch].terminator() != Term::Scalar(Branch::Jump(tail.header()))
        {
            continue;
        }
        let states: Vec<(Option<u64>, usize, &Type)> = match &ty.kind {
            LayoutKind::Tagged(variants) => variants
                .iter()
                .enumerate()
                .filter_map(|(i, variant)| {
                    Some((Some(i as u64), variant.offset, variant.ty.as_deref()?))
                })
                .collect(),
            LayoutKind::Product(_) => vec![(None, 0, ty)],
            _ => continue,
        };
        let fold = states.into_iter().find_map(|(tag, offset, payload)| {
            let [a, b] = payload.fields().ok()? else {
                return None;
            };
            let (index, sum) = match (&a.ty.kind, &b.ty.kind) {
                (&INDEX, &SUM) => (offset + a.offset, offset + b.offset),
                (&SUM, &INDEX) => (offset + b.offset, offset + a.offset),
                _ => return None,
            };
            let mut current = (0..ty.words).map(Word::Unchanged).collect::<Vec<_>>();
            if let Some(tag) = tag {
                current[0] = Word::Bits(tag);
            }
            current[index] = Word::Index;
            current[sum] = Word::Sum;
            let mut visit = Visit {
                layout,
                initial,
                values: BTreeMap::from([(carrier.get(), current.clone())]),
                through: None,
                input: None,
            };
            let mut seen = BTreeSet::new();
            let mut site = header;
            while site != latch {
                if seen.len() == MAX_VISITS
                    || !seen.insert(site)
                    || !flow.reachable[site]
                    || flow.skip_action[site]
                    || flow.complete[site]
                    || flow.defs[site].contains(&carrier.get())
                {
                    return None;
                }
                let block = &plan.blocks()[site];
                visit.step(&recipes[site], block.action())?;
                site = visit.successor(block.terminator())?;
            }
            seen.insert(latch);
            let (input, geometry) = visit.input?;
            let last = visit.through?;
            if !(2..=(isize::MAX as u64 / 8)).contains(&last) {
                return None;
            }
            let next = visit.words(tail.next())?;
            current[index] = Word::Next;
            current[sum] = Word::Updated;
            if next.len() != current.len()
                || next[index] != Word::Next
                || next[sum] != Word::Updated
                || tag.is_some_and(|tag| next[0] != Word::Bits(tag))
            {
                return None;
            }
            let base = layout.slot(carrier.get());
            let mut constants = Vec::new();
            for (lane, (&before, &after)) in current.iter().zip(&next).enumerate() {
                if before != after {
                    let Word::Bits(bits) = after else {
                        return None;
                    };
                    constants.push((base + lane, bits));
                }
            }
            // Only the updated carrier can be read after any skipped visit.
            let local = seen
                .iter()
                .flat_map(|&site| flow.defs[site].iter().copied())
                .filter(|&value| value != carrier.get())
                .collect::<BTreeSet<_>>();
            if local.contains(&input.get())
                || flow.outputs.iter().any(|value| local.contains(value))
                || flow.uses.iter().enumerate().any(|(site, reads)| {
                    !seen.contains(&site) && reads.iter().any(|value| local.contains(value))
                })
            {
                return None;
            }
            Some(Fold {
                base,
                tag,
                index: base + index,
                sum: base + sum,
                constants,
                input: input.get(),
                array: layout.slot(input.get()),
                geometry,
                last,
            })
        });
        if let Some(fold) = fold {
            folds.insert(header, fold);
        }
    }
    folds
}

impl Fold {
    pub(super) fn covers_matrix(&self, value: u32, rows: u64, width: u64) -> bool {
        self.input == value
            && matches!(self.geometry, Geometry::RowMajor { columns } if columns == width)
            && rows.checked_mul(width) == Some(self.last)
    }

    pub(super) fn covers_cursor(&self, tag: Option<u64>, index: usize) -> bool {
        self.tag == tag && self.index == index
    }

    pub(super) fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        kernel: FuncId,
        squares: Option<crate::native_artifact::program::codegen::numeric_phase_reductions::MapSquares>,
    ) {
        let cursor = words.read(b, self.index);
        let index = b.ins().iadd_imm(cursor, -1);
        let in_range = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, index, self.last as i64);
        let mut valid = in_range;
        if let Some(tag) = self.tag {
            let actual = words.read(b, self.base);
            let matches = b.ins().icmp_imm(IntCC::Equal, actual, tag as i64);
            valid = b.ins().band(valid, matches);
        }
        let [data, length, rows, columns] =
            [0, 1, 3, 4].map(|lane| words.read(b, self.array + lane));
        let shape = match self.geometry {
            Geometry::Vector => {
                let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
                let column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
                b.ins().bor(row, column)
            }
            Geometry::RowMajor { columns: width } => {
                let exact_width = b.ins().icmp_imm(IntCC::Equal, columns, width as i64);
                let enough_rows = b.ins().icmp_imm(
                    IntCC::UnsignedGreaterThanOrEqual,
                    rows,
                    self.last.div_ceil(width) as i64,
                );
                b.ins().band(exact_width, enough_rows)
            }
        };
        let initialized =
            b.ins()
                .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, length, self.last as i64);
        let present = b.ins().icmp_imm(IntCC::NotEqual, data, 0);
        let span = b.ins().iconst(types::I64, (self.last * 8) as i64);
        let (_, overflow) = b.ins().uadd_overflow(data, span);
        let addressable = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        for check in [shape, initialized, present, addressable] {
            valid = b.ins().band(valid, check);
        }
        let fast = b.create_block();
        let resume = b.create_block();
        b.ins().brif(valid, fast, &[], resume, &[]);
        b.switch_to_block(fast);
        // The producer starts at +0. A resumed cursor or any other seed
        // still needs the original ordered kernel (including a -0 seed).
        let cached = squares.map(|squares| {
            let valid = b.use_var(squares.valid);
            let first = b.ins().icmp_imm(IntCC::Equal, index, 0);
            let seed = words.read(b, self.sum);
            let positive_zero = b.ins().icmp_imm(IntCC::Equal, seed, 0);
            let whole = b.ins().icmp_imm(IntCC::Equal, length, self.last as i64);
            let ready = b.ins().band(valid, first);
            let ready = b.ins().band(ready, positive_zero);
            let ready = b.ins().band(ready, whole);
            let joined = b.create_block();
            let result = b.append_block_param(joined, types::F64);
            let ordinary = b.create_block();
            let sum = b.use_var(squares.sum);
            b.ins().brif(ready, joined, &[sum.into()], ordinary, &[]);
            b.switch_to_block(ordinary);
            (joined, result)
        });
        let offset = b.ins().ishl_imm(index, 3);
        let pointer = b.ins().iadd(data, offset);
        let last = b.ins().iconst(types::I64, self.last as i64);
        let count = b.ins().isub(last, index);
        let seed = words.read(b, self.sum);
        let seed = b.ins().bitcast(types::F64, MemFlags::new(), seed);
        let kernel = module.declare_func_in_func(kernel, b.func);
        let call = b.ins().call(kernel, &[pointer, count, seed]);
        let result = b.inst_results(call)[0];
        let result = if let Some((joined, value)) = cached {
            b.ins().jump(joined, &[result.into()]);
            b.switch_to_block(joined);
            value
        } else {
            result
        };
        let result = b.ins().bitcast(types::I64, MemFlags::new(), result);
        let done = b.ins().iconst(types::I64, self.last as i64 + 1);
        words.write(b, self.index, done);
        words.write(b, self.sum, result);
        for &(slot, bits) in &self.constants {
            let value = b.ins().iconst(types::I64, bits as i64);
            words.write(b, slot, value);
        }
        b.ins().jump(resume, &[]);
        b.switch_to_block(resume);
    }
}

const SYMBOL: &str = "mech_compact_ordered_square_fold";

fn signature<M: Module>(module: &M) -> cranelift_codegen::ir::Signature {
    let mut signature = module.make_signature();
    signature.params = [types::I64, types::I64, types::F64]
        .map(AbiParam::new)
        .to_vec();
    signature.returns.push(AbiParam::new(types::F64));
    signature
}

pub(super) fn declare<M: Module>(module: &mut M) -> Result<FuncId, NativeCompileError> {
    module
        .declare_function(SYMBOL, Linkage::Local, &signature(module))
        .map_err(backend)
}

pub(super) fn define<M: Module>(
    module: &mut M,
    function: FuncId,
) -> Result<(), NativeCompileError> {
    let mut context = module.make_context();
    context.func.signature = signature(module);
    let mut storage = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut storage);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [data, count, seed] = <[Value; 3]>::try_from(b.block_params(entry)).unwrap();
    let sum = emit_ordered_square_fold(&mut b, data, count, seed);
    b.ins().return_(&[sum]);
    b.seal_all_blocks();
    b.finalize();
    context.verify(module.isa()).map_err(backend)?;
    module
        .define_function(function, &mut context)
        .map_err(backend)
}
