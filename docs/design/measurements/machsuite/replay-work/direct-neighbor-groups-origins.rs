//! Evaluate one admitted neighbor range for two consecutive origins.
//! Both output lanes see the source element order. On a mixed guard,
//! finish only that member through the original scalar comparison chain.
use super::super::{Limit, Operands, SourceValue};
use super::{
    Address, Inputs, Kernel, OrderedRows, Word,
    conditional::{Guard, PackedRange},
    pack_pair,
};
use crate::native_artifact::compiler::{f64_arithmetic, f64_comparison};
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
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

    pub(in super::super) fn reduce(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        span: Range<Value>,
        seeds: &[Value],
        inputs: &Inputs,
        direct_only: bool,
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
        // Duplicate a bounded arithmetic body only in direct schedules.
        // A schedule with a separate packing path already emits both
        // record and packed-span traversal in the same function.
        if direct_only && self.guard.plan.arm.ops.len() <= 32 {
            self.emit_pairs(fold, b, start, stop, seeds, inputs, head, done);
        } else {
            b.ins().jump(head, &args(start, seeds));
        }

        b.switch_to_block(head);
        let sums = b.block_params(head)[1..].to_vec();
        let flags = MemFlags::new().with_readonly();
        let cells: Vec<_> = fold
            .reads
            .iter()
            .zip(&inputs.stable)
            .map(|(read, fixed)| {
                fixed.unwrap_or_else(|| {
                    let ptr = b.ins().iadd(inputs.pointers[&read.source.get()], offset);
                    let neighbor = b.ins().load(types::F64, flags, ptr, 0);
                    b.ins().splat(types::F64X2, neighbor)
                })
            })
            .collect();
        let next = b.ins().iadd_imm(offset, 8);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
        let [left, right] = self.guard.cells.map(|i| cells[i]);
        let condition = f64_comparison(b, self.guard.test, left, right);
        if self.guard.take_if_true {
            let both = b.ins().vall_true(condition);
            b.ins().brif(both, update, &[], mixed, &[]);
        } else {
            let any = b.ins().vany_true(condition);
            b.ins().brif(any, mixed, &[], update, &[]);
        }

        b.switch_to_block(update);
        b.seal_block(update);
        let carried = self.accumulate(fold, b, inputs, &cells, &sums);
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

    fn accumulate(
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

    // Each lane is one independent origin. Test the first decisive
    // comparison for two consecutive members with one horizontal transfer.
    // Until both tests admit the arithmetic arm, keep the old sums and
    // cursor intact so the single-member loop can resume at that position.
    fn emit_pairs(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        start: Value,
        stop: Value,
        seeds: &[Value],
        inputs: &Inputs,
        single: Block,
        done: Block,
    ) {
        let pair = b.create_block();
        let update = b.create_block();
        let finish = b.create_block();
        let at = b.append_block_param(pair, types::I64);
        for _ in seeds {
            b.append_block_param(pair, types::F64X2);
        }
        // The admitted nonempty span is in bytes. A pair load must
        // end before or at its exclusive limit on every iteration.
        let last = b.ins().iadd_imm(stop, -8);
        let available = b.ins().icmp(IntCC::UnsignedLessThan, start, last);
        let initial = args(start, seeds);
        b.ins().brif(available, pair, &initial, single, &initial);

        b.switch_to_block(pair);
        let sums = b.block_params(pair)[1..].to_vec();
        let flags = MemFlags::new().with_readonly();
        let rows = OrderedRows::new(b);
        let mut cells = [Vec::new(), Vec::new()];
        for (read, fixed) in fold.reads.iter().zip(&inputs.stable) {
            if let Some(value) = fixed {
                cells[0].push(*value);
                cells[1].push(*value);
            } else {
                let ptr = b.ins().iadd(inputs.pointers[&read.source.get()], at);
                let neighbors = b.ins().load(types::F64X2, flags, ptr, 0);
                // Both origins read the same neighbor in each term.
                let [a, c] = rows.columns(b, [neighbors; 2]);
                cells[0].push(a);
                cells[1].push(c);
            }
        }
        let [first, second] = cells.each_ref().map(|fields| {
            let [left, right] = self.guard.cells.map(|i| fields[i]);
            f64_comparison(b, self.guard.test, left, right)
        });
        let resume = args(at, &sums);
        branch_on_members(
            b,
            self.guard.take_if_true,
            [first, second],
            update,
            single,
            &resume,
        );

        b.switch_to_block(update);
        b.seal_block(update);
        let a = self.accumulate(fold, b, inputs, &cells[0], &sums);
        let carried = self.accumulate(fold, b, inputs, &cells[1], &a);
        let next = b.ins().iadd_imm(at, 16);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, last);
        let forward = args(next, &carried);
        b.ins().brif(more, pair, &forward, finish, &[]);
        b.seal_block(pair);
        b.switch_to_block(finish);
        b.seal_block(finish);
        let complete = b.ins().icmp(IntCC::Equal, next, stop);
        b.ins()
            .brif(complete, done, &forward[1..], single, &forward);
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

fn args(next: Value, sums: &[Value]) -> Vec<BlockArg> {
    std::iter::once(next)
        .chain(sums.iter().copied())
        .map(BlockArg::Value)
        .collect()
}

// Each comparison has one all-ones or zero mask per origin.
// For a disjunction every first comparison must be true. For a
// conjunction every first comparison must be false.
fn branch_on_members(
    b: &mut FunctionBuilder<'_>,
    take_if_true: bool,
    [first, second]: [Value; 2],
    update: Block,
    single: Block,
    resume: &[BlockArg],
) {
    if take_if_true {
        let both = b.ins().band(first, second);
        let all = b.ins().vall_true(both);
        b.ins().brif(all, update, &[], single, resume);
    } else {
        let either = b.ins().bor(first, second);
        let any = b.ins().vany_true(either);
        b.ins().brif(any, single, resume, update, &[]);
    }
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn grouped_guards_require_each_member_and_each_origin_to_agree() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut signature = module.make_signature();
    signature.params.push(AbiParam::new(types::I64));
    signature.returns.push(AbiParam::new(types::I64));
    let variants = [false, true].map(|take_if_true| {
        let function = module.declare_anonymous_function(&signature).unwrap();
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let base = b.block_params(entry)[0];
        let [first, second] =
            [0, 16].map(|at| b.ins().load(types::I64X2, MemFlags::new(), base, at));
        let update = b.create_block();
        let single = b.create_block();
        branch_on_members(&mut b, take_if_true, [first, second], update, single, &[]);
        for (block, result) in [(update, 1), (single, 0)] {
            b.switch_to_block(block);
            let value = b.ins().iconst(types::I64, result);
            b.ins().return_(&[value]);
        }
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function, &mut context).unwrap();
        (function, take_if_true)
    });
    module.finalize_definitions().unwrap();
    for (function, take_if_true) in variants {
        // The generated function reads exactly four initialized lane masks.
        let check: unsafe extern "C" fn(*const u64) -> u64 =
            unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        for bits in 0..16 {
            let lanes = [1, 2, 4, 8].map(|mask| bits & mask != 0);
            let masks = lanes.map(|yes| if yes { u64::MAX } else { 0 });
            let expected = lanes.into_iter().all(|yes| yes == take_if_true);
            assert_eq!(unsafe { check(masks.as_ptr()) }, u64::from(expected));
        }
    }
}
