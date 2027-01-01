//! Read-only U32 dot products with byte weights. A weight may include
//! the high part of another U32 read at the same index. The source fixes
//! the shift, the loop bound and the order of the arguments.
//! Admission checks both visits of the canonical CFG. The ordinary checked
//! traversal remains the fallback.
use super::{
    arrays::Arrays,
    checked_entry::{invalid, production_marks, production_values::Words as ObservedWords, resources::{self, ResourceModule}},
    constants::Initial,
    flow::Flow,
    layout::{ARRAY_WORDS, Layout, LayoutKind},
    owner_flow::OwnerFlow,
    recipes::Recipe,
};
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::prepare::PreparedNativeProgram;
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::{
    Context,
    ir::{self, AbiParam, Block, Endianness, FuncRef, Inst, InstBuilder, InstructionData, MemFlags, Opcode, ValueDef, types},
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeAggregateWord as Lane, NativeControlLoop, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue as Value,
    NativeScalarAggregateAction as Aggregate, NativeScalarOp as Op,
};
use mech_core::{IntegerWidth, SchemaBody};
use std::collections::{BTreeMap, BTreeSet};

/// A vector weight is formed in U32 before widening. Every term is
/// nonnegative, so the worst-case total also bounds each partial sum,
/// both vector lanes, and the source's left-to-right scalar recurrence.
fn maximum_sum(end: u64, shift: Option<u8>) -> Option<u64> {
    let high = match shift {
        Some(bits) => u32::MAX.checked_shr(u32::from(bits))?,
        None => 0,
    };
    let weight = high.checked_add(u32::from(u8::MAX))?;
    end.checked_mul(u64::from(u32::MAX) * u64::from(weight))
}

const VECTOR_ITEMS: i64 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Word {
    Current(usize),
    Constant(u64),
    Length,
    NextIndex,
    Read32,
    Read8,
    Wide32,
    Wide8,
    Extra32,
    WideExtra,
    Shifted(u8),
    Weight(u8),
    Product(Option<u8>),
    UpdatedCost(Option<u8>),
}

#[derive(Clone, Copy)]
pub(super) struct Reduction {
    pub header: usize,
    pub exit: usize,
    arrays: [usize; 2],
    cursor: usize,
    cost: usize,
    result: usize,
    end: u64,
    extra: Option<(usize, u8)>,
    maximum_sum: u64,
}

struct Visit<'a> {
    layout: &'a Layout,
    initial: &'a BTreeMap<usize, Initial>,
    locals: BTreeMap<u32, Vec<Word>>,
    extra: Option<usize>,
    arrays: [usize; 2],
    cursor: usize,
    cost: usize,
    active: bool,
    end: Option<u64>,
}

impl Visit<'_> {
    fn value(&self, value: Value) -> Option<Vec<Word>> {
        if let Some(words) = self.locals.get(&value.get()) {
            return Some(words.clone());
        }
        let Initial::Bits(bits) = *self.initial.get(&self.layout.slot(value.get()))? else {
            return None;
        };
        Some(vec![Word::Constant(bits)])
    }

    fn word(&self, value: Value) -> Option<Word> {
        let [word] = self.value(value)?[..] else {
            return None;
        };
        Some(word)
    }

    fn array(&self, value: Value) -> Option<usize> {
        let current = self.value(value)?;
        self.arrays.iter().copied().chain(self.extra).position(|base| {
            current
                .iter()
                .copied()
                .eq((base..base + ARRAY_WORDS).map(Word::Current))
        })
    }

    fn primitive(&mut self, op: Op, args: &[Value]) -> Option<Word> {
        use Word::*;
        let args = args
            .iter()
            .map(|&value| self.word(value))
            .collect::<Option<Vec<_>>>()?;
        let cursor = Current(self.cursor);
        let cost = Current(self.cost);
        Some(match (op, args.as_slice()) {
            (Op::U64Lt, [a, Constant(end)]) if *a == cursor => {
                if self.end.is_some_and(|old| old != *end) {
                    return None;
                }
                self.end = Some(*end);
                Constant(u64::from(self.active))
            }
            (Op::U64Lt, [a, Length]) if self.active && *a == cursor => Constant(1),
            (Op::U64Add | Op::U64WrappingAdd, [a, Constant(1)]) if self.active && *a == cursor => {
                NextIndex
            }
            (Op::U32ToU64, [Read32]) => Wide32,
            (Op::U32ToU64, [Extra32]) => WideExtra,
            (Op::U64ShrWrap, [WideExtra, Constant(bits)]) => {
                Shifted((bits % u64::from(u64::BITS)) as u8)
            }
            (Op::U64ShrWrap, [Constant(0), Constant(_)]) => Constant(0),
            (Op::U64Add, [Wide8, Shifted(bits)] | [Shifted(bits), Wide8]) => Weight(*bits),
            (Op::U64Add, [Constant(0), Constant(0)]) => Constant(0),
            (Op::U8ToU64, [Read8]) => Wide8,
            (Op::U32ToU64, [Constant(n)]) if *n <= u64::from(u32::MAX) => Constant(*n),
            (Op::U8ToU64, [Constant(n)]) if *n <= u64::from(u8::MAX) => Constant(*n),
            (Op::U64Mul, [Wide32, Wide8] | [Wide8, Wide32]) => Product(None),
            (Op::U64Mul, [Wide32, Weight(bits)] | [Weight(bits), Wide32]) => Product(Some(*bits)),
            (Op::U64Mul, [Constant(0), Constant(0)]) => Constant(0),
            (Op::U64Add, [a, Product(bits)] | [Product(bits), a]) if *a == cost => {
                UpdatedCost(*bits)
            }
            (Op::U64Add, [a, Constant(0)] | [Constant(0), a]) if *a == cost => cost,
            _ => return None,
        })
    }

    fn action(&mut self, recipe: &Recipe, action: &Action) -> Option<()> {
        let (output, words) = match recipe {
            Recipe::Aggregate(Aggregate::Copy { source, output }) => {
                (*output, self.value(*source)?)
            }
            Recipe::Aggregate(Aggregate::Project {
                source,
                offset,
                guards,
                output,
            }) if guards.is_empty() => {
                let width = self.layout.ty(output.get()).words;
                (
                    *output,
                    self.value(*source)?.get(*offset..*offset + width)?.to_vec(),
                )
            }
            Recipe::Aggregate(Aggregate::Pack { output, words }) => (
                *output,
                words
                    .iter()
                    .map(|lane| match *lane {
                        Lane::Scalar(v) => self.word(v),
                        Lane::Field(v, field) => self.value(v)?.get(field).copied(),
                        Lane::Constant(n) => Some(Word::Constant(n)),
                    })
                    .collect::<Option<Vec<_>>>()?,
            ),
            Recipe::Read {
                source,
                index,
                column: None,
                output,
            } if self.active && self.word(*index)? == Word::NextIndex => (
                *output,
                vec![[Word::Read32, Word::Read8, Word::Extra32][self.array(*source)?]],
            ),
            Recipe::Length { source, output } => {
                self.array(*source)?;
                (*output, vec![Word::Length])
            }
            Recipe::None => match action {
                Action::Scalar(Scalar::None) => return Some(()),
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => (*output, vec![self.primitive(*op, operands)?]),
                _ => return None,
            },
            _ => return None,
        };
        self.locals.insert(output.get(), words);
        Some(())
    }

    fn successor(&self, term: Term) -> Option<usize> {
        let site = match term {
            Term::Scalar(Branch::Jump(site)) | Term::TailHeader { body: site, .. } => site,
            Term::Scalar(Branch::LiteralBranch {
                left,
                right,
                yes,
                no,
            }) => {
                let (Word::Constant(left), Word::Constant(right)) =
                    (self.word(left)?, self.word(right)?)
                else {
                    return None;
                };
                if left == right { yes } else { no }
            }
            Term::Scalar(Branch::Branch { condition, yes, no }) => match self.word(condition)? {
                Word::Constant(1) => yes,
                Word::Constant(0) => no,
                _ => return None,
            },
            _ => return None,
        };
        Some(site as usize)
    }
}

/// Compact lowering transports the complete view (including shape and owner).
/// A fixed seed and a varying parameter need not have identical managed-frame
/// schemas. Prove closure in the selected compact graph. Only the returned
/// scalar can escape, and both symbolic visits must preserve every view lane.
fn reduction_sites(
    prepared: &PreparedNativeProgram,
    flow: &Flow,
    actions: &[Recipe],
    iteration: u32,
    tail: &mech_engine::native_artifact::NativeTailLoop,
) -> Option<BTreeSet<usize>> {
    let plan = prepared.plan();
    let mut sites = BTreeSet::new();
    let mut defined = BTreeSet::new();
    let mut pending = vec![tail.header() as usize];
    while let Some(site) = pending.pop() {
        if !sites.insert(site) {
            continue;
        }
        let block = &plan.blocks()[site];
        if block.iteration() != Some(iteration)
            || plan.activation_boundary() == Some(site as u32)
            || flow.skip_action[site]
            || !flow.reachable[site]
        {
            return None;
        }
        match &actions[site] {
            Recipe::Aggregate(Aggregate::Copy { .. } | Aggregate::Pack { .. })
            | Recipe::Length { .. }
            | Recipe::Read { column: None, .. } => {}
            Recipe::Aggregate(Aggregate::Project { guards, .. }) if guards.is_empty() => {}
            Recipe::None => match block.action() {
                Action::Scalar(Scalar::None | Scalar::Primitive { .. }) => {}
                Action::Latch { iteration: id }
                    if *id == iteration && site == tail.latch() as usize
                        && flow.successors[site] == [tail.header() as usize] => {}
                _ => return None,
            },
            _ => return None,
        }
        defined.extend(flow.defs[site].iter().copied());
        for &next in &flow.successors[site] {
            if next != tail.exit() as usize {
                pending.push(next);
            } else if site != tail.finish() as usize {
                return None;
            }
        }
    }
    defined.remove(&tail.returned().get());
    if !sites.contains(&(tail.latch() as usize))
        || !sites.contains(&(tail.finish() as usize))
        || flow.outputs.iter().any(|v| defined.contains(v))
        || flow.uses.iter().enumerate().any(|(site, reads)| {
            flow.reachable[site] && !sites.contains(&site)
                && reads.iter().any(|v| defined.contains(v))
        })
    {
        return None;
    }
    Some(sites)
}

pub(super) fn derive(
    prepared: &PreparedNativeProgram,
    layout: &Layout,
    flow: &Flow,
    actions: &[Recipe],
    initial: &BTreeMap<usize, Initial>,
) -> BTreeMap<usize, Reduction> {
    if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
        || prepared
            .compiler_inputs()
            .var_os("MECH_WIDENING_REDUCTION")
            .is_none()
    {
        return BTreeMap::new();
    }
    let plan = prepared.plan();
    plan.iterations()
        .iter()
        .enumerate()
        .filter_map(|(iteration, control)| {
            let NativeControlLoop::Tail(tail) = control else {
                return None;
            };
            let carrier = tail.carrier().get();
            let returned = tail.returned().get();
            if !flow.reachable[tail.header() as usize] {
                return None;
            }
            let SchemaBody::Tuple(items) = plan.values()[carrier as usize].definition().body() else {
                return None;
            };
            let fields = layout.ty(carrier).fields().ok()?;
            if !matches!(items.len(), 4 | 5) || items.len() != fields.len() {
                return None;
            }
            let base = layout.slot(carrier);
            let mut bytes = None;
            let mut words = Vec::new();
            for (item, field) in items.iter().zip(fields) {
                if *item == SchemaBody::UnsignedInteger(IntegerWidth::W64) {
                    continue;
                }
                let SchemaBody::Matrix { element, dimensions } = item else {
                    return None;
                };
                if dimensions.len() != 2 || field.ty.words != ARRAY_WORDS {
                    return None;
                }
                let slot = base + field.offset;
                match element.as_ref() {
                    SchemaBody::UnsignedInteger(IntegerWidth::W8) if bytes.is_none() => {
                        bytes = Some(slot);
                    }
                    SchemaBody::UnsignedInteger(IntegerWidth::W32) => words.push(slot),
                    _ => return None,
                }
            }
            let bytes = bytes?;
            // Try both roles for the two word views. Only the proved
            // multiply and shift, never the argument order, select them.
            let roles = words.iter().map(|&left| {
                ([left, bytes], words.iter().copied().find(|&slot| slot != left))
            });
            let unsigned_word = LayoutKind::Scalar {
                bytes: 8,
                signed: false,
                float: false,
            };
            if layout.ty(returned).kind != unsigned_word
                || layout.ty(tail.next().get()) != layout.ty(carrier)
                || layout.ty(tail.seed().get()) != layout.ty(carrier)
            {
                return None;
            }
            let scalar = fields
                .iter()
                .filter(|field| field.ty.kind == unsigned_word)
                .map(|field| base + field.offset)
                .collect::<Vec<_>>();
            let &[first, second] = scalar.as_slice() else {
                return None;
            };
            let header = tail.header() as usize;
            let exit = tail.exit() as usize;
            let latch = tail.latch() as usize;
            let finish = tail.finish() as usize;
            if !flow.reachable[exit]
                || !matches!(plan.blocks()[finish].action(), Action::Scalar(Scalar::None))
                || plan.blocks()[finish].terminator() != Term::Scalar(Branch::Jump(tail.exit()))
            {
                return None;
            }
            let sites = reduction_sites(prepared, flow, actions, iteration as u32, tail)?;
            let current = (base..base + layout.ty(carrier).words)
                .map(Word::Current)
                .collect::<Vec<_>>();
            for ((arrays, extra), (cursor, cost)) in roles.flat_map(|role| {
                [(role, (first, second)), (role, (second, first))]
            }) {
                let check = |active, end| -> Option<(u64, Option<u8>)> {
                    let mut visit = Visit {
                        layout,
                        initial,
                        locals: BTreeMap::from([(carrier, current.clone())]),
                        extra,
                        arrays,
                        cursor,
                        cost,
                        active,
                        end,
                    };
                    let mut site = header;
                    for _ in 0..sites.len() {
                        if site == latch && active {
                            let mut expected = current.clone();
                            expected[cursor - base] = Word::NextIndex;
                            let actual = visit.value(tail.next())?;
                            let &Word::UpdatedCost(shift) = actual.get(cost - base)? else {
                                return None;
                            };
                            expected[cost - base] = Word::UpdatedCost(shift);
                            return (actual == expected && shift.is_some() == extra.is_some())
                                .then_some((visit.end?, shift));
                        }
                        if site == finish && !active {
                            return (visit.word(tail.returned())? == Word::Current(cost))
                                .then_some((visit.end?, None));
                        }
                        if !sites.contains(&site) {
                            return None;
                        }
                        let block = &plan.blocks()[site];
                        visit.action(&actions[site], block.action())?;
                        site = visit.successor(block.terminator())?;
                    }
                    None
                };
                if let Some((end, shift)) = check(true, None)
                    && end >= VECTOR_ITEMS as u64
                    && let Some(maximum_sum) = maximum_sum(end, shift)
                    && check(false, Some(end)) == Some((end, None))
                {
                    return Some((
                        header,
                        Reduction {
                            header,
                            exit,
                            arrays,
                            cursor,
                            cost,
                            result: layout.slot(returned),
                            end,
                            extra: extra.zip(shift),
                            maximum_sum,
                        },
                    ));
                }
            }
            None
        })
        .collect()
}

impl Reduction {
    fn views(self) -> impl Iterator<Item = usize> {
        self.arrays.into_iter().chain(self.extra.map(|(slot, _)| slot))
    }

    pub(super) fn shift(self) -> Option<u8> {
        self.extra.map(|(_, bits)| bits)
    }

    #[cfg(feature = "early-region-emission")]
    pub(super) fn word_effects(self, owners: &OwnerFlow) -> super::word_boundary::Effects {
        let mut effect = super::word_boundary::Effects::default();
        effect.read(self.cursor);
        effect.read(self.cost);
        for base in self.views() {
            for lane in [0, 1, 3, 4] {
                effect.read(base + lane);
            }
        }
        effect.write(self.result);
        for word in owners.retire_bypass(self.header, self.exit, &[]) {
            effect.read(word);
            effect.clear(word);
        }
        effect
    }
    pub(super) fn emit<M: Module>(
        self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        function: FuncId,
        words: &Words,
        arrays: &Arrays,
        owners: &OwnerFlow,
        observer: Option<FuncRef>,
        exit: Block,
        error: Block,
        retirement_source: Option<(u32, Option<u32>)>,
        production_scope: Option<u32>,
        retirements: &mut Vec<super::checked_entry::production_retirement::Retirement<cranelift_codegen::ir::Value>>,
    ) -> Result<Option<DotCall<[ir::Value; 5], ir::Value>>, NativeCompileError> {
        let cursor = words.read(b, self.cursor);
        let cost = words.read(b, self.cost);
        let fallback = b.create_block();
        let fast = b.create_block();
        let end = b.ins().iconst(types::I64, self.end as i64);
        let limit = self.end - VECTOR_ITEMS as u64;
        let count = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, cursor, limit as i64);
        // All terms are nonnegative. This bounds every source prefix as well
        // as each independently accumulated vector lane.
        let budget = b
            .ins()
            .iconst(types::I64, (u64::MAX - self.maximum_sum) as i64);
        let safe = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, cost, budget);
        let mut admitted = b.ins().band(count, safe);
        for base in self.views() {
            let length = words.read(b, base + 1);
            let rows = words.read(b, base + 3);
            let columns = words.read(b, base + 4);
            let length = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, length, end);
            let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
            let column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
            let flat = b.ins().bor(row, column);
            let valid = b.ins().band(length, flat);
            admitted = b.ins().band(admitted, valid);
        }
        let guard = b.ins().brif(admitted, fast, &[], fallback, &[]);
        b.switch_to_block(fast);
        if let Some(observer) = observer {
            let header = b.ins().iconst(types::I64, self.header as i64);
            let route = b.ins().iconst(types::I64, 5);
            b.ins().call(observer, &[arrays.heap, header, route]);
        }
        let [left, right] = self.arrays.map(|base| words.read(b, base));
        let target = module.declare_func_in_func(function, b.func);
        let extra = self.extra.map(|(base, _)| words.read(b, base));
        let call = match extra {
            None => b.ins().call(target, &[left, right, cursor, end]),
            Some(view) => b.ins().call(target, &[left, right, cursor, end, view]),
        };
        let binding = if let Some(scope) = production_scope {
            let site = u32::try_from(self.header).map_err(backend)?;
            let marker = production_marks::dot_call(site)
                .ok_or_else(|| invalid("dot product source identity is out of range"))?;
            b.func.set_srcloc(call, ir::SourceLoc::new(marker));
            Some(DotCall {
                marker, scope, call, guard, fast, function, end: self.end,
                words: [left, right, cursor, end, admitted],
                extra,
            })
        } else {
            None
        };
        let sum = b.inst_results(call)[0];
        let result = b.ins().iadd(cost, sum);
        words.write(b, self.result, result);
        arrays.retire_checked(
            b, words, &owners.retire_bypass(self.header, self.exit, &[]),
            error, retirement_source, retirements,
        )?;
        b.ins().jump(exit, &[]);
        b.switch_to_block(fallback);
        if let Some(observer) = observer {
            let header = b.ins().iconst(types::I64, self.header as i64);
            let route = b.ins().iconst(types::I64, 0);
            b.ins().call(observer, &[arrays.heap, header, route]);
        }
        Ok(binding)
    }
}

pub(super) type Functions = BTreeMap<Option<u8>, FuncId>;

pub(super) fn declare<M: Module>(
    module: &mut M,
    reductions: &BTreeMap<usize, Reduction>,
) -> Result<Functions, NativeCompileError> {
    let mut functions = Functions::new();
    for proof in reductions.values() {
        let shift = proof.shift();
        if let std::collections::btree_map::Entry::Vacant(entry) = functions.entry(shift) {
            let name = match shift {
                None => "mech_compact_unsigned_dot_product".to_owned(),
                Some(bits) => format!("mech_compact_unsigned_dot_product_shift_{bits}"),
            };
            let id = module
                .declare_function(&name, Linkage::Local, &signature(module, shift))
                .map_err(backend)?;
            entry.insert(id);
        }
    }
    Ok(functions)
}

fn signature<M: Module>(module: &M, shift: Option<u8>) -> ir::Signature {
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 4 + usize::from(shift.is_some())];
    signature.returns = vec![AbiParam::new(types::I64)];
    signature
}

pub(super) fn define<M: ResourceModule>(
    module: &mut M,
    functions: &Functions,
) -> Result<(), NativeCompileError> {
    for (&shift, &function) in functions {
        define_one(module, function, shift)?;
    }
    Ok(())
}

fn define_one<M: ResourceModule>(
    module: &mut M,
    function: FuncId,
    shift: Option<u8>,
) -> Result<(), NativeCompileError> {
    let mut context = module.make_context();
    context.func.signature = signature(module, shift);
    let mut storage = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut storage);
    let entry = b.create_block();
    let vector = b.create_block();
    let reduce = b.create_block();
    let tail = b.create_block();
    let single = b.create_block();
    let done = b.create_block();
    b.append_block_params_for_function_params(entry);
    for block in [vector, reduce, tail] {
        b.append_block_param(block, types::I64);
        b.append_block_param(
            block,
            if block == tail {
                types::I64
            } else {
                types::I64X2
            },
        );
    }
    b.switch_to_block(entry);
    let args = b.block_params(entry);
    let [left, right, start, end] = [args[0], args[1], args[2], args[3]];
    let extra = shift.map(|bits| (args[4], i64::from(bits)));
    let zero = b.ins().iconst(types::I64, 0);
    let sum = b.ins().splat(types::I64X2, zero);
    let remaining = b.ins().isub(end, start);
    let bulk = b.ins().band_imm(remaining, -VECTOR_ITEMS);
    let limit = b.ins().iadd(start, bulk);
    b.ins().jump(vector, &[start.into(), sum.into()]);
    b.switch_to_block(vector);
    let at = b.block_params(vector)[0];
    let sum = b.block_params(vector)[1];
    let left_offset = b.ins().ishl_imm(at, 2);
    let lhs = b.ins().iadd(left, left_offset);
    let rhs = b.ins().iadd(right, at);
    let left_vector = b.ins().load(types::I32X4, MemFlags::new(), lhs, 0);
    let right_bytes = b.ins().load(types::I32, MemFlags::new(), rhs, 0);
    let right_vector = b.ins().scalar_to_vector(types::I32X4, right_bytes);
    let little = MemFlags::new().with_endianness(Endianness::Little);
    let right_vector = b.ins().bitcast(types::I8X16, little, right_vector);
    let right_vector = b.ins().uwiden_low(right_vector);
    let right_vector = b.ins().uwiden_low(right_vector);
    let right_vector = if let Some((base, bits)) = extra {
        let address = b.ins().iadd(base, left_offset);
        let packed = b.ins().load(types::I32X4, MemFlags::new(), address, 0);
        let high = b.ins().ushr_imm(packed, bits);
        b.ins().iadd(right_vector, high)
    } else {
        right_vector
    };
    let left_low = b.ins().uwiden_low(left_vector);
    let right_low = b.ins().uwiden_low(right_vector);
    let low = b.ins().imul(left_low, right_low);
    let left_high = b.ins().uwiden_high(left_vector);
    let right_high = b.ins().uwiden_high(right_vector);
    let high = b.ins().imul(left_high, right_high);
    let sum = b.ins().iadd(sum, low);
    let sum = b.ins().iadd(sum, high);
    let next = b.ins().iadd_imm(at, VECTOR_ITEMS);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, limit);
    b.ins().brif(
        more,
        vector,
        &[next.into(), sum.into()],
        reduce,
        &[next.into(), sum.into()],
    );
    b.switch_to_block(reduce);
    let at = b.block_params(reduce)[0];
    let sum = b.block_params(reduce)[1];
    let low = b.ins().extractlane(sum, 0);
    let high = b.ins().extractlane(sum, 1);
    let sum = b.ins().iadd(low, high);
    b.ins().jump(tail, &[at.into(), sum.into()]);
    b.switch_to_block(tail);
    let at = b.block_params(tail)[0];
    let result = b.block_params(tail)[1];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at, end);
    b.ins().brif(more, single, &[], done, &[]);
    b.switch_to_block(single);
    let left_offset = b.ins().ishl_imm(at, 2);
    let lhs = b.ins().iadd(left, left_offset);
    let rhs = b.ins().iadd(right, at);
    let a = b.ins().uload32(MemFlags::new(), lhs, 0);
    let z = b.ins().uload8(types::I64, MemFlags::new(), rhs, 0);
    let weight = if let Some((base, bits)) = extra {
        let address = b.ins().iadd(base, left_offset);
        let packed = b.ins().uload32(MemFlags::new(), address, 0);
        let high = b.ins().ushr_imm(packed, bits);
        b.ins().iadd(z, high)
    } else {
        z
    };
    let product = b.ins().imul(a, weight);
    let sum = b.ins().iadd(result, product);
    let next = b.ins().iadd_imm(at, 1);
    b.ins().jump(tail, &[next.into(), sum.into()]);
    b.switch_to_block(done);
    b.ins().return_(&[result]);
    b.seal_all_blocks();
    b.finalize();
    context.verify(module.isa()).map_err(backend)?;
    module.define_function(function, &mut context).map_err(backend)?;
    if module.tracks_production_scopes() {
        let summary = dot_work(&context.func, shift.is_some()).ok_or_else(|| {
            if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                let _ = std::fs::write(std::path::PathBuf::from(dir).join("selected-dot-product.clif"), context.func.to_string());
            }
            invalid("selected dot product changed its issued reads or bounded recurrence")
        }).and_then(|work| resources::summarize_dot(&context, work));
        module.published_summary(function, summary);
    }
    Ok(())
}


pub(super) type BoundDotCall = DotCall<[usize; 5], usize>;

pub(super) struct DotCall<W, E> {
    marker: u32,
    scope: u32,
    call: Inst,
    guard: Inst,
    fast: Block,
    function: FuncId,
    end: u64,
    words: W,
    extra: Option<E>,
}

impl<W, E> DotCall<W, E> {
    fn with_words<T, A>(self, words: T, extra: Option<A>) -> DotCall<T, A> {
        DotCall {
            marker: self.marker, scope: self.scope, call: self.call, guard: self.guard, fast: self.fast,
            function: self.function, end: self.end, words, extra,
        }
    }
}

impl DotCall<[ir::Value; 5], ir::Value> {
    pub fn before_compaction(self, f: &ir::Function) -> Result<DotCall<ObservedWords<5>, ObservedWords<1>>, NativeCompileError> {
        let words = ObservedWords::before_compaction(f, self.words)
            .ok_or_else(|| invalid("dot product lost its current views and guard"))?;
        let extra = self.extra.map(|value| {
            ObservedWords::before_compaction(f, [value])
                .ok_or_else(|| invalid("dot product lost its additional word view"))
        }).transpose()?;
        Ok(self.with_words(words, extra))
    }
}

impl DotCall<ObservedWords<5>, ObservedWords<1>> {
    pub fn observe(self, context: &mut Context) -> Result<BoundDotCall, NativeCompileError> {
        let [left, right, start, end, safe] = self.words.after_compaction(&context.func)
            .ok_or_else(|| invalid("dot product lost its compacted inputs"))?;
        let extra = self.extra.map(|view| {
            let [value] = view.after_compaction(&context.func)
                .ok_or_else(|| invalid("dot product lost its compacted word view"))?;
            Ok::<_, NativeCompileError>(context.observe_operand(self.call, 4, value))
        }).transpose()?;
        let words = [context.observe_operand(self.call, 0, left), context.observe_operand(self.call, 1, right),
            context.observe_operand(self.call, 2, start), context.observe_operand(self.call, 3, end),
            context.observe_operand(self.guard, 0, safe)];
        Ok(DotCall {
            marker: self.marker, scope: self.scope, call: self.call, guard: self.guard, fast: self.fast,
            function: self.function, end: self.end, words, extra,
        })
    }
}

impl BoundDotCall {
    pub fn instruction(&self) -> Inst { self.call }

    pub fn bind(&self, context: &Context, target: FuncId) -> Result<(u32, u64), NativeCompileError> {
        let f = &context.func;
        let error = || invalid("selected dot product changed its current views, cursor, endpoint or guard");
        let same = |value, binding| f.dfg.try_resolve_aliases(value).is_some_and(|value| Some(value) == context.observed_value(binding));
        let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[self.guard] else {
            return Err(error());
        };
        if target != self.function || f.srcloc(self.call).bits() != self.marker
            || f.layout.inst_block(self.guard).is_none()
            || blocks[0].block(&f.dfg.value_lists) != self.fast
            || blocks[1].block(&f.dfg.value_lists) == self.fast
            || !context.cfg.pred_iter(self.fast).map(|edge| edge.inst).eq([self.guard])
            || !context.domtree.dominates(self.fast, self.call, &f.layout)
            || !same(arg, self.words[4])
        {
            return Err(error());
        }
        let &[left, right, start, end, ref rest @ ..] = f.dfg.inst_args(self.call) else { return Err(error()) };
        match (rest, self.extra) {
            ([], None) => {}
            ([value], Some(binding)) if same(*value, binding) => {}
            _ => return Err(error()),
        }
        if ![left, right, start, end].into_iter().zip(self.words).all(|(value, binding)| same(value, binding))
            || crate::native_artifact::program::codegen::cfg_cleanup::exact_integer(f, end) != Some(self.end)
        {
            return Err(error());
        }
        Ok((self.scope, self.end))
    }
}


// The caller admits at least four elements and all current views through
// end. Check the selected address geometry and both advancing loops before
// charging a bound for the actual generated body.
fn dot_work(f: &ir::Function, extended: bool) -> Option<u64> {
    let blocks = f.layout.blocks().collect::<Vec<_>>();
    let &[entry, vector, reduce, tail, single, done] = blocks.as_slice() else { return None };
    let &[left, right, start, end, ref rest @ ..] = f.dfg.block_params(entry) else { return None };
    let extra = match (extended, rest) {
        (false, []) => None,
        (true, &[view]) => Some(view),
        _ => return None,
    };
    let &[at, _] = f.dfg.block_params(vector) else { return None };
    let &[last, result] = f.dfg.block_params(tail) else { return None };
    let same = |a, b| f.dfg.try_resolve_aliases(a).is_some_and(|a| f.dfg.try_resolve_aliases(b) == Some(a));
    let seed = jump(f, entry, vector)?;
    if !same(argument(f, seed, 0)?, start) {
        return None;
    }
    let (condition, repeat) = split(f, vector, vector, reduce)?;
    let [next, limit] = unsigned_less(f, condition)?;
    if !same(argument(f, repeat, 0)?, next) || !constant_operation(f, next, Opcode::Iadd, Opcode::IaddImm, at, 4) {
        return None;
    }
    let [a, b] = binary(f, limit, Opcode::Iadd)?;
    let aligned = if same(a, start) { b } else if same(b, start) { a } else { return None };
    let [a, b] = binary(f, aligned, Opcode::Band)?;
    let remaining = if integer(f, a) == Some(u64::MAX - 3) { b }
        else if integer(f, b) == Some(u64::MAX - 3) { a } else { return None };
    let [last_end, first] = binary(f, remaining, Opcode::Isub)?;
    if !same(last_end, end) || !same(first, start)
        || !same(argument(f, jump(f, reduce, tail)?, 0)?, next)
    {
        return None;
    }
    let (condition, _) = split(f, tail, single, done)?;
    let [position, bound] = unsigned_less(f, condition)?;
    let scalar_next = argument(f, jump(f, single, tail)?, 0)?;
    if !same(position, last) || !same(bound, end)
        || !constant_operation(f, scalar_next, Opcode::Iadd, Opcode::IaddImm, last, 1)
        || !matches!(f.dfg.insts[f.layout.last_inst(done)?].opcode(), Opcode::Return)
        || !matches!(f.dfg.inst_args(f.layout.last_inst(done)?), [value] if same(*value, result))
    {
        return None;
    }

    let mut reads = std::collections::BTreeSet::new();
    let mut instructions = 0_u64;
    for block in blocks {
        for inst in f.layout.block_insts(block) {
            let opcode = f.dfg.insts[inst].opcode();
            if opcode.can_load() {
                let InstructionData::Load { opcode, arg, flags, offset } = f.dfg.insts[inst] else { return None };
                if flags != MemFlags::new() || offset != 0.into() {
                    return None;
                }
                let (index, scaled) = match (block, opcode, f.dfg.ctrl_typevar(inst)) {
                    (block, Opcode::Load, types::I32X4) if block == vector => (at, true),
                    (block, Opcode::Load, types::I32) if block == vector => (at, false),
                    (block, Opcode::Uload32, types::I64) if block == single => (last, true),
                    (block, Opcode::Uload8, types::I64) if block == single => (last, false),
                    _ => return None,
                };
                let [a, b] = binary(f, arg, Opcode::Iadd)?;
                let base = if !scaled {
                    right
                } else if same(a, left) || same(b, left) {
                    left
                } else {
                    extra?
                };
                let offset = if same(a, base) { b } else if same(b, base) { a } else { return None };
                let exact = if scaled {
                    constant_operation(f, offset, Opcode::Ishl, Opcode::IshlImm, index, 2)
                } else {
                    same(offset, index)
                };
                if !exact || !reads.insert((block, base)) {
                    return None;
                }
            } else if opcode.is_call() || opcode.can_store() || opcode.can_trap() {
                return None;
            }
            instructions = instructions.checked_add(1)?;
        }
    }
    (reads.len() == 2 * (2 + usize::from(extended))).then_some(instructions)
}

fn definition(f: &ir::Function, value: ir::Value) -> Option<InstructionData> {
    let ValueDef::Result(inst, 0) = f.dfg.value_def(f.dfg.try_resolve_aliases(value)?) else { return None };
    Some(f.dfg.insts[inst])
}

fn integer(f: &ir::Function, value: ir::Value) -> Option<u64> {
    crate::native_artifact::program::codegen::cfg_cleanup::exact_integer(f, value)
}

fn binary(f: &ir::Function, value: ir::Value, expected: Opcode) -> Option<[ir::Value; 2]> {
    let InstructionData::Binary { opcode, args } = definition(f, value)? else { return None };
    (opcode == expected).then_some(args)
}

fn constant_operation(
    f: &ir::Function, value: ir::Value, binary: Opcode, immediate: Opcode, input: ir::Value, amount: u64,
) -> bool {
    let same = |arg| f.dfg.try_resolve_aliases(arg) == f.dfg.try_resolve_aliases(input);
    match definition(f, value) {
        Some(InstructionData::BinaryImm64 { opcode, arg, imm }) =>
            opcode == immediate && same(arg) && imm.bits() as u64 == amount,
        Some(InstructionData::Binary { opcode, args: [a, b] }) => opcode == binary
            && (same(a) && integer(f, b) == Some(amount)
                || binary == Opcode::Iadd && same(b) && integer(f, a) == Some(amount)),
        _ => false,
    }
}

fn unsigned_less(f: &ir::Function, condition: ir::Value) -> Option<[ir::Value; 2]> {
    match definition(f, condition)? {
        InstructionData::IntCompare { opcode: Opcode::Icmp, cond: IntCC::UnsignedLessThan, args } => Some(args),
        _ => None,
    }
}

fn jump(f: &ir::Function, from: Block, to: Block) -> Option<ir::BlockCall> {
    let InstructionData::Jump { destination, .. } = f.dfg.insts[f.layout.last_inst(from)?] else { return None };
    (destination.block(&f.dfg.value_lists) == to).then_some(destination)
}

fn split(f: &ir::Function, from: Block, yes: Block, no: Block) -> Option<(ir::Value, ir::BlockCall)> {
    let InstructionData::Brif { arg, blocks, .. } = f.dfg.insts[f.layout.last_inst(from)?] else { return None };
    (blocks.map(|b| b.block(&f.dfg.value_lists)) == [yes, no]).then_some((arg, blocks[0]))
}

fn argument(f: &ir::Function, edge: ir::BlockCall, lane: usize) -> Option<ir::Value> {
    edge.args(&f.dfg.value_lists).nth(lane)?.as_value()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_admitted_weight_and_recurrence_fit_before_widening() {
        for bits in 0..u64::BITS as u8 {
            for end in [4, 7, 43, 119, 1027, 65_537, u64::MAX] {
                let high = u128::from(u32::MAX) >> bits;
                let weight = high + u128::from(u8::MAX);
                let sum = (u128::from(end) * u128::from(u32::MAX)).checked_mul(weight);
                let expected = if high == 0 || weight > u128::from(u32::MAX) {
                    None
                } else {
                    sum.and_then(|value| u64::try_from(value).ok())
                };
                assert_eq!(maximum_sum(end, Some(bits)), expected, "{bits}, {end}");
            }
        }
    }

    #[test]
    fn scalar_and_extended_terms_refuse_the_first_overflowing_length() {
        for shift in [None, Some(7), Some(13), Some(23), Some(31)] {
            let term = maximum_sum(1, shift).unwrap();
            let limit = u64::MAX / term;
            assert_eq!(maximum_sum(limit, shift), Some(limit * term));
            assert_eq!(maximum_sum(limit + 1, shift), None);
        }
    }
}
