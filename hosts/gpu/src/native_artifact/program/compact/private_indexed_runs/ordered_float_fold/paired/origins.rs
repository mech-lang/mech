//! Evaluate one admitted neighbor range for one or two pairs of origins.
//! All output lanes see the source element order. On a mixed guard,
//! finish only that member through the original scalar comparison chain.
use super::super::{Limit, Operands, SourceValue};
use super::{
    Address, Inputs, Kernel, Word,
    conditional::{Guard, PackedRange},
    pack_pair,
};
use crate::native_artifact::compiler::{f64_arithmetic, f64_comparison};
use cranelift_codegen::ir::{BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use std::{collections::BTreeMap, ops::Range};

pub(in super::super) struct OriginPair<'a> {
    guard: Guard<'a>,
    pub(in super::super) origin: SourceValue,
}

impl<'a> OriginPair<'a> {
    pub(in super::super) fn prove(fold: &'a Kernel) -> Option<Self> {
        let guard = PackedRange::independent(fold)?;
        let Limit::External(origin) = fold.reads.iter().find_map(|read| read.fixed())? else {
            return None;
        };
        // The only changing scalar names the two consecutive fixed reads.
        // Their sources also participate in the admitted cursor span.
        if fold.captures.len() != 1
            || !fold.captures.contains_key(&origin.get())
            || !fold.reads.iter().all(|read| match read.address {
                Address::Cursor => true,
                Address::Fixed(Limit::External(index)) if index == origin => fold
                    .reads
                    .iter()
                    .any(|other| other.address == Address::Cursor && other.source == read.source),
                _ => false,
            })
            || fold
                .prefix
                .iter()
                .chain(guard.plan.arm.ops.iter())
                .flat_map(|term| &term.inputs)
                .any(|word| matches!(word, Word::FoldExternal(_)))
        {
            return None;
        }
        Some(Self { guard, origin })
    }

    // Use the same expression-size limit as the four-member fold.
    // Budget two sets of fixed inputs and sums plus one shared cursor
    // set. Leave at least twelve AArch64 vector registers for temporaries.
    pub(in super::super) fn two_pairs(&self, fold: &Kernel) -> bool {
        let fixed = fold
            .reads
            .iter()
            .filter(|read| read.fixed().is_some())
            .count();
        cfg!(target_arch = "aarch64")
            && self.guard.plan.arm.ops.len() <= 28
            && fold.reads.len() + fixed + 2 * fold.accumulators.len() <= 20
    }

    pub(in super::super) fn reduce(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        span: Range<Value>,
        seeds: &[Value],
        inputs: &Inputs,
    ) -> Vec<Value> {
        let head = b.create_block();
        let update = b.create_block();
        let mixed = b.create_block();
        b.set_cold_block(mixed);
        let done = b.create_block();
        let offset = b.append_block_param(head, types::I64);
        for _ in seeds {
            b.append_block_param(head, types::F64X2);
            b.append_block_param(done, types::F64X2);
        }
        let bytes = |b: &mut FunctionBuilder<'_>, index| {
            let ordinal = b.ins().iadd_imm(index, -1);
            b.ins().ishl_imm(ordinal, 3)
        };
        let start = bytes(b, span.start);
        let stop = bytes(b, span.end);
        let args = |next, sums: &[Value]| {
            std::iter::once(next)
                .chain(sums.iter().copied())
                .map(BlockArg::Value)
                .collect::<Vec<_>>()
        };
        b.ins().jump(head, &args(start, seeds));

        b.switch_to_block(head);
        let sums = b.block_params(head)[1..].to_vec();
        let flags = MemFlags::new().with_readonly();
        // A cursor operand is the same for every fixed origin. Read
        // it once and broadcast it to both pairs of independent sums.
        let cells = inputs.stable.chunks_exact(fold.reads.len());
        let mut shared = vec![None; fold.reads.len()];
        let groups = cells
            .map(|stable| {
                fold.reads
                    .iter()
                    .zip(stable)
                    .enumerate()
                    .map(|(i, (read, fixed))| {
                        fixed.unwrap_or_else(|| {
                            *shared[i].get_or_insert_with(|| {
                                let ptr = b.ins().iadd(inputs.pointers[&read.source.get()], offset);
                                let neighbor = b.ins().load(types::F64, flags, ptr, 0);
                                b.ins().splat(types::F64X2, neighbor)
                            })
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let count = self.guard.plan.reductions.len();
        debug_assert_eq!(count * groups.len(), sums.len());
        let next = b.ins().iadd_imm(offset, 8);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
        let mut condition = None;
        for cells in &groups {
            let [left, right] = self.guard.cells.map(|i| cells[i]);
            let mask = f64_comparison(b, self.guard.test, left, right);
            condition = Some(match condition {
                None => mask,
                Some(prior) if self.guard.take_if_true => b.ins().band(prior, mask),
                Some(prior) => b.ins().bor(prior, mask),
            });
        }
        let condition = condition.expect("at least one origin pair");
        if self.guard.take_if_true {
            let both = b.ins().vall_true(condition);
            b.ins().brif(both, update, &[], mixed, &[]);
        } else {
            let any = b.ins().vany_true(condition);
            b.ins().brif(any, mixed, &[], update, &[]);
        }

        b.switch_to_block(update);
        b.seal_block(update);
        // Two independent accumulator banks and two sets of origins
        // remain live here. Prefer local vector immediates to spilled
        // loop invariants only for the wider schedule.
        let mut local = (groups.len() > 1).then(BTreeMap::new);
        let mut carried = Vec::with_capacity(sums.len());
        for (cells, sums) in groups.iter().zip(sums.chunks_exact(count)) {
            let values = self.guard.plan.evaluate_with_literals(
                b,
                fold,
                inputs,
                cells,
                types::F64X2,
                local.as_mut(),
            );
            for (&sum, &(op, term)) in sums.iter().zip(&self.guard.plan.reductions) {
                carried.push(f64_arithmetic(
                    b,
                    op,
                    sum,
                    values[term].expect("proved term"),
                ));
            }
        }
        let forward = args(next, &carried);
        b.ins().brif(more, head, &forward, done, &forward[1..]);

        b.switch_to_block(mixed);
        b.seal_block(mixed);
        // Do not speculate a division or update through a mixed
        // comparison. Revisit each lane with its original guard chain.
        let mut carried = Vec::with_capacity(sums.len());
        for (cells, sums) in groups.iter().zip(sums.chunks_exact(count)) {
            let [first, second] =
                [0, 1].map(|lane| self.scalar_member(fold, b, inputs, cells, sums, lane));
            for (a, c) in first.into_iter().zip(second) {
                carried.push(pack_pair(b, a, c));
            }
        }
        let forward = args(next, &carried);
        b.ins().brif(more, head, &forward, done, &forward[1..]);
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        b.block_params(done).to_vec()
    }

    fn scalar_member(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        inputs: &Inputs,
        cells: &[Value],
        sums: &[Value],
        lane: u8,
    ) -> Vec<Value> {
        let cells = cells
            .iter()
            .map(|&v| b.ins().extractlane(v, lane))
            .collect::<Vec<_>>();
        let sums = sums
            .iter()
            .map(|&v| b.ins().extractlane(v, lane))
            .collect::<Vec<_>>();
        let raw = cells
            .iter()
            .map(|&v| b.ins().bitcast(types::I64, MemFlags::new(), v))
            .collect::<Vec<_>>();
        let operands = Operands {
            first_expression: fold.prefix.len(),
            cells: &raw,
            reads: &fold.reads,
            carry: BTreeMap::new(),
            external: &inputs.external,
        };
        let update = b.create_block();
        let preserve = b.create_block();
        let done = b.create_block();
        for _ in &sums {
            b.append_block_param(done, types::F64);
        }
        let (yes, no) = if self.guard.take_if_true {
            (update, preserve)
        } else {
            (preserve, update)
        };
        operands.branch_on_comparisons(
            b,
            &fold.prefix,
            fold.comparison_join.expect("proved comparisons"),
            yes,
            no,
        );
        b.switch_to_block(preserve);
        b.seal_block(preserve);
        let original = sums
            .iter()
            .copied()
            .map(BlockArg::Value)
            .collect::<Vec<_>>();
        b.ins().jump(done, &original);

        b.switch_to_block(update);
        b.seal_block(update);
        let mut sums = sums;
        self.guard
            .plan
            .accumulate_one(b, fold, inputs, &cells, &mut sums);
        let updated = sums.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        b.ins().jump(done, &updated);
        b.switch_to_block(done);
        b.seal_block(done);
        b.block_params(done).to_vec()
    }
}
