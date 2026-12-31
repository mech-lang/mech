//! Fuse a rank update with the transposed product that consumes its rows.
//! Follow single-use product edges in the CFG while retaining the updated
//! matrix. Only the immediately preceding column can feed the next product.
use super::super::caller_output;
use super::super::phase_storage::reserve_f64_span;
use super::super::projection_transition::{
    STACK_LIMIT, checked_source, checked_source_span, region_boundary, stable_inputs,
};
use super::{
    ARRAY_OWNER, Arrays, Flow, Layout, LayoutKind, OwnerFlow, PreparedNativeProgram, Source, Words,
    arrays, column_epilogues::ColumnEpilogue, numeric_product, outer_updates::OuterUpdates,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::compilation_inputs::CompilationInputs,
    compiler::{backend, compiled_stack_bytes, offset},
    program::codegen::numeric_product_epilogues::CompactProductCell,
};
use cranelift_codegen::ir::{
    AbiParam, Block, InstBuilder, MemFlags, Signature, StackSlotData, StackSlotKind, Value, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch,
    NativeProgramArtifactPlan as Plan,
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
    following: Vec<&'a ColumnEpilogue<'a>>,
    result_cells: u64,
    shape: [u64; 2],
    inputs: BTreeMap<u32, Option<[u64; 2]>>,
    column_offsets: [u32; 2],
    streamed_columns: Option<u64>,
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
                let roots =
                    |column: &ColumnEpilogue<'_>| column.roots.map(|at| column.source.external[at]);
                let [first_matrix, vector] = roots(leading);
                if leading.product != 1 || first_matrix != updates.output() {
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
                reserve_f64_span(&mut scratch_bytes, rows.checked_mul(columns)?, u32::MAX)?;
                // The fused row traversal supplies A' * v. Later products may
                // read either orientation, provided the previous length is
                // their reduction extent. Reject cycles before reserving scratch.
                let mut following = Vec::new();
                let mut visited = BTreeSet::from([leading.entry()]);
                let mut last = leading;
                let mut result_cells = columns;
                let mut capacities = [0u64; 2];
                while let Some(&next) = epilogues.get(&last.exit()) {
                    if roots(next) != [first_matrix, last.source.output] {
                        break;
                    }
                    if !visited.insert(next.entry()) {
                        return None;
                    }
                    let [height, inner] = if next.product == 1 {
                        [columns, rows]
                    } else {
                        [rows, columns]
                    };
                    if result_cells != inner {
                        return None;
                    }
                    // The current result becomes dead when this consumer
                    // completes. Its bank can next be written two stages later.
                    let bank = following.len() % 2;
                    capacities[bank] = capacities[bank].max(result_cells);
                    following.push(next);
                    last = next;
                    result_cells = height;
                }
                let mut column_offsets = [0; 2];
                for (offset, capacity) in column_offsets.iter_mut().zip(capacities) {
                    if capacity != 0 {
                        *offset = reserve_f64_span(&mut scratch_bytes, capacity, u32::MAX)?;
                    }
                }
                // The transpose finishes one result per physical column. A
                // forward consumer reduces those same columns in order. Its
                // last use of the private matrix is therefore local to a
                // panel iff no later edge can read the matrix again. The
                // region and escape checks below still cover every stage.
                let streamed_columns = following.split_first().and_then(|(consumer, later)| {
                    if !later.is_empty() || consumer.product != 0 || !cfg!(target_arch = "aarch64")
                    {
                        return None;
                    }
                    let width =
                        numeric_product::updated_column::panel_columns(updates.term_count());
                    if width >= columns {
                        return None;
                    }
                    let mut bytes = 0;
                    reserve_f64_span(&mut bytes, rows.checked_mul(width)?, STACK_LIMIT)?;
                    scratch_bytes = bytes;
                    Some(width)
                });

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
                let chain = std::iter::once(leading).chain(following.iter().copied());
                for epilogue in chain.clone() {
                    let rows = if epilogue.product == 1 {
                        if !epilogue.geometry[0].admits_shape([columns, rows]) {
                            return None;
                        }
                        columns
                    } else {
                        rows
                    };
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
                let mut sites: BTreeSet<_> = updates.sites().collect();
                for stage in chain {
                    for step in &stage.source.steps {
                        if !sites.insert(step.site() as usize) {
                            return None;
                        }
                    }
                }
                let result = last.source.output.get();
                let owner = layout.slot(result) + ARRAY_OWNER;
                let entry = updates.entry;
                let exit = last.exit();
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
                    following,
                    result_cells,
                    shape: [rows, columns],
                    inputs,
                    column_offsets,
                    streamed_columns,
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
        self.last().exit()
    }

    fn last(&self) -> &ColumnEpilogue<'a> {
        self.following.last().copied().unwrap_or(self.leading)
    }

    fn registered_scratch(&self) -> bool {
        self.scratch_bytes > STACK_LIMIT
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> serde_json::Value {
        let mut report = serde_json::json!({"entry":self.entry(), "exit":self.exit(), "shape":self.shape,
            "product_stages":1 + self.following.len(), "result_cells":self.result_cells,
            "private_numeric_bytes":self.scratch_bytes,
            "intermediate_heap_allocations":usize::from(self.registered_scratch())});
        if let Some(columns) = self.streamed_columns {
            report["streamed_panel_columns"] = columns.into();
        } else if let Some(height) = numeric_product::updated_column::band_height(
            self.shape.map(|n| n as usize),
            self.updates.term_count(),
        ) {
            report["contraction_band_rows"] = height.into();
        }
        report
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
        // A direct caller supplies no heap. Use the ordinary compact entry
        // when the kernel needs a private owner for its intermediate spans.
        if self.registered_scratch()
            || flow.outputs.as_slice() != [self.last().source.output.get()]
            || self.inputs.len() != flow.inputs.len()
            || !flow.inputs.iter().all(|id| self.inputs.contains_key(id))
        {
            return None;
        }
        let mut site = flow.entry;
        let mut seen = BTreeSet::new();
        while site != self.entry() {
            let block = plan.blocks().get(site)?;
            if !seen.insert(site)
                || flow.skip_action[site]
                || !matches!(block.action(), Action::Scalar(Scalar::None))
            {
                return None;
            }
            let Term::Scalar(Branch::Jump(next)) = block.terminator() else {
                return None;
            };
            site = next as usize;
        }
        let block = plan.blocks().get(self.exit())?;
        if !matches!(block.action(), Action::Scalar(Scalar::None))
            || block.terminator() != Term::Scalar(Branch::Complete)
        {
            return None;
        }
        let mut matrix_fields = 0u64;
        let arguments = self
            .inputs
            .iter()
            .map(|(&value, &shape)| {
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
            })
            .collect::<Option<Vec<_>>>()?;
        let packet_words = offsets.values().copied().max()?.checked_add(1)?;
        Some(TerminalInputs {
            arguments,
            matrix_fields,
            packet_words,
        })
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
        if (1..=isize::MAX as u64 / 8).contains(&self.result_cells) {
            let signature = caller_output::signature(signature);
            report["direct_results"] = self.define_entry(
                module,
                inputs,
                functions,
                caller_output::SYMBOL,
                &signature,
                true,
            )?;
            report["direct_results"]["shapes"] = serde_json::json!([[self.result_cells, 1]]);
            report["direct_results"]["cells"] = self.result_cells.into();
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
        let entry = module
            .declare_function(symbol, Linkage::Export, signature)
            .map_err(backend)?;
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
                Ok::<_, NativeCompileError>(b.ins().load(
                    types::I64,
                    MemFlags::new(),
                    packet,
                    offset(at)?,
                ))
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
                    let view = [
                        read(&mut b, at)?,
                        read(&mut b, at + 1)?,
                        read(&mut b, at + 2)?,
                        read(&mut b, at + 3)?,
                        read(&mut b, at + 4)?,
                    ];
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
                let (end, mut valid) =
                    caller_output::extent_guard(&mut b, data, capacity, self.result_cells);
                for (source, bytes) in loans {
                    // The source span has already passed its geometry guard.
                    let separate = caller_output::fixed_spans_disjoint(
                        &mut b,
                        data,
                        self.result_cells * 8,
                        source,
                        bytes,
                    );
                    valid = b.ins().band(valid, separate);
                }
                let separate =
                    caller_output::packet_disjoint(&mut b, data, end, packet, inputs.packet_words);
                valid = b.ins().band(valid, separate);
                let admitted = b.create_block();
                b.ins().brif(valid, admitted, &[], fallback, &[]);
                b.switch_to_block(admitted);
                arguments.push(data);
                None
            } else {
                // The existing reservation checks every live input span before
                // writing inline storage. It declines bounded heaps before work.
                let rows = b.ins().iconst(types::I64, self.result_cells as i64);
                let one = b.ins().iconst(types::I64, 1);
                let fields = b.ins().iconst(types::I64, inputs.matrix_fields as i64);
                let denied = denied.expect("ordinary connected product reserves a result");
                let result = arrays::allocate_checked_f64_output(
                    module,
                    &mut b,
                    "mech_compact_allocate_checked_inline_f64_output",
                    heap,
                    rows,
                    rows,
                    one,
                    [packet, fields],
                    denied,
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
                let invalid = b.ins().iconst(
                    types::I64,
                    crate::native_artifact::compact_runtime::INVALID as i64,
                );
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
        module
            .define_function(entry, &mut context)
            .map_err(backend)?;
        let code = context
            .compiled_code()
            .ok_or_else(|| backend("missing terminal connected product"))?;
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
        let arity = self.inputs.len() + 1 + usize::from(self.registered_scratch());
        signature.params = vec![AbiParam::new(types::I64); arity];
        let name = format!("{symbol}_updated_products_{}", self.entry());
        let id = module
            .declare_function(&name, Linkage::Local, &signature)
            .map_err(backend)?;
        context.func.signature = signature;
        let mut context_builder = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut context.func, &mut context_builder);
            let entry = b.create_block();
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
            let first = CompactProductCell {
                ops: &self.leading.operations,
                inputs: &first_leaves,
                transposed_left: false,
            };
            let scratch = (!self.registered_scratch()).then(|| {
                b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    self.scratch_bytes,
                    4,
                ))
            });
            let updated = match scratch {
                Some(slot) => b.ins().stack_addr(types::I64, slot, 0),
                None => arguments[self.inputs.len() + 1],
            };
            let destination = |b: &mut FunctionBuilder<'_>, stage: usize| {
                if stage == self.following.len() {
                    output
                } else {
                    let offset = self.column_offsets[stage % 2];
                    match scratch {
                        Some(slot) => b.ins().stack_addr(types::I64, slot, offset as i32),
                        None => b.ins().iadd_imm(updated, i64::from(offset)),
                    }
                }
            };
            let streamed = self.streamed_columns.map(|_| self.following[0]);
            let consumer_leaves = streamed.map(leaves);
            let consumer = streamed.map(|column| CompactProductCell {
                ops: &column.operations,
                inputs: consumer_leaves.as_ref().unwrap(),
                transposed_left: false,
            });
            let mut next_column = if consumer.is_some() {
                output
            } else {
                destination(&mut b, 0)
            };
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
                    &mut b,
                    operands,
                    shape,
                    &updates,
                    true,
                    &first,
                    consumer.as_ref(),
                );
                b.ins().jump(ready, &[]);
                b.switch_to_block(seeded);
                numeric_product::updated_column::emit(
                    &mut b,
                    operands,
                    shape,
                    &updates,
                    false,
                    &first,
                    consumer.as_ref(),
                );
                b.ins().jump(ready, &[]);
                b.switch_to_block(ready);
            } else {
                numeric_product::updated_column::emit(
                    &mut b,
                    operands,
                    shape,
                    &updates,
                    false,
                    &first,
                    consumer.as_ref(),
                );
            }
            for (index, column) in self
                .following
                .iter()
                .enumerate()
                .skip(usize::from(consumer.is_some()))
            {
                let transposed = column.product == 1;
                let shape = if transposed {
                    [self.shape[1], self.shape[0]]
                } else {
                    self.shape
                };
                let axes = shape.map(|extent| b.ins().iconst(types::I64, extent as i64));
                let inner = shape[1];
                let pitch = (cfg!(target_arch = "aarch64") && !transposed && inner >= 4)
                    .then(|| {
                        i32::try_from(inner * 8)
                            .ok()
                            .filter(|&bytes| bytes <= i32::MAX / 3)
                    })
                    .flatten();
                let inputs = leaves(column);
                let cell = CompactProductCell {
                    ops: &column.operations,
                    inputs: &inputs,
                    transposed_left: transposed,
                };
                let dest = destination(&mut b, index + 1);
                let done = b.create_block();
                numeric_product::emit_column_epilogue(
                    &mut b,
                    updated,
                    next_column,
                    dest,
                    axes,
                    &cell,
                    pitch,
                    done,
                );
                b.switch_to_block(done);
                next_column = dest;
            }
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
        let rows = b.ins().iconst(types::I64, self.result_cells as i64);
        let one = b.ins().iconst(types::I64, 1);
        let output = self.last().source.output.get();
        arrays.source(self.last().source.end as usize);
        let mut result = arrays.allocate(b, rows, layout.ty(output).element()?, false, refused)?;
        arguments.push(result[0]);
        // All input guards dominate these reservations. The final result
        // has no language reference until the synchronous kernel returns.
        let scratch = if self.registered_scratch() {
            let denied = b.create_block();
            b.append_block_param(denied, types::I64);
            b.set_cold_block(denied);
            let cells = b
                .ins()
                .iconst(types::I64, i64::from(self.scratch_bytes / 8));
            let view = arrays.allocate_aligned(
                b,
                cells,
                layout.ty(output).element()?,
                16,
                false,
                denied,
            )?;
            arguments.push(view[0]);
            Some((view[ARRAY_OWNER], denied))
        } else {
            None
        };
        let kernel = if let Some(kernel) = terminal_kernel {
            kernel
        } else {
            self.define_kernel(module, symbol)?
        };
        let kernel = module.declare_func_in_func(kernel, b.func);
        b.ins().call(kernel, &arguments);
        if let Some((owner, _)) = scratch {
            arrays.free_private(b, owner, error);
        }
        result[1] = rows;
        [result[3], result[4]] = [rows, one];
        arrays.retain(b, result[ARRAY_OWNER]);
        arrays::write(words, b, layout.slot(output), &result);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        if let Some((_, denied)) = scratch {
            b.switch_to_block(denied);
            arrays.free_private(b, result[ARRAY_OWNER], error);
            b.ins().jump(ordinary, &[]);
        }
        b.switch_to_block(refused);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry());
        Ok(())
    }
}
