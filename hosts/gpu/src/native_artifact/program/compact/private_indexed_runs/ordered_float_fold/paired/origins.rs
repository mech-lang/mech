//! Evaluate one admitted neighbor range for two consecutive origins.
//! Both output lanes see the source element order. On a mixed guard,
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

pub(in super::super) struct ScalarGuard {
    fixed: [Value; 2],
    cursor: usize,
    cursor_first: bool,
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

    pub(in super::super) fn scalar_guard(
        &self,
        b: &mut FunctionBuilder<'_>,
        inputs: &Inputs,
    ) -> Option<ScalarGuard> {
        let [left, right] = self.guard.cells;
        let (fixed, cursor, cursor_first) = match (inputs.stable[left], inputs.stable[right]) {
            (Some(fixed), None) => (fixed, right, false),
            (None, Some(fixed)) => (fixed, left, true),
            _ => return None,
        };
        let fixed = [0, 1].map(|lane| b.ins().extractlane(fixed, lane));
        Some(ScalarGuard {
            fixed,
            cursor,
            cursor_first,
        })
    }

    pub(in super::super) fn reduce(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        span: Range<Value>,
        seeds: &[Value],
        inputs: &Inputs,
        scalar: Option<&ScalarGuard>,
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
        let mut scalar_cell = None;
        let cells: Vec<_> = fold
            .reads
            .iter()
            .zip(&inputs.stable)
            .enumerate()
            .map(|(index, (read, fixed))| {
                fixed.unwrap_or_else(|| {
                    let ptr = b.ins().iadd(inputs.pointers[&read.source.get()], offset);
                    let neighbor = b.ins().load(types::F64, flags, ptr, 0);
                    if scalar.is_some_and(|guard| guard.cursor == index) {
                        scalar_cell = Some(neighbor);
                    }
                    b.ins().splat(types::F64X2, neighbor)
                })
            })
            .collect();
        let next = b.ins().iadd_imm(offset, 8);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
        if let Some(check) = scalar {
            // Compare the shared scalar load to both fixed coordinates
            // directly in floating flags. Reject either undecided lane.
            let neighbor = scalar_cell.expect("proved cursor comparison");
            let check_other = b.create_block();
            for (fixed, accept) in check.fixed.into_iter().zip([check_other, update]) {
                let [left, right] = if check.cursor_first {
                    [neighbor, fixed]
                } else {
                    [fixed, neighbor]
                };
                let condition = f64_comparison(b, self.guard.test, left, right);
                if self.guard.take_if_true {
                    b.ins().brif(condition, accept, &[], mixed, &[]);
                } else {
                    b.ins().brif(condition, mixed, &[], accept, &[]);
                }
                if accept == check_other {
                    b.switch_to_block(check_other);
                    b.seal_block(check_other);
                }
            }
        } else {
            let [left, right] = self.guard.cells.map(|i| cells[i]);
            let condition = f64_comparison(b, self.guard.test, left, right);
            if self.guard.take_if_true {
                let both = b.ins().vall_true(condition);
                b.ins().brif(both, update, &[], mixed, &[]);
            } else {
                let any = b.ins().vany_true(condition);
                b.ins().brif(any, mixed, &[], update, &[]);
            }
        }

        b.switch_to_block(update);
        b.seal_block(update);
        let values = self
            .guard
            .plan
            .evaluate(b, fold, inputs, &cells, types::F64X2);
        let carried = sums
            .iter()
            .zip(&self.guard.plan.reductions)
            .map(|(&sum, &(op, term))| {
                f64_arithmetic(b, op, sum, values[term].expect("proved term"))
            })
            .collect::<Vec<_>>();
        let forward = args(next, &carried);
        b.ins().brif(more, head, &forward, done, &forward[1..]);

        b.switch_to_block(mixed);
        b.seal_block(mixed);
        let [first, second] =
            [0, 1].map(|lane| self.scalar_member(fold, b, inputs, &cells, &sums, lane));
        let carried = first
            .into_iter()
            .zip(second)
            .map(|(a, c)| pack_pair(b, a, c))
            .collect::<Vec<_>>();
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
