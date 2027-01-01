//! Compact invocation of an existing closed generator with read-only row loans.
//! Its private banks, output staging and scalar capture words are synchronous.
//! Only a completed generator may replace the ordinary collection builder.
use super::*;
use crate::native_artifact::codegen::{control::plan::CodePlan, options::OptimizationOptions};
use crate::native_artifact::program::{
    codegen::numeric_generator,
    prepare::numeric_generators::{
        Region as SourceRegion,
        banks::{Frame, MatrixView},
        paired_rows::{self, Pairing},
        rows, seed_banks,
    },
};
use std::{
    collections::BTreeSet,
    mem::{offset_of, size_of},
};

// One shared stack reservation per compact function. A larger result can
// use its own unpublished heap owner. Move scratch off stack only if the
// frame and row banks still do not fit after removing the staged result.
const MAX_LOCAL_BYTES: usize = 64 * 1024;

struct Offsets {
    scratch: Option<usize>,
    output: Option<usize>,
    scratch_cells: u64,
    captures: usize,
    bytes: usize,
}

impl Offsets {
    fn for_region(plan: &Plan, region: &SourceRegion, scratch_cells: u64) -> Option<Self> {
        let scratch = size_of::<Frame>();
        let bank_cells = usize::try_from(scratch_cells).ok()?;
        let output = scratch.checked_add(bank_cells.checked_mul(8)?)?;
        let cells = usize::try_from(region.extents[0].checked_mul(region.extents[1])?).ok()?;
        let end = output.checked_add(cells.checked_mul(8)?)?;
        let max_capture = region
            .captures
            .iter()
            .copied()
            .filter(|&v| plan.values()[v as usize].scalar_kind().is_some())
            .max()
            .unwrap_or(0);
        let words = (max_capture as usize).checked_add(1)?.checked_mul(8)?;
        let available = MAX_LOCAL_BYTES.checked_sub(words)?;
        let captures = if end <= available {
            end
        } else if output <= available {
            output
        } else {
            scratch
        };
        let bytes = captures.checked_add(words)?;
        (cells > 0 && bank_cells > 0 && bytes <= MAX_LOCAL_BYTES).then_some(Self {
            scratch: (output <= available).then_some(scratch),
            output: (end <= available).then_some(output),
            scratch_cells,
            captures,
            bytes,
        })
    }
}

struct Region {
    selected: usize,
    offsets: Offsets,
    canonical: Variable,
    row_sites: Vec<serde_json::Value>,
    pairing: Option<Pairing>,
}
pub(super) struct Generators {
    regions: BTreeMap<u32, Region>,
    slot: Option<StackSlot>,
}

impl Generators {
    pub(super) fn derive(
        b: &mut FunctionBuilder<'_>,
        prepared: &PreparedNativeProgram,
        zero: Value,
        serial: bool,
        owns_iteration: impl Fn(usize) -> bool,
        owns_collection: impl Fn(usize) -> bool,
    ) -> Self {
        let plan = prepared.plan();
        let facts = plan.facts();
        let mut regions = BTreeMap::new();
        let mut bytes = 0;
        if serial && prepared.metadata().parallel.regions.is_empty() {
            for (selected, group) in prepared
                .metadata()
                .numeric_generators
                .compact_candidates()
                .enumerate()
            {
                let source = group.region;
                if !owns_collection(source.collection as usize)
                    || group
                        .banks
                        .loops
                        .iter()
                        .any(|&id| !owns_iteration(id as usize))
                    || source
                        .maps
                        .iter()
                        .any(|map| !owns_collection(map.region.collection as usize))
                {
                    continue;
                }
                // Both consumers must accept exactly the same nonescaping,
                // contiguous row. The shared proof checks all reads and uses,
                // dominance, the fixed bounds, and the whole compact source CFG.
                let mut reads = BTreeSet::new();
                let mut repeated = false;
                let mut row_sites = Vec::new();
                for (map, bridge) in source.maps.iter().zip(&source.map_bridges) {
                    if let Some(row) = rows::prove(&facts, source, group.banks, map, bridge) {
                        repeated |=
                            !reads.insert((row.matrix, row.columns, row.first_column, map.count));
                        row_sites.push(serde_json::json!({
                            "entry": map.entry, "matrix_value": row.matrix,
                            "first_column_zero_based": row.first_column, "matrix_columns": row.columns,
                            "cells_per_row": map.count, "map_output_value": map.output,
                        }));
                    }
                }
                let paired =
                    paired_rows::prove(prepared, source, group.banks).and_then(|pairing| {
                        let offsets = Offsets::for_region(plan, source, pairing.scratch_cells)?;
                        Some((offsets, Some(pairing)))
                    });
                let Some((offsets, pairing)) = paired.or_else(|| {
                    repeated
                        .then(|| Offsets::for_region(plan, source, group.banks.elements))
                        .flatten()
                        .map(|offsets| (offsets, None))
                }) else {
                    continue;
                };
                bytes = bytes.max(offsets.bytes);
                regions.insert(
                    source.collection,
                    Region {
                        selected,
                        offsets,
                        canonical: variable(b, zero),
                        row_sites,
                        pairing,
                    },
                );
            }
        }
        let slot = (bytes != 0).then(|| {
            b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                bytes as u32,
                3,
            ))
        });
        Self { regions, slot }
    }

    pub(super) fn canonical(&self, collection: u32) -> Option<Variable> {
        Some(self.regions.get(&collection)?.canonical)
    }

    pub(super) fn summary(&self, prepared: &PreparedNativeProgram) -> Vec<serde_json::Value> {
        self.regions
            .values()
            .map(|row| {
                let group = prepared.metadata().numeric_generators.compact_candidates().nth(row.selected).expect("proved generator candidate");
                let seeds = seed_banks::derive(prepared, group.region, group.banks, true);
                let mut summary = serde_json::json!({"header":group.region.header,"exit":group.region.exit,
                "borrowed_row_maps":row.row_sites,"source_children":group.banks.children,
                "reused_seed_banks":seeds.reused,"overwritten_seed_maps":seeds.overwritten,
                "source_sites":group.region.sites,"scratch_cells":row.offsets.scratch_cells,
                "private_extent_bytes":row.offsets.bytes,"destination_shape":group.region.extents});
                if let Some(bound) = group.wide_replay {
                    summary["managed_replay_bound"] = bound.to_string().into();
                }
                if row.offsets.output.is_none() {
                    summary["private_output_owner"] = true.into();
                    summary["private_scratch_owner"] = row.offsets.scratch.is_none().into();
                }
                if let Some(pairing) = &row.pairing {
                    summary["paired_rows"] = serde_json::json!({
                        "source_rows":group.region.count, "paired_groups":group.region.count/2,
                        "one_row_tail":group.region.count%2, "proof":pairing,
                    });
                }
                summary
            })
            .collect()
    }

    pub(super) fn emit<M: Module>(
        &self,
        module: &mut M,
        collections: &Collections,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        prepared: &PreparedNativeProgram,
        iteration: u32,
        cursor: &Cursor,
        exit: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let plan = prepared.plan();
        let Loop::Collection(source) = &plan.iterations()[iteration as usize] else {
            return Ok(());
        };
        let Some(row) = self.regions.get(&source.collection()) else {
            return Ok(());
        };
        let group = prepared
            .metadata()
            .numeric_generators
            .compact_candidates()
            .nth(row.selected)
            .expect("proved generator candidate");
        let region = group.region;
        if iteration != region.iteration {
            return Ok(());
        }
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        let ordinary = b.create_block();
        let require = |b: &mut FunctionBuilder<'_>, valid| {
            let next = b.create_block();
            b.ins().brif(valid, next, &[], ordinary, &[]);
            b.switch_to_block(next);
        };
        let existing = collections.view(b, region.collection);
        for current in [
            b.use_var(cursor.index),
            existing[1],
            existing[2],
            existing[5],
        ] {
            let fresh = b.ins().icmp_imm(IntCC::Equal, current, 0);
            require(b, fresh);
        }
        for (actual, expected) in [(cursor.start, region.start), (cursor.count, region.count)] {
            let current = b.use_var(actual);
            let same = b.ins().icmp_imm(IntCC::Equal, current, expected as i64);
            require(b, same);
        }
        // Outstanding source operations after this generator can still allocate.
        // With append-only bounded storage their first failing source origin
        // depends on how many earlier allocations succeeded. Keep that order
        // until a funding proof covers the entire remaining computation.
        let bounded =
            arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
        let bounded = module.declare_func_in_func(bounded, b.func);
        let call = b.ins().call(bounded, &[arrays.heap]);
        let ordered = b.inst_results(call)[0];
        let automatic = b.ins().icmp_imm(IntCC::Equal, ordered, 0);
        require(b, automatic);
        let frame = b
            .ins()
            .stack_addr(types::I64, self.slot.expect("prepared row frame"), 0);
        let local_scratch = row
            .offsets
            .scratch
            .map(|at| b.ins().iadd_imm(frame, at as i64));
        let local_output = row
            .offsets
            .output
            .map(|at| b.ins().iadd_imm(frame, at as i64));
        let locals = b.ins().iadd_imm(frame, row.offsets.captures as i64);
        let count = region.extents[0] * region.extents[1];
        let elements = b.ins().iconst(types::I64, count as i64);
        let bank_count = b.ins().iconst(types::I64, row.offsets.scratch_cells as i64);
        let visits = b.ins().iconst(types::I64, region.count as i64);
        for (at, value) in [
            (offset_of!(Frame, output), local_output),
            (offset_of!(Frame, output_elements), Some(elements)),
            (offset_of!(Frame, scratch), local_scratch),
            (offset_of!(Frame, scratch_elements), Some(bank_count)),
            (offset_of!(Frame, epoch), Some(one)),
            (offset_of!(Frame, issued), Some(one)),
            (offset_of!(Frame, completed), Some(zero)),
            (offset_of!(Frame, source_count), Some(visits)),
        ] {
            if let Some(value) = value {
                b.ins().store(MemFlags::new(), value, frame, at as i32);
            }
        }
        for i in 0..group.banks.loops.len() {
            b.ins().store(
                MemFlags::new(),
                zero,
                frame,
                (offset_of!(Frame, traversals) + i * 8) as i32,
            );
        }
        for (i, input) in group.banks.inputs.iter().enumerate() {
            let base = layout.slot(input.value);
            let count = words.read(b, base + 1);
            let capacity = words.read(b, base + 2);
            let fits = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, count, capacity);
            require(b, fits);
            let start = offset_of!(Frame, inputs) + i * size_of::<MatrixView>();
            for (from, field) in [
                (0, offset_of!(MatrixView, input)),
                (1, offset_of!(MatrixView, count)),
                (3, offset_of!(MatrixView, rows)),
                (4, offset_of!(MatrixView, columns)),
            ] {
                let value = words.read(b, base + from);
                b.ins()
                    .store(MemFlags::new(), value, frame, (start + field) as i32);
            }
        }
        for &v in &region.captures {
            if plan.values()[v as usize].scalar_kind().is_some() {
                let value = words.read(b, layout.slot(v));
                b.ins()
                    .store(MemFlags::new(), value, locals, (v * 8) as i32);
            }
        }
        // No preflight check below may branch directly to the ordinary
        // source while we still own an unpublished reservation.
        let element = layout.ty(region.output).element()?;
        let denial = |b: &mut FunctionBuilder<'_>| {
            let block = b.create_block();
            b.append_block_param(block, types::I64);
            block
        };
        let mut denied = None;
        let mut result_owner = None;
        let mut scratch_owner = None;
        let mut decline = ordinary;
        let staged = if let Some(address) = local_output {
            address
        } else {
            let refused = denial(b);
            denied = Some(refused);
            let result = arrays.allocate(b, elements, element, false, refused)?;
            let address = result[0];
            b.ins().store(
                MemFlags::new(),
                address,
                frame,
                offset_of!(Frame, output) as i32,
            );
            result_owner = Some(result);
            decline = b.create_block();
            address
        };
        let scratch = if let Some(address) = local_scratch {
            address
        } else {
            let refused = denial(b);
            let bank = arrays.allocate(b, bank_count, element, false, refused)?;
            scratch_owner = Some((bank[5], refused));
            b.ins().store(
                MemFlags::new(),
                bank[0],
                frame,
                offset_of!(Frame, scratch) as i32,
            );
            bank[0]
        };
        // The paired proof admits only borrowed input reads and private
        // buffers initialized cell by cell before consumption. Its child
        // carriers use the completely overwritten seed banks.
        if row.pairing.is_none() {
            let clear = b.create_block();
            b.append_block_param(clear, types::I64);
            let ready = b.create_block();
            b.ins().jump(clear, &[zero.into()]);
            b.switch_to_block(clear);
            let i = b.block_params(clear)[0];
            let offset = b.ins().ishl_imm(i, 3);
            let dest = b.ins().iadd(scratch, offset);
            b.ins().store(MemFlags::new(), zero, dest, 0);
            let next = b.ins().iadd_imm(i, 1);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, bank_count);
            b.ins().brif(more, clear, &[next.into()], ready, &[]);
            b.switch_to_block(ready);
        }
        let complete = b.create_block();
        let miss = b.create_block();
        b.append_block_param(miss, types::I64);
        numeric_generator::emit(
            b,
            OptimizationOptions::default(),
            CodePlan::Program(prepared),
            region,
            group.banks,
            row.pairing.as_ref(),
            frame,
            locals,
            complete,
            miss,
            decline,
        )?;
        b.switch_to_block(miss);
        b.ins().jump(decline, &[]);
        if let Some(output) = &result_owner {
            // Allocation registers a private owner with zero value references.
            // Only collections.replace below retains a completed value.
            b.switch_to_block(decline);
            if let Some((owner, refused)) = scratch_owner {
                arrays.free_private(b, owner, error);
                b.ins().jump(refused, &[zero.into()]);
                b.switch_to_block(refused);
            }
            arrays.free_private(b, output[5], error);
            b.ins().jump(ordinary, &[]);
        }
        b.switch_to_block(complete);
        // A local result still needs a final owner and a copy. An owned
        // result is already complete, so only its temporary banks retire.
        let denied = denied.unwrap_or_else(|| denial(b));
        let mut output = if let Some(output) = result_owner {
            if let Some((owner, _)) = scratch_owner {
                arrays.free_private(b, owner, error);
            }
            output
        } else {
            let output = arrays.allocate(b, elements, element, false, denied)?;
            let bytes = b.ins().ishl_imm(elements, 3);
            arrays.copy(b, output[0], staged, bytes);
            output
        };
        arrays.work(b, arrays::work_events::CELLS, |_| elements);
        output[1] = elements;
        output[3] = b.ins().iconst(types::I64, region.extents[0] as i64);
        output[4] = b.ins().iconst(types::I64, region.extents[1] as i64);
        collections.replace(b, arrays, region.collection, &output, error);
        arrays.work(b, arrays::work_events::PHASE, |_| one);
        b.def_var(row.canonical, one);
        b.def_var(cursor.index, visits);
        b.ins().jump(exit, &[]);
        b.switch_to_block(denied);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }
}
