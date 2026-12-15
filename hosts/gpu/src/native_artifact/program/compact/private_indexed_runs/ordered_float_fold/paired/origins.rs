//! Evaluate admitted neighbor ranges for one or two pairs of origins.
//! All lanes see the original member order. A pair whose first comparison
//! decides both lanes stays packed even if a different pair needs scalar tests.
use super::super::{Limit, Operands, SourceValue};
use super::{
    Address, Inputs, Kernel, Word,
    conditional::{Guard, PackedRange},
    pack_pair,
};
use crate::native_artifact::compiler::{f64_arithmetic, f64_comparison};
use cranelift_codegen::ir::{Block, BlockArg, InstBuilder, MemFlags, Value, types};
use cranelift_frontend::FunctionBuilder;
use std::collections::BTreeMap;

mod records;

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

    pub(in super::super) fn reduce_records(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        records: Value,
        count: Value,
        seeds: &[Value],
        inputs: &Inputs,
    ) -> Vec<Value> {
        // Index the one-based cursors directly. Only the sum of the biased
        // base and scaled cursor is dereferenced, at base + 8 * (index - 1).
        let local_bases = fold
            .outer
            .as_ref()
            .is_some_and(|plan| plan.subspan_schedule());
        let bases = inputs
            .pointers
            .iter()
            .map(|(&id, &ptr)| {
                let base = b.ins().iadd_imm(ptr, -8);
                // Each biased base is used by every member in the chosen
                // traversal. Keep it after the memo and width branches so
                // it does not stay live across those branches or a rebuild.
                if local_bases {
                    b.func.preserve_value_placement(base);
                }
                (id, base)
            })
            .collect::<BTreeMap<_, _>>();
        let record = records::Loop::begin(b, records, count, seeds);
        let sums = record.sums(b);
        let offset = b.ins().ishl_imm(record.index, 3);
        let update = b.create_block();
        let mixed = b.create_block();
        b.set_cold_block(mixed);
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
                                let ptr = b.ins().iadd(bases[&read.source.get()], offset);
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
        let mut masks = Vec::with_capacity(groups.len());
        let mut condition = None;
        for cells in &groups {
            let [left, right] = self.guard.cells.map(|i| cells[i]);
            let mask = f64_comparison(b, self.guard.test, left, right);
            masks.push(mask);
            condition = Some(match condition {
                None => mask,
                Some(prior) if self.guard.take_if_true => b.ins().band(prior, mask),
                Some(prior) => b.ins().bor(prior, mask),
            });
        }
        let condition = condition.expect("at least one origin pair");
        branch_on_pair(b, condition, self.guard.take_if_true, update, mixed);

        b.switch_to_block(update);
        b.seal_block(update);
        let mut carried = Vec::with_capacity(sums.len());
        for (cells, sums) in groups.iter().zip(sums.chunks_exact(count)) {
            carried.extend(self.update_pair(fold, b, inputs, cells, sums));
        }
        record.advance(b, &carried);

        b.switch_to_block(mixed);
        b.seal_block(mixed);
        let mut carried = Vec::with_capacity(sums.len());
        for ((cells, sums), mask) in groups.iter().zip(sums.chunks_exact(count)).zip(masks) {
            // With one pair the combined test already failed. With two,
            // only a pair whose own test failed needs the remaining guards.
            let finish = if groups.len() > 1 {
                let ready = b.create_block();
                let uncertain = b.create_block();
                let finish = b.create_block();
                for _ in sums {
                    b.append_block_param(finish, types::F64X2);
                }
                branch_on_pair(b, mask, self.guard.take_if_true, ready, uncertain);
                b.switch_to_block(ready);
                b.seal_block(ready);
                let values = self.update_pair(fold, b, inputs, cells, sums);
                pass_sums(b, finish, &values);
                b.switch_to_block(uncertain);
                b.seal_block(uncertain);
                Some(finish)
            } else {
                None
            };
            let [first, second] =
                [0, 1].map(|lane| self.scalar_member(fold, b, inputs, cells, sums, lane));
            let values = first
                .into_iter()
                .zip(second)
                .map(|(a, c)| pack_pair(b, a, c))
                .collect::<Vec<_>>();
            if let Some(finish) = finish {
                pass_sums(b, finish, &values);
                b.switch_to_block(finish);
                b.seal_block(finish);
                carried.extend_from_slice(b.block_params(finish));
            } else {
                carried.extend(values);
            }
        }
        record.advance(b, &carried);
        record.finish(b)
    }

    fn update_pair(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        inputs: &Inputs,
        cells: &[Value],
        sums: &[Value],
    ) -> Vec<Value> {
        let values = self
            .guard
            .plan
            .evaluate(b, fold, inputs, cells, types::F64X2);
        sums.iter()
            .zip(&self.guard.plan.reductions)
            .map(|(&sum, &(op, term))| {
                f64_arithmetic(b, op, sum, values[term].expect("proved term"))
            })
            .collect()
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

// The first leaf settles OR on true and AND on false. Never execute
// arithmetic, including division, in a lane with an undecided guard.
fn branch_on_pair(
    b: &mut FunctionBuilder<'_>,
    mask: Value,
    take_if_true: bool,
    ready: Block,
    uncertain: Block,
) {
    if take_if_true {
        let both = b.ins().vall_true(mask);
        b.ins().brif(both, ready, &[], uncertain, &[]);
    } else {
        let any = b.ins().vany_true(mask);
        b.ins().brif(any, uncertain, &[], ready, &[]);
    }
}

fn pass_sums(b: &mut FunctionBuilder<'_>, finish: Block, values: &[Value]) {
    let args = values
        .iter()
        .copied()
        .map(BlockArg::Value)
        .collect::<Vec<_>>();
    b.ins().jump(finish, &args);
}

#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn first_comparison_must_settle_both_origin_lanes() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};
    for take_if_true in [true, false] {
        let mut module = JITModule::new(
            JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
        );
        let mut ctx = module.make_context();
        ctx.func.signature = module.make_signature();
        ctx.func.signature.params.push(AbiParam::new(types::I64));
        ctx.func.signature.returns.push(AbiParam::new(types::I64));
        let func = module
            .declare_anonymous_function(&ctx.func.signature)
            .unwrap();
        let mut front = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut front);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let ptr = b.block_params(entry)[0];
        let mask = b.ins().load(types::I64X2, MemFlags::new(), ptr, 0);
        let ready = b.create_block();
        let uncertain = b.create_block();
        branch_on_pair(&mut b, mask, take_if_true, ready, uncertain);
        for (block, result) in [(ready, 1), (uncertain, 0)] {
            b.switch_to_block(block);
            let r = b.ins().iconst(types::I64, result);
            b.ins().return_(&[r]);
        }
        b.seal_all_blocks();
        b.finalize();
        module.define_function(func, &mut ctx).unwrap();
        module.finalize_definitions().unwrap();
        // SAFETY: the declared function accepts one pointer to a two-word mask
        // and returns one I64. The module and both words outlive every call.
        let check: unsafe extern "C" fn(*const u64) -> u64 =
            unsafe { std::mem::transmute(module.get_finalized_function(func)) };
        for left in [false, true] {
            for right in [false, true] {
                let mask = [left, right].map(|v| if v { u64::MAX } else { 0 });
                assert_eq!(
                    unsafe { check(mask.as_ptr()) },
                    u64::from(left == take_if_true && right == take_if_true)
                );
            }
        }
    }
}
