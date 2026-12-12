//! Emit packed signed arithmetic after checking the current immutable loans.
use super::proof::{Cell, Expression, Extent, Index, Lane, Packing, Window};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{
    AbiParam, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Module};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

fn offset(b: &mut FunctionBuilder<'_>, pointer: Value, bytes: i64) -> (Value, i32) {
    i32::try_from(bytes).map_or_else(
        |_| (b.ins().iadd_imm(pointer, bytes), 0),
        |displacement| (pointer, displacement),
    )
}

fn address(b: &mut FunctionBuilder<'_>, pointer: Value, ordinal: Value) -> Value {
    let bytes = b.ins().ishl_imm(ordinal, 3);
    b.ins().iadd(pointer, bytes)
}

// Check the same immutable span while packing it. On little-endian AArch64
// the paired memory operations transfer raw bits. There is no FP conversion.
impl Lane {
    fn group(self) -> u64 {
        16 / self.bytes()
    }
    fn vector(self) -> cranelift_codegen::ir::Type {
        match self {
            Self::I32 => types::I32X4,
            Self::I16 => types::I16X8,
        }
    }
}

fn packed_peak(
    b: &mut FunctionBuilder<'_>,
    base: Value,
    scratch: Value,
    groups: u64,
    magnitude: i64,
    lane: Lane,
) -> Value {
    use cranelift_codegen::ir::Endianness;

    debug_assert!(groups > 0 && (0..i64::from(i32::MAX)).contains(&magnitude));
    let flags = MemFlags::new().with_readonly();
    let lanes = MemFlags::new().with_endianness(Endianness::Little);
    let ty = lane.vector();
    let zero = b.ins().iconst(ty.lane_type(), 0);
    let initial = b.ins().splat(ty, zero);
    let count = b.ins().iconst(types::I64, groups as i64);
    let body = b.create_block();
    let done = b.create_block();
    let src = b.append_block_param(body, types::I64);
    let dst = b.append_block_param(body, types::I64);
    let remaining = b.append_block_param(body, types::I64);
    // Unsigned maxima are exact and associative. Keep one carry per
    // packed vector so the next group does not wait on all four updates.
    let mut peaks = [(); 4].map(|_| b.append_block_param(body, ty));
    let args =
        |src, dst, count, [a, b, c, d]: [Value; 4]| [src, dst, count, a, b, c, d].map(Into::into);
    b.ins()
        .jump(body, &args(base, scratch, count, [initial; 4]));
    b.switch_to_block(body);
    for pair in 0..2 {
        let [first, second] = [2 * pair, 2 * pair + 1].map(|index| {
            let mut four = |n: usize| {
                let (lo, hi) = b
                    .ins()
                    .load_f64x2_pair(types::F64X2, flags, src, (n * 32) as i32);
                let lo = b.ins().bitcast(types::I64X2, lanes, lo);
                let hi = b.ins().bitcast(types::I64X2, lanes, hi);
                b.ins().snarrow(lo, hi)
            };
            let packed = match lane {
                Lane::I32 => four(index),
                Lane::I16 => {
                    let lo = four(2 * index);
                    let hi = four(2 * index + 1);
                    b.ins().snarrow(lo, hi)
                }
            };
            // Saturation sends every out-of-width value to an endpoint.
            // Both endpoints exceed the admitted magnitude. Unsigned max
            // rejects the minimum signed value even after wrapping abs.
            let absolute = b.ins().iabs(packed);
            peaks[index] = b.ins().umax(peaks[index], absolute);
            b.ins().bitcast(types::F64X2, lanes, packed)
        });
        b.ins()
            .store_f64x2_pair(MemFlags::new(), first, second, dst, (pair * 32) as i32);
    }
    let next = b.ins().iadd_imm(src, (4 * lane.group() * 8) as i64);
    let output = b.ins().iadd_imm(dst, 4 * 16);
    let left = b.ins().iadd_imm(remaining, -1);
    b.ins()
        .brif(left, body, &args(next, output, left, peaks), done, &[]);
    b.switch_to_block(done);
    let low = b.ins().umax(peaks[0], peaks[1]);
    let high = b.ins().umax(peaks[2], peaks[3]);
    let peak = b.ins().umax(low, high);
    let bound = b.ins().iconst(ty.lane_type(), magnitude);
    let cap = b.ins().splat(ty, bound);
    let bad = b.ins().icmp(IntCC::UnsignedGreaterThan, peak, cap);
    b.ins().vany_true(bad)
}

fn scan(
    b: &mut FunctionBuilder<'_>,
    pointer: Value,
    span: Range<u64>,
    magnitude: i64,
    scratch: Option<Value>,
    lane: Lane,
) -> Value {
    let pack_group = 4 * lane.group();
    let groups = (span.end - span.start) / pack_group;
    debug_assert!(lane == Lane::I32 || magnitude < i64::from(i16::MAX));
    // If +i32::MAX itself is admissible, saturation could conceal a
    // positive overflow. Check the original wide words in that case.
    if let Some(destination) = scratch
        && cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && magnitude < i64::from(i32::MAX)
        && groups >= 2
    {
        let base = b.ins().iadd_imm(pointer, (span.start * 8) as i64);
        let exceeded = packed_peak(b, base, destination, groups, magnitude, lane);
        let cells = groups * pack_group;
        let tail = span.start + cells;
        if tail == span.end {
            return exceeded;
        }
        let output = b.ins().iadd_imm(destination, (cells * lane.bytes()) as i64);
        let rest = scan_wide(b, pointer, tail..span.end, magnitude, Some(output), lane);
        return b.ins().bor(exceeded, rest);
    }
    scan_wide(b, pointer, span, magnitude, scratch, lane)
}

fn scan_wide(
    b: &mut FunctionBuilder<'_>,
    pointer: Value,
    span: Range<u64>,
    magnitude: i64,
    scratch: Option<Value>,
    lane: Lane,
) -> Value {
    let base = b.ins().iadd_imm(pointer, (span.start * 8) as i64);
    let count = span.end - span.start;
    let step = if scratch.is_some() { lane.group() } else { 2 };
    let flags = MemFlags::new().with_readonly();
    let bound = b.ins().iconst(types::I64, magnitude);
    let limit = b.ins().iconst(types::I64, magnitude * 2);
    let mut exceeded = b.ins().iconst(types::I8, 0);
    if count >= step {
        // Adding the magnitude maps the signed interval onto an unsigned
        // prefix. Wrapping this test is valid even at both I64 extrema.
        let bias = b.ins().splat(types::I64X2, bound);
        let cap = b.ins().splat(types::I64X2, limit);
        let zero = b.ins().iconst(types::I64, 0);
        let clean = b.ins().splat(types::I64X2, zero);
        let iterations = b.ins().iconst(types::I64, (count / step) as i64);
        let body = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(body, types::I64);
        let remaining = b.append_block_param(body, types::I64);
        let prior = b.append_block_param(body, types::I64X2);
        let found = b.append_block_param(done, types::I64X2);
        let destination = scratch.map(|_| b.append_block_param(body, types::I64));
        let mut arguments = vec![base.into(), iterations.into(), clean.into()];
        arguments.extend(scratch.map(cranelift_codegen::ir::BlockArg::Value));
        b.ins().jump(body, &arguments);
        b.switch_to_block(body);
        let words: Vec<_> = (0..step / 2)
            .map(|i| b.ins().load(types::I64X2, flags, at, (16 * i) as i32))
            .collect();
        if let Some(to) = destination {
            let mut narrow = b.ins().snarrow(words[0], words[1]);
            if lane == Lane::I16 {
                let high = b.ins().snarrow(words[2], words[3]);
                narrow = b.ins().snarrow(narrow, high);
            }
            b.ins().store(MemFlags::new(), narrow, to, 0);
        }
        let mut any = prior;
        for pair in words {
            let biased = b.ins().iadd(pair, bias);
            let bad = b.ins().icmp(IntCC::UnsignedGreaterThan, biased, cap);
            any = b.ins().bor(any, bad);
        }
        let next = b.ins().iadd_imm(at, (step * 8) as i64);
        let left = b.ins().iadd_imm(remaining, -1);
        let mut arguments = vec![next.into(), left.into(), any.into()];
        if let Some(to) = destination {
            arguments.push(b.ins().iadd_imm(to, 16).into());
        }
        b.ins().brif(left, body, &arguments, done, &[any.into()]);
        b.switch_to_block(done);
        exceeded = b.ins().vany_true(found);
    }
    for ordinal in (count / step * step)..count {
        let (at, displacement) = offset(b, base, (ordinal * 8) as i64);
        let word = b.ins().load(types::I64, flags, at, displacement);
        let biased = b.ins().iadd(word, bound);
        let bad = b.ins().icmp(IntCC::UnsignedGreaterThan, biased, limit);
        exceeded = b.ins().bor(exceeded, bad);
        if let Some(to) = scratch {
            let narrow = b.ins().ireduce(lane.vector().lane_type(), word);
            b.ins()
                .store(MemFlags::new(), narrow, to, (ordinal * lane.bytes()) as i32);
        }
    }
    exceeded
}

// The literal length is part of the rectangular proof. Strip mining leaves
// only the statically known tail for the caller to emit.
pub(super) fn chunks(
    b: &mut FunctionBuilder<'_>,
    start: Value,
    count: u64,
    width: u64,
    mut body: impl FnMut(&mut FunctionBuilder<'_>, Value),
) -> Value {
    let end = count / width * width;
    if end == 0 {
        return start;
    }
    if end == width {
        body(b, start);
        return b.ins().iadd_imm(start, width as i64);
    }
    let stop = b.ins().iadd_imm(start, end as i64);
    let loop_body = b.create_block();
    let done = b.create_block();
    let at = b.append_block_param(loop_body, types::I64);
    b.ins().jump(loop_body, &[start.into()]);
    b.switch_to_block(loop_body);
    body(b, at);
    let next = b.ins().iadd_imm(at, width as i64);
    let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
    b.ins().brif(more, loop_body, &[next.into()], done, &[]);
    b.switch_to_block(done);
    stop
}

// For an immutable window, read (input, delta + stride) of row r
// is exactly read (input, delta) of row r+1. Bind the latter to its
// earlier SSA value. Each row still evaluates its own expression tree.
struct RowBatch {
    stride: i64,
    rows: u64,
    from_previous: Vec<Option<usize>>,
}

impl RowBatch {
    fn plan(
        stride: i64,
        offsets: &[Option<(u32, i64)>],
        invariants: usize,
        row_limit: usize,
    ) -> Option<Self> {
        let mut reads = BTreeMap::new();
        for (index, &key) in offsets.iter().enumerate() {
            if let Some(key) = key {
                reads.entry(key).or_insert(index);
            }
        }
        let mut shared = 0;
        let mut from_previous = vec![None; offsets.len()];
        for (&(input, delta), &index) in &reads {
            let next = delta.checked_add(stride)?;
            if let Some(&earlier) = reads.get(&(input, next)) {
                from_previous[index] = Some(earlier);
                shared += 1;
            }
        }
        // Amortize the second set of stores and address calculations.
        // Reserve eight of the 32 SIMD registers for intermediate values.
        if shared < 2 || shared * 2 < reads.len() {
            return None;
        }
        // Each additional row brings only offsets that cannot be shared.
        // Stop at the largest group that fits the same register budget.
        let rows = (2..=row_limit)
            .rev()
            .find(|&rows| reads.len() + (rows - 1) * (reads.len() - shared) + invariants <= 24)?;
        Some(Self {
            stride,
            rows: rows as u64,
            from_previous,
        })
    }

    fn bulk_rows(&self, height: u64, packing: Packing) -> u64 {
        // output_offset proves a pair can finish at the last interior row.
        // Ending a batch one row earlier frees eight bytes per column of
        // output but shifts unread packed data back at most four. The margin
        // covers one more packed input row. Keep a final row in reserve.
        let reserve = if matches!(packing, Packing::Output { .. }) {
            self.rows - 2
        } else {
            0
        };
        height.saturating_sub(reserve) / self.rows * self.rows
    }
}

#[derive(Clone, Copy)]
enum Invariant {
    Broadcast(Value),
    Indexed { vector: Value, lane: u8 },
}

/// Only coefficients consumed exclusively by products with moving inputs
/// can stay packed through the complete window body.
fn indexed_coefficients(expression: &Expression) -> Vec<usize> {
    let mut eligible = vec![false; expression.cells.len()];
    let mut used_elsewhere = eligible.clone();
    used_elsewhere[expression.result] = true;
    let moving = |index: usize| matches!(expression.cells[index], Cell::Load(_, Index::Offset(_)));
    for &cell in &expression.cells {
        match cell {
            Cell::Mul(a, c) => match (moving(a), moving(c)) {
                (true, false) => eligible[c] = true,
                (false, true) => eligible[a] = true,
                _ => {
                    used_elsewhere[a] = true;
                    used_elsewhere[c] = true;
                }
            },
            Cell::Add(a, c) | Cell::Sub(a, c) => {
                used_elsewhere[a] = true;
                used_elsewhere[c] = true;
            }
            Cell::Load(..) | Cell::Literal(_) => {}
        }
    }
    eligible
        .into_iter()
        .zip(used_elsewhere)
        .zip(&expression.cells)
        .enumerate()
        .filter_map(|(index, ((eligible, other), cell))| {
            (eligible
                && !other
                && matches!(cell, Cell::Literal(_) | Cell::Load(_, Index::Literal(_))))
            .then_some(index)
        })
        .collect()
}

fn invariant_word(
    b: &mut FunctionBuilder<'_>,
    pointers: &BTreeMap<u32, Value>,
    ty: cranelift_codegen::ir::Type,
    cell: Cell,
) -> Option<Value> {
    match cell {
        Cell::Literal(bits) => Some(b.ins().iconst(ty, bits)),
        Cell::Load(input, Index::Literal(at)) => {
            let (pointer, bytes) = offset(b, pointers[&input.get()], (at * 8) as i64);
            let value = b
                .ins()
                .load(types::I64, MemFlags::new().with_readonly(), pointer, bytes);
            Some(b.ins().ireduce(ty, value))
        }
        _ => None,
    }
}

fn contiguous_coefficients(
    b: &mut FunctionBuilder<'_>,
    pointers: &BTreeMap<u32, Value>,
    cells: &[Cell],
    group: &[usize],
) -> Option<Value> {
    let [first, ..] = *group else {
        return None;
    };
    let Cell::Load(input, Index::Literal(start)) = cells[first] else {
        return None;
    };
    if group.len() != 8
        || !group.iter().enumerate().all(|(lane, &index)| {
            cells[index] == Cell::Load(input, Index::Literal(start + lane as u64))
        })
    {
        return None;
    }

    // The scan already admitted all eight source words to signed i16.
    // Narrowing the two independent groups therefore preserves the low bits.
    let flags = MemFlags::new().with_readonly();
    let endian = MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little);
    let [low, high] = [0, 32].map(|delta| {
        let (base, disp) = offset(b, pointers[&input.get()], (start * 8) as i64 + delta);
        let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, base, disp);
        let a = b.ins().bitcast(types::I64X2, endian, a);
        let c = b.ins().bitcast(types::I64X2, endian, c);
        b.ins().snarrow(a, c)
    });
    Some(b.ins().snarrow(low, high))
}

struct Bank<'a> {
    output: Value,
    lane: Lane,
    pointers: BTreeMap<u32, Value>,
    packed: BTreeMap<u32, (Value, u64)>,
    invariants: Vec<Option<Invariant>>,
    expression: &'a Expression,
    edge: Cell,
}

impl Bank<'_> {
    fn load(&self, b: &mut FunctionBuilder<'_>, key: u32, index: Index, at: Value) -> (Value, i64) {
        let pointer = self.pointers[&key];
        match index {
            Index::Literal(at) => (pointer, (at * 8) as i64),
            Index::Offset(delta) => (address(b, pointer, at), delta * 8),
        }
    }

    fn narrow(
        &self,
        b: &mut FunctionBuilder<'_>,
        input: u32,
        index: Index,
        at: Value,
        origins: &mut BTreeMap<u32, (Value, i64)>,
    ) -> Value {
        if let (Index::Offset(delta), Some(&(base, start))) = (index, self.packed.get(&input)) {
            // Each packed input has several offset reads. Use the first
            // reached cell as their common base so nearby loads can encode
            // their displacement directly. All reads are in the same proven
            // span, even when the first cell is not the leftmost one.
            let (origin, first) = *origins.entry(input).or_insert_with(|| {
                let relative = b.ins().iadd_imm(at, delta.wrapping_sub(start as i64));
                let bytes = b
                    .ins()
                    .ishl_imm(relative, i64::from(self.lane.bytes().trailing_zeros()));
                let origin = b.ins().iadd(base, bytes);
                if cfg!(target_arch = "aarch64") {
                    b.func.preserve_value_placement(origin);
                }
                (origin, delta)
            });
            let (pointer, displacement) =
                offset(b, origin, (delta - first) * self.lane.bytes() as i64);
            // The preceding scan initialized this private bank.
            return b
                .ins()
                .load(self.lane.vector(), MemFlags::new(), pointer, displacement);
        }
        let flags = MemFlags::new().with_readonly();
        debug_assert_eq!(self.lane, Lane::I32);
        let (base, bytes) = self.load(b, input, index, at);
        let (pointer, displacement) = offset(b, base, bytes);
        let lo = b.ins().load(types::I64X2, flags, pointer, displacement);
        let (pointer, displacement) = offset(b, base, bytes + 16);
        let hi = b.ins().load(types::I64X2, flags, pointer, displacement);
        b.ins().snarrow(lo, hi)
    }

    // A narrow input load supplies two independent groups of four i32
    // results. Widen at use, so either half of a signed multiply can be
    // folded into an accumulating instruction. Only input values are shared
    // between rows. Every arithmetic node stays in the proved i32 domain.
    fn evaluate<const N: usize>(
        &self,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        previous: Option<(&RowBatch, &[[Value; N]])>,
    ) -> Vec<[Value; N]> {
        debug_assert_eq!(N as u64 * 4, self.lane.group());
        let mut results: Vec<[Value; N]> = Vec::with_capacity(self.expression.cells.len());
        let mut origins = BTreeMap::new();
        for (i, cell) in self.expression.cells.iter().enumerate() {
            if let Some((batch, values)) = previous
                && let Some(index) = batch.from_previous[i]
            {
                results.push(values[index]);
                continue;
            }
            let loaded = match *cell {
                Cell::Load(input, index @ Index::Offset(_)) => {
                    Some(self.narrow(b, input.get(), index, at, &mut origins))
                }
                _ => self.invariants[i].map(|value| match value {
                    Invariant::Broadcast(value) => value,
                    Invariant::Indexed { vector, lane } => {
                        let coefficient = b.ins().extractlane(vector, lane);
                        b.ins().splat(types::I16X8, coefficient)
                    }
                }),
            };
            let result = std::array::from_fn(|half| {
                if let Some(value) = loaded {
                    let widened = match self.lane {
                        Lane::I32 => return value,
                        Lane::I16 if half == 0 => b.ins().swiden_low(value),
                        Lane::I16 => b.ins().swiden_high(value),
                    };
                    // Leave both halves of a shared broadcast in the loop
                    // until instruction selection. Moving the extension
                    // inside the splat would require separate extensions
                    // on the other, varying operand of each product.
                    if self.invariants[i].is_some() {
                        b.func.preserve_value_placement(widened);
                    }
                    return widened;
                }
                match *cell {
                    Cell::Add(a, c) => b.ins().iadd(results[a][half], results[c][half]),
                    Cell::Sub(a, c) => b.ins().isub(results[a][half], results[c][half]),
                    Cell::Mul(a, c) => b.ins().imul(results[a][half], results[c][half]),
                    _ => unreachable!("input or literal already bound"),
                }
            });
            results.push(result);
        }
        results
    }

    fn store(&self, b: &mut FunctionBuilder<'_>, at: Value, value: Value) {
        let lo = b.ins().swiden_low(value);
        let hi = b.ins().swiden_high(value);
        let destination = address(b, self.output, at);
        b.ins().store(MemFlags::new(), lo, destination, 0);
        b.ins().store(MemFlags::new(), hi, destination, 16);
    }

    fn store_pair(
        b: &mut FunctionBuilder<'_>,
        destination: Value,
        displacement: i32,
        value: Value,
    ) {
        let lo = b.ins().swiden_low(value);
        let hi = b.ins().swiden_high(value);
        let flags = MemFlags::new();
        let bits = flags.with_endianness(cranelift_codegen::ir::Endianness::Little);
        let lo = b.ins().bitcast(types::F64X2, bits, lo);
        let hi = b.ins().bitcast(types::F64X2, bits, hi);
        b.ins()
            .store_f64x2_pair(flags, lo, hi, destination, displacement);
    }

    fn group<const N: usize>(
        &self,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        batch: Option<&RowBatch>,
    ) {
        let mut values: Option<Vec<[Value; N]>> = None;
        for row in 0..batch.map_or(1, |batch| batch.rows) {
            let row_at = if row == 0 {
                at
            } else {
                b.ins().iadd_imm(at, row as i64 * batch.unwrap().stride)
            };
            let next = self.evaluate::<N>(b, row_at, batch.zip(values.as_deref()));
            let outputs = next[self.expression.result];
            if N == 2 && cfg!(all(target_arch = "aarch64", target_endian = "little")) {
                // Both result packs use this row's base with fixed offsets.
                let destination = address(b, self.output, row_at);
                for (pack, value) in outputs.into_iter().enumerate() {
                    Self::store_pair(b, destination, (pack * 32) as i32, value);
                }
            } else {
                for (i, value) in outputs.into_iter().enumerate() {
                    let cursor = if i == 0 {
                        row_at
                    } else {
                        b.ins().iadd_imm(row_at, 4 * i as i64)
                    };
                    self.store(b, cursor, value);
                }
            }
            values = Some(next);
        }
    }

    fn interior(
        &self,
        b: &mut FunctionBuilder<'_>,
        start: Value,
        count: u64,
        batch: Option<&RowBatch>,
    ) {
        // Window::derive requires at least one full group per interior row.
        let lanes = self.lane.group();
        let group = |b: &mut FunctionBuilder<'_>, at| match self.lane {
            Lane::I16 => self.group::<2>(b, at, batch),
            Lane::I32 => self.group::<1>(b, at, batch),
        };
        debug_assert!(count >= lanes);
        chunks(b, start, count, lanes, group);
        if count % lanes != 0 {
            // End the last group exactly at the interior boundary. Overlap
            // is safe because all reads come from checked immutable inputs
            // and repeated stores write identical bits to private output.
            let last = b.ins().iadd_imm(start, (count - lanes) as i64);
            group(b, last);
        }
    }

    fn edge_value(&self, b: &mut FunctionBuilder<'_>, at: Value, packed: bool) -> Value {
        match self.edge {
            Cell::Literal(bits) => {
                let word = b.ins().iconst(types::I64, bits);
                if packed {
                    b.ins().splat(types::I64X2, word)
                } else {
                    word
                }
            }
            Cell::Load(input, index) => {
                let vector = packed && matches!(index, Index::Offset(_));
                let (pointer, bytes) = self.load(b, input.get(), index, at);
                let (pointer, displacement) = offset(b, pointer, bytes);
                let ty = if vector { types::I64X2 } else { types::I64 };
                let word = b
                    .ins()
                    .load(ty, MemFlags::new().with_readonly(), pointer, displacement);
                if packed && !vector {
                    b.ins().splat(types::I64X2, word)
                } else {
                    word
                }
            }
            _ => unreachable!("checked edge expression is a literal or copy"),
        }
    }

    fn edge(&self, b: &mut FunctionBuilder<'_>, start: Value, count: u64) {
        let tail = chunks(b, start, count, 2, |b, at| {
            let value = self.edge_value(b, at, true);
            let destination = address(b, self.output, at);
            b.ins().store(MemFlags::new(), value, destination, 0);
        });
        if count % 2 != 0 {
            let word = self.edge_value(b, tail, false);
            let destination = address(b, self.output, tail);
            b.ins().store(MemFlags::new(), word, destination, 0);
        }
    }

    fn row(&self, b: &mut FunctionBuilder<'_>, start: Value, window: &Window) {
        let columns = &window.axes[0];
        self.edge(b, start, columns.valid.start);
        let inside = b.ins().iadd_imm(start, columns.valid.start as i64);
        self.interior(b, inside, columns.valid.end - columns.valid.start, None);
        let after = b.ins().iadd_imm(start, columns.valid.end as i64);
        self.edge(b, after, columns.size - columns.valid.end);
    }

    fn row_batch(&self, window: &Window) -> Option<RowBatch> {
        let [columns, rows] = window.axes.as_slice() else {
            return None;
        };
        if !cfg!(target_arch = "aarch64")
            || rows.valid.end - rows.valid.start < 2
            || columns.size != rows.stride
            || self.expression.cells.len() > 48
        {
            return None;
        }
        let offsets = self
            .expression
            .cells
            .iter()
            .map(|cell| match *cell {
                Cell::Load(input, Index::Offset(delta)) => Some((input.get(), delta)),
                _ => None,
            })
            .collect::<Vec<_>>();
        // Folded-away literals have no machine register. Count only
        // invariant lanes referenced by the emitted arithmetic.
        let mut used = vec![false; self.expression.cells.len()];
        for cell in &self.expression.cells {
            if let Cell::Add(a, c) | Cell::Sub(a, c) | Cell::Mul(a, c) = *cell {
                used[a] = true;
                used[c] = true;
            }
        }
        let mut coefficient_vectors = BTreeSet::new();
        let mut broadcasts = 0;
        for (invariant, live) in self.invariants.iter().zip(used) {
            if !live {
                continue;
            }
            match invariant {
                Some(Invariant::Indexed { vector, .. }) => {
                    coefficient_vectors.insert(*vector);
                }
                Some(Invariant::Broadcast(_)) => broadcasts += 1,
                None => {}
            }
        }
        // Use the freed registers for more shared rows, with a code-size
        // cap on the unrolled body. The published-buffer packing proof
        // reserves rows - 2 trailing rows for each proposed batch.
        let cap = if coefficient_vectors.is_empty() { 3 } else { 5 };
        let height = rows.valid.end - rows.valid.start;
        let fit = match window.packing {
            Packing::Output { .. } => height.saturating_add(2) / 2,
            _ => height,
        };
        RowBatch::plan(
            rows.stride as i64,
            &offsets,
            broadcasts + coefficient_vectors.len(),
            cap.min(fit) as usize,
        )
    }

    fn batched_rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        window: &Window,
        start: Value,
        batch: &RowBatch,
    ) {
        let columns = &window.axes[0];
        let rows = &window.axes[1].valid;
        let width = columns.size;
        let first = rows.start * width;
        let height = rows.end - rows.start;
        // All rows in a batch belong to the same proved interior box.
        // Edge accesses use their original wide words, even for copies
        // whose sources are outside the narrowed interior span.
        self.edge(b, start, first);
        let base = b.ins().iadd_imm(start, first as i64);
        let bulk = batch.bulk_rows(height, window.packing);
        let tail = chunks(b, base, bulk * width, batch.rows * width, |b, row| {
            for i in 0..batch.rows {
                let at = if i == 0 {
                    row
                } else {
                    b.ins().iadd_imm(row, i as i64 * batch.stride)
                };
                self.edge(b, at, columns.valid.start);
                let after = b.ins().iadd_imm(at, columns.valid.end as i64);
                self.edge(b, after, width - columns.valid.end);
            }
            let inside = b.ins().iadd_imm(row, columns.valid.start as i64);
            self.interior(
                b,
                inside,
                columns.valid.end - columns.valid.start,
                Some(batch),
            );
        });
        chunks(b, tail, (height - bulk) * width, width, |b, row| {
            self.row(b, row, window);
        });
        let after = rows.end * width;
        let rest = b.ins().iadd_imm(start, after as i64);
        self.edge(b, rest, window.count - after);
    }

    fn rows(&self, b: &mut FunctionBuilder<'_>, window: &Window, start: Value) {
        if let Some(batch) = self.row_batch(window) {
            return self.batched_rows(b, window, start, &batch);
        }
        let width = window.axes[0].size;
        let outer = &window.axes[1..];
        chunks(b, start, window.count, width, |b, at| {
            let mut tests = outer.iter().filter(|axis| axis.valid != (0..axis.size));
            if let Some(first) = tests.next() {
                let mut good = row_inside(b, at, first);
                for axis in tests {
                    let valid = row_inside(b, at, axis);
                    good = b.ins().band(good, valid);
                }
                let interior = b.create_block();
                let edge = b.create_block();
                let done = b.create_block();
                b.ins().brif(good, interior, &[], edge, &[]);
                b.switch_to_block(interior);
                self.row(b, at, window);
                b.ins().jump(done, &[]);
                b.switch_to_block(edge);
                self.edge(b, at, width);
                b.ins().jump(done, &[]);
                b.switch_to_block(done);
            } else {
                self.row(b, at, window);
            }
        });
    }
}

fn row_inside(b: &mut FunctionBuilder<'_>, at: Value, axis: &Extent) -> Value {
    let row = b.ins().udiv_imm(at, axis.stride as i64);
    let coordinate = b.ins().urem_imm(row, axis.size as i64);
    let at = b.ins().iadd_imm(coordinate, -(axis.valid.start as i64));
    b.ins().icmp_imm(
        IntCC::UnsignedLessThan,
        at,
        (axis.valid.end - axis.valid.start) as i64,
    )
}

pub(in crate::native_artifact::program::compact) fn define<M: Module>(
    module: &mut M,
    window: &Window,
) -> Result<FuncId, NativeCompileError> {
    let mut signature = module.make_signature();
    let input_words = 1 + window.inputs.len();
    signature.params = vec![
        AbiParam::new(types::I64);
        input_words + usize::from(window.heap_scratch_bytes().is_some())
    ];
    signature.returns.push(AbiParam::new(types::I64));
    let function = module
        .declare_anonymous_function(&signature)
        .map_err(backend)?;
    let mut context = module.make_context();
    context.func.signature = signature;
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    let miss = b.create_block();
    b.set_cold_block(miss);
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let output = b.block_params(entry)[0];
    let pointers: BTreeMap<_, _> = window
        .inputs
        .iter()
        .zip(&b.block_params(entry)[1..input_words])
        .map(|(input, &pointer)| (input.value.get(), pointer))
        .collect();
    let scratch = match window.packing {
        Packing::None => None,
        // Only the private, unpublished result can hold packed words.
        // output_offset and RowBatch::bulk_rows together bound stores
        // strictly before the first unread packed cell of each batch.
        Packing::Output { offset } => Some(b.ins().iadd_imm(output, offset as i64)),
        Packing::Stack { bytes } => {
            let slot = b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                bytes,
                4,
            ));
            Some(b.ins().stack_addr(types::I64, slot, 0))
        }
        Packing::Heap { .. } => Some(b.block_params(entry)[input_words]),
    };
    let mut packed = BTreeMap::new();
    for input in &window.inputs {
        if let Some(span) = &input.scan {
            let id = input.value.get();
            let destination = input.packed_offset.map(|offset| {
                let base = b
                    .ins()
                    .iadd_imm(scratch.expect("planned narrow bank"), offset as i64);
                packed.insert(id, (base, span.start));
                base
            });
            let bad = scan(
                &mut b,
                pointers[&id],
                span.clone(),
                window.magnitude,
                destination,
                window.lane,
            );
            let next = b.create_block();
            b.ins().brif(bad, miss, &[], next, &[]);
            b.switch_to_block(next);
        }
    }
    let ty = window.lane.vector();
    let cells = &window.interior.cells;
    let mut invariants = vec![None; cells.len()];
    if window.lane == Lane::I16
        && module.isa().name() == "aarch64"
        && module.isa().flags().regalloc_algorithm()
            == cranelift_codegen::settings::RegallocAlgorithm::Backtracking
    {
        let coefficients = indexed_coefficients(&window.interior);
        for group in coefficients.chunks(8).filter(|group| group.len() > 1) {
            let vector =
                contiguous_coefficients(&mut b, &pointers, cells, group).unwrap_or_else(|| {
                    let mut words = group
                        .iter()
                        .map(|&index| {
                            invariant_word(&mut b, &pointers, ty.lane_type(), cells[index])
                                .expect("invariant coefficient")
                        })
                        .collect::<Vec<_>>()
                        .into_iter();
                    let mut vector = b.ins().splat(ty, words.next().unwrap());
                    for (lane, word) in words.enumerate() {
                        vector = b.ins().insertlane(vector, word, (lane + 1) as u8);
                    }
                    vector
                });
            for (lane, &index) in group.iter().enumerate() {
                invariants[index] = Some(Invariant::Indexed {
                    vector,
                    lane: lane as u8,
                });
            }
        }
    }
    for (entry, &cell) in invariants.iter_mut().zip(cells) {
        if entry.is_none() {
            *entry = invariant_word(&mut b, &pointers, ty.lane_type(), cell)
                .map(|word| Invariant::Broadcast(b.ins().splat(ty, word)));
        }
    }
    let bank = Bank {
        output,
        lane: window.lane,
        pointers,
        packed,
        invariants,
        expression: &window.interior,
        edge: window.edge,
    };
    let zero = b.ins().iconst(types::I64, 0);
    bank.rows(&mut b, window, zero);
    let success = b.ins().iconst(types::I64, 0);
    b.ins().return_(&[success]);
    b.switch_to_block(miss);
    let declined = b.ins().iconst(types::I64, 1);
    b.ins().return_(&[declined]);
    b.seal_all_blocks();
    b.finalize();
    module
        .define_function(function, &mut context)
        .map_err(backend)?;
    Ok(function)
}

#[test]
fn adjacent_rows_share_only_equal_locations_within_the_same_input() {
    let offsets = [
        Some((2, 10)),
        Some((3, -1)),
        Some((2, -1)),
        None,
        Some((2, 21)),
        Some((3, 21)),
        Some((2, -12)),
    ];
    let batch = RowBatch::plan(11, &offsets, 4, 3).unwrap();
    assert_eq!(
        batch.from_previous,
        [Some(4), None, Some(0), None, None, None, Some(2)]
    );
    assert_eq!(batch.rows, 3);
    // A full batch must leave enough separation for unfinished packed
    // rows. Separate scratch has no such restriction.
    assert_eq!(batch.bulk_rows(6, Packing::Output { offset: 512 }), 3);
    assert_eq!(batch.bulk_rows(7, Packing::Output { offset: 512 }), 6);
    assert_eq!(batch.bulk_rows(6, Packing::Stack { bytes: 480 }), 6);
    assert_eq!(RowBatch::plan(11, &offsets, 13, 3).unwrap().rows, 2);
    // Measure addresses in units of a packed row. Fill the final-pair
    // separation bound exactly and check each batch, including its edges.
    for group in 2..=5 {
        let batch = RowBatch::plan(11, &offsets, 2, group).unwrap();
        assert_eq!(batch.rows, group as u64);
        for height in 2..=64 {
            let bulk = batch.bulk_rows(height, Packing::Output { offset: 0 });
            let base = height + 2;
            for row in (0..bulk).step_by(batch.rows as usize) {
                assert!(2 * (row + batch.rows) <= base + row);
            }
            for row in bulk..height {
                assert!(2 * (row + 1) <= base + row);
            }
        }
    }
    assert!(RowBatch::plan(12, &offsets, 4, 3).is_none());
    assert!(RowBatch::plan(11, &offsets, 16, 3).is_none());
    let mut at_limit = offsets;
    at_limit[5] = Some((3, i64::MAX));
    assert!(RowBatch::plan(11, &at_limit, 4, 3).is_none());
}

#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn packed_origins_are_local_to_each_input_and_cursor() {
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut context = module.make_context();
    context.func.signature.params = vec![AbiParam::new(types::I64); 4];
    let function = module
        .declare_anonymous_function(&context.func.signature)
        .unwrap();
    let mut frontend = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [a, c, output, cursor] = b.block_params(entry) else {
        unreachable!()
    };
    let (a, c, output, cursor) = (*a, *c, *output, *cursor);
    let bank = Bank {
        output,
        lane: Lane::I32,
        pointers: BTreeMap::new(),
        packed: BTreeMap::from([(0, (a, 121)), (1, (c, 40))]),
        invariants: Vec::new(),
        expression: &Expression {
            cells: Vec::new(),
            result: 0,
        },
        edge: Cell::Literal(0),
    };
    // Interleave two banks, read on both sides of each first tap, then
    // overlap the final group. Some displacements exceed signed imm9.
    let taps = [(0, 75), (1, -46), (0, -10), (1, 43), (0, 26), (1, -91)];
    for shift in 0..4 {
        let mut origins = BTreeMap::new();
        let at = b.ins().iadd_imm(cursor, shift);
        for (slot, (input, delta)) in taps.into_iter().enumerate() {
            let value = bank.narrow(&mut b, input, Index::Offset(delta), at, &mut origins);
            let offset = slot * 28 + shift as usize * 4;
            b.ins().store(MemFlags::new(), value, output, offset as i32);
        }
        assert_eq!(origins.len(), 2);
    }
    b.ins().return_(&[]);
    b.seal_all_blocks();
    b.finalize();
    module.define_function(function, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    let read: unsafe extern "C" fn(*const i32, *const i32, *mut i32, i64) =
        unsafe { std::mem::transmute(module.get_finalized_function(function)) };
    let first: Vec<i32> = (0..192).map(|i| 1000 - i).collect();
    let second: Vec<i32> = (0..192).map(|i| i - 1000).collect();
    for at in 131..180 {
        let mut output = [i32::MIN; 42];
        unsafe { read(first.as_ptr(), second.as_ptr(), output.as_mut_ptr(), at) };
        for (slot, (input, delta)) in taps.into_iter().enumerate() {
            let (words, start) = if input == 0 {
                (&first, 121)
            } else {
                (&second, 40)
            };
            let from = (at + delta - start) as usize;
            assert_eq!(&output[slot * 7..][..7], &words[from..][..7]);
        }
    }
}

#[cfg(all(test, target_arch = "aarch64"))]
#[test]
fn signed_scan_checks_both_extrema_and_the_scalar_tail() {
    check_scan(Lane::I32, i32::MAX);
    check_scan(Lane::I16, i16::MAX);
}

#[cfg(all(test, target_arch = "aarch64"))]
fn check_scan<T: Copy + Into<i64> + std::fmt::Debug + Eq>(lane: Lane, sentinel: T) {
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    let mut signature = module.make_signature();
    signature.params = vec![AbiParam::new(types::I64); 2];
    signature.returns.push(AbiParam::new(types::I8));
    let max = sentinel.into();
    let variants = [
        (false, 7, 19_000),
        (true, 7, 19_000),
        (true, 31, 1),
        (true, 32, 19_000),
        (true, 33, 19_000),
        (true, 47, max - 1),
        (true, 131, 19_000),
        (true, 63, max - 1),
        (true, 64, max - 1),
        (true, 65, max - 1),
        (true, 67, if lane == Lane::I32 { max } else { max - 1 }),
        (true, 79, 19_000),
    ]
    .map(|(pack, count, limit)| {
        let function = module.declare_anonymous_function(&signature).unwrap();
        let mut context = module.make_context();
        context.func.signature = signature.clone();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let data = b.block_params(entry)[0];
        let scratch = pack.then(|| b.block_params(entry)[1]);
        let declined = scan(&mut b, data, 1..count as u64 + 1, limit, scratch, lane);
        b.ins().return_(&[declined]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function, &mut context).unwrap();
        (pack, count, limit, function)
    });
    module.finalize_definitions().unwrap();
    for (pack, count, limit, function) in variants {
        let check: unsafe extern "C" fn(*const i64, *mut T) -> u8 =
            unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        for index in 0..count + 2 {
            for value in [
                i64::MIN,
                -max - 2,
                -max - 1,
                -limit - 1,
                -limit,
                0,
                limit,
                limit + 1,
                max,
                max + 1,
                i64::MAX,
            ] {
                let mut buffer: Vec<i64> = (0..count + 2).map(|i| (i % 3) as i64 - 1).collect();
                buffer[index] = value;
                let mut packed = vec![sentinel; count + 2];
                // The scanned and written spans have a sentinel on each side.
                let denied = unsafe { check(buffer.as_ptr(), packed.as_mut_ptr().add(1)) } != 0;
                assert_eq!(
                    denied,
                    (1..=count).contains(&index) && !(-limit..=limit).contains(&value),
                    "count={count}, limit={limit}, index={index}, value={value}"
                );
                assert_eq!(packed[0], sentinel);
                assert_eq!(packed[count + 1], sentinel);
                if pack && !denied {
                    assert!(
                        packed[1..=count]
                            .iter()
                            .map(|&v| v.into())
                            .eq(buffer[1..=count].iter().copied())
                    );
                }
            }
        }
    }
}
