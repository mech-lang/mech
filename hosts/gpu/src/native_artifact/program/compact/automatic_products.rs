//! Caller-independent storage for proved, fully overwritten product graphs.
//! The two ABI adapters enter the same numerical function after checking the
//! source geometry. The function receives only pointers, extents and offsets.
use super::{
    View, cell_count,
    storage::{Op, Placement, Plan},
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::compilation_inputs::CompilationInputs,
    compact_runtime::INVALID,
    compiler::{backend, compiled_stack_bytes, f64_arithmetic, guard, offset},
    program::{
        codegen::{
            numeric_minimal::UNSUPPORTED,
            numeric_product,
            numeric_product_epilogues::{
                CompactProductCell, PANEL_COLUMNS, emit_compact_panel, emit_compact_product_column,
            },
        },
        compact::{
            arrays::{self, Arrays},
            layout::Layout,
        },
        prepare::numeric_product_epilogues::Source,
    },
};
use cranelift_codegen::ir::{
    AbiParam, Block, InstBuilder, MemFlags, Signature, StackSlotData, StackSlotKind, Value,
    condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Linkage, Module};
use serde_json::{Value as Json, json};
use std::collections::BTreeMap;

#[path = "automatic_product_rows.rs"]
mod row_tiles;

const STACK_LIMIT: usize = 8 * 1024;
const DIRECT: &str = "mech_compact_f64_into_v1";
const BODY: &str = "mech_compact_f64_products";
const STREAM_BODY: &str = "mech_compact_f64_streamed_product_column";
/// The caller binds each matrix from an initialized shared F64 slice. The
/// canonical packet keeps length and capacity equal, with a zero owner word.
/// The loan is synchronous and disjoint from the heap and result packet.
/// Geometry and source allocation failures remain in the compact call.
const BORROWED_F64_PACKET: &str = "mech_compact_borrowed_f64_packet_v1";
const GENERIC_BORROWED_PRODUCT: &str = "mech_compact_generic_borrowed_product";

pub(in crate::native_artifact::program::compact) const DYNAMIC: &str =
    "mech_compact_closed_dynamic";

pub(in crate::native_artifact::program::compact) fn refusal(plan: &Plan) -> Option<&'static str> {
    if plan.epilogues.is_empty()
        && plan.combined_vector.is_none()
        && (!plan.steps.iter().all(|s| matches!(s.op, Op::Product))
            || !plan.inputs.iter().all(|p| p.matrix))
    {
        return Some(
            "automatic lowering requires a graph of ordered products with supported pointwise epilogues",
        );
    }
    if plan
        .fixed_scratch_bytes
        .is_some_and(|bytes| bytes > STACK_LIMIT)
    {
        return Some("fixed intermediate storage exceeds the automatic stack tier");
    }
    // The shape packet is also automatic storage. Bound it independently of
    // the source graph size before creating a stack slot in either adapter.
    if plan.inputs.len() + 3 * product_count(plan) + plan.scratch_slots.saturating_sub(1) > 256 {
        return Some("product shape packet exceeds the automatic stack tier");
    }
    None
}

fn terminal_epilogue(plan: &Plan) -> bool {
    plan.scratch_slots == 0
        && plan.epilogues.len() == 1
        && plan
            .epilogues
            .get(&0)
            .is_some_and(|tail| tail.last + 1 == plan.steps.len())
        && plan
            .steps
            .first()
            .is_some_and(|step| !step.transposed_left && step.transpose_checks.is_empty())
        && plan
            .steps
            .last()
            .is_some_and(|step| step.placement == Placement::Result)
}

fn product_count(plan: &Plan) -> usize {
    plan.steps
        .iter()
        .filter(|s| matches!(s.op, Op::Product))
        .count()
}

fn signature<M: Module>(module: &M, inputs: usize, results: usize) -> Signature {
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); inputs];
    signature.returns = vec![AbiParam::new(types::I64); results];
    signature
}

fn frame(b: &mut FunctionBuilder<'_>, bytes: usize) -> Result<Value, NativeCompileError> {
    let size = u32::try_from(bytes).map_err(backend)?;
    let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, size, 3));
    Ok(b.ins().stack_addr(types::I64, slot, 0))
}

fn load(
    b: &mut FunctionBuilder<'_>,
    pointer: Value,
    cell: usize,
) -> Result<Value, NativeCompileError> {
    Ok(b.ins()
        .load(types::I64, MemFlags::new(), pointer, offset(cell)?))
}

fn checked_site(
    b: &mut FunctionBuilder<'_>,
    errors: &mut Vec<(Block, usize)>,
    site: usize,
) -> Block {
    let block = b.create_block();
    b.append_block_param(block, types::I64);
    b.set_cold_block(block);
    errors.push((block, site));
    block
}

#[derive(Clone, Copy)]
struct Shape {
    rows: Value,
    columns: Value,
    count: Value,
}

#[derive(Default)]
struct Operands {
    shapes: BTreeMap<u32, Shape>,
    pointers: BTreeMap<u32, Value>,
    ranges: Vec<(Value, Value)>,
}

impl Operands {
    fn shape(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        input: Value,
        source: u32,
        error: Block,
        borrowed_f64: bool,
    ) -> Result<Shape, NativeCompileError> {
        if let Some(&shape) = self.shapes.get(&source) {
            return Ok(shape);
        }
        let port = plan
            .inputs
            .iter()
            .find(|p| p.value == source)
            .ok_or_else(|| backend("automatic product lacks a current input"))?;
        let at = port.packet_offset;
        let data = load(b, input, at)?;
        let shape = if port.matrix {
            let count = load(b, input, at + 1)?;
            let capacity = if borrowed_f64 {
                count
            } else {
                load(b, input, at + 2)?
            };
            let rows = load(b, input, at + 3)?;
            let columns = load(b, input, at + 4)?;
            if borrowed_f64 {
                let (cells, overflow) = b.ins().umul_overflow(rows, columns);
                let represents = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                let same = b.ins().icmp(IntCC::Equal, cells, count);
                let valid = b.ins().band(represents, same);
                guard(b, valid, error, INVALID);
            } else {
                View::validate(b, data, count, capacity, rows, columns, error);
            }
            if let Some(fixed) = port.fixed_shape {
                for (actual, exact) in [rows, columns].into_iter().zip(fixed) {
                    let ok = b.ins().icmp_imm(IntCC::Equal, actual, exact as i64);
                    guard(b, ok, error, INVALID);
                }
            }
            let bytes = b.ins().imul_imm(count, 8);
            let end = b.ins().iadd(data, bytes);
            self.ranges.push((data, end));
            Shape {
                rows,
                columns,
                count,
            }
        } else {
            let one = b.ins().iconst(types::I64, 1);
            Shape {
                rows: one,
                columns: one,
                count: one,
            }
        };
        self.pointers.insert(source, data);
        self.shapes.insert(source, shape);
        Ok(shape)
    }
}

struct Ready {
    arguments: Vec<Value>,
    ranges: Vec<(Value, Value)>,
    counts: Vec<Value>,
    result: Shape,
    streamed_column: Option<Value>,
}

fn prepare(
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
    input: Value,
    stack_bytes: usize,
    direct: bool,
    exact_epilogues: bool,
    borrowed_f64: bool,
    errors: &mut Vec<(Block, usize)>,
) -> Result<Ready, NativeCompileError> {
    let zero = b.ins().iconst(types::I64, 0);
    let mut values = Operands::default();
    let mut terms = Vec::new();
    let mut counts = Vec::new();
    let mut slot_bytes = vec![zero; plan.scratch_slots];
    let mut slot_sites = vec![0usize; plan.scratch_slots];
    let reused = direct && product_count(plan) - 1 > plan.scratch_slots;
    let mut growth = Vec::new();
    let mut streamed_column = None;
    for (ordinal, step) in plan.steps.iter().enumerate() {
        for view in &step.transpose_checks {
            let error = checked_site(b, errors, view.site);
            let shape = values.shape(b, plan, input, view.input, error, borrowed_f64)?;
            view.operation
                .check_shape(b, [shape.columns, shape.rows], error);
        }
        let error = checked_site(b, errors, step.site);
        let [left, right] = step.operands;
        let mut lhs = values.shape(b, plan, input, left, error, borrowed_f64)?;
        let rhs = values.shape(b, plan, input, right, error, borrowed_f64)?;
        if step.transposed_left {
            std::mem::swap(&mut lhs.rows, &mut lhs.columns);
        }
        let (rows, columns, admitted_count) = match step.op {
            Op::Product => {
                let conforms = b.ins().icmp(IntCC::Equal, lhs.columns, rhs.rows);
                guard(b, conforms, error, INVALID);
                (lhs.rows, rhs.columns, None)
            }
            Op::Broadcast(_) if exact_epilogues => {
                let scalar = |value| plan.inputs.iter().any(|p| p.value == value && !p.matrix);
                let shape = if scalar(left) {
                    rhs
                } else {
                    if !scalar(right) {
                        // This entry accepts only exact matrix epilogues. A
                        // different broadcast replays through the source CFG.
                        let rows = b.ins().icmp(IntCC::Equal, lhs.rows, rhs.rows);
                        let columns = b.ins().icmp(IntCC::Equal, lhs.columns, rhs.columns);
                        let exact = b.ins().band(rows, columns);
                        guard(b, exact, error, UNSUPPORTED);
                    }
                    lhs
                };
                let dimensions = b.ins().bor(shape.rows, shape.columns);
                let fits =
                    b.ins()
                        .icmp_imm(IntCC::UnsignedLessThanOrEqual, dimensions, u32::MAX as i64);
                guard(b, fits, error, INVALID);
                (shape.rows, shape.columns, Some(shape.count))
            }
            Op::Broadcast(_) => {
                let rows = super::broadcast_axis(b, lhs.rows, rhs.rows, error);
                let columns = super::broadcast_axis(b, lhs.columns, rhs.columns, error);
                // Scalars are values in the packet. The fused pointwise loads
                // require dense, exact shape for every matrix operand.
                for (operand, shape) in step.operands.into_iter().zip([lhs, rhs]) {
                    if plan.inputs.iter().any(|p| p.value == operand && !p.matrix) {
                        continue;
                    }
                    let r = b.ins().icmp(IntCC::Equal, shape.rows, rows);
                    let c = b.ins().icmp(IntCC::Equal, shape.columns, columns);
                    let exact = b.ins().band(r, c);
                    guard(b, exact, error, UNSUPPORTED);
                }
                (rows, columns, None)
            }
        };
        step.operation.check_shape(b, [rows, columns], error);
        let count = if let Some(count) = admitted_count {
            count
        } else {
            let count = cell_count(b, rows, columns, error);
            let fits = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                count,
                (isize::MAX / 8) as i64,
            );
            guard(b, fits, error, INVALID);
            count
        };
        values.shapes.insert(
            step.output,
            Shape {
                rows,
                columns,
                count,
            },
        );
        if matches!(step.op, Op::Product) {
            terms.extend([count, columns, lhs.columns]);
        }
        counts.push(count);
        if let Placement::Scratch(slot) = step.placement {
            let bytes = b.ins().imul_imm(count, 8);
            let bytes = if ordinal == 0 && plan.streams_column_product() {
                let single = b.ins().icmp_imm(IntCC::Equal, columns, 1);
                streamed_column = Some(single);
                b.ins().select(single, zero, bytes)
            } else {
                bytes
            };
            let grows = b
                .ins()
                .icmp(IntCC::UnsignedGreaterThan, bytes, slot_bytes[slot]);
            let previous = slot_bytes[slot];
            slot_bytes[slot] = b.ins().select(grows, bytes, previous);
            if reused {
                growth.push((step.site, slot_bytes[slot], previous));
            }
            slot_sites[slot] = step.site;
        }
    }
    // Unused source ports do not participate in any arithmetic. A null
    // pointer remains unobserved in the arithmetic packet for such a port.
    let mut arguments: Vec<_> = plan
        .inputs
        .iter()
        .map(|p| values.pointers.get(&p.value).copied().unwrap_or(zero))
        .collect();
    arguments.extend(terms);
    // Color order equals allocation order only when no slot is reused. On the
    // direct ABI, report the first source step whose growing color exceeds the
    // limit. Keep all geometry checks ahead of this route-specific refusal.
    let mut used = zero;
    for (site, maximum, previous) in growth {
        let increase = b.ins().isub(maximum, previous);
        used = b.ins().iadd(used, increase);
        // The preceding successful total fits the stack tier, and one matrix
        // is bounded by isize::MAX. Their sum cannot overflow a u64.
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, used, stack_bytes as i64);
        let error = checked_site(b, errors, site);
        guard(b, fits, error, UNSUPPORTED);
    }
    let mut cursor = zero;
    for (index, bytes) in slot_bytes.into_iter().enumerate() {
        if index != 0 {
            arguments.push(cursor);
        }
        if reused {
            // The cumulative sum of the final maxima was checked above.
            cursor = b.ins().iadd(cursor, bytes);
            continue;
        }
        let (end, overflow) = b.ins().uadd_overflow(cursor, bytes);
        let no_overflow = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, end, stack_bytes as i64);
        let ok = b.ins().band(no_overflow, fits);
        let error = checked_site(b, errors, slot_sites[index]);
        guard(b, ok, error, UNSUPPORTED);
        cursor = end;
    }
    Ok(Ready {
        arguments,
        ranges: values.ranges,
        counts,
        result: values.shapes[&plan.result],
        streamed_column,
    })
}

/// The selected intermediate stays private and appears exactly once in the
/// physical operand graph, as the final product's left input.
fn packed_left_edge(plan: &Plan) -> Option<(usize, usize)> {
    let consumer_at = plan.steps.len().checked_sub(1)?;
    let consumer = &plan.steps[consumer_at];
    if consumer.placement != Placement::Result
        || plan
            .steps
            .iter()
            .any(|step| !matches!(step.op, Op::Product) || !step.transpose_checks.is_empty())
    {
        return None;
    }
    let left = consumer.operands[0];
    let (producer_at, _) = plan.steps[..consumer_at]
        .iter()
        .enumerate()
        .find(|(_, step)| step.output == left && matches!(step.placement, Placement::Scratch(_)))?;
    let uses = plan
        .steps
        .iter()
        .flat_map(|step| step.operands)
        .filter(|&word| word == left)
        .count();
    (uses == 1).then_some((producer_at, consumer_at))
}

fn emit_combined_vector(
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
    inputs: &[Value],
    [rows, inner]: [Value; 2],
    output: Value,
) {
    let combined = plan
        .combined_vector
        .as_ref()
        .expect("proved shared-column plan");
    let port_value = |value| {
        let at = plan
            .inputs
            .iter()
            .position(|port| port.value == value)
            .expect("proved matrix input");
        inputs[at]
    };
    let matrices = combined.matrices.map(port_value);
    let column = port_value(combined.vector);
    let scalars: Vec<_> = plan
        .inputs
        .iter()
        .zip(inputs)
        .map(|(port, &value)| {
            (!port.matrix).then(|| b.ins().bitcast(types::F64, MemFlags::new(), value))
        })
        .collect();
    let done = b.create_block();
    numeric_product::emit_shared_column(
        b,
        matrices,
        column,
        output,
        rows,
        inner,
        done,
        |b, sums| {
            let mut values = Vec::from(sums);
            for &(op, sources) in &combined.ops {
                let [left, right] = sources.map(|source| match source {
                    Source::External(at) => scalars[at].expect("proved scalar epilogue input"),
                    Source::Node(at) => values[at],
                });
                values.push(f64_arithmetic(b, op, left, right));
            }
            *values.last().expect("proved result cell")
        },
    );
    b.switch_to_block(done);
}

#[derive(Clone, Copy)]
struct DenseProduct {
    rows: i64,
    columns: i64,
    inner: i64,
    height: usize,
}

impl DenseProduct {
    /// Propagate a rectangle across ordinary product edges independently of
    /// whether the preceding operation itself fits the register schedule.
    /// These are code generation hints. Each emitted tile checks the actual
    /// admitted dimensions, including on the public borrowed entry.
    fn stages(
        plan: &Plan,
        source: &mech_engine::native_artifact::NativeProgramArtifactPlan,
        compiler: &CompilationInputs,
        scratch_bytes: usize,
    ) -> BTreeMap<usize, Self> {
        let mut stages = BTreeMap::new();
        if !plan.epilogues.is_empty()
            || plan.combined_vector.is_some()
            || plan
                .steps
                .iter()
                .any(|s| s.transposed_left || !s.transpose_checks.is_empty())
        {
            return stages;
        }
        let mut shapes = BTreeMap::new();
        for port in plan.inputs.iter().filter(|p| p.matrix) {
            let hint = source
                .inputs()
                .iter()
                .find(|p| p.value().get() == port.value)
                .and_then(|input| compiler.matrix_shape(input.name()));
            if let Some(shape) = port.fixed_shape.or(hint) {
                shapes.insert(port.value, shape);
            }
        }
        for (i, step) in plan.steps.iter().enumerate() {
            let [Some([rows, inner]), Some([shared, columns])] =
                step.operands.map(|v| shapes.get(&v).copied())
            else {
                continue;
            };
            if !matches!(step.op, Op::Product)
                || inner != shared
                || !step.operation.admits_shape([rows, columns])
            {
                continue;
            }
            if matches!(step.placement, Placement::Scratch(_))
                && rows
                    .checked_mul(columns)
                    .is_none_or(|cells| cells > (scratch_bytes / 8) as u64)
            {
                // This hinted rectangle cannot use the automatic frame.
                continue;
            }
            shapes.insert(step.output, [rows, columns]);
            if let Some(tile) = Self::specialize(rows, inner, columns) {
                stages.insert(i, tile);
            }
        }
        stages
    }

    fn specialize(rows: u64, inner: u64, columns: u64) -> Option<Self> {
        if rows == 0
            || rows % 2 != 0
            || inner == 0
            || !(6..=numeric_product::MAX_PAIRED_COLUMNS as u64).contains(&columns)
            || columns % 2 != 0
        {
            return None;
        }
        // Each row group uses at most 24 vector accumulators. Bound each
        // matrix span before using its shape as a constant address stride.
        for (height, width) in [(rows, inner), (inner, columns), (rows, columns)] {
            height
                .checked_mul(width)
                .filter(|&cells| cells <= (isize::MAX / 8) as u64)?;
        }
        let quartet = numeric_product::PRODUCT_TILE_ROWS;
        let height = if rows % quartet as u64 == 0
            && (columns / 2) * quartet as u64 <= numeric_product::MAX_PAIRED_COLUMNS as u64
        {
            quartet
        } else {
            2
        };
        Some(Self {
            rows: rows as i64,
            columns: columns as i64,
            inner: inner as i64,
            height,
        })
    }

    fn emit(
        self,
        b: &mut FunctionBuilder<'_>,
        left: Value,
        right: Value,
        output: Value,
        [count, columns, inner]: [Value; 3],
        done: Block,
    ) {
        let cells_match = b
            .ins()
            .icmp_imm(IntCC::Equal, count, self.rows * self.columns);
        let width_matches = b.ins().icmp_imm(IntCC::Equal, columns, self.columns);
        let depth_matches = b.ins().icmp_imm(IntCC::Equal, inner, self.inner);
        let rectangle = b.ins().band(cells_match, width_matches);
        let exact = b.ins().band(rectangle, depth_matches);
        let fixed = b.create_block();
        let generic = b.create_block();
        b.ins().brif(exact, fixed, &[], generic, &[]);
        b.switch_to_block(fixed);
        numeric_product::emit_fixed_dense_rows(
            b,
            left,
            right,
            output,
            [self.rows, self.columns, self.inner],
            self.height,
            done,
        );
        b.switch_to_block(generic);
    }
}

fn body<M: Module>(
    module: &mut M,
    plan: &Plan,
    bytes: usize,
    stream_column: bool,
    row_tiling: Option<row_tiles::Schedule<'_>>,
    packed_edge: Option<(usize, usize, usize)>,
    dense: &BTreeMap<usize, DenseProduct>,
    panels: &[(usize, Option<u64>)],
) -> Result<(FuncId, Json), NativeCompileError> {
    let signature = signature(
        module,
        2 + usize::from(row_tiling.is_some() || packed_edge.is_some()),
        0,
    );
    let symbol = if stream_column {
        STREAM_BODY
    } else if packed_edge.is_some() {
        "mech_compact_f64_products_packed"
    } else {
        BODY
    };
    let allow_packed_rows = module.isa().name() == "aarch64" && cfg!(target_endian = "little");
    let id = module
        .declare_function(symbol, Linkage::Local, &signature)
        .map_err(backend)?;
    let mut context = module.make_context();
    context.func.signature = signature;
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut context.func, &mut fc);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let packet = b.block_params(entry)[0];
        let out = b.block_params(entry)[1];
        let mut pointers = BTreeMap::new();
        for (i, p) in plan.inputs.iter().enumerate() {
            pointers.insert(p.value, load(&mut b, packet, i)?);
        }
        if plan.combined_vector.is_some() {
            let at = plan.inputs.len();
            let rows = load(&mut b, packet, at)?;
            let inner = load(&mut b, packet, at + 2)?;
            let inputs: Vec<_> = plan
                .inputs
                .iter()
                .map(|port| pointers[&port.value])
                .collect();
            emit_combined_vector(&mut b, plan, &inputs, [rows, inner], out);
        } else if let Some(schedule) = row_tiling {
            let rows = b.block_params(entry)[2];
            let at = plan.inputs.len();
            let shape = [
                load(&mut b, packet, at + 1)?,
                load(&mut b, packet, at + 2)?,
                load(&mut b, packet, at + 4)?,
                load(&mut b, packet, at + 5)?,
            ];
            schedule.emit(
                &mut b,
                plan,
                shape,
                out,
                rows,
                bytes,
                &pointers,
                allow_packed_rows,
            )?;
        } else if stream_column {
            let [producer, consumer] = plan.steps.as_slice() else {
                return Err(backend("streamed product requires two ordered products"));
            };
            let inputs = [
                pointers[&consumer.operands[0]],
                pointers[&producer.operands[0]],
                pointers[&producer.operands[1]],
            ];
            let at = plan.inputs.len();
            let inner = load(&mut b, packet, at + 2)?;
            // The column admission proves the final cell count is its row count.
            let rows = load(&mut b, packet, at + 3)?;
            let shared = load(&mut b, packet, at + 5)?;
            let done = b.create_block();
            emit_compact_product_column(&mut b, inputs, out, rows, inner, shared, done);
            b.switch_to_block(done);
        } else {
            let mut slots = Vec::new();
            if plan.scratch_slots > 0 {
                // Even a statically empty matrix has an aligned address. It is
                // never dereferenced when its logical count is zero.
                let base = frame(&mut b, bytes.max(8))?;
                slots.push(base);
                for i in 1..plan.scratch_slots {
                    let at = plan.inputs.len() + 3 * product_count(plan) + i - 1;
                    let offset = load(&mut b, packet, at)?;
                    slots.push(b.ins().iadd(base, offset));
                }
            }
            let leaves: Vec<_> = plan
                .inputs
                .iter()
                .map(|p| (pointers[&p.value], !p.matrix))
                .collect();
            let wide_dense_tiles = plan.epilogues.is_empty()
                && !plan.steps.iter().any(|step| step.transposed_left)
                && (plan.steps.len() == 1 || (plan.scratch_slots > 0 && product_count(plan) > 1));
            let private_right = packed_edge.and_then(|(left, consumer, _)| {
                let right = plan.steps[consumer].operands[1];
                plan.steps[..consumer]
                    .iter()
                    .enumerate()
                    .position(|(i, step)| {
                        i != left
                            && step.output == right
                            && matches!(step.placement, Placement::Scratch(_))
                    })
            });
            let mut at = plan.inputs.len();
            for (i, step) in plan.steps.iter().enumerate() {
                if !matches!(step.op, Op::Product) {
                    continue;
                }
                let epilogue = plan.epilogues.get(&i);
                let result = epilogue.map_or(step, |e| &plan.steps[e.last]);
                let count = load(&mut b, packet, at)?;
                let columns = load(&mut b, packet, at + 1)?;
                let inner = load(&mut b, packet, at + 2)?;
                at += 3;
                let destination = match result.placement {
                    Placement::Scratch(s) => slots[s],
                    Placement::Result => out,
                    Placement::Cell => {
                        return Err(backend("product group has no materialized output"));
                    }
                };
                let done = b.create_block();
                let left = pointers[&step.operands[0]];
                let right = pointers[&step.operands[1]];
                let packed_stage =
                    packed_edge.filter(|&(producer, consumer, _)| i == producer || i == consumer);
                // Packed edges have a different physical layout. All other
                // stages, including the private right operand, are row-major.
                if packed_stage.is_none()
                    && let Some(tile) = dense.get(&i)
                {
                    tile.emit(
                        &mut b,
                        left,
                        right,
                        destination,
                        [count, columns, inner],
                        done,
                    );
                }
                if let Some((producer, _, scratch_offset)) = packed_stage {
                    let rows = b.block_params(entry)[2];
                    let packs_output = i == producer;
                    let scratch =
                        packs_output.then(|| b.ins().iadd_imm(slots[0], scratch_offset as i64));
                    numeric_product::packed_rows::emit_admitted(
                        &mut b,
                        left,
                        right,
                        destination,
                        rows,
                        columns,
                        inner,
                        scratch,
                        packs_output,
                        done,
                    );
                } else if private_right == Some(i) {
                    numeric_product::emit_private_right_product(
                        &mut b,
                        left,
                        right,
                        destination,
                        count,
                        columns,
                        inner,
                        done,
                    );
                } else if wide_dense_tiles {
                    numeric_product::emit_wide_dense(
                        &mut b,
                        left,
                        right,
                        destination,
                        count,
                        columns,
                        inner,
                        done,
                    );
                } else if let Some(epilogue) = epilogue {
                    let cell = CompactProductCell {
                        ops: &epilogue.ops,
                        inputs: &leaves,
                        transposed_left: step.transposed_left,
                    };
                    if let Some(&(_, depth)) = panels.iter().find(|&&(index, _)| index == i) {
                        emit_compact_panel(
                            &mut b,
                            left,
                            right,
                            destination,
                            count,
                            columns,
                            inner,
                            &cell,
                            depth,
                            done,
                        );
                    }
                    numeric_product::emit_epilogue(
                        &mut b,
                        left,
                        right,
                        destination,
                        count,
                        columns,
                        inner,
                        &cell,
                        true,
                        true,
                        done,
                    );
                } else {
                    numeric_product::emit(
                        &mut b,
                        left,
                        right,
                        destination,
                        count,
                        columns,
                        inner,
                        true,
                        true,
                        step.transposed_left,
                        done,
                    );
                }
                b.switch_to_block(done);
                pointers.insert(result.output, destination);
            }
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    module.define_function(id, &mut context).map_err(backend)?;
    let compiled = context
        .compiled_code()
        .ok_or_else(|| backend("automatic product body missing native code"))?;
    Ok((
        id,
        json!({"symbol":symbol,"code_bytes":compiled.code_info().total_size,
        "stack_bytes":compiled_stack_bytes(&compiled.buffer)?}),
    ))
}

fn disjoint(b: &mut FunctionBuilder<'_>, begin: Value, end: Value, a: Value, z: Value) -> Value {
    let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, a);
    let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, z, begin);
    let separate = b.ins().bor(before, after);
    let empty = b.ins().icmp(IntCC::Equal, a, z);
    let no_write = b.ins().icmp(IntCC::Equal, begin, end);
    let empty = b.ins().bor(empty, no_write);
    b.ins().bor(separate, empty)
}

fn product_matrix_fields(plan: &Plan) -> Option<u64> {
    plan.inputs
        .iter()
        .filter(|port| port.matrix)
        .try_fold(0u64, |mask, port| {
            let shift = u32::try_from(port.packet_offset).ok()?;
            Some(mask | 1u64.checked_shl(shift)?)
        })
}

/// Start bringing the borrowed operands of a product chain into cache
/// while the call still has to reserve its result. Limit the combined
/// lookahead to one Apple silicon page and issue a hint only for a cell
/// inside the admitted span. This runs inside the numerical entry.
fn prefetch_product_inputs(
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
    input: Value,
    ready: &Ready,
) -> Result<(), NativeCompileError> {
    const PAGE_BYTES: usize = 16 * 1024;
    const LINE_BYTES: usize = 128;
    let matrices = plan
        .inputs
        .iter()
        .zip(&ready.arguments)
        .filter(|(p, _)| p.matrix && plan.steps.iter().any(|s| s.operands.contains(&p.value)))
        .collect::<Vec<_>>();
    let Some(lines) = (PAGE_BYTES / LINE_BYTES).checked_div(matrices.len()) else {
        return Ok(());
    };
    if lines == 0 {
        return Ok(());
    }
    let zero = b.ins().iconst(types::I64, 0);
    let limit = b.ins().iconst(types::I64, (lines * LINE_BYTES / 8) as i64);
    for (port, &base) in matrices {
        let count = load(b, input, port.packet_offset + 1)?;
        let end = b.ins().umin(count, limit);
        let body = b.create_block();
        let done = b.create_block();
        let offset = b.append_block_param(body, types::I64);
        b.ins().brif(end, body, &[zero.into()], done, &[]);
        b.switch_to_block(body);
        let bytes = b.ins().ishl_imm(offset, 3);
        let address = b.ins().iadd(base, bytes);
        b.ins().prefetch_read(address);
        let next = b.ins().iadd_imm(offset, (LINE_BYTES / 8) as i64);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins().brif(more, body, &[next.into()], done, &[]);
        b.switch_to_block(done);
    }
    Ok(())
}

fn wrapper<M: Module>(
    module: &mut M,
    compiler_inputs: &CompilationInputs,
    plan: &Plan,
    layout: &Layout,
    bytes: usize,
    observe: bool,
    name: &str,
    body: FuncId,
    streamed_body: Option<FuncId>,
    packed: Option<(FuncId, (usize, usize, usize))>,
    row_schedule: Option<row_tiles::Schedule<'_>>,
    owned_dense_output: bool,
    fallback: Option<FuncId>,
    borrowed_f64: bool,
    exact: Option<&row_tiles::ExactLayout>,
    prefetch: bool,
) -> Result<(FuncId, Json), NativeCompileError> {
    let signature = signature(module, 3, 2);
    let linkage = if name == GENERIC_BORROWED_PRODUCT {
        Linkage::Local
    } else {
        Linkage::Export
    };
    let id = module
        .declare_function(name, linkage, &signature)
        .map_err(backend)?;
    let mut context = module.make_context();
    context.func.signature = signature;
    let mut fc = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut context.func, &mut fc);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let normal = fallback.is_some();
        let row_tiled = row_schedule.is_some();
        let combined = plan.combined_vector.is_some();
        // Each admitted schedule below fully overwrites the terminal product bank.
        let terminal_product_inputs = if row_tiled
            || packed.is_some()
            || owned_dense_output
            || (borrowed_f64 && (terminal_epilogue(plan) || combined))
        {
            product_matrix_fields(plan)
        } else {
            None
        };
        let inline_result = normal
            && !observe
            && (streamed_body.is_some() || terminal_product_inputs.is_some())
            && cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().default_call_conv() == cranelift_codegen::isa::CallConv::AppleAarch64;
        let bounded_route = fallback
            .filter(|_| {
                combined || (!inline_result && plan.steps.iter().any(|s| s.transposed_left))
            })
            .map(|id| (b.create_block(), module.declare_func_in_func(id, b.func)));
        if let Some((target, _)) = bounded_route {
            // Preserve the order and failure origins of caller-funded source
            // allocations when the faster schedule omits intermediates.
            let mode =
                arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
            let mode = module.declare_func_in_func(mode, b.func);
            let call = b.ins().call(mode, &[args[0]]);
            let bounded = b.inst_results(call)[0];
            let inspect = b.create_block();
            b.ins().brif(bounded, target, &[], inspect, &[]);
            b.switch_to_block(inspect);
        }
        let input = args[usize::from(normal)];
        let mut errors = Vec::new();
        let mismatch = exact.map(|_| {
            let block = b.create_block();
            b.set_cold_block(block);
            block
        });
        let ready = if let Some((exact, mismatch)) = exact.zip(mismatch) {
            exact.prepare(&mut b, plan, input, mismatch)?
        } else {
            prepare(
                &mut b,
                plan,
                input,
                bytes,
                !normal,
                combined || (inline_result && row_tiled),
                borrowed_f64,
                &mut errors,
            )?
        };
        let origin = plan.steps.last().unwrap().site;
        let error = checked_site(&mut b, &mut errors, origin);
        if prefetch && inline_result {
            prefetch_product_inputs(&mut b, plan, input, &ready)?;
        }
        if combined {
            let at = plan.inputs.len();
            let first_count = ready.arguments[at];
            let second_count = ready.arguments[at + 3];
            let columns = ready.arguments[at + 1];
            let one_column = b.ins().icmp_imm(IntCC::Equal, columns, 1);
            let same_rows = b.ins().icmp(IntCC::Equal, first_count, second_count);
            let compatible = b.ins().band(one_column, same_rows);
            guard(&mut b, compatible, error, UNSUPPORTED);
        }
        let allocation_error = b.create_block();
        b.append_block_param(allocation_error, types::I64);
        b.set_cold_block(allocation_error);
        let mut output = None;
        let storage = if normal && !inline_result {
            Some(Arrays::new(
                compiler_inputs,
                module,
                &mut b,
                args[0],
                observe,
            )?)
        } else {
            None
        };
        let pointer = if inline_result {
            let view = if exact.is_some() {
                // The shape proof admits a positive result and the borrowed
                // packet contract keeps every input disjoint from the heap.
                arrays::allocate_exact_borrowed_product_output(
                    module,
                    &mut b,
                    args[0],
                    ready.result.count,
                    ready.result.rows,
                    ready.result.columns,
                    allocation_error,
                )?
            } else if let Some(matrix_fields) = terminal_product_inputs {
                // The typed packet borrows all initialized input spans
                // disjointly from the heap. The raw entry checks each span.
                let fields = if borrowed_f64 { 0 } else { matrix_fields };
                let fields = b.ins().iconst(types::I64, fields as i64);
                let allocator = if owned_dense_output {
                    "mech_compact_allocate_owned_dense_product_output"
                } else {
                    "mech_compact_allocate_owned_row_product_output"
                };
                arrays::allocate_checked_f64_output(
                    module,
                    &mut b,
                    allocator,
                    args[0],
                    ready.result.count,
                    ready.result.rows,
                    ready.result.columns,
                    [input, fields],
                    allocation_error,
                )?
            } else {
                // A declined streamed reservation replays the original source.
                arrays::allocate_inline_f64_output(
                    module,
                    &mut b,
                    args[0],
                    ready.result.count,
                    ready.result.rows,
                    ready.result.columns,
                    allocation_error,
                )?
            };
            let pointer = view[0];
            output = Some(view.to_vec());
            pointer
        } else if let Some(storage) = &storage {
            storage.source(origin);
            let mut view = storage.allocate(
                &mut b,
                ready.result.count,
                layout.ty(plan.output_value).element()?,
                false,
                allocation_error,
            )?;
            view[1] = ready.result.count;
            view[3] = ready.result.rows;
            view[4] = ready.result.columns;
            let pointer = view[0];
            output = Some(view);
            pointer
        } else {
            let dst = args[1];
            let capacity = args[2];
            let ok = b.ins().icmp(
                IntCC::UnsignedGreaterThanOrEqual,
                capacity,
                ready.result.count,
            );
            guard(&mut b, ok, error, INVALID);
            let len = b.ins().imul_imm(ready.result.count, 8);
            let (end, overflow) = b.ins().uadd_overflow(dst, len);
            let ok = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            guard(&mut b, ok, error, INVALID);
            let low = b.ins().band_imm(dst, 7);
            let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
            let nonnull = b.ins().icmp_imm(IntCC::NotEqual, dst, 0);
            let empty = b.ins().icmp_imm(IntCC::Equal, len, 0);
            let valid = b.ins().band(aligned, nonnull);
            let valid = b.ins().bor(valid, empty);
            guard(&mut b, valid, error, INVALID);
            let packet_words = plan
                .inputs
                .last()
                .map(|p| p.packet_offset + if p.matrix { 6 } else { 1 })
                .unwrap_or(0);
            let packet_end = b.ins().iadd_imm(input, (8 * packet_words) as i64);
            // Every initialized input span is borrowed, including declared
            // inputs that do not appear in the numerical expression.
            for port in plan.inputs.iter().filter(|port| {
                port.matrix
                    && !plan
                        .steps
                        .iter()
                        .any(|step| step.operands.contains(&port.value))
            }) {
                let data = load(&mut b, input, port.packet_offset)?;
                let count = load(&mut b, input, port.packet_offset + 1)?;
                let capacity = load(&mut b, input, port.packet_offset + 2)?;
                let rows = load(&mut b, input, port.packet_offset + 3)?;
                let columns = load(&mut b, input, port.packet_offset + 4)?;
                View::validate(&mut b, data, count, capacity, rows, columns, error);
                let size = b.ins().imul_imm(count, 8);
                let limit = b.ins().iadd(data, size);
                let ok = disjoint(&mut b, dst, end, data, limit);
                guard(&mut b, ok, error, INVALID);
            }
            for (a, z) in ready
                .ranges
                .iter()
                .copied()
                .chain(std::iter::once((input, packet_end)))
            {
                let ok = disjoint(&mut b, dst, end, a, z);
                guard(&mut b, ok, error, INVALID);
            }
            dst
        };
        let packed = packed.map(|(function, (producer, _, scratch_offset))| {
            let p = plan.inputs.len() + 3 * producer;
            let producer_columns = ready.arguments[p + 1];
            let producer_inner = ready.arguments[p + 2];
            let mut eligible = numeric_product::packed_rows::admits(
                &mut b,
                ready.result.rows,
                producer_columns,
                producer_inner,
                ready.result.columns,
            );
            let offsets = plan.inputs.len() + 3 * product_count(plan);
            for (i, step) in plan.steps.iter().enumerate() {
                if let Placement::Scratch(slot) = step.placement {
                    let offset = if slot == 0 {
                        b.ins().iconst(types::I64, 0)
                    } else {
                        ready.arguments[offsets + slot - 1]
                    };
                    let extent = b.ins().imul_imm(ready.counts[i], 8);
                    let end = b.ins().iadd(offset, extent);
                    let fits = b.ins().icmp_imm(
                        IntCC::UnsignedLessThanOrEqual,
                        end,
                        scratch_offset as i64,
                    );
                    eligible = b.ins().band(eligible, fits);
                }
            }
            (function, eligible)
        });
        if combined && inline_result {
            // The borrowed adapter already holds the checked pointers and extents.
            let inner = ready.arguments[plan.inputs.len() + 2];
            emit_combined_vector(
                &mut b,
                plan,
                &ready.arguments,
                [ready.result.rows, inner],
                pointer,
            );
        } else if let Some((schedule, exact)) = row_schedule.zip(exact) {
            schedule.emit_exact(&mut b, plan, exact, &ready.arguments, pointer)?;
        } else if let Some(schedule) = row_schedule.filter(|_| inline_result) {
            // The checked adapter already has the admitted geometry and input
            // SSA values. The numerical schedule can consume them directly.
            let at = plan.inputs.len();
            let [producer_columns, producer_inner, columns, inner] =
                [1, 2, 4, 5].map(|lane| ready.arguments[at + lane]);
            let pointers = plan
                .inputs
                .iter()
                .zip(&ready.arguments)
                .map(|(port, &value)| (port.value, value))
                .collect();
            let allow_packed = module.isa().name() == "aarch64" && cfg!(target_endian = "little");
            schedule.emit(
                &mut b,
                plan,
                [producer_columns, producer_inner, columns, inner],
                pointer,
                ready.result.rows,
                bytes,
                &pointers,
                allow_packed,
            )?;
        } else {
            let packet = frame(&mut b, ready.arguments.len() * 8)?;
            for (i, arg) in ready.arguments.into_iter().enumerate() {
                b.ins().store(MemFlags::new(), arg, packet, offset(i)?);
            }
            let kernel = module.declare_func_in_func(body, b.func);
            if let Some((single, streamed_body)) = ready.streamed_column.zip(streamed_body) {
                let stream = b.create_block();
                let buffered = b.create_block();
                let complete = b.create_block();
                b.ins().brif(single, stream, &[], buffered, &[]);
                b.switch_to_block(stream);
                let streamed = module.declare_func_in_func(streamed_body, b.func);
                b.ins().call(streamed, &[packet, pointer]);
                b.ins().jump(complete, &[]);
                b.switch_to_block(buffered);
                b.ins().call(kernel, &[packet, pointer]);
                b.ins().jump(complete, &[]);
                b.switch_to_block(complete);
            } else if let Some((packed_body, eligible)) = packed {
                let alternate = b.create_block();
                let ordinary = b.create_block();
                let complete = b.create_block();
                b.ins().brif(eligible, alternate, &[], ordinary, &[]);
                b.switch_to_block(alternate);
                let packed = module.declare_func_in_func(packed_body, b.func);
                b.ins().call(packed, &[packet, pointer, ready.result.rows]);
                b.ins().jump(complete, &[]);
                b.switch_to_block(ordinary);
                b.ins().call(kernel, &[packet, pointer]);
                b.ins().jump(complete, &[]);
                b.switch_to_block(complete);
            } else if row_tiled {
                b.ins().call(kernel, &[packet, pointer, ready.result.rows]);
            } else {
                b.ins().call(kernel, &[packet, pointer]);
            }
        }
        if let Some(view) = output {
            if let Some(storage) = &storage {
                for (ordinal, (step, count)) in plan.steps.iter().zip(ready.counts).enumerate() {
                    if step.placement == Placement::Cell {
                        continue;
                    }
                    storage.source(step.site);
                    storage.work(&mut b, arrays::work_events::CELLS, |b| {
                        if ordinal == 0
                            && let Some(single) = ready.streamed_column
                        {
                            let zero = b.ins().iconst(types::I64, 0);
                            b.ins().select(single, zero, count)
                        } else {
                            count
                        }
                    });
                }
                storage.retain(&mut b, view[5]);
            }
            for (i, value) in view.into_iter().enumerate() {
                b.ins().store(MemFlags::new(), value, args[2], offset(i)?);
            }
        }
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[zero, zero]);
        let ordinary = bounded_route.or_else(|| {
            fallback.map(|id| (b.create_block(), module.declare_func_in_func(id, b.func)))
        });
        b.switch_to_block(allocation_error);
        if let Some((target, _)) = ordinary {
            // This was our only backing request. A denied reservation commits
            // neither a live owner nor an advance of the bounded workspace.
            // Replay from entry to preserve the first failing source operation.
            b.ins().jump(target, &[]);
        } else {
            let status = b.block_params(allocation_error)[0];
            let at = b.ins().iconst(types::I64, origin as i64);
            b.ins().return_(&[status, at]);
        }
        for (block, site) in errors {
            b.switch_to_block(block);
            if let Some((target, _)) = ordinary {
                b.ins().jump(target, &[]);
            } else {
                let status = b.block_params(block)[0];
                let at = b.ins().iconst(types::I64, site as i64);
                b.ins().return_(&[status, at]);
            }
        }
        if let Some((target, ordinary)) = ordinary {
            if let Some(mismatch) = mismatch {
                b.switch_to_block(mismatch);
                b.ins().jump(target, &[]);
            }
            b.switch_to_block(target);
            let call = b.ins().call(ordinary, &args);
            let values = b.inst_results(call).to_vec();
            b.ins().return_(&values);
        }
        b.seal_all_blocks();
        b.finalize();
    }
    module.define_function(id, &mut context).map_err(backend)?;
    let compiled = context
        .compiled_code()
        .ok_or_else(|| backend("automatic product adapter missing native code"))?;
    Ok((
        id,
        json!({"symbol":name,"code_bytes":compiled.code_info().total_size,
        "stack_bytes":compiled_stack_bytes(&compiled.buffer)?}),
    ))
}

pub(in crate::native_artifact::program::compact) fn define<M: Module>(
    module: &mut M,
    compiler_inputs: &CompilationInputs,
    plan: &Plan,
    layout: &Layout,
    observe: bool,
    symbol: &str,
    fallback: FuncId,
    source: &mech_engine::native_artifact::NativeProgramArtifactPlan,
) -> Result<Json, NativeCompileError> {
    let bytes = plan.fixed_scratch_bytes.unwrap_or(STACK_LIMIT);
    let row_tiling = row_tiles::Schedule::derive(plan);
    let dense = if module.isa().name() == "aarch64" && cfg!(target_endian = "little") {
        DenseProduct::stages(plan, source, compiler_inputs, bytes)
    } else {
        BTreeMap::new()
    };
    // Share the ordered product emitter with other native entries. Emit a
    // wider schedule only if a full panel is reachable. The ordinary path
    // remains available when the admitted runtime width is smaller.
    let mut panels = Vec::new();
    if module.isa().name() == "aarch64"
        && cfg!(target_endian = "little")
        && row_tiling.is_none()
        && plan.combined_vector.is_none()
    {
        let hints = |value| {
            let port = plan.inputs.iter().find(|p| p.value == value && p.matrix)?;
            let id = source.inputs().iter().find(|p| p.value().get() == value)?;
            port.fixed_shape
                .or_else(|| compiler_inputs.matrix_shape(id.name()))
        };
        for &i in plan.epilogues.keys() {
            let step = &plan.steps[i];
            if !step.transposed_left
                && let [Some([rows, inner]), Some([shared, columns])] = step.operands.map(hints)
                && inner > 0
                && inner == shared
                && rows >= numeric_product::PRODUCT_TILE_ROWS as u64
                && columns >= PANEL_COLUMNS as u64
            {
                let depth =
                    crate::native_artifact::program::codegen::numeric_schedule::product_term_band(
                        [rows, inner, columns],
                        numeric_product::PRODUCT_TILE_ROWS as u64,
                    );
                panels.push((i, depth));
            }
        }
    }
    let (math, math_info) = body(
        module, plan, bytes, false, row_tiling, None, &dense, &panels,
    )?;
    let packed_edge = if module.isa().name() == "aarch64"
        && cfg!(target_endian = "little")
        && let Some((producer, consumer)) = packed_left_edge(plan)
        && let Some(capacity) = bytes.checked_sub(numeric_product::packed_rows::SCRATCH_BYTES)
    {
        Some((producer, consumer, capacity & !15))
    } else {
        None
    };
    let packed = packed_edge
        .map(|edge| body(module, plan, bytes, false, None, Some(edge), &dense, &[]))
        .transpose()?;
    let packed_dispatch = packed.as_ref().map(|(id, _)| *id).zip(packed_edge);
    let streamed = plan
        .streams_column_product()
        .then(|| body(module, plan, 0, true, None, None, &BTreeMap::new(), &[]))
        .transpose()?;
    let streamed_body = streamed.as_ref().map(|(id, _)| *id);
    let standalone = dense.get(&0).filter(|_| plan.steps.len() == 1);
    let owned_dense_output = standalone.is_some_and(|shape| {
        use crate::native_artifact::compact_runtime::{
            INLINE_DENSE_RESULT_BYTES, INLINE_WIDE_RESULT_BYTES,
        };
        let bytes = shape.rows * shape.columns * 8;
        (INLINE_WIDE_RESULT_BYTES as i64 + 1..=INLINE_DENSE_RESULT_BYTES as i64).contains(&bytes)
    });
    let (_, call) = wrapper(
        module,
        compiler_inputs,
        plan,
        layout,
        bytes,
        observe,
        symbol,
        math,
        streamed_body,
        packed_dispatch,
        row_tiling,
        owned_dense_output,
        Some(fallback),
        false,
        None,
        false,
    )?;
    let (_, direct) = wrapper(
        module,
        compiler_inputs,
        plan,
        layout,
        bytes,
        false,
        DIRECT,
        math,
        streamed_body,
        packed_dispatch,
        row_tiling,
        false,
        None,
        false,
        None,
        false,
    )?;
    let mut info = json!({"selected":true,"plan":plan.summary(),"stack_tier_bytes":bytes,"arithmetic":math_info,
        "ordinary_entry":call,"direct_entry":direct,"ordinary_refusal":"original compact dynamic computation",
        "direct_contract":"NativeStatus(const u64 *input_packet, f64 *destination, u64 capacity_cells); caller supplies a readable aligned input_words packet and live input spans, an aligned writable nonempty destination, and synchronous lifetimes; the destination write span must be disjoint from the packet and every initialized input span; no writes on refusal",
        "direct_refusals":{"invalid_geometry_or_destination":INVALID,"temporary_capacity_exceeded":UNSUPPORTED}});
    if let Some(dense) = standalone {
        info["fixed_dense_product"] = json!({
            "rows": dense.rows,
            "columns": dense.columns,
            "terms": dense.inner,
            "row_tile": dense.height,
        });
    } else if !dense.is_empty() {
        info["fixed_dense_stages"] =
            json!(dense.iter().map(|(&step, tile)| json!({
            "step": step, "rows": tile.rows, "columns": tile.columns, "terms": tile.inner,
            "row_tile": tile.height,
            "packed_body": packed_edge.is_some_and(|(a, b, _)| step != a && step != b),
        })).collect::<Vec<_>>());
    }
    if plan.combined_vector.is_some() {
        info["combined_vector_products"] = json!({
            "shared_input": true, "required_columns": 1, "intermediate_buffers": 0,
        });
        info["direct_refusals"]["combined_vector_geometry"] = json!(UNSUPPORTED);
    }
    let borrowable = row_tiling.is_some()
        || terminal_epilogue(plan)
        || plan.combined_vector.is_some()
        || (packed.is_some() && product_matrix_fields(plan).is_some());
    if borrowable
        && !observe
        && cfg!(all(target_arch = "aarch64", target_os = "macos"))
        && module.isa().default_call_conv() == cranelift_codegen::isa::CallConv::AppleAarch64
    {
        let exact = row_tiling
            .filter(|_| product_matrix_fields(plan).is_some())
            .and_then(|schedule| schedule.specialize(plan, source, compiler_inputs, bytes));
        let replay = if exact.is_some() {
            let (id, generic) = wrapper(
                module,
                compiler_inputs,
                plan,
                layout,
                bytes,
                false,
                GENERIC_BORROWED_PRODUCT,
                math,
                streamed_body,
                packed_dispatch,
                row_tiling,
                false,
                Some(fallback),
                true,
                None,
                false,
            )?;
            info["generic_borrowed_product"] = generic;
            id
        } else {
            fallback
        };
        // The compact input-panel schedules can consume most of their
        // inputs within a few row groups. Generic fallback and streaming
        // kernels keep their original entry and access pattern.
        let prefetch = plan.scratch_slots > 0
            && product_count(plan) > 1
            && (exact.is_some() || !dense.is_empty());
        let (_, borrowed) = wrapper(
            module,
            compiler_inputs,
            plan,
            layout,
            bytes,
            false,
            BORROWED_F64_PACKET,
            math,
            streamed_body,
            packed_dispatch,
            row_tiling,
            false,
            Some(replay),
            true,
            exact.as_ref(),
            prefetch,
        )?;
        if prefetch {
            info["prefetch_borrowed_operands"] = json!(true);
        }
        if let Some(exact) = exact {
            info["specialized_matrix_shapes"] = exact.summary();
        }
        // The selected allocator can use a larger invocation-local owner.
        // The reservation is optional. Even for an exact plan the allocator
        // checks the actual length and falls back if the loan is occupied.
        if product_matrix_fields(plan).is_some()
            && let Some(result) = plan.result_reservation_bytes(|value| {
                let input = source.inputs().iter().find(|p| p.value().get() == value)?;
                compiler_inputs.matrix_shape(input.name())
            })
        {
            if let Some(request) = arrays::ResultReservation::for_bytes(result) {
                info["result_reservation"] = request.summary();
            }
        }
        info["borrowed_f64_packet"] = borrowed;
    }
    if !panels.is_empty() {
        info["ordered_epilogue_panels"] = json!({
            "steps":panels.iter().map(|p| p.0).collect::<Vec<_>>(),
            "rows":numeric_product::PRODUCT_TILE_ROWS, "columns":PANEL_COLUMNS,
        });
        let bands: Vec<_> = panels
            .iter()
            .filter_map(|&(step, d)| d.map(|terms| json!({"step": step, "maximum_terms": terms})))
            .collect();
        if !bands.is_empty() {
            info["ordered_epilogue_panels"]["term_bands"] = json!(bands);
        }
    }
    if let Some((_, arithmetic)) = packed {
        info["packed_intermediate"] = json!({
            "arithmetic": arithmetic,
            "selection": "complete four-row bands in an admitted private sole-use left operand",
        });
    }
    if let Some((_, arithmetic)) = streamed {
        info["streamed_column_product"] = json!({
            "arithmetic": arithmetic,
            "admission": "proved sole-use product, transposed left consumer, one result column",
            "reached_scratch_slots": 0,
        });
    }
    if let Some(schedule) = row_tiling {
        info["row_tiled_product_chain"] = schedule.summary();
    }
    if !plan.epilogues.is_empty() {
        info["direct_refusals"]["matrix_operand_requires_broadcast"] = json!(UNSUPPORTED);
        info["direct_refusal_order"] = json!(
            "The direct entry returns at the first unsupported source operation encountered. Later operations may have invalid geometry. The ordinary entry replays source order on refusal."
        );
    }
    Ok(info)
}
