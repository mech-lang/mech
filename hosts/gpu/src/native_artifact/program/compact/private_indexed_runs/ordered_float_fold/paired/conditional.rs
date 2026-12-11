//! A single comparison can determine which arm both lanes take. Keep the
//! original scalar fold for a short tail or a pair that needs further tests.
use super::{
    Address, Inputs, Kernel, Op, OrderedRows, Plan, Word, group_seeds, splat, unpack_sums,
};
use crate::native_artifact::compiler::f64_comparison;
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;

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
    /// Keep adjacent, independently updated sums together across ranges.
    /// A short or uncertain group must first recover the exact scalar state.
    pub(in super::super) fn range_seeds(
        &self,
        b: &mut FunctionBuilder<'_>,
        seeds: Vec<Value>,
    ) -> Vec<Value> {
        let Some(guard) = Guard::prove(self) else {
            return seeds;
        };
        group_seeds(b, &seeds, &guard.plan.reductions)
    }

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
        let rows = (seeds.len() < self.accumulators.len()).then(|| OrderedRows::new(b));
        for &seed in seeds {
            let ty = b.func.dfg.value_type(seed);
            sums.push(b.append_block_param(body, ty));
            b.append_block_param(scalar, ty);
            b.append_block_param(done, ty);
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
        let offset = b.ins().ishl_imm(at, 3);
        let cells: Vec<_> = self
            .reads
            .iter()
            .zip(&inputs.stable)
            .map(|(read, fixed)| match read.address {
                Address::Cursor => {
                    let source = inputs.pointers[&read.source.get()];
                    let pointer = b.ins().iadd(source, offset);
                    b.ins().load(types::F64X2, MemFlags::new(), pointer, 0)
                }
                Address::Fixed(_) => splat(b, fixed.expect("validated invariant")),
                Address::Indirect => unreachable!("contiguous range"),
            })
            .collect();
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
            .accumulate(b, self, inputs, &cells, &mut sums, rows.as_ref());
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
        let previous = unpack_sums(b, &previous);
        let values = self.reduce(b, rest, end, &previous, inputs, ordinary);
        let values = group_seeds(b, &values, &guard.plan.reductions);
        let values = values.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        b.ins().jump(done, &values);
        b.switch_to_block(done);
        b.seal_block(done);
        b.block_params(done).to_vec()
    }
}
