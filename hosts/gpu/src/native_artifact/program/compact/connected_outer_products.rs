//! Keep a complete rank-updated matrix and the following column result private.
use super::super::projection_transition::{
    checked_source, region_boundary, reserve_bank, stable_inputs,
};
use super::{
    ARRAY_OWNER, Arrays, Flow, Layout, LayoutKind, OwnerFlow, PreparedNativeProgram, Source, Words,
    arrays, column_epilogues::ColumnEpilogue, numeric_product, outer_updates::OuterUpdates,
};
use crate::native_artifact::{
    NativeCompileError, codegen::compilation_inputs::CompilationInputs, compiler::backend,
    program::codegen::numeric_product_epilogues::CompactProductCell,
};
use cranelift_codegen::ir::{
    AbiParam, Block, InstBuilder, StackSlotData, StackSlotKind, Value, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) struct ConnectedUpdate<'a> {
    updates: &'a OuterUpdates,
    leading: &'a ColumnEpilogue<'a>,
    trailing: &'a ColumnEpilogue<'a>,
    shape: [u64; 2],
    inputs: BTreeMap<u32, Option<[u64; 2]>>,
    column_offset: u32,
    scratch_bytes: u32,
    retire: Vec<usize>,
}

impl<'a> ConnectedUpdate<'a> {
    pub(in crate::native_artifact::program::compact) fn derive_all(
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        layout: &Layout,
        owners: &OwnerFlow,
        compiler: &CompilationInputs,
        updates: &'a [OuterUpdates],
        columns: &'a [ColumnEpilogue<'a>],
    ) -> Vec<Self> {
        let epilogues: BTreeMap<_, _> = columns
            .iter()
            .map(|column| (column.entry(), column))
            .collect();
        let mut claimed = BTreeSet::new();
        updates
            .iter()
            .filter_map(|updates| {
                let leading = *epilogues.get(&updates.exit)?;
                let trailing = *epilogues.get(&leading.exit())?;
                let roots =
                    |column: &ColumnEpilogue<'_>| column.roots.map(|at| column.source.external[at]);
                let [first_matrix, vector] = roots(leading);
                if leading.product != 1
                    || trailing.product != 0
                    || first_matrix != updates.output()
                    || roots(trailing) != [first_matrix, leading.source.output]
                {
                    return None;
                }
                let base = updates.base();
                let [rows, columns] = prepared
                    .plan()
                    .inputs()
                    .iter()
                    .find(|input| input.value() == base)
                    .and_then(|input| compiler.matrix_shape(input.name()))?;
                let mut scratch_bytes = 0;
                reserve_bank(&mut scratch_bytes, rows.checked_mul(columns)?)?;
                let column_offset = reserve_bank(&mut scratch_bytes, columns)?;
                if !leading.geometry[0].admits_shape([columns, rows]) {
                    return None;
                }

                let mut inputs = BTreeMap::new();
                let mut bind = |source: Source, shape| {
                    inputs
                        .insert(source.get(), shape)
                        .is_none_or(|existing| existing == shape)
                };
                for (source, shape) in updates.exact_inputs([rows, columns])? {
                    if !bind(source, Some(shape)) {
                        return None;
                    }
                }
                if !bind(vector, Some([rows, 1])) {
                    return None;
                }
                for (epilogue, rows) in [(leading, columns), (trailing, rows)] {
                    if !epilogue.geometry[epilogue.product..]
                        .iter()
                        .all(|op| op.admits_shape([rows, 1]))
                    {
                        return None;
                    }
                    for &peer in &epilogue.peers {
                        let source = epilogue.source.external[peer];
                        let shape = match layout.ty(source.get()).kind {
                            LayoutKind::Scalar {
                                bytes: 8,
                                float: true,
                                ..
                            } => None,
                            LayoutKind::Array { .. } => Some([rows, 1]),
                            _ => return None,
                        };
                        if !bind(source, shape) {
                            return None;
                        }
                    }
                }
                let sites: BTreeSet<_> = updates
                    .sites()
                    .chain(
                        leading
                            .source
                            .steps
                            .iter()
                            .chain(&trailing.source.steps)
                            .map(|step| step.site() as usize),
                    )
                    .collect();
                let result = trailing.source.output.get();
                let owner = layout.slot(result) + ARRAY_OWNER;
                let entry = updates.entry;
                let exit = trailing.exit();
                if !sites.is_disjoint(&claimed)
                    || owners.live_at_entry(entry, owner)
                    || !region_boundary(&flow.successors, &sites, entry, exit)
                    || !stable_inputs(
                        &flow.defs,
                        &flow.uses,
                        &sites,
                        &inputs.keys().copied().collect(),
                        &BTreeSet::from([result]),
                    )
                {
                    return None;
                }
                claimed.extend(sites);
                Some(Self {
                    updates,
                    leading,
                    trailing,
                    shape: [rows, columns],
                    inputs,
                    column_offset,
                    scratch_bytes,
                    retire: owners.retire_bypass(entry, exit, &[owner]),
                })
            })
            .collect()
    }

    pub(in crate::native_artifact::program::compact) fn entry(&self) -> usize {
        self.updates.entry
    }

    pub(in crate::native_artifact::program::compact) fn exit(&self) -> usize {
        self.trailing.exit()
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        serde_json::json!({"entry":self.entry(), "exit":self.exit(), "shape":self.shape,
            "private_numeric_bytes":self.scratch_bytes, "intermediate_heap_allocations":0})
    }

    fn define_kernel<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
    ) -> Result<FuncId, NativeCompileError> {
        let mut context = module.make_context();
        let mut signature = module.make_signature();
        signature.params = vec![AbiParam::new(types::I64); self.inputs.len() + 1];
        let name = format!("{symbol}_updated_products_{}", self.entry());
        let id = module
            .declare_function(&name, Linkage::Local, &signature)
            .map_err(backend)?;
        context.func.signature = signature;
        let mut context_builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut context_builder);
            let entry = b.create_block();
            let done = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let arguments = b.block_params(entry).to_vec();
            let bound: BTreeMap<_, _> = self
                .inputs
                .keys()
                .copied()
                .zip(arguments.iter().copied())
                .collect();
            let read = |value: Source| bound[&value.get()];
            let output = arguments[self.inputs.len()];
            let zero = b.ins().iconst(types::I64, 0);
            let leaves = |column: &ColumnEpilogue<'_>| {
                column
                    .source
                    .external
                    .iter()
                    .map(|value| {
                        let id = value.get();
                        (
                            bound.get(&id).copied().unwrap_or(zero),
                            self.inputs.get(&id) == Some(&None),
                        )
                    })
                    .collect::<Vec<_>>()
            };
            let first_leaves = leaves(self.leading);
            let last_leaves = leaves(self.trailing);
            let first = CompactProductCell {
                ops: &self.leading.operations,
                inputs: &first_leaves,
                transposed_left: false,
            };
            let last = CompactProductCell {
                ops: &self.trailing.operations,
                inputs: &last_leaves,
                transposed_left: false,
            };
            let scratch = b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                self.scratch_bytes,
                4,
            ));
            let updated = b.ins().stack_addr(types::I64, scratch, 0);
            let next_column = b
                .ins()
                .stack_addr(types::I64, scratch, self.column_offset as i32);
            let vector = read(self.leading.source.external[self.leading.roots[1]]);
            let updates = self.updates.lowered_updates(read);
            let operands = [read(self.updates.base()), updated, vector, next_column];
            let shape @ [rows, columns] = self.shape.map(|extent| extent as usize);
            if cfg!(target_arch = "aarch64") && rows * columns > 4 * (rows + columns) {
                let seeded = b.create_block();
                let ready = b.create_block();
                b.set_cold_block(seeded);
                numeric_product::updated_column::guard_nonnegative_factors(
                    &mut b, shape, &updates, seeded,
                );
                numeric_product::updated_column::emit(
                    &mut b, operands, shape, &updates, true, &first,
                );
                b.ins().jump(ready, &[]);
                b.switch_to_block(seeded);
                numeric_product::updated_column::emit(
                    &mut b, operands, shape, &updates, false, &first,
                );
                b.ins().jump(ready, &[]);
                b.switch_to_block(ready);
            } else {
                numeric_product::updated_column::emit(
                    &mut b, operands, shape, &updates, false, &first,
                );
            }
            let axes = self
                .shape
                .map(|extent| b.ins().iconst(types::I64, extent as i64));
            let inner = self.shape[1];
            let pitch = (cfg!(target_arch = "aarch64") && inner >= 4).then(|| {
                i32::try_from(inner * 8).ok().filter(|&bytes| bytes <= i32::MAX / 3)
            }).flatten();
            numeric_product::emit_column_epilogue(
                &mut b,
                updated,
                next_column,
                output,
                axes,
                &last,
                pitch,
                done,
            );
            b.switch_to_block(done);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
        }
        module.define_function(id, &mut context).map_err(backend)?;
        Ok(id)
    }

    pub(in crate::native_artifact::program::compact) fn emit<M: Module>(
        &self,
        module: &mut M,
        symbol: &str,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        unbounded: Value,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let inspect = b.create_block();
        let ordinary = b.create_block();
        let refused = b.create_block();
        b.append_block_param(refused, types::I64);
        b.set_cold_block(refused);
        b.ins().brif(unbounded, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        let mut arguments = Vec::with_capacity(self.inputs.len() + 1);
        for (&source, &shape) in &self.inputs {
            let value = if let Some(shape) = shape {
                checked_source(b, words, layout, source, shape, ordinary)
            } else {
                words.read(b, layout.slot(source))
            };
            arguments.push(value);
        }
        let rows = b.ins().iconst(types::I64, self.shape[0] as i64);
        let one = b.ins().iconst(types::I64, 1);
        let output = self.trailing.source.output.get();
        arrays.source(self.trailing.source.end as usize);
        let mut result = arrays.allocate(b, rows, layout.ty(output).element()?, false, refused)?;
        arguments.push(result[0]);
        let kernel = self.define_kernel(module, symbol)?;
        let kernel = module.declare_func_in_func(kernel, b.func);
        b.ins().call(kernel, &arguments);
        result[1] = rows;
        [result[3], result[4]] = [rows, one];
        arrays.retain(b, result[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(output), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(refused);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}
