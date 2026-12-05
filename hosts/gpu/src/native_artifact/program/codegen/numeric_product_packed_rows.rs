//! A private four-row band stores the rows of one reduction term together.
//! A sole left consumer can use that representation directly.
use super::{address, super::numeric_product_epilogues::{CompactProductCell, ProductCell}};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    Block, ConstantData, Endianness, InstBuilder, MemFlags, Value,
    condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

const MAX_TERMS: u32 = 32;
const BYTES_PER_TERM: i64 = 32;
const MIN_COLUMNS: i64 = 12;

pub(in crate::native_artifact::program) const SCRATCH_BYTES: usize =
    MAX_TERMS as usize * BYTES_PER_TERM as usize;

pub(super) fn interleave(b: &mut FunctionBuilder<'_>, a: Value, c: Value) -> [Value; 2] {
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let a = b.ins().bitcast(types::I8X16, flags, a);
    let c = b.ins().bitcast(types::I8X16, flags, c);
    [
        [0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23],
        [8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31],
    ]
    .map(|lanes: [u8; 16]| {
        let mask = b.func.dfg.immediates.push(ConstantData::from(lanes.as_slice()));
        let joined = b.ins().shuffle(a, c, mask);
        b.ins().bitcast(types::F64X2, flags, joined)
    })
}

pub(in crate::native_artifact::program) fn pack(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    inner: Value,
    destination: Value,
) {
    let pitch = b.ins().imul_imm(inner, 8);
    let left1 = b.ins().iadd(left, pitch);
    let left2 = b.ins().iadd(left1, pitch);
    let left3 = b.ins().iadd(left2, pitch);
    let rows = [left, left1, left2, left3];

    let paired = b.ins().band_imm(inner, -2);
    let zero = b.ins().iconst(types::I64, 0);
    let head = b.create_block();
    let tail = b.create_block();
    let last = b.create_block();
    let done = b.create_block();
    b.append_block_param(head, types::I64);
    b.ins().brif(paired, head, &[zero.into()], tail, &[]);
    b.switch_to_block(head);
    let at = b.block_params(head)[0];
    let cells = rows.map(|row| {
        let pointer = address(b, row, at);
        b.ins().load(types::F64X2, MemFlags::new(), pointer, 0)
    });
    let offset = b.ins().imul_imm(at, BYTES_PER_TERM);
    let output = b.ins().iadd(destination, offset);
    for (pair, [a, c]) in [[cells[0], cells[1]], [cells[2], cells[3]]].into_iter().enumerate() {
        let [lo, hi] = interleave(b, a, c);
        b.ins().store(MemFlags::new(), lo, output, (pair * 16) as i32);
        b.ins().store(MemFlags::new(), hi, output, (pair * 16 + 32) as i32);
    }
    let next = b.ins().iadd_imm(at, 2);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, paired);
    b.ins().brif(more, head, &[next.into()], tail, &[]);

    b.switch_to_block(tail);
    let odd = b.ins().band_imm(inner, 1);
    b.ins().brif(odd, last, &[], done, &[]);
    b.switch_to_block(last);
    let cells = rows.map(|row| {
        let pointer = address(b, row, paired);
        b.ins().load(types::F64, MemFlags::new(), pointer, 0)
    });
    let offset = b.ins().imul_imm(paired, BYTES_PER_TERM);
    let output = b.ins().iadd(destination, offset);
    for (pair, [a, c]) in [[cells[0], cells[1]], [cells[2], cells[3]]].into_iter().enumerate() {
        let low = b.ins().splat(types::F64X2, a);
        let both = b.ins().insertlane(low, c, 1);
        b.ins().store(MemFlags::new(), both, output, (pair * 16) as i32);
    }
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
}

#[derive(Clone, Copy)]
struct BandEpilogue<'a> {
    cell: &'a CompactProductCell<'a>,
    columns: Value,
    first_column: Value,
}

impl BandEpilogue<'_> {
    fn finish(
        self, b: &mut FunctionBuilder<'_>, sum: Value, row: usize, column: usize,
    ) -> Value {
        let col = b.ins().iadd_imm(self.first_column, column as i64);
        let row_offset = b.ins().imul_imm(self.columns, row as i64);
        let index = b.ins().iadd(row_offset, col);
        let row = b.ins().iconst(types::I64, row as i64);
        self.cell.apply(b, sum, row, col, index, true)
    }
}

fn tile<const COLUMNS: usize>(
    b: &mut FunctionBuilder<'_>,
    packed: Value,
    right: Value,
    output: Value,
    inner: Value,
    pitch: Value,
    packed_output: bool,
    epilogue: Option<BandEpilogue<'_>>,
) {
    let left = b.declare_var(types::I64);
    let weights = b.declare_var(types::I64);
    let remaining = b.declare_var(types::I64);
    b.def_var(left, packed);
    b.def_var(weights, right);
    b.def_var(remaining, inner);
    let zero = b.ins().f64const(0.0);
    let zero = b.ins().splat(types::F64X2, zero);
    debug_assert!([4, 6].contains(&COLUMNS));
    let sums: [[_; COLUMNS]; 2] = std::array::from_fn(|_| {
        std::array::from_fn(|_| {
            let sum = b.declare_var(types::F64X2);
            b.def_var(sum, zero);
            sum
        })
    });
    // The caller admits a positive inner extent. Each lane keeps one
    // original dot, with the original ordering of its two operands.
    let head = b.create_block();
    let done = b.create_block();
    b.ins().jump(head, &[]);
    b.switch_to_block(head);
    let lhs = b.use_var(left);
    let rhs = b.use_var(weights);
    let count = b.use_var(remaining);
    let [a, c] = [0, 16].map(|at| b.ins().load(types::F64X2, MemFlags::new(), lhs, at));
    for pair in (0..COLUMNS).step_by(2) {
        let at = (pair * 8) as i32;
        let adjacent = b.ins().load(types::F64X2, MemFlags::new(), rhs, at);
        for lane in 0..2 {
            let column = pair + lane;
            let weight = b.ins().extractlane(adjacent, lane as u8);
            let weight = b.ins().splat(types::F64X2, weight);
            for (row, input) in [a, c].into_iter().enumerate() {
                let sum = sums[row][column];
                let prior = b.use_var(sum);
                let term = f64_arithmetic(b, F64Mul, input, weight);
                let value = f64_arithmetic(b, F64Add, prior, term);
                b.def_var(sum, value);
            }
        }
    }
    let lhs = b.ins().iadd_imm(lhs, BYTES_PER_TERM);
    let rhs = b.ins().iadd(rhs, pitch);
    let count = b.ins().iadd_imm(count, -1);
    b.def_var(left, lhs);
    b.def_var(weights, rhs);
    b.def_var(remaining, count);
    b.ins().brif(count, head, &[], done, &[]);

    b.switch_to_block(done);
    if packed_output {
        for (pair, columns) in sums.into_iter().enumerate() {
            for (column, sum) in columns.into_iter().enumerate() {
                let sum = b.use_var(sum);
                let value = if let Some(epilogue) = epilogue {
                    // A packed result has row lanes. Its admitted epilogue
                    // uses scalar captures and per-cell intermediates only.
                    epilogue.finish(b, sum, pair * 2, column)
                } else {
                    sum
                };
                let offset = column as i32 * BYTES_PER_TERM as i32 + pair as i32 * 16;
                b.ins().store(MemFlags::new(), value, output, offset);
            }
        }
        return;
    }
    let mut row = output;
    for (pair, sums) in sums.into_iter().enumerate() {
        for cols in (0..COLUMNS).step_by(2) {
            let at = (cols * 8) as i32;
            let first = b.use_var(sums[cols]);
            let second = b.use_var(sums[cols + 1]);
            let [mut top, mut bottom] = interleave(b, first, second);
            let next = b.ins().iadd(row, pitch);
            if let Some(epilogue) = epilogue {
                // Restore column lanes before loading any matrix bias.
                top = epilogue.finish(b, top, pair * 2, cols);
                bottom = epilogue.finish(b, bottom, pair * 2 + 1, cols);
            }
            b.ins().store(MemFlags::new(), top, row, at);
            b.ins().store(MemFlags::new(), bottom, next, at);
        }
        let next = b.ins().iadd(row, pitch);
        row = b.ins().iadd(next, pitch);
    }
}

/// The caller checks spans and geometry before selecting complete even tiles.
pub(in crate::native_artifact::program) fn admits(
    b: &mut FunctionBuilder<'_>,
    rows: Value,
    columns: Value,
    inner: Value,
    output_columns: Value,
) -> Value {
    let nonempty = b.ins().icmp_imm(IntCC::NotEqual, rows, 0);
    let row_tail = b.ins().band_imm(rows, 3);
    let whole_bands = b.ins().icmp_imm(IntCC::Equal, row_tail, 0);
    let terms = b.ins().iadd_imm(inner, -1);
    let inner_fits = b.ins().icmp_imm(IntCC::UnsignedLessThan, terms, MAX_TERMS as i64);
    let enough_columns = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, columns, MIN_COLUMNS);
    let columns_fit = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, columns, MAX_TERMS as i64);
    let wide_output = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, output_columns, MIN_COLUMNS);
    let widths = b.ins().bor(columns, output_columns);
    let odd = b.ins().band_imm(widths, 1);
    let even = b.ins().icmp_imm(IntCC::Equal, odd, 0);
    let rows_fit = b.ins().band(nonempty, whole_bands);
    let basic = b.ins().band(rows_fit, inner_fits);
    let width = b.ins().band(enough_columns, columns_fit);
    let full = b.ins().band(wide_output, even);
    let tiles = b.ins().band(width, full);
    b.ins().band(basic, tiles)
}

/// Run complete four-row bands only. A private packed result has the same byte
/// size as its row-major result, and the sole consumer uses the same band pitch.
pub(in crate::native_artifact::program) fn emit_admitted(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    rows: Value,
    columns: Value,
    inner: Value,
    scratch: Option<Value>,
    packed_output: bool,
    done: Block,
) {
    let zero = b.ins().iconst(types::I64, 0);
    let band = b.create_block();
    b.append_block_param(band, types::I64);
    b.ins().jump(band, &[zero.into()]);
    b.switch_to_block(band);
    let row = b.block_params(band)[0];
    let left_start = b.ins().imul(row, inner);
    let left = address(b, left, left_start);
    let packed = if let Some(scratch) = scratch {
        pack(b, left, inner, scratch);
        scratch
    } else {
        left
    };
    let destination_start = b.ins().imul(row, columns);
    let destination = address(b, output, destination_start);
    let next_band = emit_band(b, packed, right, destination, columns, inner, zero, packed_output, None);
    b.switch_to_block(next_band);
    let row = b.ins().iadd_imm(row, 4);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, row, rows);
    b.ins().brif(more, band, &[row.into()], done, &[]);
}

/// Traverse every column of one admitted band with its packed left operand.
/// Matrix leaves in the epilogue already start at the band's first row.
/// A packed destination requires a scalar-only epilogue.
pub(in crate::native_artifact::program) fn emit_band(
    b: &mut FunctionBuilder<'_>,
    packed: Value,
    right: Value,
    destination: Value,
    columns: Value,
    inner: Value,
    zero: Value,
    packed_output: bool,
    epilogue: Option<&CompactProductCell<'_>>,
) -> Block {
    let pitch = b.ins().imul_imm(columns, 8);
    let complete = b.ins().band_imm(columns, -4);
    let tail = b.ins().band_imm(columns, 2);
    let joined = b.ins().ishl_imm(tail, 1);
    let regular = b.ins().isub(complete, joined);
    let tile_output = |b: &mut FunctionBuilder<'_>, column| {
        let index = if packed_output { b.ins().ishl_imm(column, 2) } else { column };
        address(b, destination, index)
    };

    let head = b.create_block();
    let remainder = b.create_block();
    let fringe = b.create_block();
    let next_band = b.create_block();
    b.append_block_param(head, types::I64);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let column = b.block_params(head)[0];
    let weights = address(b, right, column);
    let output = tile_output(b, column);
    let finish = |first_column| {
        epilogue.map(|cell| BandEpilogue { cell, columns, first_column })
    };
    tile::<4>(b, packed, weights, output, inner, pitch, packed_output, finish(column));
    let next = b.ins().iadd_imm(column, 4);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, regular);
    b.ins().brif(more, head, &[next.into()], remainder, &[]);

    b.switch_to_block(remainder);
    b.ins().brif(tail, fringe, &[], next_band, &[]);
    b.switch_to_block(fringe);
    let weights = address(b, right, regular);
    let output = tile_output(b, regular);
    tile::<6>(b, packed, weights, output, inner, pitch, packed_output, finish(regular));
    b.ins().jump(next_band, &[]);
    next_band
}
