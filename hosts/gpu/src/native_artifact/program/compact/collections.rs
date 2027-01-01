//! Native collection builders and fresh selected range cursors. Checked
//! whole-collection emitters fill private backing from the same Plan. The
//! shared source CFG remains available for ordinary execution and replay.
#[path = "generator_rows.rs"]
mod generator_rows;
#[path = "diagonal_overwrite.rs"]
mod diagonal_overwrite;
#[path = "linear_map_body.rs"]
pub(super) mod linear_map_body;
#[path = "rectangular_literals.rs"]
mod rectangular_literals;

use rectangular_literals::RectangularLiteral;
use super::numeric_matrices::range_tail::{grid_fusion::Fusion, Tail, expansion::ExpansionChain, pipeline::Pipeline};

use super::{
    arrays::{self, Arrays, CheckedAppend, CollectionCapacity},
    constants::Initial,
    flow::Flow,
    checked_maps,
    layout::{ARRAY_OWNER, Layout, LayoutKind, Type, fixed_input_shape},
    owner_flow::OwnerFlow,
    packed,
    word_collections::Kernel,
};
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::{
    codegen::{
        copy_diagonal_rows,
        numeric_phase_reductions::{
            CompactMapInput, CompactMapOutput, CompactMapWork, MapSquares, SelectedRow, emit_compact_map,
        },
        numeric_transpose,
    },
    prepare::{
        PreparedNativeProgram, collection_progress::range_maximum,
        numeric_maps::{MatrixRead, RectangleBounds, Region, dots::{RowSelection, row_major_reindex}},
        numeric_phase::masks::Mask,
    },
};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, guard},
};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{
    Block, Inst, InstBuilder, MemFlags, StackSlot, StackSlotData, StackSlotKind, Value, types,
};
use cranelift_frontend::{FunctionBuilder, Variable};
use cranelift_module::Module;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as P, NativeCollectionResult as ResultKind,
    NativeProgramReadRole as Read, NativeCollectionSource as Source, NativeControlLoop as Loop, NativeIterationAction as Action,
    NativeIterationTerminator as Terminator, NativeMatchTerminator as Branch,
    NativeProgramArtifactPlan as Plan, NativeScalarKind,
    NativeUniformWordCollection,
};
use mech_engine::{ComprehensionKind, MatrixBlockRows};
use std::collections::BTreeMap;
const INVALID: u64 = 0x19403;
// Preserve the checked source range's representation bound even when the
// native cursor keeps only its endpoints.
pub(super) const MAX_RANGE_LENGTH: u64 =
    (isize::MAX as usize / std::mem::size_of::<mech_core::snapshot::ValueDataDraft>() - 2) as u64;
// This single non-escaping slot is reused by all eligible synchronous maps
// in the function. Keep large maps on the usual heap-backed result path.
const MAX_MASKED_MAP_SCRATCH_BYTES: u32 = 16 * 1024;

pub(super) fn one_based_end(
    plan: &Plan,
    generator: &mech_engine::native_artifact::NativeCollectionLoop,
) -> Option<u32> {
    let Source::U64Range(range) = generator.source() else {
        return None;
    };
    let [first, last] = range.operands();
    if range.template().primitive() != P::RangeInclusive
        || !plan.constants().iter().any(|c| {
            c.value() == *first && matches!(c.constant().data(), mech_core::ValueData::U64(1))
        })
    {
        return None;
    }
    Some(last.get())
}

#[derive(Clone)]
struct MaskedReuse {
    source: usize,
    bytes: u32,
    // Whole-map scratch can serve the general checked DAG. Row scratch
    // belongs exclusively to a proved single-row kernel.
    staged_row: Option<std::sync::Arc<SelectedRow>>,
}

impl MaskedReuse {
    fn derive(
        plan: &Plan,
        layout: &Layout,
        owners: &OwnerFlow,
        region: &Region,
        mask: &Mask,
    ) -> Option<Self> {
        let Loop::Collection(generator) = &plan.iterations()[region.iteration as usize] else {
            return None;
        };
        let source = layout.slot(region.matrices[mask.base()].value);
        let owner = source + ARRAY_OWNER;
        if !owners.live_at_entry(generator.header() as usize, owner)
            || owners.live_at_entry(generator.exit() as usize, owner)
        {
            return None;
        }
        let bytes = u32::try_from(mask.columns().checked_mul(8)?).ok()?;
        if bytes > MAX_MASKED_MAP_SCRATCH_BYTES {
            return None;
        }
        let full = mask.rows().checked_mul(u64::from(bytes))?;
        if full <= u64::from(MAX_MASKED_MAP_SCRATCH_BYTES) {
            return Some(Self { source, bytes: full as u32, staged_row: None });
        }
        let row = SelectedRow::derive(plan, region, mask)?;
        Some(Self { source, bytes, staged_row: Some(std::sync::Arc::new(row)) })
    }
}

struct OwnedMapInput {
    slot: usize,
    producer: u32,
    is_product: bool,
}

/// The original numeric operation owns the whole row-major result, and the
/// map is its sole consumer. Borrowed inputs and escaping aliases stay live.
fn owned_map_input(
    plan: &Plan, layout: &Layout, owners: &OwnerFlow, region: &Region, read: &MatrixRead,
) -> Option<OwnedMapInput> {
    let matrix = region.matrices.get(read.matrix)?;
    let slot = layout.slot(matrix.value);
    let owner = slot + ARRAY_OWNER;
    if !owners.live_at_entry(region.header as usize, owner)
        || owners.live_at_entry(region.exit as usize, owner)
    {
        return None;
    }
    let facts = plan.facts();
    let local = super::numeric_matrices::local_matrix(&facts, matrix.value, read.site)?;
    if !facts.strictly_dominates(local.producer, region.header).ok()? {
        return None;
    }
    Some(OwnedMapInput {
        slot, producer: local.producer, is_product: local.unchecked_product,
    })
}

#[derive(Clone, Copy)]
struct RowReuse {
    selection: RowSelection,
    keep: usize,
    source: usize,
}

impl RowReuse {
    fn derive(plan: &Plan, layout: &Layout, owners: &OwnerFlow, region: &Region) -> Option<Self> {
        let selection = RowSelection::derive(plan, region)?;
        [selection.prefix, selection.suffix].into_iter().enumerate().find_map(|(keep, matrix)| {
            let read = region.reads.iter().find(|read| read.matrix == matrix)?;
            let source = owned_map_input(plan, layout, owners, region, read)?.slot;
            Some(Self { selection, keep, source })
        })
    }

    fn emit<M: Module>(
        &self, module: &mut M, b: &mut FunctionBuilder<'_>, words: &Words, arrays: &Arrays,
        views: &[[Value; 4]], starts: [Value; 2], [columns, rows]: [Value; 2],
        cells: Value, bytes: Value, miss: Block,
    ) -> Result<[Value; 6], NativeCompileError> {
        let require = |b: &mut FunctionBuilder<'_>, valid| {
            let next = b.create_block();
            b.ins().brif(valid, next, &[], miss, &[]);
            b.switch_to_block(next);
        };
        for start in starts {
            let one_based = b.ins().icmp_imm(IntCC::Equal, start, 1);
            require(b, one_based);
        }
        let target = [0, 1, 2, 3, 4, 5].map(|lane| words.read(b, self.source + lane));
        let output = target[0];
        let (output_end, overflow) = b.ins().uadd_overflow(output, bytes);
        let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, valid);
        let mut inputs = [None; 2];
        let matrices = [self.selection.prefix, self.selection.suffix];
        for (arm, matrix) in matrices.into_iter().enumerate() {
            let [input, length, input_rows, input_columns] = views[matrix];
            for (actual, expected) in [(length, cells), (input_rows, rows), (input_columns, columns)] {
                let valid = b.ins().icmp(IntCC::Equal, actual, expected);
                require(b, valid);
            }
            if arm != self.keep {
                let (input_end, overflow) = b.ins().uadd_overflow(input, bytes);
                let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                let live = b.ins().icmp_imm(IntCC::NotEqual, input, 0);
                let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, input_end, output);
                let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, output_end, input);
                let disjoint = b.ins().bor(before, after);
                let span = b.ins().band(fits, live);
                let valid = b.ins().band(disjoint, span);
                require(b, valid);
                inputs[arm] = Some(input);
            }
        }
        let unique = arrays::declare_import(module, "mech_compact_exclusive_f64", 4, 1)?;
        let unique = module.declare_func_in_func(unique, b.func);
        let call = b.ins().call(unique, &[arrays.heap, target[5], output, cells]);
        let private = b.inst_results(call)[0];
        require(b, private);
        copy_diagonal_rows(b, &self.selection, inputs, [columns, rows], cells, output);
        arrays.work(b, arrays::work_events::CELLS, |b| {
            let short = b.ins().umin(rows, columns);
            let delta = if self.selection.includes_diagonal { 1 } else { -1 };
            let endpoint = b.ins().iadd_imm(short, delta);
            let sum = b.ins().imul(short, endpoint);
            let triangle = b.ins().ushr_imm(sum, 1);
            let extra_rows = b.ins().isub(rows, short);
            let extra = b.ins().imul(extra_rows, columns);
            let prefix = b.ins().iadd(triangle, extra);
            if self.keep == 0 { b.ins().isub(cells, prefix) } else { prefix }
        });
        Ok(target)
    }
}

#[derive(Clone, Copy)]
enum RectangleRows {
    Fixed(u64),
    Current { operands: [u32; 2], inclusive: bool },
}

#[derive(Clone, Copy)]
struct BorrowedReshape {
    source: usize,
    input_shape: [u64; 2],
    output_columns: u64,
}

impl BorrowedReshape {
    fn derive(plan: &Plan, layout: &Layout, region: &Region, rows: u64) -> Option<Self> {
        let [matrix] = region.matrices.as_slice() else { return None; };
        let Loop::Collection(generator) = &plan.iterations()[region.iteration as usize] else {
            return None;
        };
        let end = one_based_end(plan, generator)?;
        let columns = plan.constants().iter().find_map(|constant| {
            match constant.constant().data() {
                mech_core::ValueData::U64(value) if constant.value().get() == end => Some(*value),
                _ => None,
            }
        })?;
        let input_shape = fixed_input_shape(plan, matrix.value)?;
        let cells = rows.checked_mul(columns)?;
        if cells == 0 || cells > isize::MAX as u64 / 8
            || input_shape[0].checked_mul(input_shape[1])? != cells
        {
            return None;
        }
        let collection = plan.collections().get(region.collection as usize)?;
        let output = collection.output();
        let facts = plan.facts();
        let [Read::Action(consumer)] = facts.read_roles(output).ok()? else { return None; };
        let finish = collection.finish();
        let exit = &plan.blocks()[region.exit as usize];
        if region.exit != finish
            && (!matches!(exit.action(), Action::Scalar(mech_engine::native_artifact::NativeMatchAction::None))
                || exit.terminator() != Terminator::Scalar(Branch::Jump(finish)))
        {
            return None;
        }
        if plan.blocks()[finish as usize].terminator() != Terminator::Scalar(Branch::Jump(*consumer))
            || !matches!(
                plan.blocks()[*consumer as usize].action(),
                Action::LibraryCall { template, .. } if template.f64_matrix_product()
            )
        {
            return None;
        }
        row_major_reindex(plan, region, input_shape[1], [rows, columns])?;
        Some(Self {
            source: layout.slot(matrix.value),
            input_shape,
            output_columns: columns,
        })
    }
}

#[derive(Clone)]
struct RectangularMap {
    rows: RectangleRows,
    row_major: Variable,
    squares: Option<MapSquares>,
    square_packet: Option<StackSlot>,
    mask: Option<Mask>,
    reuse: Option<MaskedReuse>,
    row_reuse: Option<RowReuse>,
    literals: Option<RectangularLiteral>,
    reshape: Option<BorrowedReshape>,
}
pub(super) struct FirstRectangle {
    pub initialize: usize,
    pub header: usize,
    pub exit: usize,
    pub repeated_source_order_query: bool,
}

#[derive(Clone)]
struct Cursor {
    start: Variable,
    count: Variable,
    index: Variable,
}
#[path = "collection_capacity.rs"]
mod capacity;
#[path = "collection_groups.rs"]
mod groups;

pub(super) struct CheckedCollectionPush<'a> {
    pub scope: Option<u32>,
    pub append: CheckedAppend<'a>,
    pub owners: &'a mut Vec<super::checked_entry::production_owner_access::OwnerAccess<Value>>,
    pub retirements: &'a mut Vec<super::checked_entry::production_retirement::Retirement<Value>>,
}

pub(super) struct CheckedCollectionRead<'a> {
    pub site: usize,
    pub sites: &'a super::checked_entry::provenance::LoopSites,
    pub prepared: &'a PreparedNativeProgram,
    pub reads: &'a mut Vec<super::checked_entry::resources::PhaseAccessAnchor>,
}

pub(super) struct Collections {
    builders: Vec<Vec<Variable>>,
    cursors: Vec<Option<Cursor>>,
    rows_set: Vec<Option<Variable>>,
    dense_scalar_cursors: Vec<Option<u32>>,
    rectangles: Vec<Option<RectangularMap>>,
    diagonal_overwrites: BTreeMap<u32, diagonal_overwrite::Overwrite>,
    masked_scratch: Option<StackSlot>,
    rectangle_source_order: Option<Value>,
    linear_maps: Vec<u32>,
    large_maps: Vec<Region>,
    linear_packet: Option<StackSlot>,
    repeated_input: std::cell::Cell<Option<(u32, StackSlot)>>,
    generators: generator_rows::Generators,
    uniform_f64: Vec<NativeUniformWordCollection>,
    range_counts: Vec<Option<Variable>>,
}
fn variable(b: &mut FunctionBuilder<'_>, zero: Value) -> Variable {
    let v = b.declare_var(types::I64);
    b.def_var(v, zero);
    v
}
fn transpose_block(
    b: &mut FunctionBuilder<'_>,
    input: Value,
    output: Value,
    count: Value,
    output_columns: Value,
    input_columns: Value,
    element: &Type,
    done: Block,
) -> Result<(), NativeCompileError> {
    let stride = element.packed_bytes.expect("compact collection element stride") as i64;
    numeric_transpose::emit_cells(b, count, output_columns, input_columns, done, |b, from, to| {
        let from = b.ins().imul_imm(from, stride);
        let from = b.ins().iadd(input, from);
        let to = b.ins().imul_imm(to, stride);
        let to = b.ins().iadd(output, to);
        let cell = packed::load(b, from, element)?;
        packed::store(b, to, element, &cell)
    })
}

fn needs_transpose(b: &mut FunctionBuilder<'_>, rows: Value, columns: Value) -> Value {
    let rows = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, rows, 1);
    let columns = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, columns, 1);
    b.ins().band(rows, columns)
}

fn complete_f64_span(b: &mut FunctionBuilder<'_>, input: Value, bytes: Value) -> Value {
    let present = b.ins().icmp_imm(IntCC::NotEqual, input, 0);
    let low = b.ins().band_imm(input, 7);
    let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
    let (_, overflow) = b.ins().uadd_overflow(input, bytes);
    let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    let span = b.ins().band(present, aligned);
    b.ins().band(span, fits)
}

fn checked_map_inputs(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    layout: &Layout,
    region: &Region,
    ordinary: Block,
) -> (Vec<[Value; 4]>, BTreeMap<u32, Value>) {
    let views = region.matrices.iter().map(|matrix| {
        let home = layout.slot(matrix.value);
        let [data, length, capacity, rows, columns] =
            [0, 1, 2, 3, 4].map(|lane| words.read(b, home + lane));
        let valid = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
        let check = b.create_block();
        b.ins().brif(valid, check, &[], ordinary, &[]);
        b.switch_to_block(check);
        [data, length, rows, columns]
    }).collect();
    let captures = region.captures.iter()
        .map(|&value| (value, words.read(b, layout.slot(value))))
        .collect();
    (views, captures)
}

impl Collections {
    pub fn new(
        b: &mut FunctionBuilder<'_>,
        prepared: &PreparedNativeProgram,
        layout: &Layout,
        owners: Option<&OwnerFlow>,
        zero: Value,
        owns_specialized_map: impl Fn(usize) -> bool,
    ) -> Result<Self, NativeCompileError> {
        let mut collections = Self::new_scoped(
            b, prepared, layout, owners, zero, |_| true, |_| true, owns_specialized_map,
        )?;
        if let Some(owners) = owners {
            collections.diagonal_overwrites = prepared
                .metadata()
                .numeric_maps
                .regions
                .iter()
                .filter_map(|region| {
                    diagonal_overwrite::Overwrite::derive(b, prepared.plan(), layout, owners, region, zero)
                        .map(|overwrite| (region.collection, overwrite))
                })
                .collect();
        }
        Ok(collections)
    }
    /// Each physical unit owns complete cursor/builder scopes. Unowned scopes
    /// receive no SSA variables, while canonical resource IDs remain stable.
    pub(super) fn new_scoped(
        b: &mut FunctionBuilder<'_>,
        prepared: &PreparedNativeProgram,
        layout: &Layout,
        owners: Option<&OwnerFlow>,
        zero: Value,
        owns_iteration: impl Fn(usize) -> bool,
        owns_collection: impl Fn(usize) -> bool,
        owns_specialized_map: impl Fn(usize) -> bool,
    ) -> Result<Self, NativeCompileError> {
        let plan = prepared.plan();
        for definition in plan.collections() {
            if definition.generators().is_empty()
                || (definition.kind() == ComprehensionKind::MatrixPreserveShape
                    && definition.generators().len() != 1)
                || !matches!(definition.result(), ResultKind::Materialized)
                || !matches!(
                    definition.kind(),
                    ComprehensionKind::Matrix
                        | ComprehensionKind::MatrixPreserveShape
                        | ComprehensionKind::MatrixHorizontalBlocks { .. }
                )
            {
                return Err(backend(
                    "compact collections require one actual numeric matrix generator",
                ));
            }
        }
        let builders = plan
            .collections()
            .iter()
            .enumerate()
            .map(|(id, _)| {
                (0..if owns_collection(id) { 6 } else { 0 })
                    .map(|_| variable(b, zero))
                    .collect()
            })
            .collect();
        let cursors: Vec<_> = plan
            .iterations()
            .iter()
            .enumerate()
            .map(|(id, i)| {
                if owns_iteration(id) && matches!(i, Loop::Collection(_)) {
                    Some(Cursor {
                        start: variable(b, zero),
                        count: variable(b, zero),
                        index: variable(b, zero),
                    })
                } else {
                    None
                }
            })
            .collect();
        let rows_set = plan
            .collections()
            .iter()
            .enumerate()
            .map(|(id, _)| owns_collection(id).then(|| variable(b, zero)))
            .collect();
        let facts = plan.facts();
        let dense_scalar_cursors = plan.collections().iter().enumerate().map(|(id, definition)| {
            if !owns_collection(id)
                || !matches!(definition.kind(), ComprehensionKind::Matrix | ComprehensionKind::MatrixPreserveShape)
            {
                return None;
            }
            let [iteration] = definition.generators() else { return None };
            let Loop::Collection(cursor) = plan.iterations().get(*iteration as usize)? else {
                return None;
            };
            let push = plan.blocks().get(definition.push() as usize)?;
            // The one yield is local to this source cursor, reaches the latch
            // on every completed binding, and jumps directly to that latch.
            (owns_iteration(*iteration as usize)
                && cursor.collection() as usize == id
                && push.iteration() == Some(*iteration)
                && push.terminator() == Terminator::Scalar(Branch::Jump(cursor.latch()))
                && facts.strictly_dominates(definition.push(), cursor.latch()).ok()?)
                .then_some(*iteration)
        }).collect();
        let mut rectangles = vec![None; plan.collections().len()];
        for region in &prepared.metadata().numeric_maps.regions {
            let Some(rectangle) = &region.rectangle else {
                continue;
            };
            let rows = match rectangle.bounds {
                RectangleBounds::Fixed { rows, .. } if rows <= MAX_RANGE_LENGTH => {
                    RectangleRows::Fixed(rows)
                }
                RectangleBounds::Current { operands } if owners.is_some() => {
                    let Loop::Collection(inner) = &plan.iterations()[rectangle.inner_iteration as usize] else {
                        continue;
                    };
                    let Source::U64Range(range) = inner.source() else {
                        continue;
                    };
                    let inclusive = match range.template().primitive() {
                        P::RangeExclusive => false,
                        P::RangeInclusive => true,
                        _ => continue,
                    };
                    RectangleRows::Current { operands, inclusive }
                }
                _ => continue,
            };
            if region.range
                && region.nested.is_empty()
                && region.reduction.is_none()
                && plan.values()[region.result as usize].scalar_kind() == Some(NativeScalarKind::F64)
                && owns_iteration(region.iteration as usize)
                && owns_iteration(rectangle.inner_iteration as usize)
                && owns_collection(region.collection as usize)
                && owns_collection(rectangle.inner_collection as usize)
            {
                let mask = Mask::derive_compact_rectangle(plan, region);
                let reuse = owners.zip(mask.as_ref()).and_then(|(owners, mask)| {
                    MaskedReuse::derive(plan, layout, owners, region, mask)
                });
                let row_reuse = owners.and_then(|owners| RowReuse::derive(plan, layout, owners, region));
                let literals = if mask.is_none() && row_reuse.is_none() {
                    RectangularLiteral::derive(plan, region)
                } else {
                    None
                };
                let reshape = match rows {
                    RectangleRows::Fixed(rows) if owners.is_some()
                        && mask.is_none() && row_reuse.is_none() && literals.is_none() =>
                    {
                        BorrowedReshape::derive(plan, layout, region, rows)
                    }
                    _ => None,
                };
                rectangles[region.collection as usize] = Some(RectangularMap {
                    rows,
                    row_major: variable(b, zero),
                    squares: None,
                    square_packet: None,
                    mask,
                    reuse,
                    row_reuse,
                    literals,
                    reshape,
                });
            }
        }
        let masked_scratch = rectangles
            .iter()
            .flatten()
            .filter_map(|rectangle| rectangle.reuse.as_ref().map(|reuse| reuse.bytes))
            .max()
            .map(|bytes| {
                b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3))
            });
        let uniform_f64: Vec<_> = facts.uniform_f64_collections().into_iter()
            .filter(|proof| owns_iteration(proof.iteration() as usize) && owns_collection(proof.collection() as usize))
            .collect();
        let mut large_maps = prepared.metadata().numeric_maps.large_ranges(&facts).map_err(backend)?;
        large_maps.retain(|region| linear_map_body::has_runs(plan, region));
        let linear_regions = prepared.metadata().numeric_maps.regions.iter().chain(&large_maps)
            .filter(|region| {
                region.rectangle.is_none()
                    && region.reduction.is_none()
                    && owns_iteration(region.iteration as usize)
                    && owns_collection(region.collection as usize)
                    && !owns_specialized_map(region.header as usize)
                    // The leaf writes the full-width scalar word into private
                    // storage and replays checked failures through the source.
                    && matches!(
                        plan.values()[region.result as usize].scalar_kind(),
                        Some(NativeScalarKind::F64 | NativeScalarKind::I64 | NativeScalarKind::U64)
                    )
                    && !prepared.metadata().word_collections.iter().any(|proof| proof.iteration == region.iteration)
                    && !uniform_f64.iter().any(|proof| proof.iteration() == region.iteration)
            });
        let linear_maps = linear_regions.clone().map(|region| region.iteration).collect();
        // The outlined calls finish before the next collection can bind this
        // packet. Its captures never escape or alias the private result.
        let linear_packet = linear_regions.map(linear_map_body::binding_words).max().map(|words| {
            b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot, (words.max(1) * 8) as u32, 3,
            ))
        });
        let generators = generator_rows::Generators::derive(
            b, prepared, zero, owners.is_some(), &owns_iteration, &owns_collection,
        );
        let range_counts = plan.collections().iter().enumerate().map(|(id, _)| {
            if !owns_collection(id) {
                return None;
            }
            let generator = capacity::dense_range(&facts, id as u32)?;
            Some(cursors[generator as usize].as_ref()?.count)
        }).collect();
        Ok(Self {
            range_counts,
            generators,
            builders,
            cursors,
            rows_set,
            dense_scalar_cursors,
            rectangles,
            diagonal_overwrites: BTreeMap::new(),
            masked_scratch,
            rectangle_source_order: None,
            linear_maps,
            large_maps,
            linear_packet,
            repeated_input: std::cell::Cell::new(None),
            uniform_f64,
        })
    }
    /// Reserve SSA facts for FP64 views connected to a candidate
    /// periodic read. Connectivity never authorizes skipping a check.
    pub(super) fn track_grid_bounds(
        &self, b: &mut FunctionBuilder<'_>, prepared: &PreparedNativeProgram,
        layout: &Layout, words: &mut Words, owners: &OwnerFlow,
    ) {
        use mech_engine::native_artifact::{NativeMatchAction as Scalar, NativeScalarOp as Op};
        let mut families = std::collections::BTreeSet::new();
        for region in prepared.metadata().numeric_maps.regions.iter().chain(&self.large_maps) {
            if !region.range || !self.linear_maps.contains(&region.iteration)
                || !region.steps.iter().any(|&at| matches!(
                    prepared.plan().blocks()[at as usize].action(),
                    Action::Scalar(Scalar::Primitive { op: Op::U64Rem, .. })
                ))
            {
                continue;
            }
            for m in &region.matrices {
                let ty = layout.ty(m.value);
                if let LayoutKind::Array { element } = &ty.kind
                    && matches!(element.kind, LayoutKind::Scalar { float: true, bytes: 8, .. })
                {
                    families.insert(owners.owner_family(layout.slot(m.value) + ARRAY_OWNER));
                }
            }
        }
        if families.is_empty() {
            return;
        }
        for (&base, ty) in layout.base.iter().zip(&layout.types) {
            if !ty.owners.is_empty() {
                ty.visit_inline(base, &mut |slot, kind| {
                    if let LayoutKind::Array { element } = kind
                        && matches!(element.kind, LayoutKind::Scalar { float: true, bytes: 8, .. })
                        && families.contains(&owners.owner_family(slot + ARRAY_OWNER))
                    {
                        words.track_view_bound(b, slot, super::layout::ARRAY_WORDS);
                    }
                });
            }
        }
    }

    /// Share one bounded block directory across synchronous reads of the
    /// same immutable port. Nothing survives the native entry invocation.
    pub(super) fn bind_repeated_input(
        &mut self, b: &mut FunctionBuilder<'_>, prepared: &PreparedNativeProgram,
        flow: &Flow, zero: Value,
    ) {
        use crate::native_artifact::program::codegen::RangeRuns;
        let plan = prepared.plan();
        let mut uses = BTreeMap::<u32, usize>::new();
        for region in prepared.metadata().numeric_maps.regions.iter().chain(&self.large_maps) {
            if self.linear_maps.contains(&region.iteration)
                && let Some(runs) = RangeRuns::derive(plan, region)
                && let Some((id, _)) = runs.repeated_input()
            {
                *uses.entry(id).or_default() += 1;
            }
        }
        if let Some((id, _)) = uses.into_iter()
            .filter(|&(id, count)| count > 1 && flow.inputs.contains(&id)
                && !flow.defs.iter().any(|v| v.contains(&id)))
            .max_by_key(|&(_, count)| count)
        {
            let slot = b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot, RangeRuns::DIRECTORY_BYTES, 3,
            ));
            // Block zero is its own representative and the safe fallback
            // flag even for a traversal shorter than one block.
            let one = b.ins().iconst(types::I64, 1);
            b.ins().stack_store(one, slot, 0);
            b.ins().stack_store(zero, slot, 8);
            self.repeated_input.set(Some((id, slot)));
        }
    }
    /// Grid fusion is proved during code generation. If this is the first
    /// repeated read, initialize its directory at entry, before any backedge.
    pub(super) fn bind_grid_input(
        &self, b: &mut FunctionBuilder<'_>, fusion: &Fusion, flow: &Flow,
    ) {
        use crate::native_artifact::program::codegen::RangeRuns;
        use cranelift_codegen::cursor::{Cursor, FuncCursor};
        if self.repeated_input.get().is_some() {
            return;
        }
        let Some(id) = fusion.immutable_peer(flow) else { return };
        let slot = b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot, RangeRuns::DIRECTORY_BYTES, 3,
        ));
        let entry = b.func.layout.entry_block().expect("compact entry");
        let mut cursor = FuncCursor::new(b.func);
        cursor.goto_first_inst(entry);
        let one = cursor.ins().iconst(types::I64, 1);
        let zero = cursor.ins().iconst(types::I64, 0);
        cursor.ins().stack_store(one, slot, 0);
        cursor.ins().stack_store(zero, slot, 8);
        self.repeated_input.set(Some((id, slot)));
    }

    /// The heap's workspace loan cannot change during a compact invocation.
    /// Preserve the queried mode across repeated rectangular evaluations.
    pub(super) fn bind_rectangle_source_order<M: Module>(
        &mut self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
    ) -> Result<(), NativeCompileError> {
        let probe = b.create_block();
        let ready = b.create_block();
        let mode = b.append_block_param(ready, types::I64);
        let ordered = b.ins().iconst(types::I64, 1);
        b.ins().brif(arrays.heap, probe, &[], ready, &[ordered.into()]);
        b.switch_to_block(probe);
        let current = self.read_source_order(module, b, arrays)?;
        b.ins().jump(ready, &[current.into()]);
        b.switch_to_block(ready);
        self.rectangle_source_order = Some(mode);
        Ok(())
    }

    pub(super) fn read_source_order<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
    ) -> Result<Value, NativeCompileError> {
        if let Some(mode) = self.rectangle_source_order {
            return Ok(mode);
        }
        let source_order = arrays::declare_import(
            module, "mech_compact_requires_source_allocations", 1, 1,
        )?;
        let source_order = module.declare_func_in_func(source_order, b.func);
        let call = b.ins().call(source_order, &[arrays.heap]);
        Ok(b.inst_results(call)[0])
    }

    pub(super) fn borrowed_reshape_summary(&self) -> Vec<serde_json::Value> {
        self.rectangles.iter().enumerate().filter_map(|(collection, rectangle)| {
            let rectangle = rectangle.as_ref()?;
            let reshape = rectangle.reshape?;
            let RectangleRows::Fixed(rows) = rectangle.rows else { return None; };
            Some(serde_json::json!({
                "collection": collection, "input_shape": reshape.input_shape,
                "output_shape": [rows, reshape.output_columns],
            }))
        }).collect()
    }

    pub(super) fn row_generator_summary(&self, prepared: &PreparedNativeProgram) -> Vec<serde_json::Value> {
        self.generators.summary(prepared)
    }

    fn cursor(&self, id: u32) -> Result<&Cursor, NativeCompileError> {
        self.cursors[id as usize]
            .as_ref()
            .ok_or_else(|| backend("compact collection cursor is not a source generator"))
    }
    pub(super) fn view(&self, b: &mut FunctionBuilder<'_>, id: u32) -> Vec<Value> {
        self.builders[id as usize]
            .iter()
            .map(|&v| b.use_var(v))
            .collect()
    }
    fn set(&self, b: &mut FunctionBuilder<'_>, id: u32, view: &[Value]) {
        for (&v, &word) in self.builders[id as usize].iter().zip(view) {
            b.def_var(v, word)
        }
    }
    fn replace(
        &self,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
        id: u32,
        view: &[Value],
        error: Block,
    ) {
        self.replace_with_allocation(b, arrays, id, view, error, None);
    }

    fn replace_with_allocation(
        &self,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
        id: u32,
        view: &[Value],
        error: Block,
        allocation: Option<cranelift_codegen::ir::SourceLoc>,
    ) {
        let previous = self.view(b, id)[5];
        if let Some(allocation) = allocation {
            arrays.retain_allocation(b, view[5], allocation);
        } else {
            arrays.retain(b, view[5]);
        }
        self.set(b, id, view);
        arrays.release(b, previous, error);
    }

    pub(super) fn scan_cursor(
        &self,
        b: &mut FunctionBuilder<'_>,
        id: u32,
        range: bool,
    ) -> Option<(Value, Value, Option<Value>)> {
        let cursor = self.cursor(id).ok()?;
        Some((
            b.use_var(cursor.index),
            b.use_var(cursor.count),
            range.then(|| b.use_var(cursor.start)),
        ))
    }

    pub(super) fn commit_scan(
        &self,
        b: &mut FunctionBuilder<'_>,
        iteration: u32,
        collection: u32,
        next: Value,
        view: &[Value],
    ) {
        let cursor = self.cursor(iteration).expect("checked scan cursor");
        b.def_var(cursor.index, next);
        self.set(b, collection, view);
    }

    pub(super) fn parallel_cursor(
        &self,
        b: &mut FunctionBuilder<'_>,
        iteration: u32,
    ) -> Result<(Value, Value), NativeCompileError> {
        let cursor = self.cursor(iteration)?;
        Ok((b.use_var(cursor.index), b.use_var(cursor.count)))
    }
    pub(super) fn install_result(
        &self,
        b: &mut FunctionBuilder<'_>,
        arrays: &Arrays,
        collection: u32,
        iteration: u32,
        view: &[Value],
        count: Value,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        self.replace(b, arrays, collection, view, error);
        let cursor = self.cursor(iteration)?;
        b.def_var(cursor.index, count);
        Ok(())
    }
    pub fn begin_owner(&self, b: &mut FunctionBuilder<'_>, action: &Action) -> Option<Value> {
        let Action::CollectionBegin { collection } = action else { return None };
        Some(self.view(b, *collection)[5])
    }

    pub fn finish_owner(&self, b: &mut FunctionBuilder<'_>, action: &Action) -> Option<Value> {
        let Action::CollectionFinish { collection } = action else { return None };
        let owner = self.view(b, *collection)[5];
        let zero = b.ins().iconst(types::I64, 0);
        b.def_var(self.builders[*collection as usize][5], zero);
        Some(owner)
    }
    pub fn action(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        plan: &Plan,
        action: &Action,
        error: Block,
        checked_push: Option<CheckedCollectionPush<'_>>,
        checked_read: Option<CheckedCollectionRead<'_>>,
    ) -> Result<bool, NativeCompileError> {
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        match action {
            Action::CollectionBegin { collection } => {
                let (rows, known) = match plan.collections()[*collection as usize].kind() {
                    ComprehensionKind::MatrixHorizontalBlocks {
                        rows: MatrixBlockRows::Fixed(n),
                    } => (b.ins().iconst(types::I64, n as i64), one),
                    ComprehensionKind::MatrixHorizontalBlocks {
                        rows: MatrixBlockRows::InferOrZero,
                    } => (zero, zero),
                    ComprehensionKind::MatrixHorizontalBlocks {
                        rows: MatrixBlockRows::InputMatrixElements { .. },
                    } => {
                        let source = plan
                            .block_row_source(*collection)
                            .ok_or_else(|| backend("native block rows input absent"))?;
                        layout.ty(source.get()).element()?;
                        (words.read(b, layout.slot(source.get()) + 1), one)
                    }
                    _ => (one, one),
                };
                b.def_var(
                    self.rows_set[*collection as usize].expect("owned collection rows"),
                    known,
                );
                self.set(b, *collection, &[zero, zero, zero, rows, zero, zero]);
                if let Some(overwrite) = self.diagonal_overwrites.get(collection) {
                    b.def_var(overwrite.canonical(), zero);
                }
                if let Some(rectangle) = &self.rectangles[*collection as usize] {
                    b.def_var(rectangle.row_major, zero);
                    // The checked fallback can produce a different result on
                    // every invocation. Never carry a prior invocation's sum.
                    if let Some(squares) = rectangle.squares {
                        squares.reset(b);
                    }
                }
                if let Some(canonical) = self.generators.canonical(*collection) {
                    b.def_var(canonical, zero);
                }
            }
            Action::PrepareU64Range { iteration } => {
                let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else {
                    return Err(backend("compact range lacks checked source collection"));
                };
                let Source::U64Range(source) = generator.source() else {
                    return Err(backend("compact range is not a checked selected range"));
                };
                let [start, end] = source
                    .operands()
                    .map(|v| words.read(b, layout.slot(v.get())));
                let valid = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, end, start);
                guard(b, valid, error, INVALID);
                let mut count = b.ins().isub(end, start);
                match source.template().primitive() {
                    P::RangeInclusive => {
                        let (sum, overflow) = b.ins().uadd_overflow(count, one);
                        let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                        guard(b, valid, error, INVALID);
                        count = sum;
                    }
                    P::RangeExclusive => {}
                    _ => {
                        return Err(backend(
                            "compact range primitive is not inclusive/exclusive",
                        ));
                    }
                }
                let positive = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
                guard(b, positive, error, INVALID);
                // The source range's original representation bound is retained
                // even though this checked cursor does not allocate its Matrix.
                let maximum = range_maximum();
                let fits = b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThanOrEqual, count, maximum as i64);
                guard(b, fits, error, INVALID);
                let cursor = self.cursor(*iteration)?;
                b.def_var(cursor.start, start);
                b.def_var(cursor.count, count);
            }
            Action::Initialize { iteration } => {
                let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else {
                    return Ok(false);
                };
                let cursor = self.cursor(*iteration)?;
                b.def_var(cursor.index, zero);
                if let Source::Value(source) = generator.source() {
                    let source = arrays::read(words, b, layout, *source);
                    b.def_var(cursor.count, source[1]);
                }
            }
            Action::Latch { iteration } => {
                if !matches!(plan.iterations()[*iteration as usize], Loop::Collection(_)) {
                    return Ok(false);
                }
                let cursor = self.cursor(*iteration)?;
                let old = b.use_var(cursor.index);
                let next = b.ins().iadd_imm(old, 1);
                b.def_var(cursor.index, next);
            }
            Action::CollectionElement { iteration } => {
                let Loop::Collection(generator) = &plan.iterations()[*iteration as usize] else {
                    return Err(backend("compact element lacks generator"));
                };
                let Some(element) = generator.element() else {
                    return Ok(true);
                };
                let cursor = self.cursor(*iteration)?;
                let index = b.use_var(cursor.index);
                let count = b.use_var(cursor.count);
                let valid = b.ins().icmp(IntCC::UnsignedLessThan, index, count);
                guard(b, valid, error, arrays::BOUNDS);
                let values = match generator.source() {
                    Source::U64Range(_) => {
                        let start = b.use_var(cursor.start);
                        vec![b.ins().iadd(start, index)]
                    }
                    Source::Value(source) => {
                        let source_ty = layout.ty(source.get()).element()?;
                        let view = arrays::read(words, b, layout, *source);
                        let offset = b
                            .ins()
                            .imul_imm(index, source_ty.packed_bytes.unwrap() as i64);
                        let address = b.ins().iadd(view[0], offset);
                        let values = packed::load(b, address, source_ty)?;
                        if let Some(checked) = checked_read
                            && let &[read] = values.as_slice()
                            && let cranelift_codegen::ir::ValueDef::Result(at, 0) = b.func.dfg.value_def(read)
                            && let Ok(width) = u8::try_from(source_ty.packed_bytes.unwrap())
                            && let Some(anchor) = super::checked_entry::resources::PhaseAccessAnchor::collection_read(
                                checked.sites, checked.site, *iteration, *source, element, at, address, width,
                            )?
                        {
                            checked.reads.push(anchor);
                        }
                        values
                    }
                };
                if values.len() != layout.ty(element.get()).words {
                    return Err(backend(
                        "compact generator element differs from declared result",
                    ));
                }
                arrays::write(words, b, layout.slot(element.get()), &values);
            }
            Action::CollectionPush { collection, value } => {
                let definition = &plan.collections()[*collection as usize];
                let element = layout.ty(definition.output().get()).element()?;
                if let ComprehensionKind::MatrixHorizontalBlocks { rows: row_spec } = definition.kind() {
                    if element.as_ref() != layout.ty(value.get()).element()?.as_ref() {
                        return Err(backend("native block yield element differs"));
                    }
                    let view = self.view(b, *collection);
                    let block = arrays::read(words, b, layout, *value);
                    let known = b.use_var(
                        self.rows_set[*collection as usize].expect("owned collection rows"),
                    );
                    let rows = b.ins().select(known, view[3], block[3]);
                    let same = b.ins().icmp(IntCC::Equal, rows, block[3]);
                    guard(b, same, error, INVALID);
                    if row_spec != MatrixBlockRows::Fixed(1) {
                        let (block_cells, overflow) = b.ins().umul_overflow(rows, block[4]);
                        let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                        let exact = b.ins().icmp(IntCC::Equal, block_cells, block[1]);
                        let valid = b.ins().band(fits, exact);
                        guard(b, valid, error, INVALID);
                    }
                    let (length, overflow) = b.ins().uadd_overflow(view[1], block[1]);
                    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                    guard(b, valid, error, 1);
                    let (columns, overflow) = b.ins().uadd_overflow(view[4], block[4]);
                    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                    guard(b, valid, error, 1);
                    let stride = element.packed_bytes.unwrap();
                    let capacity = arrays.grown_capacity(b, view[2], length, stride, error);
                    let mut next = arrays.writable(b, &view, true, capacity, element, error)?;
                    let offset = b.ins().imul_imm(view[1], stride as i64);
                    let destination = b.ins().iadd(next[0], offset);
                    let bytes = b.ins().imul_imm(block[1], stride as i64);
                    // Keep the private append builder column-major. An
                    // arbitrary-width row-major block must be transposed
                    // before its columns can be appended contiguously.
                    if row_spec == MatrixBlockRows::Fixed(1) {
                        arrays.copy(b, destination, block[0], bytes);
                    } else {
                        let reorder = b.create_block();
                        let contiguous = b.create_block();
                        let done = b.create_block();
                        let transpose = needs_transpose(b, rows, block[4]);
                        b.ins().brif(transpose, reorder, &[], contiguous, &[]);
                        b.switch_to_block(reorder);
                        transpose_block(b, block[0], destination, block[1], rows, block[4], element, done)?;
                        b.switch_to_block(contiguous);
                        arrays.copy(b, destination, block[0], bytes);
                        b.ins().jump(done, &[]);
                        b.switch_to_block(done);
                    }
                    next[1] = length;
                    next[3] = rows;
                    next[4] = columns;
                    b.def_var(
                        self.rows_set[*collection as usize].expect("owned collection rows"),
                        one,
                    );
                    self.replace(b, arrays, *collection, &next, error);
                    return Ok(true);
                }
                if element.as_ref() != layout.ty(value.get()).as_ref() {
                    return Err(backend("compact yield has a different native element type"));
                }
                let view = self.view(b, *collection);
                let values = arrays::read(words, b, layout, *value);
                let range_count = self.range_counts[*collection as usize].map(|v| b.use_var(v));
                if let Some(checked) = checked_push {
                    let site = checked.append.site;
                    // A total pointwise map also emits one element per visit.
                    let exact_count = if let Some(region) = checked_read.as_ref().and_then(|access| {
                        access.prepared.metadata().word_collections.iter().find(|region| {
                            region.collection == *collection
                                && region.push as usize == access.site
                                && access.sites.has_collection_read(region.iteration)
                                && access.sites.physical_scope(Some(region.iteration)) == Some(region.iteration)
                        })
                    }) {
                        Some(b.use_var(self.cursor(region.iteration)?.count))
                    } else {
                        range_count
                    };
                    let next = arrays.append_collection(
                        b, &view, &values, element, error, Some(checked.append),
                        exact_count.map(CollectionCapacity::Exact),
                    )?;
                    // The builder already holds one reference. An in-place push
                    // keeps that reference, even when the initialized length changes.
                    // Only a new backing needs to be acquired before releasing the old one.
                    let changed = b.create_block();
                    let done = b.create_block();
                    let same = b.ins().icmp(IntCC::Equal, view[5], next[5]);
                    b.ins().brif(same, done, &[], changed, &[]);
                    b.switch_to_block(changed);
                    arrays.retain_checked(b, next[5], checked.scope, checked.owners)?;
                    arrays.release_checked(b, view[5], error, (site, checked.scope), checked.retirements)?;
                    b.ins().jump(done, &[]);
                    b.switch_to_block(done);
                    self.set(b, *collection, &next);
                    if let Some(access) = checked_read {
                        self.checked_group(b, words, layout, *collection, &next, access)?;
                    }
                } else {
                let dense_scalar = self.dense_scalar_cursors[*collection as usize].filter(|iteration| {
                    match element.kind {
                        // Retain the compact replay code when a complete map
                        // already places the integer result on the usual path.
                        LayoutKind::Scalar { bytes: 8, float, .. } => {
                            float || !self.linear_maps.contains(iteration)
                        }
                        _ => false,
                    }
                });
                let Some(iteration) = dense_scalar else {
                    let next = arrays.append_collection(
                        b, &view, &values, element, error, None,
                        range_count.map(CollectionCapacity::Exact),
                    )?;
                    self.replace(b, arrays, *collection, &next, error);
                    return Ok(true);
                };

                let append = b.create_block();
                let grow = b.create_block();
                let done = b.create_block();
                let fits = b.ins().icmp(IntCC::UnsignedLessThan, view[1], view[2]);
                b.ins().brif(fits, append, &[], grow, &[]);
                b.switch_to_block(append);
                // A continuing scalar builder holds the only reference to
                // its backing. The builder is published only at finish.
                // Whole-collection shortcuts jump straight to that finish.
                // With spare capacity we can write the next initialized cell
                // without probing, retaining or releasing the same owner.
                let offset = b.ins().imul_imm(view[1], 8);
                let cell = b.ins().iadd(view[0], offset);
                packed::store(b, cell, element, &values)?;
                let len = b.ins().iadd_imm(view[1], 1);
                let builder = &self.builders[*collection as usize];
                b.def_var(builder[1], len);
                b.def_var(builder[4], len);
                b.ins().jump(done, &[]);

                b.switch_to_block(grow);
                // Keep integer growth on its original allocation schedule.
                // The private in-capacity store needs no capacity hint.
                let reservation = if let Some(count) = range_count {
                    Some(CollectionCapacity::Exact(count))
                } else if matches!(element.kind, LayoutKind::Scalar { float: true, .. }) {
                    Some(CollectionCapacity::Hint(b.use_var(self.cursor(iteration)?.count)))
                } else {
                    None
                };
                let next = arrays.append_collection(
                    b, &view, &values, element, error, None, reservation,
                )?;
                self.replace(b, arrays, *collection, &next, error);
                b.ins().jump(done, &[]);
                b.switch_to_block(done);
                }
            }
            Action::CollectionFinish { collection } => {
                let definition = &plan.collections()[*collection as usize];
                let mut view = self.view(b, *collection);
                if definition.kind() == ComprehensionKind::MatrixPreserveShape {
                    let Loop::Collection(generator) =
                        &plan.iterations()[definition.generators()[0] as usize]
                    else {
                        return Err(backend("compact preserved shape has no generator"));
                    };
                    let Source::Value(source) = generator.source() else {
                        return Err(backend("compact preserved shape requires actual matrix"));
                    };
                    let source = arrays::read(words, b, layout, *source);
                    let valid = b.ins().icmp(IntCC::Equal, view[1], source[1]);
                    guard(b, valid, error, INVALID);
                    view[3] = source[3];
                    view[4] = source[4];
                } else if let ComprehensionKind::MatrixHorizontalBlocks { rows: row_spec } = definition.kind() {
                    // Each appended block has already matched the row count.
                    // Only the completed sequence determines the total width.
                    if let Some([_, columns]) = fixed_input_shape(plan, definition.output().get()) {
                        let exact = b.ins().icmp_imm(IntCC::Equal, view[4], columns as i64);
                        guard(b, exact, error, INVALID);
                    }
                    if row_spec != MatrixBlockRows::Fixed(1) {
                        // Publication and every subsequent consumer require
                        // canonical row-major cells, including non-square
                        // matrices and nested blocks with different widths.
                        let mut transpose = needs_transpose(b, view[3], view[4]);
                        if let Some(rectangle) = &self.rectangles[*collection as usize] {
                            let row_major = b.use_var(rectangle.row_major);
                            let staged = b.ins().icmp_imm(IntCC::Equal, row_major, 0);
                            transpose = b.ins().band(transpose, staged);
                        }
                        if let Some(overwrite) = self.diagonal_overwrites.get(collection) {
                            let canonical = b.use_var(overwrite.canonical());
                            let staged = b.ins().icmp_imm(IntCC::Equal, canonical, 0);
                            transpose = b.ins().band(transpose, staged);
                        }
                        if let Some(canonical) = self.generators.canonical(*collection) {
                            let row_major = b.use_var(canonical);
                            let staged = b.ins().icmp_imm(IntCC::Equal, row_major, 0);
                            transpose = b.ins().band(transpose, staged);
                        }
                        let reorder = b.create_block();
                        let done = b.create_block();
                        b.ins().brif(transpose, reorder, &[], done, &[]);
                        b.switch_to_block(reorder);
                        let element = layout.ty(definition.output().get()).element()?;
                        let mut normalized = arrays.allocate(b, view[1], element, false, error)?;
                        let populated = b.create_block();
                        transpose_block(b, view[0], normalized[0], view[1], view[4], view[3], element, populated)?;
                        b.switch_to_block(populated);
                        normalized[1] = view[1];
                        normalized[3] = view[3];
                        normalized[4] = view[4];
                        self.replace(b, arrays, *collection, &normalized, error);
                        b.ins().jump(done, &[]);
                        b.switch_to_block(done);
                        view = self.view(b, *collection);
                    }
                } else {
                    view[3] = one;
                    view[4] = view[1];
                }
                arrays::write(words, b, layout.slot(definition.output().get()), &view);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub(super) fn ordered_fold<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        plan: &Plan,
        region: &Region,
        retire: &[usize],
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let reduction = region.reduction.as_ref().expect("proved ordered fold");
        let cursor = self.cursor(region.iteration)?;
        let index = b.use_var(cursor.index);
        let first = b.use_var(cursor.start);
        let count = b.use_var(cursor.count);
        let view = self.view(b, region.collection);
        let mut fresh = b.ins().icmp_imm(IntCC::Equal, index, 0);
        for lane in [view[1], view[2], view[5]] {
            let empty = b.ins().icmp_imm(IntCC::Equal, lane, 0);
            fresh = b.ins().band(fresh, empty);
        }
        // Folding eliminates the source row and the checked 1x1 sum.
        // A caller that observes their reservations must keep them.
        let ordered = self.read_source_order(module, b, arrays)?;
        let private = b.ins().icmp_imm(IntCC::Equal, ordered, 0);
        let fresh = b.ins().band(fresh, private);
        let fold = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(fresh, fold, &[], ordinary, &[]);
        b.switch_to_block(fold);
        let (views, captures) = checked_map_inputs(b, words, layout, region, ordinary);
        // The accumulator stays private through every checked source term.
        // The eliminated map and sum each have only the proved next consumer.
        let work = emit_compact_map(
            b, region, plan, CompactMapInput::Range { first, count },
            &views, &captures, None, None, ordinary,
        )?;
        let value = work.fold.ok_or_else(|| backend("compact ordered fold lost its scalar result"))?;
        words.write(b, layout.slot(reduction.scalar), value);
        b.def_var(cursor.index, count);
        arrays.retire(b, words, retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }

    pub(super) fn linear_region<'a>(
        &'a self, prepared: &'a PreparedNativeProgram, site: usize, iteration: u32,
    ) -> Option<&'a Region> {
        if !self.linear_maps.contains(&iteration) {
            return None;
        }
        prepared.metadata().numeric_maps.at_header(site)
            .or_else(|| self.large_maps.iter().find(|r| r.iteration == iteration))
    }

    fn linear_map<M: Module>(
        &self,
        module: &mut M,
        range_runs: &mut Vec<serde_json::Value>,
        tail: Option<&Tail>,
        pipeline: Option<&Pipeline<'_>>,
        expansion: Option<&ExpansionChain<'_>>,
        fusion: Option<&Fusion>,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        plan: &Plan,
        region: &Region,
        cursor: &Cursor,
        affine_fill: Option<&super::integer_windows::Fill>,
        exit: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        let ready = b.create_block();
        let declined = b.create_block();
        let failed = b.create_block();
        b.append_block_param(declined, types::I64);
        b.set_cold_block(declined);
        b.set_cold_block(failed);
        let count = b.use_var(cursor.count);
        let index = b.use_var(cursor.index);
        let view = self.view(b, region.collection);
        let positive = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        let bounded = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, count, (isize::MAX / 8) as i64);
        let mut fresh = b.ins().band(positive, bounded);
        for word in [index, view[1], view[2], view[5]] {
            let empty = b.ins().icmp_imm(IntCC::Equal, word, 0);
            fresh = b.ins().band(fresh, empty);
        }
        b.ins().brif(fresh, ready, &[], ordinary, &[]);
        b.switch_to_block(ready);
        // The caller arena observes the original sequence of reservations.
        let source_order = arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
        let source_order = module.declare_func_in_func(source_order, b.func);
        let check = b.ins().call(source_order, &[arrays.heap]);
        let ordered = b.inst_results(check)[0];
        let allocate = b.create_block();
        b.ins().brif(ordered, ordinary, &[], allocate, &[]);
        b.switch_to_block(allocate);
        let fill = affine_fill.filter(|fill| {
            region.range && fill.collection == region.collection && tail.is_none()
                && pipeline.is_none() && expansion.is_none() && fusion.is_none()
        });
        if let Some(fill) = fill {
            let first = b.use_var(cursor.start);
            let start_ok = b.ins().icmp_imm(IntCC::Equal, first, fill.first as i64);
            let length_ok = b.ins().icmp_imm(IntCC::Equal, count, fill.count as i64);
            let matches = b.ins().band(start_ok, length_ok);
            let valid = b.create_block();
            b.ins().brif(matches, valid, &[], ordinary, &[]);
            b.switch_to_block(valid);
        }
        let input = if region.range {
            CompactMapInput::Range { first: b.use_var(cursor.start), count }
        } else {
            let source = layout.slot(region.source);
            let [data, length, capacity] = [0, 1, 2].map(|lane| words.read(b, source + lane));
            let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
            let same = b.ins().icmp(IntCC::Equal, count, length);
            let admitted = b.ins().band(fits, same);
            let valid = b.create_block();
            b.ins().brif(admitted, valid, &[], ordinary, &[]);
            b.switch_to_block(valid);
            CompactMapInput::Values { data, count }
        };
        let (views, captures) = checked_map_inputs(b, words, layout, region, ordinary);
        let element = layout.ty(region.output).element()?;
        if tail.is_none()
            && let Some(id) = arrays.rows.as_ref().and_then(|rows| rows.source(region))
        {
            let first = b.use_var(cursor.start);
            let owner = words.read(b, layout.slot(id) + ARRAY_OWNER);
            let copy = b.create_block();
            let sub = arrays::Rows::bind(b, plan, id, views[0], owner, first, count, copy);
            arrays.work(b, arrays::work_events::CELLS, |_| count);
            self.replace(b, arrays, region.collection, &sub, error);
            b.def_var(cursor.index, count);
            b.ins().jump(exit, &[]);
            b.switch_to_block(copy);
        }
        if let Some(chain) = expansion {
            let first = b.use_var(cursor.start);
            chain.emit(b, plan, layout, words, arrays, first, count, views[0], element, error)?;
        }
        let directory = self.repeated_input.get();
        let consumed = fusion.map(|f| {
            let first = b.use_var(cursor.start);
            f.emit(module, b, layout, words, arrays, first, count, None, directory, error)
        }).transpose()?;
        let reusable = tail.is_some_and(|tail| tail.reuse.is_some());
        let (combine, mut result) = if let Some(tail) = tail {
            let first = b.use_var(cursor.start);
            let (peer, result) = tail.bind(
                b, words, layout, arrays, element, &views, &captures, first, count, declined,
            )?;
            (Some(peer), result)
        } else {
            (None, arrays.allocate(b, count, element, false, declined)?)
        };
        if let Some(pipeline) = pipeline {
            let first = b.use_var(cursor.start);
            pipeline.emit(
                module, range_runs, b, plan, layout, words, arrays, directory,
                first, count, &result, error,
            )?;
        }
        let proof = fusion.map(|f| {
            let first = b.use_var(cursor.start);
            f.emit(module, b, layout, words, arrays, first, count, Some(&result), directory, error)
        }).transpose()?;
        let prior = range_runs.len();
        // Only replace the numerical body. Both paths must share the
        // original single allocation attempt, replay and publication.
        if let Some(fill) = fill {
            let id = fill.define(module)?;
            let function = module.declare_func_in_func(id, b.func);
            let call = b.ins().call(function, &[result[0]]);
            let status = b.inst_results(call)[0];
            let complete = b.create_block();
            b.ins().brif(status, failed, &[], complete, &[]);
            b.switch_to_block(complete);
        } else {
            linear_map_body::call(
                module, range_runs, b, plan, region, self.linear_packet.expect("proved scalar map packet"),
                input, &views, &captures, result[0], combine, reusable, directory, None, failed,
            )?;
        }
        if let Some(mut proof) = proof {
            if let Some(leaf) = consumed.as_ref().and_then(|p| p.get("strips")).filter(|v| !v.is_null()) {
                proof["reuse_strips"] = leaf.clone();
            }
            if let Some(leaf) = consumed.as_ref().and_then(|p| p.get("selected")) {
                proof["selected"] = leaf.clone();
            }
            if let Some(map) = range_runs.get_mut(prior) {
                map["grid_fusion"] = proof;
            } else {
                range_runs.push(serde_json::json!({"header":region.header,"grid_fusion":proof}));
            }
        }
        if let Some(chain) = expansion {
            let map = range_runs.last_mut().expect("checked expansion map");
            map["expansion_chain"] = serde_json::json!(chain.headers());
        }
        arrays.work(b, arrays::work_events::CELLS, |_| count);
        result[1] = count;
        result[4] = count;
        if let Some(tail) = tail {
            tail.publish(b, words, arrays, &result, error);
        } else {
            self.replace(b, arrays, region.collection, &result, error);
            b.def_var(cursor.index, count);
            b.ins().jump(exit, &[]);
        }

        b.switch_to_block(failed);
        if reusable {
            // A borrowed destination is still owned by the source on a miss.
            let free = b.create_block();
            let borrowed = b.ins().icmp(IntCC::Equal, result[0], combine.unwrap().0);
            b.ins().brif(borrowed, ordinary, &[], free, &[]);
            b.switch_to_block(free);
        }
        arrays.free_private(b, result[5], error);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(declined);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }

    pub(super) fn checked_map<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        plan: &Plan,
        map: &checked_maps::Map,
        iteration: u32,
        exit: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let cursor = self.cursor(iteration)?;
        let ordinary = b.create_block();
        let candidate = b.create_block();
        let declined = b.create_block();
        let failed = b.create_block();
        b.append_block_param(declined, types::I64);
        b.set_cold_block(declined);
        b.set_cold_block(failed);
        let index = b.use_var(cursor.index);
        let first = b.use_var(cursor.start);
        let count = b.use_var(cursor.count);
        let view = self.view(b, map.collection);
        let mut fresh = b.ins().icmp_imm(IntCC::Equal, index, 0);
        for word in [view[1], view[2], view[5]] {
            let empty = b.ins().icmp_imm(IntCC::Equal, word, 0);
            fresh = b.ins().band(fresh, empty);
        }
        for (word, expected) in [(first, map.first), (count, map.count)] {
            let same = b.ins().icmp_imm(IntCC::Equal, word, expected as i64);
            fresh = b.ins().band(fresh, same);
        }
        b.ins().brif(fresh, candidate, &[], ordinary, &[]);
        b.switch_to_block(candidate);
        let ordered = self.read_source_order(module, b, arrays)?;
        let automatic = b.create_block();
        b.ins().brif(ordered, ordinary, &[], automatic, &[]);
        b.switch_to_block(automatic);
        let mut inputs = Vec::with_capacity(map.inputs.len());
        for &(value, end) in &map.inputs {
            let slot = layout.slot(value.get());
            let [pointer, length, capacity] = [0, 1, 2].map(|lane| words.read(b, slot + lane));
            let coherent = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
            let enough = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, length, end as i64);
            let present = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
            let last = u64::MAX - end * 8;
            let span_fits = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, pointer, last as i64);
            let shape = b.ins().band(coherent, enough);
            let storage = b.ins().band(present, span_fits);
            let valid = b.ins().band(shape, storage);
            let valid = if map.requires_vector() {
                let rows = words.read(b, slot + 3);
                let columns = words.read(b, slot + 4);
                let row = b.ins().icmp_imm(IntCC::Equal, rows, 1);
                let column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
                let vector = b.ins().bor(row, column);
                b.ins().band(valid, vector)
            } else {
                valid
            };
            let ready = b.create_block();
            b.ins().brif(valid, ready, &[], ordinary, &[]);
            b.switch_to_block(ready);
            inputs.push(pointer);
        }
        let element = layout.ty(plan.collections()[map.collection as usize].output().get()).element()?;
        let mut result = arrays.allocate(b, count, element, false, declined)?;
        let scratch = if let Some(bytes) = map.heap_scratch_bytes() {
            let words = b.ins().iconst(types::I64, (bytes / 8) as i64);
            let unavailable = b.create_block();
            b.append_block_param(unavailable, types::I64);
            b.set_cold_block(unavailable);
            let scratch = arrays.allocate_aligned(b, words, element, 16, false, unavailable)?;
            let ready = b.create_block();
            b.ins().jump(ready, &[]);
            b.switch_to_block(unavailable);
            b.ins().jump(failed, &[]);
            b.switch_to_block(ready);
            Some(scratch)
        } else {
            None
        };
        let leaf = map.define(module)?;
        let leaf = module.declare_func_in_func(leaf, b.func);
        let mut arguments = vec![result[0]];
        arguments.extend(inputs);
        if let Some(scratch) = &scratch {
            arguments.push(scratch[0]);
        }
        let call = b.ins().call(leaf, &arguments);
        let status = b.inst_results(call)[0];
        if let Some(scratch) = scratch {
            arrays.free_private(b, scratch[5], error);
        }
        let complete = b.create_block();
        b.ins().brif(status, failed, &[], complete, &[]);
        b.switch_to_block(complete);
        arrays.work(b, arrays::work_events::CELLS, |_| count);
        result[1] = count;
        result[4] = count;
        self.replace(b, arrays, map.collection, &result, error);
        b.def_var(cursor.index, count);
        b.ins().jump(exit, &[]);

        b.switch_to_block(failed);
        arrays.free_private(b, result[5], error);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(declined);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }

    fn rectangular_map<M: Module>(
        &self,
        module: &mut M,
        range_runs: &mut Vec<serde_json::Value>,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        plan: &Plan,
        region: &Region,
        rectangle: &RectangularMap,
        cursor: &Cursor,
        exit: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        if rectangle.mask.as_ref().is_none_or(|mask| mask.edge().is_some()) {
            return self.emit_rectangular_map(
                module, range_runs, b, words, layout, arrays, plan, region, rectangle, cursor, exit, error,
            );
        }
        // A containing mask can change the first allocation that the source
        // reaches. Bounded heaps enter the established whole-map adapter.
        let bounded = self.read_source_order(module, b, arrays)?;
        let selected = b.create_block();
        let source = b.create_block();
        let fallback = b.create_block();
        b.ins().brif(bounded, source, &[], selected, &[]);
        b.switch_to_block(selected);
        self.emit_rectangular_map(
            module, range_runs, b, words, layout, arrays, plan, region, rectangle, cursor, exit, error,
        )?;
        b.ins().jump(fallback, &[]);
        b.switch_to_block(source);
        let mut full = rectangle.clone();
        full.mask = None;
        full.reuse = None;
        self.emit_rectangular_map(
            module, range_runs, b, words, layout, arrays, plan, region, &full, cursor, exit, error,
        )?;
        b.ins().jump(fallback, &[]);
        b.switch_to_block(fallback);
        Ok(())
    }

    fn emit_rectangular_map<M: Module>(
        &self,
        module: &mut M,
        range_runs: &mut Vec<serde_json::Value>,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        plan: &Plan,
        region: &Region,
        rectangle: &RectangularMap,
        cursor: &Cursor,
        exit: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let id = region.collection;
        let old = self.view(b, id);
        let index = b.use_var(cursor.index);
        let columns = b.use_var(cursor.count);
        let first = b.use_var(cursor.start);
        let ordinary = b.create_block();
        let (rows, current_rectangle) = match rectangle.rows {
            RectangleRows::Fixed(rows) => (b.ins().iconst(types::I64, rows as i64), None),
            RectangleRows::Current { operands, inclusive } => {
                // The rectangle proof pins both endpoints outside the outer
                // loop. A miss resumes at its original inner range site.
                let [start, end] = operands.map(|id| words.read(b, layout.slot(id)));
                let (distance, underflow) = b.ins().usub_overflow(end, start);
                let ordered = b.ins().icmp_imm(IntCC::Equal, underflow, 0);
                let (rows, valid) = if inclusive {
                    let one = b.ins().iconst(types::I64, 1);
                    let (rows, overflow) = b.ins().uadd_overflow(distance, one);
                    let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                    (rows, b.ins().band(ordered, fits))
                } else {
                    (distance, ordered)
                };
                let positive = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
                let fits = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, rows, MAX_RANGE_LENGTH as i64);
                let representable = b.ins().band(positive, fits);
                let valid = b.ins().band(valid, representable);
                let ready = b.create_block();
                b.ins().brif(valid, ready, &[], ordinary, &[]);
                b.switch_to_block(ready);
                (rows, Some((start, rows)))
            }
        };
        let rows_set = b.use_var(self.rows_set[id as usize].expect("owned rectangular builder"));
        let unknown = b.ins().icmp_imm(IntCC::Equal, rows_set, 0);
        let same = b.ins().icmp(IntCC::Equal, old[3], rows);
        let mut admitted = b.ins().bor(unknown, same);
        for lane in [index, old[1], old[2], old[5]] {
            let empty = b.ins().icmp_imm(IntCC::Equal, lane, 0);
            admitted = b.ins().band(admitted, empty);
        }
        let positive = b.ins().icmp_imm(IntCC::NotEqual, columns, 0);
        let (guarded_cells, fits) = match rectangle.rows {
            RectangleRows::Fixed(rows) => {
                let limit = isize::MAX as u64 / 8 / rows;
                (None, b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, columns, limit as i64))
            }
            RectangleRows::Current { .. } => {
                let (cells, overflow) = b.ins().umul_overflow(rows, columns);
                let exact = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                let limit = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, cells, (isize::MAX / 8) as i64);
                (Some(cells), b.ins().band(exact, limit))
            }
        };
        let nonempty = b.ins().band(positive, fits);
        let admitted = b.ins().band(admitted, nonempty);
        let allocate = b.create_block();
        let declined = b.create_block();
        let failed = b.create_block();
        b.append_block_param(declined, types::I64);
        b.set_cold_block(declined);
        b.set_cold_block(failed);
        b.ins().brif(admitted, allocate, &[], ordinary, &[]);
        b.switch_to_block(allocate);

        if current_rectangle.is_some() || rectangle.row_reuse.is_some() {
            // The bounded arena observes the original allocation sequence.
            let ordered = self.read_source_order(module, b, arrays)?;
            let automatic = b.ins().icmp_imm(IntCC::Equal, ordered, 0);
            let ready = b.create_block();
            b.ins().brif(automatic, ready, &[], ordinary, &[]);
            b.switch_to_block(ready);
        }
        let (views, captures) = checked_map_inputs(b, words, layout, region, ordinary);
        let cells = guarded_cells.unwrap_or_else(|| b.ins().imul(rows, columns));
        let bytes = b.ins().imul_imm(cells, 8);
        if let Some(reshape) = rectangle.reshape.filter(|_| !arrays.observes_source_work()) {
            let [input, length, input_rows, input_columns] = views[0];
            let mut valid = b.ins().icmp_imm(IntCC::Equal, first, 1);
            let same_length = b.ins().icmp(IntCC::Equal, length, cells);
            valid = b.ins().band(valid, same_length);
            for (actual, expected) in [
                (columns, reshape.output_columns),
                (input_rows, reshape.input_shape[0]),
                (input_columns, reshape.input_shape[1]),
            ] {
                let same = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
                valid = b.ins().band(valid, same);
            }
            let span = complete_f64_span(b, input, bytes);
            let mode = self.read_source_order(module, b, arrays)?;
            let automatic = b.ins().icmp_imm(IntCC::Equal, mode, 0);
            let valid = b.ins().band(valid, span);
            let valid = b.ins().band(valid, automatic);
            let borrowed = b.create_block();
            let copy = b.create_block();
            b.ins().brif(valid, borrowed, &[], copy, &[]);
            b.switch_to_block(borrowed);
            let owner = words.read(b, reshape.source + ARRAY_OWNER);
            let capacity = words.read(b, reshape.source + 2);
            // The only consumer reads the complete result before the source
            // can change. Retain its backing through that read.
            self.replace(b, arrays, id, &[input, cells, capacity, rows, columns, owner], error);
            let one = b.ins().iconst(types::I64, 1);
            b.def_var(rectangle.row_major, one);
            b.def_var(cursor.index, columns);
            b.ins().jump(exit, &[]);
            b.switch_to_block(copy);
        }
        if let Some(reuse) = rectangle.row_reuse {
            let fresh = b.create_block();
            let inner_start = match current_rectangle {
                Some((start, _)) => start,
                None => {
                    let [start, _, _] = region.rectangle.as_ref().and_then(|r| r.fixed())
                        .ok_or_else(|| backend("row selection lost its range origin"))?;
                    b.ins().iconst(types::I64, start as i64)
                }
            };
            let result = reuse.emit(
                module, b, words, arrays, &views, [first, inner_start], [columns, rows], cells, bytes, fresh,
            )?;
            self.replace(b, arrays, id, &result, error);
            let one = b.ins().iconst(types::I64, 1);
            b.def_var(rectangle.row_major, one);
            b.def_var(cursor.index, columns);
            b.ins().jump(exit, &[]);
            b.switch_to_block(fresh);
        }
        let identity_shape = |b: &mut FunctionBuilder<'_>, base, expected_columns: u64| {
            let [input, length, input_rows, input_columns] = views[base];
            let mut valid = b.ins().icmp_imm(IntCC::Equal, first, 1);
            let same_count = b.ins().icmp_imm(IntCC::Equal, columns, expected_columns as i64);
            valid = b.ins().band(valid, same_count);
            for (actual, expected) in [(length, cells), (input_rows, rows), (input_columns, columns)] {
                let same = b.ins().icmp(IntCC::Equal, actual, expected);
                valid = b.ins().band(valid, same);
            }
            let span = complete_f64_span(b, input, bytes);
            (input, b.ins().band(valid, span))
        };
        let identity = rectangle.mask.as_ref().map(|mask| {
            let (input, good) = identity_shape(b, mask.base(), mask.columns());
            let next = b.create_block();
            b.ins().brif(good, next, &[], ordinary, &[]);
            b.switch_to_block(next);
            input
        });
        let reuse_route = if let (Some(reuse), Some(scratch), Some(input)) =
            (&rectangle.reuse, self.masked_scratch, identity)
        {
            let owner = words.read(b, reuse.source + ARRAY_OWNER);
            let capacity = words.read(b, reuse.source + 2);
            let inspect = b.create_block();
            let fresh = b.create_block();
            let present = b.ins().icmp_imm(IntCC::NotEqual, owner, 0);
            let same_capacity = b.ins().icmp(IntCC::Equal, cells, capacity);
            let candidate = b.ins().band(present, same_capacity);
            b.ins().brif(candidate, inspect, &[], fresh, &[]);
            b.switch_to_block(inspect);
            let references = b.ins().load(types::I64, MemFlags::new(), owner, 0);
            let unique = b.ins().icmp_imm(IntCC::Equal, references, 1);
            let scratch = b.ins().stack_addr(types::I64, scratch, 0);
            let yes = b.ins().iconst(types::I8, 1);
            if let Some(row) = &reuse.staged_row {
                let mask = rectangle.mask.as_ref().expect("proved selected row");
                let evaluate = b.create_block();
                let mut eligible = unique;
                if mask.edge().is_some() {
                    // Containing masks already made this check on entry.
                    let bounded = self.read_source_order(module, b, arrays)?;
                    let automatic = b.ins().icmp_imm(IntCC::Equal, bounded, 0);
                    eligible = b.ins().band(eligible, automatic);
                }
                b.ins().brif(eligible, evaluate, &[], fresh, &[]);
                b.switch_to_block(evaluate);
                // All reads see the old bank, even for same-row neighbours.
                // A failed guard or nonfinite result leaves that bank intact
                // and retries the original fresh allocation and checked map.
                let target = row.emit(
                    b, plan, &captures, &views, [first, columns], [input, bytes],
                    Some((mask.base(), yes)), Some(scratch), fresh,
                )?;
                let length = b.ins().iconst(types::I64, i64::from(reuse.bytes));
                arrays.copy(b, target, scratch, length);
                arrays.work(b, arrays::work_events::CELLS, |_| columns);
                self.replace(b, arrays, id, &[input, cells, capacity, rows, columns, owner], error);
                let one = b.ins().iconst(types::I64, 1);
                b.def_var(rectangle.row_major, one);
                b.def_var(cursor.index, columns);
                b.ins().jump(exit, &[]);
                b.switch_to_block(fresh);
                None
            } else {
                let compute = b.create_block();
                b.append_block_param(compute, types::I64); // backing for evaluation
                b.append_block_param(compute, types::I64); // owner of the final view
                b.append_block_param(compute, types::I8); // whether backing is scratch
                b.ins().brif(
                    unique,
                    compute,
                    &[scratch.into(), owner.into(), yes.into()],
                    fresh,
                    &[],
                );
                b.switch_to_block(fresh);
                Some((compute, input))
            }
        } else {
            None
        };
        let element = layout.ty(region.output).element()?;
        let fresh = arrays.allocate(b, cells, element, false, declined)?;
        if let Some(input) = identity {
            // This private result owns a copy of the unchanged complement.
            arrays.copy(b, fresh[0], input, bytes);
        }
        let (data, capacity, owner, write_back) = if let Some((compute, original)) = reuse_route {
            let no = b.ins().iconst(types::I8, 0);
            b.ins().jump(compute, &[fresh[0].into(), fresh[5].into(), no.into()]);
            b.switch_to_block(compute);
            let [data, owner, reuse] = b.block_params(compute)[..] else {
                unreachable!()
            };
            (data, cells, owner, Some((reuse, original)))
        } else {
            (fresh[0], fresh[2], fresh[5], None)
        };
        // Every reached cell observes the old views. The reusable result
        // publishes its checked cells from scratch only after they all succeed.
        let literal_done = rectangle.literals.as_ref().map(|literal| {
            // Materialize both paths after the same checked allocation. The
            // whole-map adapter retains its normal error and retry sequence
            // even if a current view disagrees with the proved fixed grid.
            let (input, good) = match literal {
                RectangularLiteral::Complement(_) => {
                    let (input, good) = identity_shape(b, 0, literal.columns());
                    (Some(input), good)
                }
                RectangularLiteral::Uniform(_) => {
                    let starts = b.ins().icmp_imm(IntCC::Equal, first, 1);
                    let width = b.ins().icmp_imm(IntCC::Equal, columns, literal.columns() as i64);
                    (None, b.ins().band(starts, width))
                }
            };
            let fill = b.create_block();
            let fallback = b.create_block();
            let done = b.create_block();
            let evaluated = b.append_block_param(done, types::I64);
            b.set_cold_block(fallback);
            b.ins().brif(good, fill, &[], fallback, &[]);
            b.switch_to_block(fill);
            if let Some(input) = input {
                arrays.copy(b, data, input, bytes);
            }
            let patched = literal.emit(b, data);
            let patched = b.ins().iconst(types::I64, patched as i64);
            b.ins().jump(done, &[patched.into()]);
            b.switch_to_block(fallback);
            (done, evaluated)
        });
        let input = CompactMapInput::Range { first, count: columns };
        let work = if let Some((slot, squares)) = rectangle.square_packet.zip(rectangle.squares)
            && module.isa().name() == "aarch64"
        {
            linear_map_body::call(
                module, range_runs, b, plan, region, slot, input, &views, &captures, data, None, false, None,
                Some((bytes, squares)), failed,
            )?;
            CompactMapWork { fold: None, selected: None, copied_back: None }
        } else {
            emit_compact_map(
                b,
                region,
                plan,
                input,
                &views,
                &captures,
                Some(CompactMapOutput {
                    data,
                    bytes,
                    write_back,
                    deferred: false,
                    current_rectangle,
                    squares: rectangle.squares,
                }),
                rectangle.mask.as_ref(),
                failed,
            )?
        };
        let evaluated = work.selected.unwrap_or(cells);
        let evaluated = if let Some((done, patched_or_current)) = literal_done {
            b.ins().jump(done, &[evaluated.into()]);
            b.switch_to_block(done);
            patched_or_current
        } else {
            evaluated
        };
        arrays.work(b, arrays::work_events::CELLS, |_| evaluated);
        if let Some(copy) = work.copied_back {
            arrays.work(b, arrays::work_events::COPY, |b| {
                let bytes = b.ins().imul_imm(evaluated, 8);
                let zero = b.ins().iconst(types::I64, 0);
                b.ins().select(copy, bytes, zero)
            });
        }
        let result = write_back.map_or(data, |(reuse, original)| {
            b.ins().select(reuse, original, data)
        });
        self.replace(b, arrays, id, &[result, cells, capacity, rows, columns, owner], error);
        let one = b.ins().iconst(types::I64, 1);
        b.def_var(rectangle.row_major, one);
        b.def_var(cursor.index, columns);
        b.ins().jump(exit, &[]);

        b.switch_to_block(failed);
        if let Some((reuse, _)) = write_back {
            let release = b.create_block();
            b.set_cold_block(release);
            b.ins().brif(reuse, ordinary, &[], release, &[]);
            b.switch_to_block(release);
        }
        arrays.free_private(b, owner, error);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(declined);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }

    fn fill_uniform(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        plan: &Plan,
        initial: &BTreeMap<usize, Initial>,
        proof: &NativeUniformWordCollection,
        cursor: &Cursor,
        exit: Block,
        allocation_error: Block,
        error: Block,
        production_allocation: Option<cranelift_codegen::ir::SourceLoc>,
        allocation_counts: &mut Vec<(Inst, Value)>,
    ) -> Result<bool, NativeCompileError> {
        let word = words.read(b, layout.slot(proof.word().get()));
        let start = b.use_var(cursor.start);
        let declared_start = words.read(b, layout.slot(proof.start().get()));
        let fresh = b.ins().icmp(IntCC::Equal, start, declared_start);
        guard(b, fresh, error, INVALID);
        let actual = b.use_var(cursor.count);
        let count = if proof.filtered() {
            let count = words.read(b, layout.slot(proof.limit().get()));
            let expected = b.ins().iadd_imm(count, 1);
            let fresh = b.ins().icmp(IntCC::Equal, expected, actual);
            guard(b, fresh, error, INVALID);
            count
        } else {
            actual
        };
        let index = b.use_var(cursor.index);
        let fresh = b.ins().icmp_imm(IntCC::Equal, index, 0);
        guard(b, fresh, error, INVALID);
        let old = self.view(b, proof.collection());
        for value in [old[1], old[2], old[5]] {
            let fresh = b.ins().icmp_imm(IntCC::Equal, value, 0);
            guard(b, fresh, error, INVALID);
        }
        let element = layout
            .ty(plan.collections()[proof.collection() as usize]
                .output()
                .get())
            .element()?;
        let zeroed = matches!(
            initial.get(&layout.slot(proof.word().get())),
            Some(Initial::Bits(0))
        );
        let selected = production_allocation.filter(|_| zeroed);
        let (mut view, call) = arrays.allocate_marked(b, count, element, element.packed_align, zeroed, allocation_error, selected)?;
        if selected.is_some() {
            allocation_counts.push((call, count));
        }
        if !zeroed {
            let zero = b.ins().iconst(types::I64, 0);
            let index = variable(b, zero);
            let header = b.create_block();
            let fill = b.create_block();
            let done = b.create_block();
            b.ins().jump(header, &[]);
            b.switch_to_block(header);
            let at = b.use_var(index);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, at, count);
            b.ins().brif(more, fill, &[], done, &[]);
            b.switch_to_block(fill);
            let offset = b.ins().imul_imm(at, element.packed_bytes.unwrap() as i64);
            let address = b.ins().iadd(view[0], offset);
            packed::store(b, address, element, &[word])?;
            let next = b.ins().iadd_imm(at, 1);
            b.def_var(index, next);
            b.ins().jump(header, &[]);
            b.switch_to_block(done);
        }
        view[1] = count;
        view[4] = count;
        arrays.work(b, arrays::work_events::CELLS, |_| count);
        self.replace_with_allocation(b, arrays, proof.collection(), &view, error, selected);
        b.def_var(cursor.index, actual);
        b.ins().jump(exit, &[]);
        Ok(selected.is_some())
    }

    pub(super) fn gram_diagonal_fill(&self, producer: usize) -> Option<u64> {
        self.diagonal_overwrites.values().find_map(|overwrite| overwrite.gram_fill(producer))
    }

    /// Pair a complete, immutable matrix value with its ordered consumer.
    /// The collection's sole finish must dominate the fold. Only the normal
    /// dense traversal publishes a sum. There is no pointer-based cache.
    pub(super) fn bind_squares(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        prepared: &PreparedNativeProgram,
        folds: &BTreeMap<usize, super::ordered_square_folds::Fold>,
    ) -> BTreeMap<usize, MapSquares> {
        use crate::native_artifact::program::prepare::numeric_maps::{
            dots::{CellProgram, Grouping},
            immutable_before,
        };
        let mut bound = BTreeMap::new();
        if folds.is_empty() {
            return bound;
        }
        let plan = prepared.plan();
        let facts = plan.facts();
        for region in &prepared.metadata().numeric_maps.regions {
            let Some(rect) = &mut self.rectangles[region.collection as usize] else { continue };
            let RectangleRows::Fixed(rows) = rect.rows else { continue };
            if rect.mask.is_some() || rect.row_reuse.is_some() || rect.literals.is_some()
                || rect.reshape.is_some() || region.transpose.is_some() || region.rectangle.is_none()
            {
                continue;
            }
            let Loop::Collection(generator) = &plan.iterations()[region.iteration as usize] else {
                continue;
            };
            let Some(end) = one_based_end(plan, generator) else { continue };
            let Some(columns) = plan.constants().iter().find_map(|c| {
                if c.value().get() == end && let mech_core::ValueData::U64(n) = c.constant().data() {
                    Some(*n)
                } else {
                    None
                }
            }) else { continue };
            let output = plan.collections()[region.collection as usize].output();
            for (&header, fold) in folds {
                // Use the existing builder/finish and lexical ancestry proof.
                // Repeated visits reset the private sum at CollectionBegin.
                if !fold.covers_matrix(output.get(), rows, columns)
                    || immutable_before(
                        &facts, output, header as u32, plan.blocks()[header].iteration(),
                    ) != Ok(true)
                {
                    continue;
                }
                let traversal = CellProgram::derive(plan, region)
                    .map(|recipe| (recipe, rows, columns))
                    .or_else(|| {
                        // Regrouping changes the loop bounds but visits
                        // exactly the same contiguous row-major ordinals.
                        let (recipe, grid) = Grouping::derive(plan, region)?;
                        let cells = rows.checked_mul(columns)?;
                        (columns == grid.columns && cells % grid.width == 0)
                            .then_some((recipe, cells / grid.width, grid.width))
                    });
                let Some((recipe, map_rows, map_columns)) = traversal else { continue };
                if !matches!(recipe.paths.as_slice(), [path] if path.predicates.is_empty()) {
                    continue;
                }
                let state = *rect.squares.get_or_insert_with(|| MapSquares::declare(b));
                // Estimate a store and reload per binding word, plus a
                // fixed call and frame allowance. Count only full four-cell
                // groups in the proved traversal. Small or narrow maps keep
                // their existing inline allocation scope.
                let bindings = linear_map_body::binding_words(region);
                let call_overhead = 64 + 2 * bindings as u64;
                let packed_groups = map_rows.saturating_mul(map_columns / 4);
                if cfg!(all(target_arch = "aarch64", target_endian = "little"))
                    && packed_groups >= 2 * call_overhead
                {
                    rect.square_packet.get_or_insert_with(|| {
                        let bytes = bindings * 8;
                        b.create_sized_stack_slot(StackSlotData::new(
                            StackSlotKind::ExplicitSlot, bytes as u32, 3,
                        ))
                    });
                }
                bound.insert(header, state);
            }
        }
        bound
    }

    /// The ordinary loop keeps its latch and replay path. Attempt the full
    /// masked map on the unique fresh edge so its builder state does not
    /// join with partially populated builders from the ordinary loop.
    pub(super) fn first_rectangles(
        &self,
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        owners: &OwnerFlow,
        incoming: &[usize],
    ) -> Vec<FirstRectangle> {
        let plan = prepared.plan();
        prepared.metadata().numeric_maps.regions.iter().filter_map(|region| {
            let rectangle = self.rectangles[region.collection as usize].as_ref()?;
            rectangle.reuse.as_ref()?;
            let Loop::Collection(generator) = &plan.iterations()[region.iteration as usize] else {
                return None;
            };
            let initialize = generator.initialize() as usize;
            let header = generator.header() as usize;
            let latch = generator.latch() as usize;
            let exit = generator.exit() as usize;
            if flow.entry == header
                || !flow.reachable[initialize]
                || flow.skip_action[initialize]
                || incoming[header] != 2
                || flow.successors[initialize].as_slice() != [header]
                || flow.successors[latch].as_slice() != [header]
                || !flow.reachable[latch]
                || !matches!(plan.blocks()[header].action(),
                    Action::Scalar(mech_engine::native_artifact::NativeMatchAction::None))
                || !owners.retire_on_edge(initialize, header).is_empty()
                || !owners.retire_after(header).is_empty()
                || self.generators.canonical(region.collection).is_some()
                || self.diagonal_overwrites.contains_key(&region.collection)
            {
                return None;
            }
            let queries_source_order = rectangle.mask.as_ref().is_some_and(|mask| mask.edge().is_none())
                || matches!(rectangle.rows, RectangleRows::Current { .. })
                || rectangle.row_reuse.is_some();
            Some(FirstRectangle {
                initialize,
                header,
                exit,
                repeated_source_order_query: queries_source_order && flow.can_revisit(initialize),
            })
        }).collect()
    }

    pub(super) fn first_rectangle<M: Module>(
        &self,
        module: &mut M,
        range_runs: &mut Vec<serde_json::Value>,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        prepared: &PreparedNativeProgram,
        first: &FirstRectangle,
        exit: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let region = prepared.metadata().numeric_maps.at_header(first.header)
            .expect("proved fixed rectangular region");
        let rectangle = self.rectangles[region.collection as usize].as_ref()
            .expect("proved fixed rectangular builder");
        self.rectangular_map(
            module, range_runs, b, words, layout, arrays, prepared.plan(), region, rectangle,
            self.cursor(region.iteration)?, exit, error,
        )
    }

    pub fn header<M: Module>(
        &self,
        module: &mut M,
        range_runs: &mut Vec<serde_json::Value>,
        tail: Option<&Tail>,
        pipeline: Option<&Pipeline<'_>>,
        expansion: Option<&ExpansionChain<'_>>,
        fusion: Option<&Fusion>,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        prepared: &PreparedNativeProgram,
        initial: &BTreeMap<usize, Initial>,
        kernel: Option<&Kernel>,
        affine_fill: Option<&super::integer_windows::Fill>,
        reuse_pointwise_source: bool,
        first_rectangle_emitted: bool,
        certified_cursor: bool,
        production_allocation: Option<cranelift_codegen::ir::SourceLoc>,
        allocation_counts: &mut Vec<(Inst, Value)>,
        iteration: u32,
        body: Block,
        exit: Block,
        error: Block,
    ) -> Result<bool, NativeCompileError> {
        let cursor = self.cursor(iteration)?;
        if !certified_cursor {
        if let Some((collection, overwrite)) = self
            .diagonal_overwrites
            .iter()
            .find(|(_, proof)| proof.iteration == iteration)
        {
            overwrite.emit(module, b, words, self, arrays, *collection, cursor, exit, error)?;
        }
        self.generators.emit(module, self, b, words, layout, arrays, prepared, iteration, cursor, exit, error)?;
        if let Some(proof) = self.uniform_f64.iter().find(|p| p.iteration() == iteration) {
            let index = b.use_var(cursor.index);
            let fresh = b.ins().icmp_imm(IntCC::Equal, index, 0);
            let fill = b.create_block();
            let ordinary = b.create_block();
            let declined = b.create_block();
            b.append_block_param(declined, types::I64);
            b.set_cold_block(declined);
            b.ins().brif(fresh, fill, &[], ordinary, &[]);
            b.switch_to_block(fill);
            self.fill_uniform(
                b, words, layout, arrays, prepared.plan(), initial, proof, cursor, exit, declined, error, None, allocation_counts,
            )?;
            // The speculative capacity may be denied. Continue at the
            // original generator, whose append owns its exact source error.
            b.switch_to_block(declined);
            b.ins().jump(ordinary, &[]);
            b.switch_to_block(ordinary);
        }
        }
        if !certified_cursor && let Some(proof) = prepared
            .metadata()
            .uniform_word_collections
            .iter()
            .find(|p| p.iteration() == iteration)
        {
            return self.fill_uniform(
                b, words, layout, arrays, prepared.plan(), initial, proof, cursor, exit, error, error,
                production_allocation, allocation_counts,
            );
        } else {
            if let Some(kernel) = kernel {
                let index = b.use_var(cursor.index);
                let count = b.use_var(cursor.count);
                let old = self.view(b, kernel.proof.collection);
                let source = (0..6)
                    .map(|lane| words.read(b, layout.slot(kernel.proof.source) + lane))
                    .collect::<Vec<_>>();
                let mut fresh = b.ins().icmp_imm(IntCC::Equal, index, 0);
                for value in [old[1], old[2], old[5]] {
                    let empty = b.ins().icmp_imm(IntCC::Equal, value, 0);
                    fresh = b.ins().band(fresh, empty);
                }
                let same = b.ins().icmp(IntCC::Equal, count, source[1]);
                fresh = b.ins().band(fresh, same);
                let fast = b.create_block();
                let ordinary = b.create_block();
                b.ins().brif(fresh, fast, &[], ordinary, &[]);
                b.switch_to_block(fast);
                let fill = b.create_block();
                b.ins().brif(count, fill, &[], exit, &[]);
                b.switch_to_block(fill);
                // This is the existing collection result capacity, including
                // its minimum-four and power-of-two growth geometry. Total
                // scalar bodies permit one physical allocation, as in the
                // ordinary admitted collection; no source error is advanced.
                let four = b.ins().iconst(types::I64, 4);
                let minimum = b.ins().umax(count, four);
                let prior = b.ins().iadd_imm(minimum, -1);
                let leading = b.ins().clz(prior);
                let bits = b.ins().iconst(types::I64, 64);
                let shift = b.ins().isub(bits, leading);
                let fits = b.ins().icmp_imm(IntCC::UnsignedLessThan, shift, 64);
                guard(b, fits, error, 1);
                let one = b.ins().iconst(types::I64, 1);
                let capacity = b.ins().ishl(one, shift);
                let element = layout
                    .ty(
                        prepared.plan().collections()[kernel.proof.collection as usize]
                            .output()
                            .get(),
                    )
                    .element()?;
                if element.packed_bytes != Some(kernel.proof.output_width.into()) {
                    return Err(backend("compact word sink differs from its total proof"));
                }
                let mut view = if reuse_pointwise_source
                    && layout.ty(kernel.proof.source).element()? == element
                {
                    arrays.last_use_destination(b, &source, capacity, element, None, error)?
                } else {
                    arrays.allocate(b, capacity, element, false, error)?
                };
                kernel.emit(module, b, words, layout, source[0], view[0], count, error)?;
                view[1] = count;
                view[4] = count;
                self.replace(b, arrays, kernel.proof.collection, &view, error);
                b.def_var(cursor.index, count);
                b.ins().jump(exit, &[]);
                b.switch_to_block(ordinary);
            }
            let plan = prepared.plan();
            let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else {
                return Err(backend("compact loop header has no collection cursor"));
            };
            if let Some(region) = prepared.metadata().numeric_maps.at_header(generator.header() as usize)
                .or_else(|| self.large_maps.iter().find(|r| r.iteration == iteration))
            {
                if let Some(rectangle) = &self.rectangles[region.collection as usize] {
                    if !first_rectangle_emitted {
                        self.rectangular_map(
                            module, range_runs, b, words, layout, arrays, plan, region, rectangle, cursor, exit, error,
                        )?;
                    }
                } else if self.linear_maps.contains(&iteration) {
                    self.linear_map(module, range_runs, tail, pipeline, expansion, fusion, b, words, layout, arrays, plan, region, cursor, affine_fill, exit, error)?;
                }
            }
            let index = b.use_var(cursor.index);
            let count = b.use_var(cursor.count);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, index, count);
            b.ins().brif(more, body, &[], exit, &[]);
        }
        Ok(false)
    }
}
