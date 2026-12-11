//! A single comparison can determine which arm both lanes take. Keep the
//! original scalar fold for a short tail or a pair that needs further tests.
use super::super::Operands;
use super::{Address, Inputs, Kernel, Op, OrderedRows, Plan, Word, group_seeds, splat};
use crate::native_artifact::compiler::f64_comparison;
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use std::{collections::BTreeMap, ops::Range};

struct Guard<'a> {
    plan: Plan<'a>,
    test: Op,
    cells: [usize; 2],
    take_if_true: bool,
}

impl<'a> Guard<'a> {
    fn prove(k: &'a Kernel) -> Option<Self> {
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || k.gather.is_some()
            || k.outer.is_none()
        {
            return None;
        }
        // comparison_chain proved a tree of like connectives with independent
        // comparison leaves. False fixes an AND, true fixes an OR.
        let take_if_true = match k.comparison_join? {
            Op::BoolAnd => false,
            Op::BoolOr => true,
            _ => return None,
        };
        let first = k.prefix.first()?;
        let [Word::FoldCell(left), Word::FoldCell(right)] = first.inputs.as_slice() else {
            return None;
        };
        let plan = Plan::derive(
            k.arms.get(usize::from(take_if_true))?,
            &k.accumulators,
            k.prefix.len(),
        )?;
        Some(Self {
            plan,
            test: first.op,
            cells: [
                k.reads.iter().position(|r| r == left)?,
                k.reads.iter().position(|r| r == right)?,
            ],
            take_if_true,
        })
    }
}

impl Kernel {
    pub(in super::super) fn reduce_range(
        &self,
        b: &mut FunctionBuilder<'_>,
        cursor: Value,
        end: Value,
        seeds: &[Value],
        inputs: &Inputs,
        ordinary: Block,
    ) -> Vec<Value> {
        let Some(guard) = Guard::prove(self) else {
            return self.reduce(b, cursor, end, seeds, inputs, ordinary);
        };
        let body = b.create_block();
        let update = b.create_block();
        let scalar = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(body, types::I64);
        let tail = b.append_block_param(scalar, types::I64);
        let mut sums = Vec::new();
        for _ in seeds {
            sums.push(b.append_block_param(body, types::F64));
            b.append_block_param(scalar, types::F64);
            b.append_block_param(done, types::F64);
        }
        let args = |index: Value, sums: &[Value]| {
            let mut values = vec![BlockArg::Value(index)];
            values.extend(sums.iter().copied().map(BlockArg::Value));
            values
        };
        // Range admission proves 1 <= cursor < end and all cursor streams
        // initialized through end - 1. Use zero-based element offsets here.
        let start = b.ins().iadd_imm(cursor, -1);
        let stop = b.ins().iadd_imm(end, -1);
        let last = b.ins().iadd_imm(stop, -1);
        let pair = b.ins().icmp(IntCC::UnsignedLessThan, start, last);
        let seed = args(start, seeds);
        b.ins().brif(pair, body, &seed, scalar, &seed);
        b.switch_to_block(body);
        let bytes = b.ins().ishl_imm(at, 3);
        let cells = cells_at(self, b, inputs, &inputs.stable, bytes, types::F64X2);
        let [left, right] = guard.cells.map(|i| cells[i]);
        let mask = f64_comparison(b, guard.test, left, right);
        // Divisions and all other branch-local arithmetic execute only after
        // both lanes have selected the same certified contribution.
        let resume = args(at, &sums);
        if guard.take_if_true {
            let both = b.ins().vall_true(mask);
            b.ins().brif(both, update, &[], scalar, &resume);
        } else {
            let either = b.ins().vany_true(mask);
            b.ins().brif(either, scalar, &resume, update, &[]);
        }
        b.switch_to_block(update);
        b.seal_block(update);
        guard
            .plan
            .accumulate(b, self, inputs, &cells, &mut sums, None);
        let next = b.ins().iadd_imm(at, 2);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, last);
        let forward = args(next, &sums);
        let finish = b.create_block();
        b.ins().brif(more, body, &forward, finish, &[]);
        b.seal_block(body);
        b.switch_to_block(finish);
        b.seal_block(finish);
        let odd = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
        b.ins().brif(odd, scalar, &forward, done, &forward[1..]);

        b.switch_to_block(scalar);
        b.seal_block(scalar);
        let rest = b.ins().iadd_imm(tail, 1);
        let previous = b.block_params(scalar)[1..].to_vec();
        let values = self.reduce(b, rest, end, &previous, inputs, ordinary);
        let values = values.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        b.ins().jump(done, &values);
        b.switch_to_block(done);
        b.seal_block(done);
        b.block_params(done).to_vec()
    }
}

fn cells_at(
    fold: &Kernel,
    b: &mut FunctionBuilder<'_>,
    inputs: &Inputs,
    fixed: &[Option<Value>],
    offset: Value,
    ty: cranelift_codegen::ir::Type,
) -> Vec<Value> {
    (0..fold.reads.len())
        .map(|i| cell_at(fold, b, inputs, fixed, i, offset, ty))
        .collect()
}

fn cell_at(
    fold: &Kernel,
    b: &mut FunctionBuilder<'_>,
    inputs: &Inputs,
    fixed: &[Option<Value>],
    index: usize,
    offset: Value,
    ty: cranelift_codegen::ir::Type,
) -> Value {
    let read = fold.reads[index];
    match read.address {
        Address::Cursor => {
            let source = inputs.pointers[&read.source.get()];
            let pointer = b.ins().iadd(source, offset);
            b.ins().load(ty, MemFlags::new(), pointer, 0)
        }
        Address::Fixed(_) => {
            let value = fixed[index].expect("validated invariant");
            if b.func.dfg.value_type(value) == ty {
                value
            } else if ty == types::F64 {
                b.ins().bitcast(ty, MemFlags::new(), value)
            } else {
                splat(b, value)
            }
        }
        Address::Indirect => unreachable!("contiguous range"),
    }
}

fn broadcast_fixed(b: &mut FunctionBuilder<'_>, inputs: &Inputs) -> Vec<Option<Value>> {
    inputs
        .stable
        .iter()
        .map(|&value| {
            value.map(|bits| {
                let broadcast = splat(b, bits);
                b.func.preserve_value_placement(broadcast);
                broadcast
            })
        })
        .collect()
}

pub(in super::super) struct PackedRange<'a> {
    guard: Guard<'a>,
    rows: OrderedRows,
    join: Op,
}

impl<'a> PackedRange<'a> {
    pub(in super::super) fn prove(b: &mut FunctionBuilder<'_>, fold: &'a Kernel) -> Option<Self> {
        let guard = Self::independent(fold)?;
        Some(Self {
            guard,
            rows: OrderedRows::new(b),
            join: fold.comparison_join?,
        })
    }

    pub(in super::super) fn supports_rebased_cursor(fold: &'a Kernel) -> bool {
        Self::independent(fold).is_some()
            && fold.prefix.iter().all(|test| {
                test.inputs.iter().all(|word| {
                    matches!(
                        word,
                        Word::FoldCell(_)
                            | Word::FoldExternal(_)
                            | Word::Bits(_)
                            | Word::FoldExpression(_)
                    )
                })
            })
    }

    fn independent(fold: &'a Kernel) -> Option<Guard<'a>> {
        let guard = Guard::prove(fold)?;
        let unchanged = &fold.arms[usize::from(!guard.take_if_true)];
        // The other arm preserves the carrier. Comparisons observe inputs,
        // so a single-member visit can test them without reading the sums.
        if !unchanged.ops.is_empty()
            || !unchanged.outputs.iter().copied().eq(fold
                .accumulators
                .iter()
                .copied()
                .map(Word::Carrier))
            || fold.prefix.iter().any(|test| {
                test.inputs
                    .iter()
                    .any(|word| matches!(word, Word::Carrier(_)))
            })
            || !guard
                .plan
                .reductions
                .windows(2)
                .any(|pair| pair[0].0 == pair[1].0)
        {
            return None;
        }
        Some(guard)
    }

    pub(in super::super) fn pack(
        &self,
        b: &mut FunctionBuilder<'_>,
        seeds: &[Value],
    ) -> Vec<Value> {
        group_seeds(b, seeds, &self.guard.plan.reductions)
    }

    pub(in super::super) fn unpack(
        &self,
        b: &mut FunctionBuilder<'_>,
        sums: &[Value],
    ) -> Vec<Value> {
        let mut published = Vec::with_capacity(self.guard.plan.reductions.len());
        for &sum in sums {
            if b.func.dfg.value_type(sum) == types::F64X2 {
                published.push(b.ins().extractlane(sum, 0));
                published.push(b.ins().extractlane(sum, 1));
            } else {
                published.push(sum);
            }
        }
        published
    }

    pub(in super::super) fn reduce_batches(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        span: Range<Value>,
        seeds: &[Value],
        inputs: &Inputs,
    ) -> Vec<Value> {
        const PAIRS: usize = 4;
        const MEMBERS: i64 = 2 * PAIRS as i64;

        let head = b.create_block();
        let test = b.create_block();
        let update = b.create_block();
        let remainder = b.create_block();
        let replay = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(head, types::I64);
        let until = b.append_block_param(replay, types::I64);
        for &seed in seeds {
            b.append_block_param(head, b.func.dfg.value_type(seed));
        }
        let args = |index, sums: &[Value]| {
            std::iter::once(index)
                .chain(sums.iter().copied())
                .map(BlockArg::Value)
                .collect::<Vec<_>>()
        };
        let fixed = broadcast_fixed(b, inputs);
        b.ins().jump(head, &args(span.start, seeds));
        b.switch_to_block(head);
        let carried = b.block_params(head)[1..].to_vec();
        // Range admission bounds the initialized byte extent. This test
        // covers every member before any of the vector loads below.
        let batch_end = b.ins().iadd_imm(at, MEMBERS);
        let fits = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, batch_end, span.end);
        b.ins().brif(fits, test, &[], remainder, &[]);
        b.switch_to_block(test);
        b.seal_block(test);
        let start = b.ins().iadd_imm(at, -1);
        let start = b.ins().ishl_imm(start, 3);
        let pairs = std::array::from_fn::<_, PAIRS, _>(|i| {
            let offset = b.ins().iadd_imm(start, (i * 16) as i64);
            let cells = self
                .guard
                .cells
                .map(|index| cell_at(fold, b, inputs, &fixed, index, offset, types::F64X2));
            let [left, right] = cells;
            let mask = f64_comparison(b, self.guard.test, left, right);
            (offset, cells, mask)
        });
        let mask = pairs
            .iter()
            .map(|&(_, _, mask)| mask)
            .reduce(|a, c| {
                if self.guard.take_if_true {
                    b.ins().band(a, c)
                } else {
                    b.ins().bor(a, c)
                }
            })
            .expect("batch comparisons");
        // A decisive comparison for every member selects the same
        // contribution. Any undecided batch starts checked replay with
        // the original cursor and sums, before emitting arithmetic.
        if self.guard.take_if_true {
            let all = b.ins().vall_true(mask);
            b.ins().brif(all, update, &[], replay, &[batch_end.into()]);
        } else {
            let any = b.ins().vany_true(mask);
            b.ins().brif(any, replay, &[batch_end.into()], update, &[]);
        }
        b.switch_to_block(update);
        b.seal_block(update);
        let mut sums = carried.clone();
        for (offset, checked, _) in pairs {
            let cells = (0..fold.reads.len())
                .map(
                    |index| match self.guard.cells.iter().position(|&cell| cell == index) {
                        Some(i) => checked[i],
                        None => cell_at(fold, b, inputs, &fixed, index, offset, types::F64X2),
                    },
                )
                .collect::<Vec<_>>();
            self.guard
                .plan
                .accumulate(b, fold, inputs, &cells, &mut sums, Some(&self.rows));
        }
        b.ins().jump(head, &args(batch_end, &sums));

        b.switch_to_block(remainder);
        b.seal_block(remainder);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, at, span.end);
        b.ins().brif(more, replay, &[span.end.into()], done, &[]);

        b.switch_to_block(replay);
        b.seal_block(replay);
        let sums = self.reduce(fold, b, at..until, &carried, inputs);
        b.ins().jump(head, &args(until, &sums));
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        carried
    }

    pub(in super::super) fn reduce(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        span: Range<Value>,
        seeds: &[Value],
        inputs: &Inputs,
    ) -> Vec<Value> {
        let pair = b.create_block();
        let pair_update = b.create_block();
        let single = b.create_block();
        let single_update = b.create_block();
        let preserve = b.create_block();
        let advance = b.create_block();
        let finish = b.create_block();
        let done = b.create_block();

        let pair_at = b.append_block_param(pair, types::I64);
        let single_at = b.append_block_param(single, types::I64);
        let next = b.append_block_param(advance, types::I64);
        let tail = b.append_block_param(finish, types::I64);
        for &seed in seeds {
            let ty = b.func.dfg.value_type(seed);
            for block in [pair, single, advance, finish, done] {
                b.append_block_param(block, ty);
            }
        }
        let args = |index, sums: &[Value]| {
            std::iter::once(index)
                .chain(sums.iter().copied())
                .map(BlockArg::Value)
                .collect::<Vec<_>>()
        };
        // The span proof bounds initialized storage in bytes. Use the
        // same byte cursor for packed pairs and single members.
        let start = b.ins().iadd_imm(span.start, -1);
        let stop = b.ins().iadd_imm(span.end, -1);
        let start = b.ins().ishl_imm(start, 3);
        let stop = b.ins().ishl_imm(stop, 3);
        let last = b.ins().iadd_imm(stop, -8);
        let fixed = broadcast_fixed(b, inputs);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, start, last);
        let initial = args(start, seeds);
        b.ins().brif(two, pair, &initial, single, &initial);

        b.switch_to_block(pair);
        let mut sums = b.block_params(pair)[1..].to_vec();
        let cells = cells_at(fold, b, inputs, &fixed, pair_at, types::F64X2);
        let [left, right] = self.guard.cells.map(|i| cells[i]);
        let mask = f64_comparison(b, self.guard.test, left, right);
        let retry = args(pair_at, &sums);
        if self.guard.take_if_true {
            let both = b.ins().vall_true(mask);
            b.ins().brif(both, pair_update, &[], single, &retry);
        } else {
            let either = b.ins().vany_true(mask);
            b.ins().brif(either, single, &retry, pair_update, &[]);
        }
        b.switch_to_block(pair_update);
        b.seal_block(pair_update);
        self.guard
            .plan
            .accumulate(b, fold, inputs, &cells, &mut sums, Some(&self.rows));
        // The pair path has its own backedge, with no branch to a
        // shared latch on a continuing iteration.
        let after = b.ins().iadd_imm(pair_at, 16);
        let resume = args(after, &sums);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, after, last);
        b.ins().brif(two, pair, &resume, finish, &resume);

        b.switch_to_block(finish);
        let rest = b.block_params(finish)[1..].to_vec();
        let resume = args(tail, &rest);
        let odd = b.ins().icmp(IntCC::UnsignedLessThan, tail, stop);
        b.ins().brif(odd, single, &resume, done, &resume[1..]);
        b.seal_block(single);

        b.switch_to_block(single);
        let sums = b.block_params(single)[1..].to_vec();
        let cells = cells_at(fold, b, inputs, &inputs.stable, single_at, types::F64);
        let words = cells
            .iter()
            .map(|&v| b.ins().bitcast(types::I64, MemFlags::new(), v))
            .collect::<Vec<_>>();
        let operands = Operands {
            first_expression: fold.prefix.len(),
            cells: &words,
            reads: &fold.reads,
            carry: BTreeMap::new(),
            external: &inputs.external,
        };
        let after = b.ins().iadd_imm(single_at, 8);
        let (yes, no) = if self.guard.take_if_true {
            (single_update, preserve)
        } else {
            (preserve, single_update)
        };
        operands.branch_on_comparisons(b, &fold.prefix, self.join, yes, no);
        b.switch_to_block(preserve);
        b.seal_block(preserve);
        b.ins().jump(advance, &args(after, &sums));
        b.switch_to_block(single_update);
        b.seal_block(single_update);
        let mut sums = sums;
        self.guard
            .plan
            .accumulate_one(b, fold, inputs, &cells, &mut sums);
        b.ins().jump(advance, &args(after, &sums));

        // An undecided pair consumes just its first member before trying
        // another pair. Both that path and odd tails keep the same carriers.
        b.switch_to_block(advance);
        b.seal_block(advance);
        let carried = b.block_params(advance)[1..].to_vec();
        let resume = args(next, &carried);
        let two = b.ins().icmp(IntCC::UnsignedLessThan, next, last);
        b.ins().brif(two, pair, &resume, finish, &resume);
        b.seal_block(pair);
        b.seal_block(finish);
        b.switch_to_block(done);
        b.seal_block(done);
        b.block_params(done).to_vec()
    }
}
