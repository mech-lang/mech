//! Keep the same ordered SIMD accumulators across short, disjoint or overlapping
//! ranges. Every record is a nonempty one-based [start, stop) in source order.
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;

pub(super) struct Loop {
    head: Block,
    boundary: Block,
    record: Value,
    limit: Value,
    pub(super) index: Value,
    stop: Value,
}

impl Loop {
    fn enter(b: &mut FunctionBuilder<'_>, head: Block, ptr: Value, sums: &[Value]) {
        let first = b.ins().load(types::I64, MemFlags::new(), ptr, 0);
        let stop = b.ins().load(types::I64, MemFlags::new(), ptr, 8);
        let args = Self::arguments(ptr, first, stop, sums);
        b.ins().jump(head, &args);
    }

    fn arguments(ptr: Value, index: Value, stop: Value, sums: &[Value]) -> Vec<BlockArg> {
        [ptr, index, stop]
            .into_iter()
            .chain(sums.iter().copied())
            .map(BlockArg::Value)
            .collect()
    }

    pub(super) fn begin(
        b: &mut FunctionBuilder<'_>,
        first: Value,
        count: Value,
        seeds: &[Value],
    ) -> Self {
        let head = b.create_block();
        let boundary = b.create_block();
        let record = b.append_block_param(head, types::I64);
        let index = b.append_block_param(head, types::I64);
        let stop = b.append_block_param(head, types::I64);
        for _ in seeds {
            b.append_block_param(head, types::F64X2);
            b.append_block_param(boundary, types::F64X2);
        }
        let bytes = b.ins().ishl_imm(count, 4);
        let limit = b.ins().iadd(first, bytes);
        Self::enter(b, head, first, seeds);
        b.switch_to_block(head);
        Self {
            head,
            boundary,
            record,
            limit,
            index,
            stop,
        }
    }

    pub(super) fn sums(&self, b: &FunctionBuilder<'_>) -> Vec<Value> {
        b.block_params(self.head)[3..].to_vec()
    }

    pub(super) fn advance(&self, b: &mut FunctionBuilder<'_>, sums: &[Value]) {
        // Both the uniform and mixed paths finish this member before advancing.
        let next = b.ins().iadd_imm(self.index, 1);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, self.stop);
        let args = Self::arguments(self.record, next, self.stop, sums);
        b.ins()
            .brif(more, self.head, &args, self.boundary, &args[3..]);
    }

    pub(super) fn finish(self, b: &mut FunctionBuilder<'_>) -> Vec<Value> {
        b.switch_to_block(self.boundary);
        b.seal_block(self.boundary);
        let sums = b.block_params(self.boundary).to_vec();
        let next = b.ins().iadd_imm(self.record, 16);
        let again = b.create_block();
        let done = b.create_block();
        // Never read at the one-past pointer, even on the last mixed lane.
        let more = b.ins().icmp(IntCC::NotEqual, next, self.limit);
        b.ins().brif(more, again, &[], done, &[]);
        b.switch_to_block(again);
        b.seal_block(again);
        Self::enter(b, self.head, next, &sums);
        b.seal_block(self.head);
        b.switch_to_block(done);
        b.seal_block(done);
        sums
    }
}

#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn record_cursor_visits_disjoint_overlapping_and_single_ranges_in_order() {
    use cranelift_codegen::ir::{AbiParam, immediates::Ieee64};
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut ctx = module.make_context();
    ctx.func.signature = module.make_signature();
    ctx.func.signature.params = vec![AbiParam::new(types::I64); 3];
    let func = module
        .declare_anonymous_function(&ctx.func.signature)
        .unwrap();
    let mut front = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut ctx.func, &mut front);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [records, count, out] = b.block_params(entry).try_into().unwrap();
    let init = b.ins().f64const(Ieee64::with_bits(1.0f64.to_bits()));
    let seed = b.ins().splat(types::F64X2, init);
    let scale = b.ins().f64const(Ieee64::with_bits(8.0f64.to_bits()));
    let scale = b.ins().splat(types::F64X2, scale);
    let cursor = Loop::begin(&mut b, records, count, &[seed]);
    let prior = cursor.sums(&b)[0];
    let value = b.ins().fcvt_from_uint(types::F64, cursor.index);
    let value = b.ins().splat(types::F64X2, value);
    let shifted = b.ins().fmul(prior, scale);
    // Use different exits for odd and even members, including range ends.
    let odd = b.ins().band_imm(cursor.index, 1);
    let add = b.create_block();
    let sub = b.create_block();
    b.ins().brif(odd, add, &[], sub, &[]);
    for (block, positive) in [(add, true), (sub, false)] {
        b.switch_to_block(block);
        b.seal_block(block);
        let updated = if positive {
            b.ins().fadd(shifted, value)
        } else {
            b.ins().fsub(shifted, value)
        };
        cursor.advance(&mut b, &[updated]);
    }
    let total = cursor.finish(&mut b)[0];
    b.ins().store(MemFlags::new(), total, out, 0);
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(func, &mut ctx).unwrap();
    module.finalize_definitions().unwrap();
    type Apply = unsafe extern "C" fn(*const [u64; 2], u64, *mut f64);
    let apply: Apply = unsafe { std::mem::transmute(module.get_finalized_function(func)) };
    let table = [[5u64, 6], [1, 5], [3, 6], [2, 3], [2, 3], [6, 7]];
    for end in 1..=table.len() {
        let expected = table[..end]
            .iter()
            .flat_map(|&[a, z]| a..z)
            .fold(1.0, |v, i| {
                v * 8.0 + if i % 2 == 1 { i as f64 } else { -(i as f64) }
            });
        let mut out = [f64::NAN; 2];
        // Every prefix is nonempty and initialized. The worker writes one vector.
        unsafe { apply(table.as_ptr(), end as u64, out.as_mut_ptr()) };
        assert_eq!(out, [expected; 2]);
    }
}
