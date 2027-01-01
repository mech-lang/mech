//! Shared matrix/vector products with ordered sums across both output axes.
use super::{
    Epilogue, address,
    chains::{broadcast, indices, lane_type, pairs_and_tail},
    get,
};
use crate::native_artifact::compiler::f64_arithmetic;
use crate::native_artifact::program::{
    prepare::numeric_product_packs::Candidate,
    protocol::abi::{NumericBinaryFrame, NumericProductFrame},
};
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{
    NativeMatchValue,
    NativeScalarOp::{F64Add, F64Mul},
};
use std::mem::{offset_of, size_of};

#[path = "numeric_shared_matvec_rows.rs"]
mod row_tiles;
pub(in crate::native_artifact::program::codegen) use row_tiles::split_product_lanes;

struct Products {
    matrix: Value,
    x: Value,
    y: Value,
    forward: Value,
    reverse: Value,
    columns: Value,
}
impl Products {
    /// The surrounding shared-input guard proves both axes nonzero and all
    /// operand spans live. The first tile starts each forward sum at +0 in a register.
    /// Each column tile resumes each row's sum, while its independent reverse
    /// sums stay in registers until the whole row dimension is consumed.
    fn column_tile<const PACKS: usize, const FIRST: bool>(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        rows: Value,
        vector: bool,
    ) {
        if cfg!(target_arch = "aarch64") && PACKS == 4 && vector {
            self.paired_rows::<PACKS, FIRST, false>(b, column, rows, None);
            return;
        }
        let lanes = lane_type(vector);
        let matrix = address(b, self.matrix, column);
        let weights = address(b, self.x, column);
        let row_pitch = b.ins().imul_imm(self.columns, 8);
        let reverse = address(b, self.reverse, column);
        let step = if vector { 16 } else { 8 };
        let x: [Value; PACKS] = std::array::from_fn(|pack| {
            b.ins()
                .load(lanes, MemFlags::new(), weights, pack as i32 * step)
        });
        let zero = b.ins().f64const(0.0);
        let initial = broadcast(b, zero, vector);
        let body = b.create_block();
        let done = b.create_block();
        for _ in 0..4 {
            b.append_block_param(body, types::I64);
        }
        for _ in 0..PACKS {
            b.append_block_param(body, lanes);
            b.append_block_param(done, lanes);
        }
        let mut first: Vec<BlockArg> = [matrix, self.forward, self.y, rows]
            .into_iter()
            .map(BlockArg::from)
            .collect();
        first.extend([initial; PACKS].map(BlockArg::from));
        b.ins().jump(body, &first);
        b.switch_to_block(body);
        let params = b.block_params(body).to_vec();
        let [matrix, forward, y, remaining] = [params[0], params[1], params[2], params[3]];
        let factor = b.ins().load(types::F64, MemFlags::new(), y, 0);
        let factor = broadcast(b, factor, vector);
        // Keep the ordered addition to positive zero in the first tile.
        // A first-product assignment would change the sign of some zero sums.
        let mut sum = if FIRST {
            zero
        } else {
            b.ins().load(types::F64, MemFlags::new(), forward, 0)
        };
        let sums: [BlockArg; PACKS] = std::array::from_fn(|pack| {
            let cells = b
                .ins()
                .load(lanes, MemFlags::new(), matrix, pack as i32 * step);
            let term = f64_arithmetic(b, F64Mul, cells, factor);
            let next = f64_arithmetic(b, F64Add, params[4 + pack], term);
            let terms = f64_arithmetic(b, F64Mul, cells, x[pack]);
            if vector {
                let low = b.ins().extractlane(terms, 0);
                let high = b.ins().extractlane(terms, 1);
                sum = f64_arithmetic(b, F64Add, sum, low);
                sum = f64_arithmetic(b, F64Add, sum, high);
            } else {
                sum = f64_arithmetic(b, F64Add, sum, terms);
            }
            next.into()
        });
        b.ins().store(MemFlags::new(), sum, forward, 0);

        let matrix = b.ins().iadd(matrix, row_pitch);
        let forward = b.ins().iadd_imm(forward, 8);
        let y = b.ins().iadd_imm(y, 8);
        let remaining = b.ins().iadd_imm(remaining, -1);
        let mut next: Vec<BlockArg> = [matrix, forward, y, remaining]
            .into_iter()
            .map(BlockArg::from)
            .collect();
        next.extend_from_slice(&sums);
        b.ins().brif(remaining, body, &next, done, &sums);
        b.switch_to_block(done);
        let results = b.block_params(done).to_vec();
        for (pack, value) in results.into_iter().enumerate() {
            b.ins()
                .store(MemFlags::new(), value, reverse, pack as i32 * step);
        }
    }

    /// A complete rectangle uses the wider loop without partial rows or
    /// columns. Geometry with a fringe keeps the existing tile schedule.
    fn wide_prefix(&self, b: &mut FunctionBuilder<'_>, rows: Value, zero: Value, done: Block) {
        let full = b.ins().udiv_imm(self.columns, 10);
        let covered = b.ins().imul_imm(full, 10);
        let complete = b.ins().icmp(IntCC::Equal, covered, self.columns);
        let repeated = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, full, 2);
        let leftover_row = b.ins().band_imm(rows, 1);
        let even_rows = b.ins().icmp_imm(IntCC::Equal, leftover_row, 0);
        let complete = b.ins().band(complete, repeated);
        let complete = b.ins().band(complete, even_rows);
        let wide = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(complete, wide, &[], ordinary, &[]);
        b.switch_to_block(wide);
        self.paired_rows::<5, true, true>(b, zero, rows, None);
        let remaining = b.ins().iadd_imm(full, -1);
        indices(b, remaining, |b, tile| {
            let tile = b.ins().iadd_imm(tile, 1);
            let column = b.ins().imul_imm(tile, 10);
            self.paired_rows::<5, false, true>(b, column, rows, None);
        });
        b.ins().jump(done, &[]);
        b.switch_to_block(ordinary);
    }

    fn column_tiles(&self, b: &mut FunctionBuilder<'_>, rows: Value, wide_columns: bool) {
        let zero = b.ins().iconst(types::I64, 0);
        let full = b.ins().ushr_imm(self.columns, 3);
        let wide = b.create_block();
        let narrow = b.create_block();
        let tail = b.create_block();
        let first_tail = b.append_block_param(tail, types::I64);
        let done = wide_columns.then(|| b.create_block());
        if let Some(done) = done {
            self.wide_prefix(b, rows, zero, done);
            self.exact_row_groups(b, rows, done);
        }
        b.ins().brif(full, wide, &[], narrow, &[]);

        b.switch_to_block(wide);
        self.column_tile::<4, true>(b, zero, rows, true);
        let remaining_tiles = b.ins().iadd_imm(full, -1);
        indices(b, remaining_tiles, |b, tile| {
            let tile = b.ins().iadd_imm(tile, 1);
            let column = b.ins().ishl_imm(tile, 3);
            self.column_tile::<4, false>(b, column, rows, true);
        });
        let full_end = b.ins().ishl_imm(full, 3);
        b.ins().jump(tail, &[full_end.into()]);

        // With no full tile, seed from the first complete pair or the
        // sole column. Every later tile can then read initialized sums.
        b.switch_to_block(narrow);
        let pair = b.create_block();
        let single = b.create_block();
        let has_pair = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, self.columns, 2);
        b.ins().brif(has_pair, pair, &[], single, &[]);
        b.switch_to_block(pair);
        self.column_tile::<1, true>(b, zero, rows, true);
        let two = b.ins().iconst(types::I64, 2);
        b.ins().jump(tail, &[two.into()]);
        b.switch_to_block(single);
        self.column_tile::<1, true>(b, zero, rows, false);
        let one = b.ins().iconst(types::I64, 1);
        b.ins().jump(tail, &[one.into()]);

        b.switch_to_block(tail);
        let remaining = b.ins().isub(self.columns, first_tail);
        pairs_and_tail(b, remaining, |b, offset, vector| {
            let column = b.ins().iadd(first_tail, offset);
            self.column_tile::<1, false>(b, column, rows, vector);
        });
        if let Some(done) = done {
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
        }
    }
}

/// One row-major matrix supplies both ordered products. The output banks
/// are distinct from one another and all inputs. Both axes are positive
/// and the caller has checked all spans. The first tile initializes every
/// forward row before any subsequent tile can read the destination.
pub(in crate::native_artifact::program) fn ordered_pair(
    b: &mut FunctionBuilder<'_>,
    matrix: Value,
    factors: [Value; 2],
    outputs: [Value; 2],
    rows: Value,
    columns: Value,
    wide_columns: bool,
) {
    let [x, y] = factors;
    let [forward, reverse] = outputs;
    let wide_columns = cfg!(target_arch = "aarch64") && wide_columns;
    Products {
        matrix,
        x,
        y,
        forward,
        reverse,
        columns,
    }
    .column_tiles(b, rows, wide_columns);
}

/// Choose among the existing paired vector tiles. A single-input traversal
/// reuses one matrix and two row streams (factor and forward result).
pub(in crate::native_artifact::program) fn paired_bands(shape: [u64; 2]) -> Option<(usize, usize)> {
    let [rows, columns] = shape.map(|n| n as usize);
    if !cfg!(target_arch = "aarch64") || !rows.is_multiple_of(2) {
        return None;
    }
    let packs = [5, 4]
        .into_iter()
        .find(|p| columns.is_multiple_of(2 * *p))?;
    let height = super::super::numeric_schedule::panel_band([rows, columns], packs, 1, 2)?;
    Some((packs, height))
}

pub(in crate::native_artifact::program) fn ordered_bands(
    b: &mut FunctionBuilder<'_>,
    matrix: Value,
    [x, y]: [Value; 2],
    [forward, reverse]: [Value; 2],
    rows: Value,
    columns: Value,
    (packs, height): (usize, usize),
) {
    let panel = Products {
        matrix,
        x,
        y,
        forward,
        reverse,
        columns,
    };
    match packs {
        5 => panel.bands::<5>(b, rows, height),
        4 => panel.bands::<4>(b, rows, height),
        _ => unreachable!("unsupported paired column panel"),
    }
}

/// Leaves the builder in the ordinary independent-field block. Any failure
/// from either epilogue discards both banks and replays original source order.
pub(in crate::native_artifact::program::codegen) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    recipe: &Candidate,
    [forward, reverse]: [usize; 2],
    is_scalar: &impl Fn(NativeMatchValue) -> bool,
    cancelled: Block,
    finished: Block,
) {
    let frames = [forward, reverse].map(|i| {
        b.ins()
            .iadd_imm(frame, (i * size_of::<NumericProductFrame>()) as i64)
    });
    let [a, t] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, left)));
    let [x, y] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, right)));
    let outputs = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, output)));
    let [rows, cols] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, count)));
    let [k, kt] = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, inner)));
    let widths = frames.map(|f| get(b, f, offset_of!(NumericBinaryFrame, columns)));
    let mut compatible = b.ins().icmp(IntCC::Equal, a, t);
    for width in widths {
        let one = b.ins().icmp_imm(IntCC::Equal, width, 1);
        compatible = b.ins().band(compatible, one);
    }
    for (count, inner) in [(rows, kt), (cols, k)] {
        let same = b.ins().icmp(IntCC::Equal, count, inner);
        let positive = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        let valid = b.ins().band(same, positive);
        compatible = b.ins().band(compatible, valid);
    }
    let shared = b.create_block();
    let independent = b.create_block();
    b.ins().brif(compatible, shared, &[], independent, &[]);
    b.switch_to_block(shared);
    ordered_pair(b, a, [x, y], outputs, rows, cols, false);
    // Products are private until checked in their original evaluation order.
    // Scalar epilogue indices are logical rows of single-column result banks.
    for (field, recipe_field) in recipe.fields.iter().enumerate() {
        let order = usize::from(field == reverse);
        let output = outputs[order];
        let length = [rows, cols][order];
        let epilogue = Epilogue::new(b, frames[order], recipe_field, is_scalar, cancelled);
        let zero = b.ins().iconst(types::I64, 0);
        indices(b, length, |b, i| {
            let cell = address(b, output, i);
            let product = b.ins().load(types::F64, MemFlags::new(), cell, 0);
            let value = epilogue.apply(b, product, i, zero, i, false);
            if recipe_field.product_index().unwrap() + 1 < recipe_field.nodes.len() {
                b.ins().store(MemFlags::new(), value, cell, 0);
            }
        });
    }
    b.ins().jump(finished, &[]);
    b.switch_to_block(independent);
}
