//! Admit a fully overwritten ordered solve from its borrowed entry state.
use super::{Arrays, OwnerFlow, Words, shadow_phase::require};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, compiled_stack_bytes, offset},
    program::{
        codegen::numeric_compact::CompleteSolve,
        compact::{arrays, layout::ARRAY_OWNER},
    },
};
use cranelift_codegen::ir::{
    AbiParam, Block, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC,
    types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};

pub(super) struct SeedlessSolve {
    source: CompleteSolve,
    function: FuncId,
    row: usize,
    limit: usize,
    matrix_views: [(usize, [u64; 3]); 3],
    result: usize,
    stack_bytes: u64,
}

impl SeedlessSolve {
    pub fn define<M: Module>(
        module: &mut M,
        source: CompleteSolve,
        arrays: &[(usize, bool)],
        row: usize,
        limit: usize,
        result: usize,
        header: usize,
    ) -> Result<Self, NativeCompileError> {
        let matrix_views = source
            .input_shapes()
            .map(|(array, shape)| (arrays[array].0, shape));
        let mut context = module.make_context();
        let mut signature = module.make_signature();
        signature.params = [types::I64, types::I64, types::I64, types::F64]
            .into_iter()
            .map(AbiParam::new)
            .collect();
        signature.returns.push(AbiParam::new(types::I64));
        let function = module
            .declare_function(
                &format!("mech_compact_complete_solve_{header}"),
                Linkage::Local,
                &signature,
            )
            .map_err(backend)?;
        context.func.signature = signature;
        let mut builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let start = b.create_block();
            let miss = b.create_block();
            b.set_cold_block(miss);
            b.append_block_params_for_function_params(start);
            b.switch_to_block(start);
            let [matrix, rhs, dest, first] = <[Value; 4]>::try_from(b.block_params(start))
                .expect("fixed complete-solve arguments");
            source.emit(&mut b, [matrix, rhs, dest], first, miss);
            let success = b.ins().iconst(types::I64, 0);
            b.ins().return_(&[success]);
            b.switch_to_block(miss);
            let replay = b.ins().iconst(types::I64, 1);
            b.ins().return_(&[replay]);
            b.seal_all_blocks();
            b.finalize();
        }
        module
            .define_function(function, &mut context)
            .map_err(backend)?;
        let code = context
            .compiled_code()
            .ok_or_else(|| backend("missing ordered prefix body"))?;
        let stack_bytes = compiled_stack_bytes(&code.buffer)?;
        Ok(Self {
            source,
            function,
            row,
            limit,
            matrix_views,
            result,
            stack_bytes,
        })
    }

    pub fn cells(&self) -> u64 {
        self.matrix_views[2].1[0]
    }

    fn expanded_result(&self) -> Option<arrays::ResultReservation> {
        let bytes = usize::try_from(self.cells())
            .ok()?
            .checked_mul(size_of::<f64>())?;
        arrays::ResultReservation::for_bytes(bytes).filter(|r| r.expands_default())
    }

    pub fn result_reservation(&self) -> Option<serde_json::Value> {
        let mut request = self.expanded_result()?.summary();
        request["kernel_stack_bytes"] = self.stack_bytes.into();
        Some(request)
    }

    pub fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        storage: &Arrays,
        owners: &OwnerFlow,
        [header, exit]: [usize; 2],
        destination: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let cells = self.cells();
        let row = words.read(b, self.row);
        let limit = words.read(b, self.limit);
        let start = b.ins().icmp_imm(IntCC::Equal, row, 1);
        let full = b.ins().icmp_imm(IntCC::Equal, limit, cells as i64);
        let seed = self.matrix_views[2].0;
        let seed_owner = words.read(b, seed + 5);
        let borrowed = b.ins().icmp_imm(IntCC::Equal, seed_owner, 0);
        let seed_capacity = words.read(b, seed + 2);
        let exact = b.ins().icmp_imm(IntCC::Equal, seed_capacity, cells as i64);
        let mut valid = b.ins().band(start, full);
        valid = b.ins().band(valid, borrowed);
        valid = b.ins().band(valid, exact);
        let base = self.matrix_views.map(|(base, [count, rows, columns])| {
            let data = words.read(b, base);
            let length = words.read(b, base + 1);
            let capacity = words.read(b, base + 2);
            let fits = b
                .ins()
                .icmp(IntCC::UnsignedGreaterThanOrEqual, capacity, length);
            valid = b.ins().band(valid, fits);
            for (value, expected) in [
                (length, count),
                (words.read(b, base + 3), rows),
                (words.read(b, base + 4), columns),
            ] {
                let equal = b.ins().icmp_imm(IntCC::Equal, value, expected as i64);
                valid = b.ins().band(valid, equal);
            }
            let live = b.ins().icmp_imm(IntCC::NotEqual, data, 0);
            let low = b.ins().band_imm(data, 7);
            let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
            let size = b.ins().iconst(types::I64, (count * 8) as i64);
            let (_, wraps) = b.ins().uadd_overflow(data, size);
            let span = b.ins().icmp_imm(IntCC::Equal, wraps, 0);
            for check in [live, aligned, span] {
                valid = b.ins().band(valid, check);
            }
            data
        });
        require(b, valid, ordinary);

        // Match the first source write's comparison before any reservation.
        // A bit-identical update keeps the original lazy allocation sequence.
        let [matrix, rhs, initial] = base;
        let first = self.source.first(b, matrix, rhs, ordinary);
        let bits = b.ins().bitcast(types::I64, MemFlags::new(), first);
        let old = b.ins().load(types::I64, MemFlags::new(), initial, 0);
        let change = b.ins().icmp(IntCC::NotEqual, bits, old);
        require(b, change, ordinary);
        // The wider owned allocator can serve caller-funded heaps elsewhere.
        // Here a workspace must return to the original lazy source sequence
        // before any reservation. The small allocator does this internally.
        let allocator = if let Some(request) = self.expanded_result() {
            let mode =
                arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
            let mode = module.declare_func_in_func(mode, b.func);
            let call = b.ins().call(mode, &[storage.heap]);
            let bounded = b.inst_results(call)[0];
            let automatic = b.ins().icmp_imm(IntCC::Equal, bounded, 0);
            require(b, automatic, ordinary);
            request.allocator()
        } else {
            "mech_compact_allocate_checked_inline_f64_output"
        };
        let packet =
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 6 * 8, 3));
        for (i, (data, (_, shape))) in base.into_iter().zip(self.matrix_views).enumerate() {
            let length = b.ins().iconst(types::I64, shape[0] as i64);
            b.ins().stack_store(data, packet, offset(2 * i)?);
            b.ins().stack_store(length, packet, offset(2 * i + 1)?);
        }
        let matrix_fields = b.ins().iconst(types::I64, 0b010101);
        let input = b.ins().stack_addr(types::I64, packet, 0);
        let [count, rows, columns] = self.matrix_views[2]
            .1
            .map(|n| b.ins().iconst(types::I64, n as i64));
        let denied = b.create_block();
        b.append_block_param(denied, types::I64);
        b.set_cold_block(denied);
        let result = arrays::allocate_checked_f64_output(
            module,
            b,
            allocator,
            storage.heap,
            count,
            rows,
            columns,
            [input, matrix_fields],
            denied,
        )?;
        let function = module.declare_func_in_func(self.function, b.func);
        let call = b.ins().call(function, &[matrix, rhs, result[0], first]);
        let status = b.inst_results(call)[0];
        let restore = b.create_block();
        let ready = b.create_block();
        b.set_cold_block(restore);
        b.ins().brif(status, restore, &[], ready, &[]);
        b.switch_to_block(denied);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(restore);
        // The original borrowed seed remains intact. No partially initialized
        // view is published or entered by the ordinary continuation.
        storage.release(b, result[5], error);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ready);
        let owner = self.result + ARRAY_OWNER;
        let prior = owners
            .live_at_entry(header, owner)
            .then(|| words.read(b, owner));
        arrays::write(words, b, self.result, &result);
        if let Some(prior) = prior {
            storage.release(b, prior, error);
        }
        storage.retire(
            b,
            words,
            &owners.retire_bypass(header, exit, &[owner]),
            error,
        );
        b.ins().jump(destination, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }
}
