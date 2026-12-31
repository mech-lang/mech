//! Typed independent cells over proved affine streams. Complete current map
//! admission is unchanged. A failed speculative window restarts the checked
//! DAG over immutable sources; only its private disjoint scratch was touched.
use super::*;
use super::super::numeric_phase_reductions::MapSquares;
mod fixed_line;
mod fixed_rows;
pub(in crate::native_artifact::program::codegen) use fixed_rows::RowBands;
pub(in crate::native_artifact::program::codegen) use fixed_line::RegisterBank;
mod row_pairs;
mod private_rows;
use private_rows::RowOrder;
mod selected_row;
mod stencil_pair;
pub(in crate::native_artifact::program) mod runs;
pub(in crate::native_artifact::program::codegen) use stencil_pair::{SplitLiteral, StencilPair, prove_alternating};
pub(in crate::native_artifact::program) use selected_row::Recipe as SelectedRow;
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{ConstantData, Endianness};
use super::super::numeric_phase_magnitude::ExactScales;
use crate::native_artifact::program::codegen::numeric_map::selection::Selection;
use crate::native_artifact::program::prepare::numeric_maps::dots::{
    CellPath, CellProgram, CellValue, Grouping,
};
use mech_engine::native_artifact::NativeScalarOp;

/// Compiler-private source proof for an in-place transactional cell kernel.
/// It grants alias permission to exactly one matrix stream and carries no
/// current pointer, owner or runtime admission. Every other overlap still fails.
/// The surrounding phase must restore entry state and replay on ANY decline.
pub(in crate::native_artifact::program::codegen) struct SameCell<'p>(CellWrite<'p>);

/// A proof for one private matrix stream. Only the staged emitter may
/// permute its rows. Masked and replayable maps still require SameCell.
pub(in crate::native_artifact::program::codegen) struct CellWrite<'p> {
    plan: &'p Plan,
    region: &'p Region,
    matrix: usize,
    recipe: CellProgram,
    maximum: [u64; 2],
    order: Dependency,
}
enum Dependency {
    Independent,
    Rows { shared: Option<Index> },
}
impl<'p> SameCell<'p> {
    pub(in crate::native_artifact::program::codegen) fn derive(
        plan: &'p Plan,
        region: &'p Region,
        matrix: usize,
    ) -> Option<Self> {
        if !region.range
            || region.output_width != 8
            || region.reduction.is_some()
            || !region.nested.is_empty()
            || region.matrices.get(matrix)?.width != 8
        {
            return None;
        }
        let value = region.matrices[matrix].value;
        let [_, rows, columns] = super::super::numeric_map::fixed_geometry(
            plan.values().get(value as usize)?.definition().body(),
        )?;
        let rectangular = region.rectangle.is_some();
        let maximum = if let Some(rectangle) = &region.rectangle {
            let [first, _, inner] = rectangle.fixed()?;
            if first != 1 || inner != rows {
                return None;
            }
            [columns, rows]
        } else {
            // A row-to-column vector transpose has the same physical scalar
            // order as the producer. A flat coordinate still names its cell.
            let transposed = region.transpose.is_some();
            match (rows, columns, transposed) {
                (rows, 1, true) => [rows, 1],
                (1, columns, false) => [columns, 1],
                _ => return None,
            }
        };
        let recipe = CellProgram::derive(plan, region)?;
        let coordinate = |index: &Index, axis| {
            index.expr == Expr::Coordinate(axis)
                && index.dependencies == [axis == 0, axis == 1]
        };
        if recipe.paths.is_empty()
            || recipe.paths.iter().any(|path| {
                path.reads.iter().any(|read| {
                    if read.matrix != matrix {
                        return false;
                    }
                    !match (read.indices.as_slice(), rectangular) {
                        ([row, column], true) => coordinate(row, 1) && coordinate(column, 0),
                        ([linear], false) => coordinate(linear, 0),
                        _ => false,
                    }
                })
            })
        {
            return None;
        }
        Some(Self(CellWrite {
            plan,
            region,
            matrix,
            recipe,
            maximum,
            order: Dependency::Independent,
        }))
    }
    pub(in crate::native_artifact::program::codegen) fn write(&self) -> &CellWrite<'p> {
        &self.0
    }
    pub(in crate::native_artifact::program::codegen) fn column_copy_source(
        &self,
        bound: u32,
    ) -> Option<usize> {
        if self.0.recipe.paths.len() != 2 {
            return None;
        }
        let path = self.0.recipe.paths.iter().find(|path| {
            matches!(path.predicates.as_slice(), [p]
                if p.axis == 0 && p.op == NativeScalarOp::U64Eq && p.bound == bound)
        })?;
        let [CellValue::Read(read)] = path.values.as_slice() else {
            return None;
        };
        let operand = path.reads.get(*read)?;
        let [row] = operand.indices.as_slice() else {
            return None;
        };
        (path.result == 0 && operand.matrix != self.0.matrix && row.expr == Expr::Coordinate(1))
            .then_some(operand.matrix)
    }
}

impl CellWrite<'_> {
    fn identity(&self, path: &CellPath) -> bool {
        matches!(self.order, Dependency::Independent)
            && matches!(path.values.as_slice(), [CellValue::Read(0)])
            && matches!(path.reads.as_slice(), [read] if read.matrix == self.matrix)
            && path.result == 0
    }

    fn matches(&self, plan: &Plan, region: &Region) -> bool {
        std::ptr::eq(self.plan, plan) && std::ptr::eq(self.region, region)
    }
}

/// Observe the final cell and any intermediate check whose failure could
/// disappear on the way to that cell. The original word DAG replays before
/// publication if a mask fires, preserving the source error and NaN payloads.
/// Keep scalar/vector masks separate so no lane reduction or branch is needed
/// inside a cell, row or path. These SSA values grant no scratch certificate.
#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::codegen) struct ResultMasks {
    scalar: cranelift_frontend::Variable,
    packed: cranelift_frontend::Variable,
    high_words: bool,
}
impl ResultMasks {
    pub(in crate::native_artifact::program::codegen) fn new(b: &mut FunctionBuilder<'_>) -> Self {
        Self::with_high_words(b, false)
    }

    fn with_high_words(b: &mut FunctionBuilder<'_>, high_words: bool) -> Self {
        let scalar = b.declare_var(types::I8);
        let kind = if high_words { types::I32X4 } else { types::I64X2 };
        let packed = b.declare_var(kind);
        let zero = b.ins().iconst(types::I8, 0);
        b.def_var(scalar, zero);
        let zero = b.ins().iconst(kind.lane_type(), 0);
        let zero = b.ins().splat(kind, zero);
        b.def_var(packed, zero);
        Self { scalar, packed, high_words }
    }

    pub(in crate::native_artifact::program::codegen) fn push(self, b: &mut FunctionBuilder<'_>, value: Value, vector: bool) {
        if vector && self.high_words {
            self.push_high_words(b, value, value);
            return;
        }
        let bad = super::super::numeric_product_epilogues::nonfinite_mask(b, value, vector);
        let variable = if vector { self.packed } else { self.scalar };
        let previous = b.use_var(variable);
        let combined = b.ins().bor(previous, bad);
        b.def_var(variable, combined);
    }
    fn push_high_words(self, b: &mut FunctionBuilder<'_>, first: Value, second: Value) {
        use super::super::numeric_phase_magnitude::HIGH_WORDS;
        let lanes = MemFlags::new().with_endianness(Endianness::Little);
        let high = b.func.dfg.immediates.push(ConstantData::from(HIGH_WORDS.as_slice()));
        let first = b.ins().bitcast(types::I8X16, lanes, first);
        let second = b.ins().bitcast(types::I8X16, lanes, second);
        let words = b.ins().shuffle(first, second, high);
        let words = b.ins().bitcast(types::I32X4, lanes, words);
        // The left shift drops the sign. All exponent bits remain, so
        // an unsigned maximum detects either sign of Infinity and every NaN.
        let magnitudes = b.ins().ishl_imm(words, 1);
        let previous = b.use_var(self.packed);
        let maximum = b.ins().umax(previous, magnitudes);
        b.def_var(self.packed, maximum);
    }

    pub(in crate::native_artifact::program::codegen) fn validate(self, b: &mut FunctionBuilder<'_>, slow: Block) {
        let packed = b.use_var(self.packed);
        let packed = if self.high_words {
            let inf = b.ins().iconst(types::I32, i64::from(0xffe0_0000u32));
            let limit = b.ins().splat(types::I32X4, inf);
            b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, packed, limit)
        } else {
            packed
        };
        let packed = b.ins().vany_true(packed);
        let scalar = b.use_var(self.scalar);
        let bad = b.ins().bor(scalar, packed);
        let good = b.create_block();
        b.ins().brif(bad, slow, &[], good, &[]);
        b.switch_to_block(good);
    }
}

fn evaluate(
    b: &mut FunctionBuilder<'_>,
    captures: &std::collections::BTreeMap<u32, Value>,
    path: &CellPath,
    vector: bool,
    read: impl FnMut(&mut FunctionBuilder<'_>, usize) -> Value,
) -> Result<Value, NativeCompileError> {
    evaluate_scales(b, captures, path, vector, None, read)
}

fn evaluate_scales(
    b: &mut FunctionBuilder<'_>,
    captures: &std::collections::BTreeMap<u32, Value>,
    path: &CellPath,
    vector: bool,
    exact: Option<&ExactScales>,
    read: impl FnMut(&mut FunctionBuilder<'_>, usize) -> Value,
) -> Result<Value, NativeCompileError> {
    evaluate_masked(b, captures, path, vector, exact, None, read)
}

fn evaluate_masked(
    b: &mut FunctionBuilder<'_>,
    captures: &std::collections::BTreeMap<u32, Value>,
    path: &CellPath,
    vector: bool,
    exact: Option<&ExactScales>,
    masks: Option<ResultMasks>,
    mut read: impl FnMut(&mut FunctionBuilder<'_>, usize) -> Value,
) -> Result<Value, NativeCompileError> {
    let mut values = Vec::<Value>::with_capacity(path.values.len());
    let mut pending = BTreeMap::new();
    for (at, node) in path.values.iter().enumerate() {
        if let Some(v) = exact.and_then(|proof| {
            proof.lower(b, &path.values, at, &mut pending, |i| values[i])
        }) {
            values.push(v);
            continue;
        }
        if let CellValue::Unary(NativeScalarOp::F64RequireFinite, input) = node {
            let value = values[*input];
            masks.ok_or_else(|| backend("checked cell has no replay mask"))?.push(b, value, vector);
            values.push(value);
            continue;
        }
        // Keep each source cell's arithmetic order through publication.
        values.push(evaluate_node(b, captures, node, vector, |at| values[at], &mut read)?);
    }
    Ok(values[path.result])
}

fn evaluate_node(
    b: &mut FunctionBuilder<'_>,
    captures: &std::collections::BTreeMap<u32, Value>,
    node: &CellValue,
    vector: bool,
    at_value: impl Fn(usize) -> Value,
    read: impl FnOnce(&mut FunctionBuilder<'_>, usize) -> Value,
) -> Result<Value, NativeCompileError> {
    let kind = if vector { types::F64X2 } else { types::F64 };
    let value = match *node {
        CellValue::Constant(bits) => {
            let value = b
                .ins()
                .f64const(cranelift_codegen::ir::immediates::Ieee64::with_bits(bits));
            if vector {
                b.ins().splat(kind, value)
            } else {
                value
            }
        }
        CellValue::Capture(id) => {
            let word = *captures
                .get(&id)
                .ok_or_else(|| backend("affine cell lost current F64 capture"))?;
            let value = b.ins().bitcast(types::F64, MemFlags::new(), word);
            if vector {
                b.ins().splat(kind, value)
            } else {
                value
            }
        }
        CellValue::Read(at) => read(b, at),
        CellValue::Unary(NativeScalarOp::F64Neg, at) => b.ins().fneg(at_value(at)),
        CellValue::Unary(NativeScalarOp::F64Sqrt, at) => b.ins().sqrt(at_value(at)),
        CellValue::Binary(op, [a, c]) => f64_arithmetic(b, op, at_value(a), at_value(c)),
        CellValue::CompareSelect { op, compared: [a, c], arms: [yes, no] } => {
            let condition = crate::native_artifact::compiler::f64_comparison(
                b, op, at_value(a), at_value(c),
            );
            if vector {
                let yes = b.ins().bitcast(types::I64X2, MemFlags::new(), at_value(yes));
                let no = b.ins().bitcast(types::I64X2, MemFlags::new(), at_value(no));
                let bits = b.ins().bitselect(condition, yes, no);
                b.ins().bitcast(types::F64X2, MemFlags::new(), bits)
            } else {
                b.ins().select(condition, at_value(yes), at_value(no))
            }
        }
        _ => return Err(backend("affine cell lost source-selected F64 operation")),
    };
    Ok(value)
}

/// Consume two consecutive F64 packs per iteration. A packed inner
/// stride and the full group bound are checked once per row. Remaining
/// columns keep their existing pair/scalar path and its ordered carry.
fn square_prefix(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    path: &CellPath,
    masks: ResultMasks,
    squares: MapSquares,
    prepared: &[streams::Prepared],
    row_reads: &[Option<Value>],
    packed: Value,
    columns: Value,
    row: Value,
    source_columns: Value,
    output: Value,
) -> Result<Value, NativeCompileError> {
    let zero = b.ins().iconst(types::I64, 0);
    let full = b.ins().band_imm(columns, -4);
    let count = b.ins().select(packed, full, zero);
    let bytes = b.ins().ishl_imm(count, 3);
    let group = b.create_block();
    let done = b.create_block();
    let at = b.append_block_param(group, types::I64);
    let sum = b.append_block_param(group, types::F64);
    let seed = b.use_var(squares.sum);
    let bases = prepared
        .iter()
        .zip(row_reads)
        .map(|(source, scalar)| {
            if let Some(value) = scalar {
                (true, b.ins().splat(types::F64X2, *value))
            } else {
                (false, source.row_base(b, row))
            }
        })
        .collect::<Vec<_>>();
    let row_index = b.ins().imul(row, source_columns);
    let displacement = b.ins().ishl_imm(row_index, 3);
    let destination = b.ins().iadd(output, displacement);
    let active = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
    b.ins().brif(active, group, &[zero.into(), seed.into()], done, &[]);
    b.switch_to_block(group);
    let flags = MemFlags::new();
    let inputs = bases
        .iter()
        .map(|&(broadcast, value)| {
            if broadcast {
                [value; 2]
            } else {
                let ptr = b.ins().iadd(value, at);
                let (first, second) = b.ins().load_f64x2_pair(types::F64X2, flags, ptr, 0);
                [first, second]
            }
        })
        .collect::<Vec<_>>();
    let first = evaluate(b, context.captures, path, true, |_, i| inputs[i][0])?;
    let second = evaluate(b, context.captures, path, true, |_, i| inputs[i][1])?;
    debug_assert!(masks.high_words);
    if !squares.check_completed_sum {
        masks.push_high_words(b, first, second);
    }
    let address = b.ins().iadd(destination, at);
    b.ins().store_f64x2_pair(flags, first, second, address, 0);
    let sum = super::paired_terms::add_pair(b, sum, first, first);
    let sum = super::paired_terms::add_pair(b, sum, second, second);
    b.def_var(squares.sum, sum);
    let next = b.ins().iadd_imm(at, 32);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, bytes);
    b.ins().brif(more, group, &[next.into(), sum.into()], done, &[]);
    b.switch_to_block(done);
    Ok(count)
}

fn window(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    masks: ResultMasks,
    path: &CellPath,
    matrices: &[(Value, Value, Value, Value)],
    first: [Value; 2],
    counts: [Value; 2],
    source_start: [Value; 2],
    source_columns: Value,
    rectangular: bool,
    output: Value,
    order: RowOrder,
    maximum: Option<[u64; 2]>,
    loop_bounds: &mut Vec<super::super::numeric_transaction::LoopBound>,
    squares: Option<MapSquares>,
) -> Result<(), NativeCompileError> {
    let work = b.create_block();
    let done = b.create_block();
    let nx = b.ins().icmp_imm(IntCC::NotEqual, counts[0], 0);
    let ny = b.ins().icmp_imm(IntCC::NotEqual, counts[1], 0);
    let active = b.ins().band(nx, ny);
    b.ins().brif(active, work, &[], done, &[]);
    b.switch_to_block(work);
    let mut prepared = Vec::new();
    for operand in &path.reads {
        let (p, n, r, c) = matrices[operand.matrix];
        prepared.push(streams::prepare(
            b,
            context,
            operand,
            [p, n, r, c],
            first[0],
            counts[0],
            rectangular.then_some((first[1], counts[1])),
        )?);
    }
    let mut packed = b.ins().iconst(types::I8, 1);
    for stream in &prepared {
        let contiguous = stream.packed_inner(b);
        packed = b.ins().band(packed, contiguous);
    }
    let column = b.ins().isub(first[0], source_start[0]);
    let row = b.ins().isub(first[1], source_start[1]);
    let row_base = b.ins().imul(row, source_columns);
    let index = b.ins().iadd(row_base, column);
    let bytes = b.ins().imul_imm(index, 8);
    let base = b.ins().iadd(output, bytes);
    let x = b.declare_var(types::I64);
    let y = b.declare_var(types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    // A row-only input and a column-only input permit two rows to reuse a
    // column load. Other cell paths keep their existing traversal.
    let has_rows = prepared
        .iter()
        .any(|s| s.inner_invariant() && !s.outer_invariant());
    let has_columns = prepared
        .iter()
        .any(|s| !s.inner_invariant() && s.outer_invariant());
    // Interleaving rows would reorder the consumer's additions. A paired
    // column still supplies two adjacent terms of the same ordered fold.
    let start_row = if squares.is_none() && rectangular && has_rows && has_columns {
        row_pairs::emit(
            b,
            context,
            path,
            masks,
            &prepared,
            packed,
            counts,
            base,
            source_columns,
            order,
            maximum,
            loop_bounds,
        )?
    } else {
        zero
    };
    b.def_var(y, start_row);
    let rows = b.create_block();
    let row_body = b.create_block();
    let head = b.create_block();
    let body = b.create_block();
    let pair = b.create_block();
    let single = b.create_block();
    let row_done = b.create_block();
    b.ins().jump(rows, &[]);
    b.switch_to_block(rows);
    let ordinal = b.use_var(y);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, ordinal, counts[1]);
    b.ins().brif(more, row_body, &[], done, &[]);
    b.switch_to_block(row_body);
    let at_y = order.physical(b, ordinal);
    // Current row, current immutable loans, already checked complete window.
    // Do not mark memory globally readonly: the enclosing phase can publish
    // into these banks after this complete scratch map has succeeded.
    let row_reads = prepared
        .iter()
        .map(|stream| {
            stream
                .inner_invariant()
                .then(|| stream.cell(b, zero, at_y, false))
        })
        .collect::<Vec<_>>();
    // Two packs per varying stream leave room for arithmetic and
    // validation. Only unrecorded, ordered maps use this extra backedge.
    let prefix = if let Some(squares) = squares
        && cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && prepared.len() <= 4
        && maximum.is_none()
    {
        square_prefix(
            b, context, path, masks, squares, &prepared, &row_reads, packed, counts[0],
            at_y, source_columns, base,
        )?
    } else {
        zero
    };
    b.def_var(x, prefix);
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let at_x = b.use_var(x);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, at_x, counts[0]);
    b.ins().brif(more, body, &[], row_done, &[]);
    b.switch_to_block(body);
    let remaining = b.ins().isub(counts[0], at_x);
    let two = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 2);
    let two = b.ins().band(two, packed);
    b.ins().brif(two, pair, &[], single, &[]);
    for (block, vector, step) in [(pair, true, 2), (single, false, 1)] {
        b.switch_to_block(block);
        let result = evaluate_masked(b, context.captures, path, vector, None, Some(masks), |b, at| match row_reads[at] {
            Some(value) if vector => b.ins().splat(types::F64.by(2).unwrap(), value),
            Some(value) => value,
            None => prepared[at].cell(b, at_x, at_y, vector),
        })?;
        if !squares.is_some_and(|squares| squares.check_completed_sum) {
            masks.push(b, result, vector);
        }
        if let Some(squares) = squares {
            let sum = b.use_var(squares.sum);
            let next = if vector {
                super::paired_terms::add_pair(b, sum, result, result)
            } else {
                let square = f64_arithmetic(b, NativeScalarOp::F64Mul, result, result);
                f64_arithmetic(b, NativeScalarOp::F64Add, sum, square)
            };
            b.def_var(squares.sum, next);
        }
        let row = b.ins().imul(at_y, source_columns);
        let at = b.ins().iadd(row, at_x);
        let bytes = b.ins().imul_imm(at, 8);
        let address = b.ins().iadd(base, bytes);
        b.ins().store(MemFlags::new(), result, address, 0);
        let next = b.ins().iadd_imm(at_x, step);
        b.def_var(x, next);
        b.ins().jump(head, &[]);
    }
    b.switch_to_block(row_done);
    let next = b.ins().iadd_imm(ordinal, 1);
    b.def_var(y, next);
    b.ins().jump(rows, &[]);
    b.switch_to_block(done);
    if let Some(maximum) = maximum {
        use super::super::numeric_transaction::LoopBound;
        loop_bounds.push(LoopBound {
            header: rows,
            latches: std::collections::BTreeSet::from([row_done]),
            maximum: maximum[1],
        });
        loop_bounds.push(LoopBound {
            header: head,
            latches: std::collections::BTreeSet::from([pair, single]),
            maximum: maximum[0],
        });
    }
    Ok(())
}
/// Returns in the original DAG's entry block. No runtime recipe is serialized.
pub(in crate::native_artifact::program::codegen) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    start: Value,
    count: Value,
    source_count: Value,
    inner_start: Value,
    inner_count: Value,
    output: Value,
    selection: Option<&Selection>,
    whole_initialized: Option<Value>,
    squares: Option<MapSquares>,
    complete: Block,
) -> Result<(), NativeCompileError> {
    emit_inner(
        b,
        Some(frame),
        region,
        plan,
        captures,
        matrices,
        start,
        count,
        source_count,
        inner_start,
        inner_count,
        output,
        selection,
        whole_initialized,
        None,
        None,
        squares,
        complete,
    )
    .map(|_| ())
}
pub(in crate::native_artifact::program::codegen) fn emit_recorded(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    start: Value,
    count: Value,
    source_count: Value,
    inner_start: Value,
    inner_count: Value,
    output: Value,
    selection: Option<&Selection>,
    whole_initialized: Option<Value>,
    maximum: [u64; 2],
    complete: Block,
) -> Result<Vec<super::super::numeric_transaction::LoopBound>, NativeCompileError> {
    emit_inner(
        b,
        Some(frame),
        region,
        plan,
        captures,
        matrices,
        start,
        count,
        source_count,
        inner_start,
        inner_count,
        output,
        selection,
        whole_initialized,
        None,
        Some(maximum),
        None,
        complete,
    )
}
pub(in crate::native_artifact::program::codegen) fn emit_transactional(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    start: Value,
    count: Value,
    source_count: Value,
    inner_start: Value,
    inner_count: Value,
    output: Value,
    selection: Option<&Selection>,
    whole_initialized: Option<Value>,
    same_cell: &SameCell<'_>,
    abort: Block,
    complete: Block,
) -> Result<Vec<super::super::numeric_transaction::LoopBound>, NativeCompileError> {
    emit_inner(
        b,
        Some(frame),
        region,
        plan,
        captures,
        matrices,
        start,
        count,
        source_count,
        inner_start,
        inner_count,
        output,
        selection,
        whole_initialized,
        Some((same_cell.write(), abort)),
        None,
        None,
        complete,
    )
}
/// Register-backed producers use one contiguous packed window. Prove its
/// loads and stores with the same recipe used by the ordinary emitter.
pub(in crate::native_artifact::program::codegen) fn register_window(
    grid: &crate::native_artifact::program::prepare::numeric_maps::dots::FixedCellWindows,
    views: &[super::super::numeric_phase_reductions::AdmittedView],
    target: usize,
) -> Option<(i32, usize)> {
    let windows = fixed_line::Window::derive(grid, views, target)?;
    let [window] = windows.as_slice() else { return None; };
    let (first, count) = window.register_span()?;
    (count % 2 == 0 && count <= 32).then_some((first, count))
}

fn rectangular_windows<'a>(
    grid: &'a crate::native_artifact::program::prepare::numeric_maps::dots::FixedCellWindows,
    geometries: &[[u64; 3]],
) -> Option<Vec<fixed_rows::Window<'a>>> {
    let binding = grid.bindings.as_slice();
    let mut budget = fixed_rows::NODE_BUDGET;
    grid.windows.iter().map(|tile| {
        fixed_rows::Window::derive(tile.start, tile.count, &tile.path, [tile.pitch, tile.repetitions], geometries, binding, &mut budget)
    }).collect()
}

pub(in crate::native_artifact::program::codegen) fn rectangular_rows_proved(
    grid: &crate::native_artifact::program::prepare::numeric_maps::dots::FixedCellWindows,
    geometries: &[[u64; 3]],
) -> bool {
    let binding = grid.bindings.as_slice();
    let mut budget = fixed_rows::NODE_BUDGET;
    grid.windows.iter().any(|tile| {
        fixed_rows::Window::derive(tile.start, tile.count, &tile.path, [tile.pitch, tile.repetitions], geometries, binding, &mut budget)
            .is_some()
    })
}

/// Emit the guarded, fixed partition using the existing affine SIMD paths.
pub(in crate::native_artifact::program::codegen) fn emit_fixed_windows(
    b: &mut FunctionBuilder<'_>,
    plan: &Plan,
    region: &Region,
    captures: &BTreeMap<u32, Value>,
    views: &[super::super::numeric_phase_reductions::AdmittedView],
    target: usize,
    grid: &crate::native_artifact::program::prepare::numeric_maps::dots::FixedCellWindows,
    destination: Value,
    bounded: Option<Value>,
    exact: Option<&ExactScales>,
    registers: Option<(&RegisterBank, usize)>,
    miss: Block,
) -> Result<(), NativeCompileError> {
    let mut captures = captures.clone();
    let columns = b.ins().iconst(types::I64, grid.columns as i64);
    for &(binding, extent) in &grid.bindings {
        captures.insert(binding, b.ins().iconst(types::I64, extent as i64));
    }
    let arithmetic = b.create_block();
    b.append_block_param(arithmetic, types::I64);
    let context = Context {
        plan, captures: &captures, slow: miss, arithmetic, maximum: None,
        loops: std::cell::RefCell::new(Vec::new()),
    };
    let rectangular = region.rectangle.is_some();
    let one = b.ins().iconst(types::I64, 1);
    let row_start = b.ins().iconst(types::I64, i64::from(rectangular));
    let masks = ResultMasks::new(b);
    let geometries = views.iter().map(|view| view.geometry).collect::<Vec<_>>();
    // Each reached writer consumes one unit of the shared precision
    // budget, including writers without a profitable contraction.
    let bounded = exact.map(|proof| proof.visit(b)).or(bounded);
    let bounded_rows = bounded.filter(|_| rectangular)
        .and_then(|admitted| Some((admitted, rectangular_windows(grid, &geometries)?)));
    if let Some((admitted, rows)) = bounded_rows {
        let fast = b.create_block();
        let checked = b.create_block();
        let join = b.create_block();
        b.set_cold_block(checked);
        b.ins().brif(admitted, fast, &[], checked, &[]);
        b.switch_to_block(fast);
        for row in &rows {
            row.emit(b, &context, None, views, grid.columns, destination, target, exact)?;
        }
        b.ins().jump(join, &[]);
        b.switch_to_block(checked);
        for row in &rows {
            row.emit(b, &context, Some(masks), views, grid.columns, destination, target, None)?;
        }
        masks.validate(b, miss);
        b.ins().jump(join, &[]);
        b.switch_to_block(join);
    } else if !rectangular && let Some(windows) = fixed_line::Window::derive(grid, views, target) {
        let registered = if let Some((bank, index)) = registers {
            use fixed_line::RegisterUse;
            let fast = b.create_block();
            let ordinary = b.create_block();
            let complete = b.create_block();
            b.ins().brif(bank.admitted, fast, &[], ordinary, &[]);
            b.switch_to_block(fast);
            let location = if index == target {
                RegisterUse::Produce(bank)
            } else {
                RegisterUse::Read { bank, matrix: index }
            };
            for window in &windows {
                window.emit(b, &context, None, views, destination, Some(location))?;
            }
            b.ins().jump(complete, &[]);
            b.switch_to_block(ordinary);
            Some(complete)
        } else {
            None
        };
        let join = if let Some(admitted) = bounded {
            let fast = b.create_block();
            let check = b.create_block();
            let join = b.create_block();
            b.set_cold_block(check);
            b.ins().brif(admitted, fast, &[], check, &[]);
            b.switch_to_block(fast);
            for window in &windows {
                window.emit(b, &context, None, views, destination, None)?;
            }
            b.ins().jump(join, &[]);
            b.switch_to_block(check);
            Some(join)
        } else {
            None
        };
        for window in windows {
            window.emit(b, &context, Some(masks), views, destination, None)?;
        }
        masks.validate(b, miss);
        if let Some(join) = join {
            b.ins().jump(join, &[]);
            b.switch_to_block(join);
        }
        if let Some(complete) = registered {
            b.ins().jump(complete, &[]);
            b.switch_to_block(complete);
        }
    } else {
        let matrices = views.iter().map(|view| view.words()).collect::<Vec<_>>();
        let binding = grid.bindings.as_slice();
        let mut row_budget = fixed_rows::NODE_BUDGET;
        for tile in &grid.windows {
            if rectangular && tile.repetitions == 1 && fixed_rows::broadcast(
                b, &context, masks, &tile.path, tile.start, tile.count, grid.columns,
                views, destination, target, &mut row_budget,
            )? {
                continue;
            }
            if rectangular && let Some(rows) = fixed_rows::Window::derive(
                tile.start, tile.count, &tile.path, [tile.pitch, tile.repetitions], &geometries, binding, &mut row_budget,
            ) {
                let join = if let Some(admitted) = bounded {
                    let fast = b.create_block();
                    let checked = b.create_block();
                    let join = b.create_block();
                    b.set_cold_block(checked);
                    b.ins().brif(admitted, fast, &[], checked, &[]);
                    b.switch_to_block(fast);
                    rows.emit(b, &context, None, views, grid.columns, destination, target, exact)?;
                    b.ins().jump(join, &[]);
                    b.switch_to_block(checked);
                    Some(join)
                } else {
                    None
                };
                rows.emit(b, &context, Some(masks), views, grid.columns, destination, target, None)?;
                if let Some(join) = join {
                    b.ins().jump(join, &[]);
                    b.switch_to_block(join);
                }
                continue;
            }
            let first_col = b.ins().iconst(types::I64, tile.start[0] as i64);
            let first_row = if rectangular {
                b.ins().iconst(types::I64, tile.start[1] as i64)
            } else {
                row_start
            };
            let count = tile.count.map(|value| b.ins().iconst(types::I64, value as i64));
            // Irregular affine streams still use checked per-window admission.
            let planes = (tile.repetitions > 1).then(|| {
                let header = b.create_block();
                let row = b.append_block_param(header, types::I64);
                b.ins().jump(header, &[first_row.into()]);
                b.switch_to_block(header);
                (header, row)
            });
            let first_row = planes.map_or(first_row, |(_, row)| row);
            window(
                b, &context, masks, &tile.path, &matrices, [first_col, first_row], count,
                [one, row_start], columns, rectangular, destination, RowOrder::Forward, None, &mut Vec::new(), None,
            )?;
            if let Some((header, row)) = planes {
                let end = tile.start[1] + tile.pitch * (tile.repetitions - 1);
                let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, row, end as i64);
                let next = b.ins().iadd_imm(row, tile.pitch as i64);
                let done = b.create_block();
                b.ins().brif(more, header, &[next.into()], done, &[]);
                b.switch_to_block(done);
            }
        }
        masks.validate(b, miss);
    }
    let complete = b.create_block();
    b.ins().jump(complete, &[]);
    b.switch_to_block(arithmetic);
    b.ins().jump(miss, &[]);
    b.switch_to_block(complete);
    Ok(())
}

/// All matrix descriptors come from staged banks. A miss discards the
/// complete private phase and its result never needs a progress frame.
pub(in crate::native_artifact::program::codegen) fn emit_staged(
    b: &mut FunctionBuilder<'_>,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    columns: u64,
    elements: u64,
    destination: Value,
    selection: Option<&Selection>,
    write: &CellWrite<'_>,
    miss: Block,
) -> Result<(), NativeCompileError> {
    let first = b.ins().iconst(types::I64, 1);
    let inner_start = b.ins().iconst(types::I64, i64::from(region.rectangle.is_some()));
    let inner_count = b.ins().iconst(types::I64, (elements / columns) as i64);
    let columns = b.ins().iconst(types::I64, columns as i64);
    let elements = b.ins().iconst(types::I64, elements as i64);
    let complete = b.create_block();
    emit_inner(
        b, None, region, plan, captures, matrices, first, elements, columns, inner_start,
        inner_count, destination, selection, None, Some((write, miss)), None, None, complete,
    )?;
    b.switch_to_block(complete);
    Ok(())
}

fn emit_inner(
    b: &mut FunctionBuilder<'_>,
    frame: Option<Value>,
    region: &Region,
    plan: &Plan,
    captures: &BTreeMap<u32, Value>,
    matrices: &[(Value, Value, Value, Value)],
    start: Value,
    count: Value,
    source_count: Value,
    inner_start: Value,
    inner_count: Value,
    output: Value,
    selection: Option<&Selection>,
    whole_initialized: Option<Value>,
    transaction: Option<(&CellWrite<'_>, Block)>,
    recorded: Option<[u64; 2]>,
    squares: Option<MapSquares>,
    complete: Block,
) -> Result<Vec<super::super::numeric_transaction::LoopBound>, NativeCompileError> {
    let skip_identity = frame.is_none();
    let mut grouping = None;
    let recipe = if let Some((authority, abort)) = transaction {
        if !authority.matches(plan, region) {
            b.ins().jump(abort, &[]);
            return Ok(Vec::new());
        }
        authority.recipe.clone()
    } else if let Some(recipe) = CellProgram::derive_masked(plan, region) {
        recipe
    } else if selection.is_none() && recorded.is_none() && frame.is_some()
        && let Some((recipe, grid)) = Grouping::derive(plan, region)
    {
        grouping = Some(grid);
        recipe
    } else {
        return Ok(Vec::new());
    };
    // A reduction can follow one complete, dense traversal. Selected
    // windows, transposed output and transactional replay keep their own order.
    let squares = squares.filter(|_| {
        frame.is_some()
            && transaction.is_none()
            && selection.is_none()
            && region.rectangle.is_some()
            && region.transpose.is_none()
            && matches!(recipe.paths.as_slice(), [path] if path.predicates.is_empty())
    });
    // Selection already proves one exact source edge. Keep only compatible
    // complete paths; no runtime coordinate or arbitrary predicate is trusted.
    let paths = recipe
        .paths
        .iter()
        .filter(|path| {
            !selection.is_some_and(|selection| {
                path.edges.iter().any(|&(site, to)| {
                    selection
                        .selected_edge(site)
                        .is_some_and(|active| active != to)
                })
            })
        })
        .collect::<Vec<_>>();
    if paths.is_empty() {
        if let Some((_, abort)) = transaction {
            b.ins().jump(abort, &[]);
        }
        return Ok(Vec::new());
    }
    let slow = transaction.map_or_else(|| b.create_block(), |(_, abort)| abort);
    let arithmetic = b.create_block();
    b.append_block_param(arithmetic, types::I64);
    let context = Context {
        plan,
        captures,
        slow,
        arithmetic,
        maximum: None,
        loops: std::cell::RefCell::new(Vec::new()),
    };
    // Ordinary local replay requires disjoint scratch. A transaction can
    // additionally alias ONLY its source-proved destination stream; its late
    // failures discard the entire phase and never enter the local word DAG.
    let maximum = transaction
        .map(|(authority, _)| authority.maximum)
        .or(recorded);
    if transaction.is_some() {
        let first = b.ins().icmp_imm(IntCC::Equal, start, 1);
        require(b, first, slow);
        if region.rectangle.is_some() {
            let inner_first = b.ins().icmp_imm(IntCC::Equal, inner_start, 1);
            require(b, inner_first, slow);
        }
    }
    if let Some(maximum) = maximum {
        for (actual, limit) in [(source_count, maximum[0]), (inner_count, maximum[1])] {
            let bounded = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, actual, limit as i64);
            require(b, bounded, slow);
        }
    }
    let output_bytes = b.ins().imul_imm(count, 8);
    let output_end = b.ins().iadd(output, output_bytes);
    for (at, &(pointer, cells, _, _)) in matrices.iter().enumerate() {
        let bytes = b
            .ins()
            .imul_imm(cells, i64::from(region.matrices[at].width));
        let end = b.ins().iadd(pointer, bytes);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, output_end, pointer);
        let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, output);
        let disjoint = b.ins().bor(before, after);
        let empty = b.ins().icmp_imm(IntCC::Equal, cells, 0);
        let mut good = b.ins().bor(empty, disjoint);
        if transaction.is_some_and(|(authority, _)| authority.matrix == at) {
            let (_, _, rows, columns) = matrices[at];
            let same = b.ins().icmp(IntCC::Equal, pointer, output);
            let length = b.ins().icmp(IntCC::Equal, cells, count);
            let (expected_rows, expected_columns) = if region.transpose.is_some() {
                (source_count, inner_count)
            } else {
                (inner_count, source_count)
            };
            let rows = b.ins().icmp(IntCC::Equal, rows, expected_rows);
            let columns = b.ins().icmp(IntCC::Equal, columns, expected_columns);
            let geometry = b.ins().band(rows, columns);
            let same = b.ins().band(same, length);
            let same = b.ins().band(same, geometry);
            good = if skip_identity { same } else { b.ins().bor(good, same) };
        }
        require(b, good, slow);
    }
    // An exact rectangular source can index a pair of vectors by the
    // quotient and remainder of its row-major ordinal. The rectangular
    // storage is unchanged. Only the private stream descriptors and loop
    // bounds use the new grouping, after checking current geometry.
    // A carried sum still consumes consecutive cells. Even for odd group
    // widths the scalar tail precedes the next group's first pair.
    let mut views;
    let (matrices, source_count, inner_count) = if let Some(grouping) = grouping {
        for (coordinate, expected) in [(start, 1), (inner_start, 1), (source_count, grouping.columns)] {
            let exact = b.ins().icmp_imm(IntCC::Equal, coordinate, expected as i64);
            require(b, exact, slow);
        }
        let remaining = b.ins().urem_imm(count, grouping.width as i64);
        let whole = b.ins().icmp_imm(IntCC::Equal, remaining, 0);
        require(b, whole, slow);
        let rows = b.ins().udiv_imm(count, grouping.width as i64);
        let columns = b.ins().iconst(types::I64, grouping.width as i64);
        views = matrices.to_vec();
        for operand in &recipe.paths[0].reads {
            if operand.indices.len() == 2 {
                let (ptr, cells, r, c) = matrices[operand.matrix];
                let exact_rows = b.ins().icmp(IntCC::Equal, r, inner_count);
                let exact_columns = b.ins().icmp(IntCC::Equal, c, source_count);
                let full = b.ins().band(exact_rows, exact_columns);
                require(b, full, slow);
                views[operand.matrix] = (ptr, cells, rows, columns);
            }
        }
        (views.as_slice(), columns, rows)
    } else {
        (matrices, source_count, inner_count)
    };
    let zero = b.ins().iconst(types::I64, 0);
    let one = b.ins().iconst(types::I64, 1);
    let rectangular = region.rectangle.is_some();
    let source_start = [start, if rectangular { inner_start } else { zero }];
    let order = match transaction.map(|(proof, _)| &proof.order) {
        Some(Dependency::Rows { shared }) => {
            if !skip_identity || selection.is_some() || !rectangular {
                return Err(backend("private row traversal requires one complete staged matrix"));
            }
            RowOrder::checked(b, &context, shared.as_ref(), inner_count)?
        }
        _ => RowOrder::Forward,
    };
    let boxes = selection.map_or_else(
        || {
            vec![(
                [zero, zero],
                [source_count, if rectangular { inner_count } else { one }],
            )]
        },
        |s| s.windows(b),
    );
    let high_words = squares.is_some() && cfg!(all(target_arch = "aarch64", target_endian = "little"));
    let masks = ResultMasks::with_high_words(b, high_words);
    let mut loop_bounds = Vec::new();
    for path in paths {
        if skip_identity && transaction.is_some_and(|(proof, _)| proof.identity(path)) {
            continue;
        }
        for &(offset, counts) in &boxes {
            let first = [
                b.ins().iadd(start, offset[0]),
                if rectangular {
                    b.ins().iadd(inner_start, offset[1])
                } else {
                    zero
                },
            ];
            let mut windows = vec![(first, counts)];
            for predicate in &path.predicates {
                let bound = context.word(b, predicate.bound)?;
                let axis = predicate.axis as usize;
                let mut clipped = Vec::new();
                for (first, counts) in windows {
                    for (offset, n) in super::windows::comparison(
                        b,
                        predicate.op,
                        bound,
                        first[axis],
                        counts[axis],
                        false,
                    ) {
                        let mut new_first = first;
                        let mut new_counts = counts;
                        new_first[axis] = b.ins().iadd(first[axis], offset);
                        new_counts[axis] = n;
                        clipped.push((new_first, new_counts));
                    }
                }
                windows = clipped;
            }
            for (first, counts) in windows {
                window(
                    b,
                    &context,
                    masks,
                    path,
                    matrices,
                    first,
                    counts,
                    source_start,
                    source_count,
                    rectangular,
                    output,
                    order,
                    maximum,
                    &mut loop_bounds,
                    squares,
                )?;
            }
        }
    }
    if let Some(squares) = squares.filter(|squares| squares.check_completed_sum) {
        // No nonfinite cell can contribute a finite square. All terms
        // are nonnegative and the ordered sum starts at +0. Overflow from
        // finite cells declines as well, preserving the ordinary FP path.
        let sum = b.use_var(squares.sum);
        super::super::numeric_product_epilogues::finite(b, sum, false, slow);
    } else {
        masks.validate(b, slow);
    }
    if let Some(squares) = squares {
        let ready = b.ins().iconst(types::I8, 1);
        b.def_var(squares.valid, ready);
    }
    // Same complete-prefix certificate as the checked selected map. Holes in
    // selected-only scratch never become initialized merely through fast code.
    if let Some(frame) = frame {
        let initialized = whole_initialized
            .map(|whole| b.ins().select(whole, count, zero))
            .unwrap_or(count);
        b.ins().store(
            MemFlags::new(),
            initialized,
            frame,
            offset_of!(Frame, next) as i32,
        );
    }
    b.ins().jump(complete, &[]);
    b.switch_to_block(arithmetic);
    b.ins().jump(slow, &[]);
    if transaction.is_none() {
        b.switch_to_block(slow);
    }
    Ok(loop_bounds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, Function};
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_module::{Linkage, Module, default_libcall_names};
    use mech_syntax::document::{
        AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
        parse_canonical_document,
    };
    type Kernel = unsafe extern "C" fn(
        *mut Frame,
        *const f64,
        *const f64,
        *const f64,
        *mut u64,
        u64,
        u64,
        u64,
        u64,
        u64,
    ) -> u64;
    const SOURCE: &str = "a := left<[f64]>\nx := rows<[f64]>\ny := columns<[f64]>\n[[((j > cut<u64>)? | true => a[i,j] - x[i] * y[j] | false => a[i,j]) | i <- 1u64..=last-row<u64>]' | j <- 1u64..=last-column<u64>]\n";
    fn function(source: &str, reduce: bool) -> Function {
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(0x4146434b), Revision(1), source).unwrap(),
            ParseConfig::default(),
        );
        assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
        let catalog = mech_stdlib::source_catalog();
        let artifact = mech_engine::CanonicalSourceFrontend
            .compile_document_with_catalog(
                &DocumentSyntax::cast(parsed.syntax()).unwrap(),
                catalog.clone(),
            )
            .unwrap()
            .compile_artifact()
            .unwrap();
        let plan = mech_engine::native_artifact::lower_native_program_artifact(&artifact, &catalog)
            .unwrap();
        let layout =
            crate::native_artifact::program::prepare::numeric_maps::Layout::derive(&plan).unwrap();
        let region = layout
            .regions
            .iter()
            .find(|r| r.rectangle.is_some() && (CellProgram::derive_masked(&plan, r).is_some()
                || Grouping::derive(&plan, r).is_some()))
            .unwrap();
        let recipe = CellProgram::derive_masked(&plan, region)
            .or_else(|| Grouping::derive(&plan, region).map(|(recipe, _)| recipe))
            .unwrap();
        assert_eq!(recipe.paths.len(), if reduce { 1 } else { 2 });
        let mut f = Function::new();
        f.signature.params = vec![AbiParam::new(types::I64); 10];
        f.signature.returns = vec![AbiParam::new(types::I64)];
        let mut context = FunctionBuilderContext::new();
        {
            let mut b = FunctionBuilder::new(&mut f, &mut context);
            let entry = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let args = b.block_params(entry).to_vec();
            let one = b.ins().iconst(types::I64, 1);
            let count = b.ins().imul(args[5], args[6]);
            let captures = region
                .captures
                .iter()
                .map(|&id| (id, args[7]))
                .collect::<BTreeMap<_, _>>();
            let mut matrices = Vec::new();
            for at in 0..region.matrices.len() {
                let operand = recipe
                    .paths
                    .iter()
                    .flat_map(|p| &p.reads)
                    .find(|o| o.matrix == at)
                    .unwrap();
                matrices.push(if operand.indices.len() == 2 {
                    (args[1], count, args[5], args[6])
                } else if operand.indices[0].dependencies[1] {
                    (args[2], args[8], args[8], one)
                } else {
                    (args[3], args[9], one, args[9])
                });
            }
            let complete = b.create_block();
            let squares = reduce.then(|| MapSquares::declare(&mut b));
            // The production caller validates complete frames/spans. This
            // wrapper supplies exact live banks and exposes fast/declined
            // status without executing the original checked DAG afterward.
            emit(
                &mut b, args[0], region, &plan, &captures, &matrices, one, count, args[6], one,
                args[5], args[4], None, None, squares, complete,
            )
            .unwrap();
            let declined = b.ins().iconst(types::I64, 1);
            b.ins().return_(&[declined]);
            b.switch_to_block(complete);
            let fast = if let Some(squares) = squares {
                let valid = b.use_var(squares.valid);
                let sum = b.use_var(squares.sum);
                let bits = b.ins().bitcast(types::I64, MemFlags::new(), sum);
                let invalid = b.ins().iconst(types::I64, -1);
                b.ins().select(valid, bits, invalid)
            } else {
                b.ins().iconst(types::I64, 0)
            };
            b.ins().return_(&[fast]);
            b.seal_all_blocks();
            b.finalize();
        }
        f
    }
    fn compile(source: &str) -> (cranelift_jit::JITModule, Kernel, String) {
        compile_map(source, false)
    }
    fn compile_map(source: &str, reduce: bool) -> (cranelift_jit::JITModule, Kernel, String) {
        let mut module = cranelift_jit::JITModule::new(
            cranelift_jit::JITBuilder::with_flags(
                &[("opt_level", "speed")],
                default_libcall_names(),
            )
            .unwrap(),
        );
        let mut context = module.make_context();
        context.func = function(source, reduce);
        #[cfg(all(target_arch = "aarch64", target_endian = "little"))]
        if reduce {
            let ir = context.func.display().to_string();
            assert!(ir.contains("load_f64x2_pair") && ir.contains("store_f64x2_pair"), "{ir}");
        }
        assert_eq!(
            context
                .func
                .layout
                .blocks()
                .flat_map(|block| context.func.layout.block_insts(block))
                .filter(|&inst| context.func.dfg.insts[inst].opcode()
                    == cranelift_codegen::ir::Opcode::VanyTrue)
                .count(),
            1,
            "one aggregate IR lane reduction before scratch completion"
        );
        context.func.signature.call_conv = module.make_signature().call_conv;
        context.set_disasm(true);
        let id = module
            .declare_function("affine_cells", Linkage::Local, &context.func.signature)
            .unwrap();
        module.define_function(id, &mut context).unwrap();
        let asm = context
            .compiled_code()
            .unwrap()
            .vcode
            .as_ref()
            .unwrap()
            .clone();
        assert!(!asm.contains("fmadd") && !asm.contains("fmla"), "{asm}");
        assert!(
            asm.contains("f64x2") || asm.contains("v0.2d") || asm.contains(".2d"),
            "independent two-lane F64 cells: {asm}"
        );
        #[cfg(target_arch = "aarch64")]
        assert_eq!(
            asm.matches("umaxp").count(),
            2,
            "the one aggregate IR reduction lowers to two ARM pairwise instructions: {asm}"
        );
        module.finalize_definitions().unwrap();
        // SAFETY: exact ten-word signature and retained executable module.
        let kernel =
            unsafe { core::mem::transmute::<*const u8, Kernel>(module.get_finalized_function(id)) };
        (module, kernel, asm)
    }
    #[test]
    fn affine_map_cells_fold_published_rows_in_order_with_odd_tails() {
        let source = SOURCE.replace(
            "((j > cut<u64>)? | true => a[i,j] - x[i] * y[j] | false => a[i,j])",
            "(a[i,j] - x[i] * y[j])",
        );
        let (_module, kernel, _asm) = compile_map(&source, true);
        let sentinel = 0xbad0_bad0_bad0_bad0;
        for rows in [1, 2, 3, 6] {
            for cols in 1..=17 {
                let x = (0..rows).map(|i| i as f64 * 0.125).collect::<Vec<_>>();
                let y = (0..cols).map(|i| i as f64 - 0.375).collect::<Vec<_>>();
                let mut a = vec![1.0; rows * cols];
                // Large terms make splitting the reduction or mixing rows
                // observable even when every cell result agrees.
                a[cols - 1] = 134_217_728.0;
                let mut dst = vec![sentinel; a.len() + 2];
                let mut frame = Frame::default();
                for value in [
                    -0.0,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::from_bits(0x7ff0_0000_0000_0001),
                    -f64::MAX,
                    -0.0,
                ] {
                    let last = a.len() - 1;
                    a[last] = value;
                    let exceptional = !value.is_finite();
                    frame.next = 0;
                    // SAFETY: all input spans and the disjoint output have
                    // the exact extents passed to this generated function.
                    let result = unsafe {
                        kernel(
                            &mut frame, a.as_ptr(), x.as_ptr(), y.as_ptr(),
                            dst.as_mut_ptr().add(1), rows as u64, cols as u64,
                            0, rows as u64, cols as u64,
                        )
                    };
                    assert_eq!([dst[0], dst[a.len() + 1]], [sentinel; 2]);
                    if exceptional {
                        assert_eq!((result, frame.next), (1, 0));
                        continue;
                    }
                    let mut sum = 0.0f64;
                    for (i, &v) in a.iter().enumerate() {
                        let cell = v - std::hint::black_box(x[i / cols] * y[i % cols]);
                        assert_eq!(dst[i + 1], cell.to_bits());
                        sum += std::hint::black_box(cell * cell);
                    }
                    assert_eq!(result, sum.to_bits(), "{rows} x {cols}");
                    assert_eq!(frame.next, a.len() as u64);
                }
            }
        }
    }

    #[test]
    fn affine_map_cells_fold_regrouped_rows_in_physical_order() {
        let sentinel = 0xfeed_face_dead_beef;
        for width in [3usize, 5, 10] {
            let ordinal = "((i - 1u64) * 6u64 + j - 1u64)";
            let cell = format!(
                "(a[i,j] - x[{ordinal} / {width}u64 + 1u64] * y[{ordinal} % {width}u64 + 1u64])"
            );
            let source = SOURCE.replace(
                "((j > cut<u64>)? | true => a[i,j] - x[i] * y[j] | false => a[i,j])",
                &cell,
            );
            let (_module, kernel, _asm) = compile_map(&source, true);
            let mut a = [1.0; 30];
            a[4] = 134_217_728.0;
            let x = (0..30 / width).map(|i| (i + 1) as f64 * 0.125).collect::<Vec<_>>();
            let y = (0..width).map(|i| i as f64 - 0.375).collect::<Vec<_>>();
            // The middle calls have a different source width, a partial
            // group or a short vector. None may publish a completed sum.
            for (rows, cols, len) in [(5, 6, width), (6, 5, width), (4, 6, width), (5, 6, width - 1), (5, 6, width)] {
                let mut frame = Frame::default();
                let mut dst = [sentinel; 32];
                // SAFETY: every declared input span fits its separate array.
                let bits = unsafe {
                    kernel(
                        &mut frame, a.as_ptr(), x.as_ptr(), y.as_ptr(), dst.as_mut_ptr().add(1),
                        rows, cols, 0, x.len() as u64, len as u64,
                    )
                };
                assert_eq!([dst[0], dst[31]], [sentinel; 2]);
                if cols != 6 || (rows * cols) % width as u64 != 0 || len != width {
                    assert_eq!((bits, frame.next), (1, 0));
                    continue;
                }
                let mut sum = 0.0f64;
                for i in 0..(rows * cols) as usize {
                    let cell = a[i] - std::hint::black_box(x[i / width] * y[i % width]);
                    assert_eq!(dst[i + 1], cell.to_bits());
                    sum += std::hint::black_box(cell * cell);
                }
                assert_eq!(bits, sum.to_bits());
                assert_eq!(frame.next, rows * cols);
            }
        }
    }

    #[test]
    fn affine_map_cells_direct_dynamic_kernel_simd_tails_null_inactive_bounds_alias_and_canaries() {
        let (_module, kernel, _assembly) = compile(SOURCE);
        let sentinel = 0xbad0_bad0_bad0_bad0;
        for rows in [0, 1, 2, 3, 5] {
            // Exercise every pair and scalar tail, including shifted windows.
            for columns in 0..=13 {
                for cut in [0, 1, 3, 8, u64::MAX] {
                    let a = (0..rows * columns)
                        .map(|i| i as f64 * 0.25 - 1.0)
                        .collect::<Vec<_>>();
                    let x = (0..rows).map(|i| i as f64 - 0.5).collect::<Vec<_>>();
                    let y = (0..columns).map(|i| i as f64 + 0.75).collect::<Vec<_>>();
                    let mut out = vec![sentinel; rows * columns + 2];
                    let mut frame = Frame::default();
                    // SAFETY: all used inputs/output are exact live disjoint banks.
                    let status = unsafe {
                        kernel(
                            &mut frame,
                            a.as_ptr(),
                            x.as_ptr(),
                            y.as_ptr(),
                            out.as_mut_ptr().add(1),
                            rows as u64,
                            columns as u64,
                            cut,
                            rows as u64,
                            columns as u64,
                        )
                    };
                    assert_eq!(status, 0, "fast kernel for {rows}/{columns}/{cut}");
                    assert_eq!(frame.next, (rows * columns) as u64);
                    assert_eq!(out[0], sentinel);
                    assert_eq!(*out.last().unwrap(), sentinel);
                    for r in 0..rows {
                        for c in 0..columns {
                            let expected = if c as u64 + 1 > cut {
                                let term = std::hint::black_box(x[r] * y[c]);
                                std::hint::black_box(a[r * columns + c] - term)
                            } else {
                                a[r * columns + c]
                            };
                            assert_eq!(
                                out[1 + r * columns + c],
                                expected.to_bits(),
                                "{rows}/{columns}/{cut} ({r},{c})"
                            );
                        }
                    }
                }
            }
        }
        let a = vec![1.0f64; 15];
        let mut out = vec![sentinel; 15];
        let mut frame = Frame::default();
        // SAFETY: j>MAX is inactive. Empty null X/Y views cannot be accessed.
        assert_eq!(
            unsafe {
                kernel(
                    &mut frame,
                    a.as_ptr(),
                    core::ptr::null(),
                    core::ptr::null(),
                    out.as_mut_ptr(),
                    3,
                    5,
                    u64::MAX,
                    0,
                    0,
                )
            },
            0
        );
        assert!(out.iter().all(|&v| v == 1.0f64.to_bits()));
        frame.next = 0;
        out.fill(sentinel);
        // SAFETY: active arm has an empty X/Y bank; preflight must decline.
        assert_eq!(
            unsafe {
                kernel(
                    &mut frame,
                    a.as_ptr(),
                    core::ptr::null(),
                    core::ptr::null(),
                    out.as_mut_ptr(),
                    3,
                    5,
                    0,
                    0,
                    0,
                )
            },
            1
        );
        assert_eq!(frame.next, 0);
        assert!(out.iter().all(|&v| v == sentinel));
        let x = vec![2.0f64; 3];
        let y = vec![3.0f64; 5];
        let mut a = a;
        let before = a.clone();
        // SAFETY: the alias case is rejected before any speculative store.
        assert_eq!(
            unsafe {
                kernel(
                    &mut frame,
                    a.as_ptr(),
                    x.as_ptr(),
                    y.as_ptr(),
                    a.as_mut_ptr().cast(),
                    3,
                    5,
                    0,
                    3,
                    5,
                )
            },
            1
        );
        assert_eq!(a, before);
        assert_eq!(frame.next, 0);
        a[14] = f64::INFINITY;
        out.fill(sentinel);
        // SAFETY: complete banks; late nonfinite result leaves only private
        // scratch partial and grants no complete-prefix certificate.
        assert_eq!(
            unsafe {
                kernel(
                    &mut frame,
                    a.as_ptr(),
                    x.as_ptr(),
                    y.as_ptr(),
                    out.as_mut_ptr(),
                    3,
                    5,
                    0,
                    3,
                    5,
                )
            },
            1
        );
        assert_eq!(frame.next, 0);
        assert!(out.iter().all(|&v| v != sentinel));
        for bad in [0, 3, 8, 14] {
            a.fill(1.0);
            a[bad] = f64::from_bits(0x7ff0_0000_0000_0123);
            out.fill(sentinel);
            frame.next = 0;
            // SAFETY: exact banks; early/middle/late NaNs must survive every
            // later row and piecewise window in the aggregate result mask.
            assert_eq!(
                unsafe {
                    kernel(
                        &mut frame,
                        a.as_ptr(),
                        x.as_ptr(),
                        y.as_ptr(),
                        out.as_mut_ptr(),
                        3,
                        5,
                        3,
                        3,
                        5,
                    )
                },
                1
            );
            assert_eq!(frame.next, 0);
            assert!(out.iter().all(|&v| v != sentinel));
        }
        // SAFETY: the completely empty map never dereferences null pointers.
        assert_eq!(
            unsafe {
                kernel(
                    &mut frame,
                    core::ptr::null(),
                    core::ptr::null(),
                    core::ptr::null(),
                    core::ptr::null_mut(),
                    0,
                    0,
                    u64::MAX,
                    0,
                    0,
                )
            },
            0
        );
    }
    #[test]
    fn affine_map_cells_transposed_input_keeps_its_strided_columns() {
        let source = SOURCE.replace("a[i,j] -", "a[j,i] -");
        let (_module, kernel, _assembly) = compile(&source);
        let length = 5usize;
        let a = (0..length * length).map(|i| i as f64).collect::<Vec<_>>();
        let x = [0.5, 1.25, -3.0, 2.0, 0.125];
        let y = [2.0, -1.0, 3.5, 0.25, 2.25];
        let sentinel = u64::MAX;
        let mut out = vec![sentinel; a.len() + 2];
        let mut frame = Frame::default();
        // SAFETY: square live input, two complete vectors and disjoint output.
        let status = unsafe {
            kernel(
                &mut frame,
                a.as_ptr(),
                x.as_ptr(),
                y.as_ptr(),
                out.as_mut_ptr().add(1),
                5,
                5,
                0,
                5,
                5,
            )
        };
        assert_eq!(status, 0);
        assert_eq!(frame.next, 25);
        assert_eq!([out[0], out[26]], [sentinel; 2]);
        for row in 0..length {
            for col in 0..length {
                let term = std::hint::black_box(x[row] * y[col]);
                assert_eq!(
                    out[1 + row * length + col],
                    (a[col * length + row] - term).to_bits()
                );
            }
        }
    }
    #[test]
    fn affine_map_cells_replay_overflow_even_when_the_quotient_is_finite() {
        let source = SOURCE.replace("a[i,j] - x[i] * y[j]", "1.0 / (a[i,j] * a[i,j])");
        let (_module, kernel, _assembly) = compile(&source);
        let sentinel = 0xbad0_bad0_bad0_bad0;
        for value in [f64::MAX, f64::INFINITY, -f64::INFINITY, 1.25] {
            let a = vec![value; 15];
            let mut out = vec![sentinel; 15];
            let mut frame = Frame::default();
            // SAFETY: the sole used matrix is A. Overflow in the checked
            // square must decline before a finite zero could be committed.
            let square = std::hint::black_box(value * value);
            assert_eq!(
                unsafe {
                    kernel(
                        &mut frame,
                        a.as_ptr(),
                        core::ptr::null(),
                        core::ptr::null(),
                        out.as_mut_ptr(),
                        3,
                        5,
                        0,
                        0,
                        0,
                    )
                },
                u64::from(!square.is_finite())
            );
            if !square.is_finite() {
                assert_eq!(frame.next, 0);
                continue;
            }
            assert_eq!(frame.next, 15);
            let expected = std::hint::black_box(1.0 / square).to_bits();
            assert!(out.iter().all(|&bits| bits == expected));
        }
    }
}
