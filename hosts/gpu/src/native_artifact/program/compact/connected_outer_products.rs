//! Keep a complete rank-updated matrix and the following column result private.
use super::super::caller_output;
use super::super::projection_transition::{
    checked_source, checked_source_span, region_boundary, reserve_bank, stable_inputs,
};
use super::{
    ARRAY_OWNER, Arrays, Flow, Layout, LayoutKind, OwnerFlow, PreparedNativeProgram, Source, Words,
    arrays, column_epilogues::ColumnEpilogue, numeric_product, outer_updates::OuterUpdates,
};
use crate::native_artifact::{
    NativeCompileError, codegen::compilation_inputs::CompilationInputs,
    compiler::{backend, compiled_stack_bytes, offset},
    program::codegen::numeric_product_epilogues::CompactProductCell,
};
use cranelift_codegen::ir::{
    AbiParam, Block, InstBuilder, MemFlags, Signature, StackSlotData, StackSlotKind, Value, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeProgramArtifactPlan as Plan,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) const REPLAY: &str =
    "mech_compact_connected_product_replay";

pub(in crate::native_artifact::program::compact) struct TerminalInputs {
    arguments: Vec<(usize, Option<[u64; 2]>)>,
    matrix_fields: u64,
    packet_words: usize,
}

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

    /// Certify that the connected region consumes the complete incoming
    /// packet and publishes the complete result. The skipped CFG has no
    /// source work or owner transfers.
    pub(in crate::native_artifact::program::compact) fn terminal_inputs(
        &self,
        plan: &Plan,
        flow: &Flow,
        layout: &Layout,
        offsets: &BTreeMap<usize, usize>,
    ) -> Option<TerminalInputs> {
        if flow.outputs.as_slice() != [self.trailing.source.output.get()]
            || self.inputs.len() != flow.inputs.len()
            || !flow.inputs.iter().all(|id| self.inputs.contains_key(id))
        {
            return None;
        }
        let mut site = flow.entry;
        let mut seen = BTreeSet::new();
        while site != self.entry() {
            let block = plan.blocks().get(site)?;
            if !seen.insert(site) || flow.skip_action[site]
                || !matches!(block.action(), Action::Scalar(Scalar::None))
            {
                return None;
            }
            let Term::Scalar(Branch::Jump(next)) = block.terminator() else { return None };
            site = next as usize;
        }
        let block = plan.blocks().get(self.exit())?;
        if !matches!(block.action(), Action::Scalar(Scalar::None))
            || block.terminator() != Term::Scalar(Branch::Complete)
        {
            return None;
        }
        let mut matrix_fields = 0u64;
        let arguments = self.inputs.iter().map(|(&value, &shape)| {
            let slot = layout.slot(value);
            let at = *offsets.get(&slot)?;
            if shape.is_some() {
                if layout.ty(value).words != 6
                    || !(0..6).all(|lane| offsets.get(&(slot + lane)) == Some(&(at + lane)))
                {
                    return None;
                }
                matrix_fields |= 1u64.checked_shl(u32::try_from(at).ok()?)?;
            }
            Some((at, shape))
        }).collect::<Option<Vec<_>>>()?;
        let packet_words = offsets.values().copied().max()?.checked_add(1)?;
        Some(TerminalInputs { arguments, matrix_fields, packet_words })
    }

    pub(in crate::native_artifact::program::compact) fn define_terminal<M: Module>(
        &self,
        module: &mut M,
        inputs: &TerminalInputs,
        functions: [FuncId; 2],
        symbol: &str,
        signature: &Signature,
    ) -> Result<serde_json::Value, NativeCompileError> {
        let mut report = self.define_entry(module, inputs, functions, symbol, signature, false)?;
        if (1..=isize::MAX as u64 / 8).contains(&self.shape[0]) {
            let signature = caller_output::signature(signature);
            report["direct_results"] = self.define_entry(
                module, inputs, functions, caller_output::SYMBOL, &signature, true,
            )?;
        }
        Ok(report)
    }

    fn define_entry<M: Module>(
        &self,
        module: &mut M,
        inputs: &TerminalInputs,
        [kernel, replay]: [FuncId; 2],
        symbol: &str,
        signature: &Signature,
        caller_destination: bool,
    ) -> Result<serde_json::Value, NativeCompileError> {
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        let entry = module.declare_function(symbol, Linkage::Export, signature).map_err(backend)?;
        let mut builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut builder);
            let start = b.create_block();
            b.append_block_params_for_function_params(start);
            b.switch_to_block(start);
            let [first, second, third] = <[Value; 3]>::try_from(b.block_params(start))
                .map_err(|_| backend("invalid connected product entry signature"))?;
            let fallback = b.create_block();
            let denied = (!caller_destination).then(|| {
                let denied = b.create_block();
                b.append_block_param(denied, types::I64);
                denied
            });
            b.set_cold_block(fallback);
            if let Some(denied) = denied {
                b.set_cold_block(denied);
            }
            let zero = b.ins().iconst(types::I64, 0);
            let (heap, packet, output, destination) = if caller_destination {
                (zero, first, zero, Some([second, third]))
            } else {
                (first, second, third, None)
            };
            let read = |b: &mut FunctionBuilder<'_>, at| {
                Ok::<_, NativeCompileError>(
                    b.ins().load(types::I64, MemFlags::new(), packet, offset(at)?)
                )
            };
            let mut owners = zero;
            for &(at, shape) in &inputs.arguments {
                if shape.is_some() {
                    let owner = read(&mut b, at + ARRAY_OWNER)?;
                    owners = b.ins().bor(owners, owner);
                }
            }
            let borrowed = b.create_block();
            b.ins().brif(owners, fallback, &[], borrowed, &[]);
            b.switch_to_block(borrowed);
            let mut arguments = Vec::with_capacity(inputs.arguments.len() + 1);
            let mut loans = Vec::new();
            for &(at, shape) in &inputs.arguments {
                let value = if let Some(shape) = shape {
                    let view = [read(&mut b, at)?, read(&mut b, at + 1)?, read(&mut b, at + 2)?,
                        read(&mut b, at + 3)?, read(&mut b, at + 4)?];
                    let data = checked_source_span(&mut b, view, shape, fallback);
                    if caller_destination {
                        loans.push((data, shape[0] * shape[1] * 8));
                    }
                    data
                } else {
                    read(&mut b, at)?
                };
                arguments.push(value);
            }
            let result = if let Some([data, capacity]) = destination {
                let (end, mut valid) = caller_output::extent_guard(&mut b, data, capacity, self.shape[0]);
                for (source, bytes) in loans {
                    // The source span has already passed its geometry guard.
                    let separate = caller_output::fixed_spans_disjoint(
                        &mut b, data, self.shape[0] * 8, source, bytes,
                    );
                    valid = b.ins().band(valid, separate);
                }
                let separate = caller_output::packet_disjoint(&mut b, data, end, packet, inputs.packet_words);
                valid = b.ins().band(valid, separate);
                let admitted = b.create_block();
                b.ins().brif(valid, admitted, &[], fallback, &[]);
                b.switch_to_block(admitted);
                arguments.push(data);
                None
            } else {
                // The existing reservation checks every live input span before
                // writing inline storage. It declines bounded heaps before work.
                let rows = b.ins().iconst(types::I64, self.shape[0] as i64);
                let one = b.ins().iconst(types::I64, 1);
                let fields = b.ins().iconst(types::I64, inputs.matrix_fields as i64);
                let denied = denied.expect("ordinary connected product reserves a result");
                let result = arrays::allocate_checked_f64_output(
                    module, &mut b, "mech_compact_allocate_checked_inline_f64_output",
                    heap, rows, rows, one, [packet, fields], denied,
                )?;
                arguments.push(result[0]);
                Some(result)
            };
            // The connected kernel completes its ordered computation and
            // writes the entire result after entry admission.
            let kernel = module.declare_func_in_func(kernel, b.func);
            b.ins().call(kernel, &arguments);
            if let Some(result) = result {
                for (at, value) in result.into_iter().enumerate() {
                    b.ins().store(MemFlags::new(), value, output, offset(at)?);
                }
            }
            b.ins().return_(&[zero, zero]);
            if let Some(denied) = denied {
                b.switch_to_block(denied);
                b.ins().jump(fallback, &[]);
            }
            b.switch_to_block(fallback);
            if caller_destination {
                let invalid = b.ins().iconst(types::I64, crate::native_artifact::compact_runtime::INVALID as i64);
                b.ins().return_(&[invalid, zero]);
            } else {
                let replay = module.declare_func_in_func(replay, b.func);
                let call = b.ins().call(replay, &[heap, packet, output]);
                let returned = b.inst_results(call).to_vec();
                b.ins().return_(&returned);
            }
            b.seal_all_blocks();
            b.finalize();
        }
        module.define_function(entry, &mut context).map_err(backend)?;
        let code = context.compiled_code().ok_or_else(|| backend("missing terminal connected product"))?;
        Ok(serde_json::json!({
            "symbol": symbol, "code_bytes": code.code_info().total_size,
            "stack_bytes": compiled_stack_bytes(&code.buffer)?,
        }))
    }

    pub(in crate::native_artifact::program::compact) fn define_kernel<M: Module>(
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
        terminal_kernel: Option<FuncId>,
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
        let kernel = if let Some(kernel) = terminal_kernel {
            kernel
        } else {
            self.define_kernel(module, symbol)?
        };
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
