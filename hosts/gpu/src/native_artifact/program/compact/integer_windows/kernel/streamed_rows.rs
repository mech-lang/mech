//! Narrow short rectangular source spans while evaluating a private output tile.
use super::super::proof::{Cell, Index, Lane, Packing, Window};
use super::{Bank, address, chunks};
use cranelift_codegen::ir::{
    Block, BlockArg, ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC,
    types,
};
use cranelift_frontend::FunctionBuilder;

const LANES: u64 = 8;
const SOURCE_ROWS: usize = 3;
const SOURCE_COLUMNS: usize = 3;
// Leave room for the rest of the execution and for smaller core caches.
const BAND_BYTES: u64 = super::super::super::APPLE_L1_DATA_BYTES / 4;

pub(super) struct Stream {
    pub(super) input: u32,
    origin: i64,
    band_rows: u64,
    locations: Vec<Option<(usize, usize)>>,
}

impl Stream {
    pub(super) fn derive(window: &Window) -> Option<Self> {
        let [columns, rows] = window.axes.as_slice() else {
            return None;
        };
        if !cfg!(all(
            target_os = "macos",
            target_arch = "aarch64",
            target_endian = "little"
        )) || window.lane != Lane::I16
            || !matches!(
                window.packing,
                Packing::Stack { .. } | Packing::Output { .. }
            )
            || rows.stride != columns.size
            || columns.valid.end - columns.valid.start < LANES
            || rows.valid.end - rows.valid.start < 2
        {
            return None;
        }

        // Keep both wide source rows and the output rows of an active
        // band in the same working set. The source has two extra halo rows.
        let row_bytes = rows.stride.checked_mul(8)?;
        let rows_in_budget = (BAND_BYTES / row_bytes).checked_sub(SOURCE_ROWS as u64 - 1)?;
        let band_rows = (rows_in_budget / 2) & !1;
        let height = rows.valid.end - rows.valid.start;
        if band_rows < 2 || height <= band_rows {
            return None;
        }

        let cells = &window.interior.cells;
        let offsets = cells.iter().filter_map(|cell| match *cell {
            Cell::Load(value, Index::Offset(delta)) => Some((value.get(), delta)),
            _ => None,
        });
        let (input, origin) = offsets.clone().min_by_key(|&(_, delta)| delta)?;
        let mut used = [[false; SOURCE_COLUMNS]; SOURCE_ROWS];
        let mut locations = Vec::with_capacity(cells.len());
        let pitch = i64::try_from(rows.stride).ok()?;
        for cell in cells {
            let location = match *cell {
                Cell::Load(value, Index::Offset(delta)) if value.get() == input => {
                    let delta = delta.checked_sub(origin)?;
                    let row = usize::try_from(delta / pitch).ok()?;
                    let col = usize::try_from(delta % pitch).ok()?;
                    *used.get_mut(row)?.get_mut(col)? = true;
                    Some((row, col))
                }
                // A fixed input keeps the original separate range check.
                Cell::Load(_, Index::Offset(_)) => return None,
                Cell::Load(value, Index::Literal(_)) if value.get() == input => return None,
                _ => None,
            };
            locations.push(location);
        }
        // Keep the rolling schedule for windows that make use of all the
        // carried rows and shifted packs. Sparse shapes keep their old path.
        if !used.into_iter().flatten().all(|active| active) {
            return None;
        }
        let descriptor = window
            .inputs
            .iter()
            .find(|value| value.value.get() == input)?;
        let span = descriptor.scan.as_ref()?;
        let first = rows
            .valid
            .start
            .checked_mul(rows.stride)?
            .checked_add(columns.valid.start)?
            .checked_add_signed(origin)?;
        let last_row = rows.valid.end.checked_add(SOURCE_ROWS as u64 - 2)?;
        let stop = last_row
            .checked_mul(rows.stride)?
            .checked_add(columns.valid.end)?
            .checked_add_signed(origin)?
            .checked_add(SOURCE_COLUMNS as u64 - 1)?;
        if first < span.start || stop > span.end || stop > descriptor.end {
            return None;
        }
        Some(Self {
            input,
            origin,
            band_rows,
            locations,
        })
    }

    pub(super) fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        bank: &Bank<'_>,
        window: &Window,
        miss: Block,
    ) {
        let [columns, rows] = window.axes.as_slice() else {
            unreachable!("proved two-dimensional window");
        };
        let first = rows.valid.start * rows.stride;
        let height = rows.valid.end - rows.valid.start;
        let width = columns.valid.end - columns.valid.start;
        let start = b
            .ins()
            .iconst(types::I64, (first + columns.valid.start) as i64);
        let bound = b.ins().iconst(types::I16, window.magnitude);
        let bound = b.ins().splat(types::I16X8, bound);
        let band = |b: &mut FunctionBuilder<'_>, start, height| {
            let stripe = |b: &mut FunctionBuilder<'_>, at| {
                self.stripe(b, bank, at, rows.stride, height, bound, miss);
            };
            chunks(b, start, width, LANES, stripe);
            if width % LANES != 0 {
                // The final stripe ends at the proved boundary. Overlap
                // writes the same bits into the still-private result.
                let last = b.ins().iadd_imm(start, (width - LANES) as i64);
                stripe(b, last);
            }
        };
        let stride = rows.stride;
        let tail = chunks(
            b,
            start,
            height * stride,
            self.band_rows * stride,
            |b, start| {
                band(b, start, self.band_rows);
            },
        );
        let remaining = height % self.band_rows;
        if remaining != 0 {
            band(b, tail, remaining);
        }

        let zero = b.ins().iconst(types::I64, 0);
        bank.edge(b, zero, first);
        let start = b.ins().iconst(types::I64, first as i64);
        let tail = chunks(b, start, height * rows.stride, rows.stride, |b, row| {
            if columns.valid.start != 0 {
                bank.edge(b, row, columns.valid.start);
            }
            if columns.valid.end != columns.size {
                let after = b.ins().iadd_imm(row, columns.valid.end as i64);
                bank.edge(b, after, columns.size - columns.valid.end);
            }
        });
        bank.edge(b, tail, window.count - rows.valid.end * rows.stride);
    }

    fn stripe(
        &self,
        b: &mut FunctionBuilder<'_>,
        bank: &Bank<'_>,
        at: Value,
        pitch: u64,
        height: u64,
        bound: Value,
        miss: Block,
    ) {
        let bytes = (pitch * 8) as i64;
        let first = b.ins().iadd_imm(at, self.origin);
        let input = address(b, bank.pointers[&self.input], first);
        let output = address(b, bank.output, at);
        let zero = b.ins().iconst(types::I16, 0);
        let clear = b.ins().splat(types::I16X8, zero);
        let (above, peak) = narrow_row(b, input, clear);
        let second = b.ins().iadd_imm(input, bytes);
        let (middle, peak) = narrow_row(b, second, peak);
        let below = b.ins().iadd_imm(second, bytes);
        let seed = Carry {
            input: below,
            output,
            above,
            middle,
            peak,
        };

        let mut finish = seed;
        if height >= 2 {
            // Process two outputs per backedge so incoming register banks
            // die before their replacements need to occupy the same banks.
            let body = b.create_block();
            let tail = b.create_block();
            let keep = Carry::parameters(b, body);
            finish = Carry::parameters(b, tail);
            let stop = b
                .ins()
                .iadd_imm(output, ((height / 2 * 2) * pitch * 8) as i64);
            b.ins().jump(body, &seed.arguments());
            b.switch_to_block(body);
            let keep = self.step(b, bank, keep, bytes);
            let keep = self.step(b, bank, keep, bytes);
            let repeat = b.ins().icmp(IntCC::NotEqual, keep.output, stop);
            let args = keep.arguments();
            b.ins().brif(repeat, body, &args, tail, &args);
            b.switch_to_block(tail);
        }
        if height % 2 != 0 {
            finish = self.step(b, bank, finish, bytes);
        }
        let bad = b.ins().icmp(IntCC::UnsignedGreaterThan, finish.peak, bound);
        let bad = b.ins().vany_true(bad);
        let ready = b.create_block();
        b.ins().brif(bad, miss, &[], ready, &[]);
        b.switch_to_block(ready);
    }

    fn step(
        &self,
        b: &mut FunctionBuilder<'_>,
        bank: &Bank<'_>,
        carry: Carry,
        bytes: i64,
    ) -> Carry {
        let (below, peak) = narrow_row(b, carry.input, carry.peak);
        let rows = [carry.above, carry.middle, below];
        let values = bank.evaluate::<2>(b, None, |_, index, _, _| {
            let (row, col) = self.locations[index].expect("admitted row lookup");
            rows[row][col]
        });
        for (i, lanes) in values[bank.expression.result].into_iter().enumerate() {
            let lo = b.ins().swiden_low(lanes);
            let hi = b.ins().swiden_high(lanes);
            let flags = MemFlags::new();
            let lo = b.ins().bitcast(types::F64X2, flags, lo);
            let hi = b.ins().bitcast(types::F64X2, flags, hi);
            b.ins()
                .store_f64x2_pair(flags, lo, hi, carry.output, (i * 32) as i32);
        }
        Carry {
            input: b.ins().iadd_imm(carry.input, bytes),
            output: b.ins().iadd_imm(carry.output, bytes),
            above: carry.middle,
            middle: below,
            peak,
        }
    }
}

#[derive(Clone, Copy)]
struct Carry {
    input: Value,
    output: Value,
    above: [Value; SOURCE_COLUMNS],
    middle: [Value; SOURCE_COLUMNS],
    peak: Value,
}

impl Carry {
    fn parameters(b: &mut FunctionBuilder<'_>, block: Block) -> Self {
        Self {
            input: b.append_block_param(block, types::I64),
            output: b.append_block_param(block, types::I64),
            above: std::array::from_fn(|_| b.append_block_param(block, types::I16X8)),
            middle: std::array::from_fn(|_| b.append_block_param(block, types::I16X8)),
            peak: b.append_block_param(block, types::I16X8),
        }
    }

    fn arguments(self) -> [BlockArg; 9] {
        let [a, c, d] = self.above;
        let [e, f, g] = self.middle;
        [self.input, self.output, a, c, d, e, f, g, self.peak].map(Into::into)
    }
}

fn narrow_row(b: &mut FunctionBuilder<'_>, pointer: Value, peak: Value) -> ([Value; 3], Value) {
    let flags = MemFlags::new().with_readonly();
    let lanes = MemFlags::new().with_endianness(Endianness::Little);
    let [first, second] = [0, 32].map(|offset| {
        let (lo, hi) = b
            .ins()
            .load_f64x2_pair(types::F64X2, flags, pointer, offset);
        let lo = b.ins().bitcast(types::I64X2, lanes, lo);
        let hi = b.ins().bitcast(types::I64X2, lanes, hi);
        b.ins().snarrow(lo, hi)
    });
    let row = b.ins().snarrow(first, second);
    let right = b.ins().load(types::I64X2, flags, pointer, 64);
    let right = b.ins().snarrow(right, right);
    let right = b.ins().snarrow(right, right);
    // Every value outside the narrow representation saturates past the
    // admitted bound. Unsigned max also detects wrapping abs of i16::MIN.
    let magnitude = b.ins().iabs(row);
    let halo = b.ins().iabs(right);
    let magnitude = b.ins().umax(magnitude, halo);
    let peak = b.ins().umax(peak, magnitude);
    let first = b.ins().bitcast(types::I8X16, lanes, row);
    let second = b.ins().bitcast(types::I8X16, lanes, right);
    let [once, twice] = [2u8, 4u8].map(|start| {
        let bytes = (start..start + 16).collect::<Vec<_>>();
        let mask = b
            .func
            .dfg
            .immediates
            .push(ConstantData::from(bytes.as_slice()));
        let shifted = b.ins().shuffle(first, second, mask);
        b.ins().bitcast(types::I16X8, lanes, shifted)
    });
    ([row, once, twice], peak)
}
