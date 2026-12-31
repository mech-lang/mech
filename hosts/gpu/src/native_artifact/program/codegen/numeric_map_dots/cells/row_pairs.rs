//! Rectangular affine paths with both row and column operands. Two rows can
//! consume the same packed column input while each retains its own cell DAG.
use super::*;
use crate::native_artifact::program::codegen::numeric_transaction::LoopBound;

enum RowInput {
    Scalars([Value; 2]),
    Columns(Value),
    Matrix([Value; 2]),
}

impl RowInput {
    fn prepare(b: &mut FunctionBuilder<'_>, stream: &streams::Prepared, rows: [Value; 2]) -> Self {
        let first = stream.row_base(b, rows[0]);
        if stream.inner_invariant() {
            let read = |b: &mut FunctionBuilder<'_>, ptr| {
                b.ins().load(types::F64, MemFlags::new(), ptr, 0)
            };
            let a = read(b, first);
            let c = if stream.outer_invariant() {
                a
            } else {
                let next = stream.row_base(b, rows[1]);
                read(b, next)
            };
            Self::Scalars([a, c])
        } else if stream.outer_invariant() {
            Self::Columns(first)
        } else {
            Self::Matrix([first, stream.row_base(b, rows[1])])
        }
    }

    /// The paired row body is reachable only if every varying inner stride
    /// equals the F64 cell width. Both rows share this one byte displacement.
    fn read(&self, b: &mut FunctionBuilder<'_>, byte: Value, vector: bool) -> [Value; 2] {
        let kind = if vector {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        let load = |b: &mut FunctionBuilder<'_>, ptr| {
            let address = b.ins().iadd(ptr, byte);
            b.ins().load(kind, MemFlags::new(), address, 0)
        };
        match *self {
            Self::Columns(ptr) => [load(b, ptr); 2],
            Self::Matrix(rows) => rows.map(|ptr| load(b, ptr)),
            Self::Scalars(values) if vector => values.map(|v| b.ins().splat(kind, v)),
            Self::Scalars(values) => values,
        }
    }

    // The enclosing window admits four adjacent columns on both rows.
    // Reuse one load pair for column-only streams and one splat per row
    // for row-only streams. Index the returned packs by row, then by half.
    fn read_four(&self, b: &mut FunctionBuilder<'_>, byte: Value) -> [[Value; 2]; 2] {
        let load = |b: &mut FunctionBuilder<'_>, ptr| {
            let base = b.ins().iadd(ptr, byte);
            let (lo, hi) = b
                .ins()
                .load_f64x2_pair(types::F64X2, MemFlags::new(), base, 0);
            [lo, hi]
        };
        match *self {
            Self::Columns(ptr) => [load(b, ptr); 2],
            Self::Matrix(rows) => rows.map(|ptr| load(b, ptr)),
            Self::Scalars(rows) => rows.map(|v| [b.ins().splat(types::F64X2, v); 2]),
        }
    }
}

fn four_columns(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    path: &CellPath,
    masks: ResultMasks,
    inputs: &[RowInput],
    output: [Value; 2],
    column: Value,
) -> Result<(), NativeCompileError> {
    let byte = b.ins().ishl_imm(column, 3);
    // Preserve the same-cell loan by loading the whole tile before writing.
    let reads = inputs
        .iter()
        .map(|input| input.read_four(b, byte))
        .collect::<Vec<_>>();
    for (row, base) in output.into_iter().enumerate() {
        let mut half = |n: usize| {
            let value = evaluate(b, context.captures, path, true, |_, at| reads[at][row][n])?;
            masks.push(b, value, true);
            Ok::<_, NativeCompileError>(value)
        };
        let lo = half(0)?;
        let hi = half(1)?;
        let address = b.ins().iadd(base, byte);
        b.ins()
            .store_f64x2_pair(MemFlags::new(), lo, hi, address, 0);
    }
    Ok(())
}

fn cells(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    path: &CellPath,
    masks: ResultMasks,
    inputs: &[RowInput],
    output: [Value; 2],
    column: Value,
    vector: bool,
) -> Result<(), NativeCompileError> {
    let byte = b.ins().ishl_imm(column, 3);
    // Acquiring both source rows before either store also preserves the
    // exact same-cell transaction permitted by the enclosing alias proof.
    let reads = inputs
        .iter()
        .map(|input| input.read(b, byte, vector))
        .collect::<Vec<_>>();
    for (row, base) in output.into_iter().enumerate() {
        let result = evaluate_masked(b, context.captures, path, vector, None, Some(masks), |_, at| reads[at][row])?;
        masks.push(b, result, vector);
        let address = b.ins().iadd(base, byte);
        b.ins().store(MemFlags::new(), result, address, 0);
    }
    Ok(())
}

/// Returns the number of completed rows. All strided windows and the odd
/// remaining row continue through the ordinary affine address recipe.
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    context: &Context<'_>,
    path: &CellPath,
    masks: ResultMasks,
    prepared: &[streams::Prepared],
    packed: Value,
    counts: [Value; 2],
    output: Value,
    source_columns: Value,
    order: RowOrder,
    maximum: Option<[u64; 2]>,
    loop_bounds: &mut Vec<LoopBound>,
) -> Result<Value, NativeCompileError> {
    let zero = b.ins().iconst(types::I64, 0);
    let even_rows = b.ins().band_imm(counts[1], -2);
    let paired_rows = b.ins().select(packed, even_rows, zero);
    // Each varying matrix input needs four SIMD registers. Leave at least
    // half the AArch64 vector bank for the cell expression and its masks.
    let wide = cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && prepared.len() <= 4
        && maximum.is_none_or(|[width, _]| width >= 4);
    let step = if wide { 4 } else { 2 };
    let paired_columns = b.ins().band_imm(counts[0], -2);
    let full_columns = if wide {
        b.ins().band_imm(counts[0], -4)
    } else {
        paired_columns
    };
    let pitch = b.ins().ishl_imm(source_columns, 3);
    let row = b.declare_var(types::I64);
    let column = b.declare_var(types::I64);
    let rows = b.create_block();
    let row_body = b.create_block();
    let columns = b.create_block();
    let tile = b.create_block();
    let tail = b.create_block();
    let single = b.create_block();
    let row_done = b.create_block();
    let done = b.create_block();
    b.def_var(row, zero);
    b.ins().jump(rows, &[]);
    b.switch_to_block(rows);
    let y = b.use_var(row);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, y, paired_rows);
    b.ins().brif(more, row_body, &[], done, &[]);
    b.switch_to_block(row_body);
    let next_row = b.ins().iadd_imm(y, 1);
    let rows_at = [y, next_row].map(|row| order.physical(b, row));
    let inputs = prepared
        .iter()
        .map(|s| RowInput::prepare(b, s, rows_at))
        .collect::<Vec<_>>();
    let displacement = b.ins().imul(rows_at[0], pitch);
    let first = b.ins().iadd(output, displacement);
    let second = match order {
        RowOrder::Forward => b.ins().iadd(first, pitch),
        RowOrder::Defer { .. } => {
            let offset = b.ins().imul(rows_at[1], pitch);
            b.ins().iadd(output, offset)
        }
    };
    let outputs = [first, second];
    b.def_var(column, zero);
    b.ins().jump(columns, &[]);
    b.switch_to_block(columns);
    let x = b.use_var(column);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, x, full_columns);
    b.ins().brif(more, tile, &[], tail, &[]);
    b.switch_to_block(tile);
    if wide {
        four_columns(b, context, path, masks, &inputs, outputs, x)?;
    } else {
        cells(b, context, path, masks, &inputs, outputs, x, true)?;
    }
    let next = b.ins().iadd_imm(x, step);
    b.def_var(column, next);
    b.ins().jump(columns, &[]);
    b.switch_to_block(tail);
    if wide {
        let pair = b.create_block();
        let scalar_tail = b.create_block();
        let two = b.ins().icmp(IntCC::NotEqual, full_columns, paired_columns);
        b.ins().brif(two, pair, &[], scalar_tail, &[]);
        b.switch_to_block(pair);
        cells(
            b,
            context,
            path,
            masks,
            &inputs,
            outputs,
            full_columns,
            true,
        )?;
        b.ins().jump(scalar_tail, &[]);
        b.switch_to_block(scalar_tail);
    }
    let odd = b.ins().icmp(IntCC::NotEqual, paired_columns, counts[0]);
    b.ins().brif(odd, single, &[], row_done, &[]);
    b.switch_to_block(single);
    cells(
        b,
        context,
        path,
        masks,
        &inputs,
        outputs,
        paired_columns,
        false,
    )?;
    b.ins().jump(row_done, &[]);
    b.switch_to_block(row_done);
    let next = b.ins().iadd_imm(y, 2);
    b.def_var(row, next);
    b.ins().jump(rows, &[]);
    b.switch_to_block(done);
    if let Some([width, height]) = maximum {
        for (header, latch, maximum) in [
            (rows, row_done, height / 2),
            (columns, tile, width / step as u64),
        ] {
            loop_bounds.push(LoopBound {
                header,
                latches: std::collections::BTreeSet::from([latch]),
                maximum,
            });
        }
    }
    Ok(paired_rows)
}
