//! Consume independent segments directly into one fresh matrix bank.
//! Bounds include every reached load. Decline abandons that entire bank,
//! leaving the caller's original cursor and all immutable inputs intact.
mod padded_pairs;
use super::{Fold, Segments};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, f64_arithmetic},
    program::codegen::ordered_rows::OrderedRows,
};
use cranelift_codegen::ir::{
    AbiParam, Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Module};
use mech_engine::native_artifact::NativeScalarOp as Op;

// Bound code growth. Longer fixed segments use the same ordered scalar
// loop as dynamically delimited segments.
const MAX_UNROLLED_TERMS: u64 = 16;
const PADDING_PREFIX: u64 = 4;
// Keep space for row cursors, bounds and transient weight words.
const MAX_INTEGER_PADDING_KEYS: u64 = 8;

fn streamed_keys(width: u64, count: u64, length: u64) -> bool {
    // Reserve the integer probe for pairs of linear streams plus their
    // indexed source that exceed the large Apple Silicon L1 data cache.
    // For smaller loops keep the narrower vector predicate and fewer
    // live integer registers. This is a scheduling cost, not admission.
    let row = width * 16 + 8;
    let bytes = count
        .saturating_mul(row)
        .saturating_add(length.saturating_mul(8));
    bytes > super::super::APPLE_L1_DATA_BYTES
}

// Leave short streams alone. For longer ones issue both hints about four
// cache lines ahead, rounded up to the next row boundary. The fixed fold
// has already proved count * width accessible words in each linear bank.
// The returned limit is exclusive, so the final hint names the first word
// of the last complete row. No key is used to compute a hint address.
pub(super) fn read_ahead(width: u64, count: u64) -> Option<(u64, u64)> {
    const LINE_BYTES: u64 = 128;
    if !(4..=MAX_UNROLLED_TERMS).contains(&width) {
        return None;
    }
    let stride = width * 8;
    let lead = (4 * LINE_BYTES).div_ceil(stride);
    (count >= 2 * lead).then(|| (count - lead, lead * stride))
}

fn address(b: &mut FunctionBuilder<'_>, base: Value, index: Value) -> Value {
    let bytes = b.ins().ishl_imm(index, 3);
    b.ins().iadd(base, bytes)
}

fn load_pair(b: &mut FunctionBuilder<'_>, base: Value, displacement: i32) -> [Value; 2] {
    let raw = b.ins().load(
        types::I128,
        MemFlags::new().with_readonly(),
        base,
        displacement,
    );
    let (low, high) = b.ins().isplit(raw);
    [low, high]
}

fn following_prefix(
    b: &mut FunctionBuilder<'_>,
    keys: Value,
    stride: i64,
    more: Value,
) -> [Value; 2] {
    let read = b.create_block();
    let ready = b.create_block();
    let result = [(); 2].map(|_| b.append_block_param(ready, types::I64));
    // The terminal edge never carries these arguments into another row.
    // Reuse the live base for its unused slots.
    b.ins().brif(more, read, &[], ready, &[keys.into(); 2]);
    b.switch_to_block(read);
    // The continuing edge proves that the next row is in the admitted
    // immutable key bank. The consumer validates these raw keys before
    // using them for indirect reads.
    let prefix = load_pair(b, keys, stride as i32);
    b.ins().jump(ready, &prefix.map(Into::into));
    b.switch_to_block(ready);
    result
}

// Short suffixes can keep their decoded keys in integer registers. The
// branch then uses those same registers as the gathered path, without a
// scalar reduction out of SIMD. Leave larger suffixes in the vector bank.
fn integer_padding(
    b: &mut FunctionBuilder<'_>,
    [weights, keys]: [Value; 2],
    span: std::ops::Range<u64>,
) -> (Value, Vec<Value>) {
    let mut loaded = Vec::with_capacity((span.end - span.start) as usize);
    let flags = MemFlags::new().with_readonly();
    let mut bits = None;
    for at in span.clone().step_by(2) {
        let offset = (at * 8) as i32;
        let pair = if at + 1 < span.end {
            let [low, high] = load_pair(b, keys, offset);
            loaded.extend([low, high]);
            let [first, second] = load_pair(b, weights, offset);
            let key_bits = b.ins().bor(low, high);
            let weight_bits = b.ins().bor(first, second);
            b.ins().bor(key_bits, weight_bits)
        } else {
            let key = b.ins().load(types::I64, flags, keys, offset);
            loaded.push(key);
            let weight = b.ins().load(types::I64, flags, weights, offset);
            b.ins().bor(key, weight)
        };
        bits = Some(match bits {
            Some(previous) => b.ins().bor(previous, pair),
            None => pair,
        });
    }
    // The branch accepts the raw nonzero word. Avoid a separate compare.
    (bits.expect("nonempty tail"), loaded)
}

struct Streams {
    weights: Value,
    keys: Value,
    values: Value,
    length: u64,
    decline: Block,
}

impl Streams {
    // The initialized key span is proved before the leaf is entered.
    // Validate a short group in flags before the first indirect access.
    // A miss discards the private bank and replays the original cursor.
    fn check_keys(&self, b: &mut FunctionBuilder<'_>, keys: &[Value], bound: Option<Value>) {
        let in_range = |b: &mut FunctionBuilder<'_>, key| match bound {
            Some(bound) => b.ins().icmp(IntCC::UnsignedLessThan, key, bound),
            None => b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, key, self.length as i64),
        };
        let mut valid = in_range(b, keys[0]);
        for &key in &keys[1..] {
            let next = in_range(b, key);
            valid = b.ins().band(valid, next);
        }
        let load = b.create_block();
        b.ins().brif(valid, load, &[], self.decline, &[]);
        b.switch_to_block(load);
    }

    fn pair_products(&self, b: &mut FunctionBuilder<'_>, left: Value, pair: &[Value]) -> Value {
        let flags = MemFlags::new().with_readonly();
        let a = address(b, self.values, pair[0]);
        let c = address(b, self.values, pair[1]);
        let low = b.ins().load(types::F64, flags, a, 0);
        let high = b.ins().load(types::F64, flags, c, 0);
        let right = b.ins().scalar_to_vector(types::F64X2, low);
        let right = b.ins().insertlane(right, high, 1);
        f64_arithmetic(b, Op::F64Mul, left, right)
    }

    fn add_pair(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: Value,
        keys: &[Value],
        seed: Value,
    ) -> Value {
        let products = self.pair_products(b, weights, keys);
        let first = b.ins().extractlane(products, 0);
        let second = b.ins().extractlane(products, 1);
        let sum = f64_arithmetic(b, Op::F64Add, seed, first);
        f64_arithmetic(b, Op::F64Add, sum, second)
    }

    fn terms(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: Value,
        keys: &[Value],
        offset: i32,
        mut sum: Value,
    ) -> Value {
        let flags = MemFlags::new().with_readonly();
        self.check_keys(b, keys, None);
        // The two products are independent. The additions retain
        // their source order even when the weights are paired.
        if cfg!(all(target_arch = "aarch64", target_endian = "little")) && keys.len() == 2 {
            let weights = b.ins().load(types::F64X2, flags, weights, offset);
            return self.add_pair(b, weights, keys, sum);
        }
        for (lane, &key) in keys.iter().enumerate() {
            let ptr = address(b, self.values, key);
            let right = b.ins().load(types::F64, flags, ptr, 0);
            let left = b
                .ins()
                .load(types::F64, flags, weights, offset + lane as i32 * 8);
            let product = f64_arithmetic(b, Op::F64Mul, left, right);
            sum = f64_arithmetic(b, Op::F64Add, sum, product);
        }
        sum
    }

    // Every admitted values bank is initialized, nonempty and immutable.
    // Classify its first word once, without speculating a floating operation
    // on an unused (possibly signaling) input. For a finite operand, +0 * x
    // is its sign bit alone. Mark either infinity or NaN unordered so the
    // original arithmetic runs if a zero-filled suffix is actually reached.
    fn zero_product(&self, b: &mut FunctionBuilder<'_>) -> Value {
        debug_assert_ne!(self.length, 0);
        let flags = MemFlags::new().with_readonly();
        let raw = b.ins().load(types::I64, flags, self.values, 0);
        let mask = f64::INFINITY.to_bits() as i64;
        let exponent = b.ins().band_imm(raw, mask);
        let finite = b.ins().icmp_imm(IntCC::NotEqual, exponent, mask);
        let sign = b.ins().band_imm(raw, i64::MIN);
        let unordered = b.ins().iconst(types::I64, f64::NAN.to_bits() as i64);
        let bits = b.ins().select(finite, sign, unordered);
        let product = b.ins().bitcast(types::F64, MemFlags::new(), bits);
        b.func.preserve_value_placement(product);
        product
    }

    // The fixed-width proof covers all records in this row and the
    // values bank is nonempty. Test the raw bits of BOTH streams. This
    // excludes negative zero weights and any nonzero (even invalid) key.
    fn vector_padding_bits(
        b: &mut FunctionBuilder<'_>,
        streams: [Value; 2],
        span: std::ops::Range<u64>,
    ) -> Value {
        let flags = MemFlags::new().with_readonly();
        debug_assert!(span.end - span.start >= 4);
        let mut at = span.start;
        let end = span.end;
        // Four records fit in two paired loads, one from each stream.
        // Interpret their bits as integers before testing for padding.
        let mut bits = None;
        while at + 4 <= end {
            let [(a, c), (d, e)] = streams.map(|base| {
                let (lo, hi) = b
                    .ins()
                    .load_f64x2_pair(types::F64X2, flags, base, (at * 8) as i32);
                let lanes =
                    MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little);
                (
                    b.ins().bitcast(types::I64X2, lanes, lo),
                    b.ins().bitcast(types::I64X2, lanes, hi),
                )
            });
            let lo = b.ins().bor(a, d);
            let hi = b.ins().bor(c, e);
            let group = b.ins().bor(lo, hi);
            bits = Some(match bits {
                Some(previous) => b.ins().bor(previous, group),
                None => group,
            });
            at += 4;
        }
        let mut bits = bits.expect("full guard group");
        while at < end {
            // An odd tail ends with an overlapping pair. OR is idempotent.
            let offset = (at.min(end - 2) * 8) as i32;
            let [a, c] = streams.map(|base| b.ins().load(types::I64X2, flags, base, offset));
            let pair = b.ins().bor(a, c);
            bits = b.ins().bor(bits, pair);
            at += 2;
        }
        bits
    }

    fn zero_tail(
        b: &mut FunctionBuilder<'_>,
        any: Value,
        sum: Value,
        term: Value,
    ) -> (Block, Value) {
        use cranelift_codegen::ir::condcodes::FloatCC;

        let ordinary = b.create_block();
        let padding = b.create_block();
        let finish = b.create_block();
        let result = b.append_block_param(finish, types::F64);
        b.ins().brif(any, ordinary, &[], padding, &[]);
        b.switch_to_block(padding);
        // Keep the first addition, including its effect on a -0 carry.
        // Repeating the same signed zero then leaves every ordered value
        // unchanged. A NaN carry or product retains the full original path.
        let ordered = b.ins().fcmp(FloatCC::Ordered, sum, term);
        let updated = f64_arithmetic(b, Op::F64Add, sum, term);
        b.ins()
            .brif(ordered, finish, &[updated.into()], ordinary, &[]);
        b.switch_to_block(ordinary);
        (finish, result)
    }

    // Carry the two linear bases rather than reconstructing a shifted
    // address for every lane. The count and byte stride are proved together.
    fn fixed(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        seed: Value,
        width: u64,
        count: u64,
        pipeline: bool,
        zero_product: Option<Value>,
    ) {
        let row = b.create_block();
        let done = b.create_block();
        let weights = b.append_block_param(row, types::I64);
        let keys = b.append_block_param(row, types::I64);
        let out = b.append_block_param(row, types::I64);
        let last = b.ins().iadd_imm(output, ((count - 1) * 8) as i64);
        let stride = (width * 8) as i64;
        let hint = pipeline.then(|| read_ahead(width, count)).flatten();
        // The scalar streamed suffix independently uses an integer bank.
        // Its short key carry can reuse the old prefix registers.
        let carry = hint.is_some() && streamed_keys(width, count, self.length);
        let lookahead = hint.filter(|_| !carry).map(|(rows, bytes)| {
            let cutoff = b.ins().iadd_imm(output, (rows * 8) as i64);
            b.func.preserve_value_placement(cutoff);
            (cutoff, bytes)
        });
        if hint.is_some() {
            b.func.preserve_value_placement(last);
        }
        let carried = carry.then(|| [(); 2].map(|_| b.append_block_param(row, types::I64)));
        let zero_product = (cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && width >= 8)
            .then(|| zero_product.unwrap_or_else(|| self.zero_product(b)));
        let bound = (cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && width >= 4
            && self.length > 31)
            .then(|| {
                let bound = b.ins().iconst(types::I64, self.length as i64);
                // Large immediates need a register in a conditional compare.
                b.func.preserve_value_placement(bound);
                bound
            });
        let mut start = vec![self.weights.into(), self.keys.into(), output.into()];
        if carried.is_some() {
            let first = load_pair(b, self.keys, 0);
            start.extend(first.map(cranelift_codegen::ir::BlockArg::Value));
        }
        b.ins().jump(row, &start);
        b.switch_to_block(row);
        if let Some((cutoff, bytes)) = lookahead {
            let hint = b.create_block();
            let compute = b.create_block();
            let valid = b.ins().icmp(IntCC::UnsignedLessThan, out, cutoff);
            b.ins().brif(valid, hint, &[], compute, &[]);
            b.switch_to_block(hint);
            for base in [weights, keys] {
                let future = b.ins().iadd_imm(base, bytes as i64);
                b.ins().prefetch_read(future);
            }
            b.ins().jump(compute, &[]);
            b.switch_to_block(compute);
        }
        let continuing = carried.map(|_| b.ins().icmp(IntCC::NotEqual, out, last));
        let mut pending = None;
        let mut sum = seed;
        let mut padded = None;
        let mut tail_keys = Vec::new();
        let flags = MemFlags::new().with_readonly();
        let mut lane = 0;
        if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            // The admitted weights span permits one load of both packs.
            // Start the first pair's gathers as soon as its keys are
            // checked. Later groups share one check for two pairs.
            let pair = |b: &mut FunctionBuilder<'_>, lane: u64, cached: &[Value]| {
                let cache = lane.saturating_sub(PADDING_PREFIX) as usize;
                if let Some(&[low, high]) = cached.get(cache..cache + 2) {
                    [low, high]
                } else {
                    load_pair(b, keys, (lane * 8) as i32)
                }
            };
            while lane + 3 < width {
                let offset = (lane * 8) as i32;
                let (first, second) = b
                    .ins()
                    .load_f64x2_pair(types::F64X2, flags, weights, offset);
                let first_keys = if lane == 0 {
                    carried.unwrap_or_else(|| pair(b, lane, &tail_keys))
                } else {
                    pair(b, lane, &tail_keys)
                };
                let second_keys = if lane == 0 {
                    self.check_keys(b, &first_keys, bound);
                    sum = self.add_pair(b, first, &first_keys, sum);
                    let keys = pair(b, lane + 2, &tail_keys);
                    self.check_keys(b, &keys, bound);
                    keys
                } else {
                    let keys = pair(b, lane + 2, &tail_keys);
                    self.check_keys(b, [first_keys, keys].as_flattened(), bound);
                    sum = self.add_pair(b, first, &first_keys, sum);
                    keys
                };
                sum = self.add_pair(b, second, &second_keys, sum);
                if lane == 0 {
                    // Both current prefix pairs are consumed. Overlap the
                    // next raw key loads with the padding probe and suffix.
                    pending = continuing.map(|more| following_prefix(b, keys, stride, more));
                }
                lane += 4;
                // Probe once after the first group. Amortize the test
                // only when at least one complete group remains.
                if lane == PADDING_PREFIX
                    && let Some(term) = zero_product
                {
                    let streams = [weights, keys];
                    let any = if cfg!(target_os = "macos")
                        && width - lane <= MAX_INTEGER_PADDING_KEYS
                        && streamed_keys(width, count, self.length)
                    {
                        let (any, keys) = integer_padding(b, streams, lane..width);
                        tail_keys = keys;
                        any
                    } else {
                        let bits = Self::vector_padding_bits(b, streams, lane..width);
                        b.ins().vany_true(bits)
                    };
                    padded = Some(Self::zero_tail(b, any, sum, term));
                }
            }
            if lane + 1 < width {
                let offset = (lane * 8) as i32;
                let keys = pair(b, lane, &tail_keys);
                self.check_keys(b, &keys, bound);
                let values = b.ins().load(types::F64X2, flags, weights, offset);
                sum = self.add_pair(b, values, &keys, sum);
                lane += 2;
            }
        }
        for at in lane..width {
            let offset = (at * 8) as i32;
            let key = tail_keys
                .get(at.saturating_sub(PADDING_PREFIX) as usize)
                .copied()
                .unwrap_or_else(|| b.ins().load(types::I64, flags, keys, offset));
            sum = self.terms(b, weights, &[key], offset, sum);
        }
        if let Some((finish, result)) = padded {
            b.ins().jump(finish, &[sum.into()]);
            b.switch_to_block(finish);
            sum = result;
        }
        b.ins().store(MemFlags::new(), sum, out, 0);
        let weights = b.ins().iadd_imm(weights, stride);
        let keys = b.ins().iadd_imm(keys, stride);
        let next = b.ins().iadd_imm(out, 8);
        let more = continuing.unwrap_or_else(|| b.ins().icmp(IntCC::NotEqual, out, last));
        let mut arguments = vec![weights.into(), keys.into(), next.into()];
        if let Some(keys) = pending {
            arguments.extend(keys.map(cranelift_codegen::ir::BlockArg::Value));
        }
        b.ins().brif(more, row, &arguments, done, &[]);
        b.switch_to_block(done);
    }

    // The caller proves two adjacent offsets are readable. Bound both
    // spans before reading any elements. A short or descending span
    // returns to the existing one-row path, including its empty-row rule.
    fn adjacent(
        &self,
        b: &mut FunctionBuilder<'_>,
        bounds: [Value; 3],
        seed: Value,
        limit: u64,
        single: Block,
    ) -> [Value; 2] {
        let [first, middle, end] = bounds;
        // For 4 <= limit <= isize::MAX / 8, the unsigned subtractions
        // reject end < 4 and middle < 2. No untrusted start is incremented.
        let last = b.ins().iadd_imm(end, -4);
        let split = b.ins().iadd_imm(middle, -2);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, last, (limit - 4) as i64);
        let second = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, split, last);
        let left = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, first, split);
        let both = b.ins().band(fits, second);
        let valid = b.ins().band(both, left);
        let together = b.create_block();
        b.ins().brif(valid, together, &[], single, &[]);
        b.switch_to_block(together);

        let flags = MemFlags::new().with_readonly();
        let keys = [first, middle].map(|start| {
            let ptr = address(b, self.keys, start);
            let raw = b.ins().load(types::I128, flags, ptr, 0);
            let (a, c) = b.ins().isplit(raw);
            [a, c]
        });
        self.check_keys(b, keys.as_flattened(), None);
        let products = [(first, keys[0]), (middle, keys[1])].map(|(start, keys)| {
            let ptr = address(b, self.weights, start);
            let weights = b.ins().load(types::F64X2, flags, ptr, 0);
            self.pair_products(b, weights, &keys)
        });
        // The first two products of each row feed that row's own seed
        // in order. Their remaining spans are independent and may differ.
        let rows = OrderedRows::new(b);
        let seeds = b.ins().splat(types::F64X2, seed);
        let sums = rows.apply(b, Op::F64Add, seeds, products);
        [(0, first, middle), (1, middle, end)].map(|(lane, start, stop)| {
            let partial = b.ins().extractlane(sums, lane);
            let at = b.ins().iadd_imm(start, 2);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, at, stop);
            let tail = b.create_block();
            let finish = b.create_block();
            let sum = b.append_block_param(finish, types::F64);
            b.ins().brif(more, tail, &[], finish, &[partial.into()]);
            b.switch_to_block(tail);
            let finished = self.ordered(b, at, stop, partial, None);
            b.ins().jump(finish, &[finished.into()]);
            b.switch_to_block(finish);
            sum
        })
    }

    // The compact read loan covers every word in these immutable spans.
    // A failed summary keeps the original checked row schedule in
    // the same private result bank.
    fn check_unsigned_bank(
        &self,
        b: &mut FunctionBuilder<'_>,
        base: Value,
        count: u64,
        limit: u64,
        checked: Block,
    ) {
        use cranelift_codegen::ir::Endianness;

        const GROUP: u64 = 16;
        let ty = types::I64X2;
        let flags = MemFlags::new().with_readonly();
        let little = MemFlags::new().with_endianness(Endianness::Little);
        let bound = b.ins().iconst(types::I64, limit as i64);
        let bounds = b.ins().splat(ty, bound);
        let clear = b.ins().iconst(types::I64, 0);
        let mut invalid = b.ins().splat(ty, clear);
        let full = count / GROUP * GROUP;
        let end = b.ins().iadd_imm(base, (full * 8) as i64);
        if full != 0 {
            let scan = b.create_block();
            let done = b.create_block();
            let at = b.append_block_param(scan, types::I64);
            let earlier = b.append_block_param(scan, ty);
            let seen = b.append_block_param(done, ty);
            b.ins().jump(scan, &[base.into(), invalid.into()]);
            b.switch_to_block(scan);
            invalid = earlier;
            for offset in (0..GROUP * 8).step_by(32) {
                let (first, second) =
                    b.ins()
                        .load_f64x2_pair(types::F64X2, flags, at, offset as i32);
                let [first, second] = [first, second].map(|value| {
                    let words = b.ins().bitcast(ty, little, value);
                    b.ins()
                        .icmp(IntCC::UnsignedGreaterThanOrEqual, words, bounds)
                });
                let pair = b.ins().bor(first, second);
                invalid = b.ins().bor(invalid, pair);
            }
            let next = b.ins().iadd_imm(at, (GROUP * 8) as i64);
            let more = b.ins().icmp(IntCC::NotEqual, next, end);
            b.ins()
                .brif(more, scan, &[next.into(), invalid.into()], done, &[invalid.into()]);
            b.switch_to_block(done);
            invalid = seen;
        }
        let pairs = (count - full) / 2;
        for pair in 0..pairs {
            let words = b.ins().load(ty, flags, end, (pair * 16) as i32);
            let outside =
                b.ins()
                    .icmp(IntCC::UnsignedGreaterThanOrEqual, words, bounds);
            invalid = b.ins().bor(invalid, outside);
        }
        let mut bad = b.ins().vany_true(invalid);
        if (count - full) % 2 != 0 {
            let word = b.ins().load(types::I64, flags, end, (pairs * 16) as i32);
            let outside =
                b.ins()
                    .icmp(IntCC::UnsignedGreaterThanOrEqual, word, bound);
            bad = b.ins().bor(bad, outside);
        }
        let admitted = b.create_block();
        b.ins().brif(bad, checked, &[], admitted, &[]);
        b.switch_to_block(admitted);
    }

    fn validated_segments(
        &self,
        b: &mut FunctionBuilder<'_>,
        table: Value,
        out: Value,
        seed: Value,
        rows: u64,
        capacity: u64,
        checked: Block,
    ) {
        self.check_unsigned_bank(b, table, rows + 1, capacity + 1, checked);
        self.check_unsigned_bank(b, self.keys, capacity, self.length, checked);

        let flags = MemFlags::new().with_readonly();
        let row = b.create_block();
        let active = b.create_block();
        let dot = b.create_block();
        let store = b.create_block();
        let done = b.create_block();
        let ordinal = b.append_block_param(row, types::I64);
        let first = b.append_block_param(row, types::I64);
        let cursor = b.append_block_param(dot, types::I64);
        let sum = b.append_block_param(dot, types::F64);
        let answer = b.append_block_param(store, types::F64);
        let zero = b.ins().iconst(types::I64, 0);
        let start = b.ins().load(types::I64, flags, table, 0);
        b.ins().jump(row, &[zero.into(), start.into()]);
        b.switch_to_block(row);
        let next = b.ins().iadd_imm(ordinal, 1);
        let stop = address(b, table, next);
        let end = b.ins().load(types::I64, flags, stop, 0);
        let nonempty = b.ins().icmp(IntCC::UnsignedLessThan, first, end);
        b.ins().brif(nonempty, active, &[], store, &[seed.into()]);
        b.switch_to_block(active);

        // A negative displacement from the admitted end addresses avoids
        // carrying an additional bound into the ordered term loop.
        let displacement = b.ins().isub(first, end);
        let keys = address(b, self.keys, end);
        let weights = address(b, self.weights, end);
        b.ins().jump(dot, &[displacement.into(), seed.into()]);
        b.switch_to_block(dot);
        let key_ptr = address(b, keys, cursor);
        let key = b.ins().load(types::I64, flags, key_ptr, 0);
        let weight_ptr = address(b, weights, cursor);
        let weight = b.ins().load(types::F64, flags, weight_ptr, 0);
        let value_ptr = address(b, self.values, key);
        let value = b.ins().load(types::F64, flags, value_ptr, 0);
        let term = f64_arithmetic(b, Op::F64Mul, weight, value);
        let sum = f64_arithmetic(b, Op::F64Add, sum, term);
        let cursor = b.ins().iadd_imm(cursor, 1);
        b.ins().brif(cursor, dot, &[cursor.into(), sum.into()], store, &[sum.into()]);

        b.switch_to_block(store);
        let destination = address(b, out, ordinal);
        b.ins().store(MemFlags::new(), answer, destination, 0);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, rows as i64);
        b.ins().brif(more, row, &[next.into(), end.into()], done, &[]);
        b.switch_to_block(done);
    }

    fn ordered(
        &self,
        b: &mut FunctionBuilder<'_>,
        first: Value,
        end: Value,
        seed: Value,
        capacity: Option<u64>,
    ) -> Value {
        let body = b.create_block();
        let done = b.create_block();
        let index = b.append_block_param(body, types::I64);
        let sum = b.append_block_param(body, types::F64);
        let answer = b.append_block_param(done, types::F64);
        if let Some(limit) = capacity {
            if cfg!(all(target_arch = "aarch64", target_endian = "little")) && limit >= 2 {
                // Unsigned (end - 2) <= (limit - 2) also rejects end < 2.
                // Together these two comparisons prove both linear reads
                // and the remaining [first + 2, end) span without forming
                // a potentially wrapping cursor from an untrusted first.
                let last_pair = b.ins().iadd_imm(end, -2);
                let fits = b.ins().icmp_imm(
                    IntCC::UnsignedLessThanOrEqual,
                    last_pair,
                    (limit - 2) as i64,
                );
                let starts = b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, first, last_pair);
                let admitted = b.ins().band(fits, starts);
                let pair = b.create_block();
                let check = b.create_block();
                b.ins().brif(admitted, pair, &[], check, &[]);
                b.switch_to_block(pair);
                let keys = address(b, self.keys, first);
                let raw = b
                    .ins()
                    .load(types::I128, MemFlags::new().with_readonly(), keys, 0);
                let (lo, hi) = b.ins().isplit(raw);
                let weights = address(b, self.weights, first);
                let updated = self.terms(b, weights, &[lo, hi], 0, seed);
                let next = b.ins().iadd_imm(first, 2);
                let more = b.ins().icmp(IntCC::NotEqual, next, end);
                b.ins().brif(
                    more,
                    body,
                    &[next.into(), updated.into()],
                    done,
                    &[updated.into()],
                );
                b.switch_to_block(check);
            }
            // Descending or empty segments do not access either stream,
            // even when their endpoints exceed the declared capacity.
            let active = b.ins().icmp(IntCC::UnsignedLessThan, first, end);
            let check = b.create_block();
            b.ins().brif(active, check, &[], done, &[seed.into()]);
            b.switch_to_block(check);
            let valid = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, end, limit as i64);
            b.ins()
                .brif(valid, body, &[first.into(), seed.into()], self.decline, &[]);
        } else {
            b.ins().jump(body, &[first.into(), seed.into()]);
        }
        b.switch_to_block(body);
        let weights = address(b, self.weights, index);
        let keys = address(b, self.keys, index);
        let key = b
            .ins()
            .load(types::I64, MemFlags::new().with_readonly(), keys, 0);
        let updated = self.terms(b, weights, &[key], 0, sum);
        let next = b.ins().iadd_imm(index, 1);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins().brif(
            more,
            body,
            &[next.into(), updated.into()],
            done,
            &[updated.into()],
        );
        b.switch_to_block(done);
        answer
    }
}

impl Fold {
    pub(in crate::native_artifact::program::compact) fn summary(
        &self,
        site: usize,
    ) -> serde_json::Value {
        let width = match self.segments {
            Segments::Fixed(width) => Some(width),
            Segments::Offsets(_) => None,
        };
        serde_json::json!({"header":site, "rows":self.count, "fixed_width":width,
            "unrolled":width.is_some_and(|n|n<=MAX_UNROLLED_TERMS),
            "term_capacity":self.terms, "gather_length":self.length, "seed_bits":self.seed})
    }

    pub(in crate::native_artifact::program::compact) fn define<M: Module>(
        &self,
        module: &mut M,
    ) -> Result<FuncId, NativeCompileError> {
        let mut signature = module.make_signature();
        signature.params = vec![AbiParam::new(types::I64); 1 + self.inputs().len()];
        signature.returns.push(AbiParam::new(types::I64));
        let function = module
            .declare_anonymous_function(&signature)
            .map_err(backend)?;
        let mut context = module.make_context();
        context.func.signature = signature;
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let apple_silicon = cfg!(all(target_arch = "aarch64", target_os = "macos"))
            && module.isa().name() == "aarch64";
        self.emit(&mut b, entry, apple_silicon);
        b.seal_all_blocks();
        b.finalize();
        context.verify(module.isa()).map_err(backend)?;
        module
            .define_function(function, &mut context)
            .map_err(backend)?;
        Ok(function)
    }

    fn emit(&self, b: &mut FunctionBuilder<'_>, entry: Block, apple_silicon: bool) {
        let decline = b.create_block();
        b.set_cold_block(decline);
        let args = b.block_params(entry);
        let out = args[0];
        let streams = Streams {
            weights: args[1],
            keys: args[2],
            values: args[3],
            length: self.length,
            decline,
        };
        let offsets = args.get(4).copied();
        let flags = MemFlags::new().with_readonly();
        let zero = b.ins().iconst(types::I64, 0);
        let bits = b.ins().iconst(types::I64, self.seed as i64);
        let seed = b.ins().bitcast(types::F64, MemFlags::new(), bits);
        if let Segments::Fixed(width) = self.segments
            && width <= MAX_UNROLLED_TERMS
        {
            // Pair the vector padding path. Large working sets retain
            // the streamed integer-key schedule and its reusable keys.
            if apple_silicon
                && width >= 8
                && self.count >= 2
                && !streamed_keys(width, self.count, streams.length)
            {
                streams.padded_pairs(b, out, seed, width, self.count);
            } else {
                streams.fixed(b, out, seed, width, self.count, apple_silicon, None);
            }
        } else {
            if apple_silicon
                && let Some(table) = offsets
                && self.terms >= 16
                // The validation warms the numerical inputs while the
                // complete working set can share the L1 data cache.
                && self.terms
                    .saturating_mul(2)
                    .saturating_add(self.count.saturating_mul(2))
                    .saturating_add(self.length)
                    .saturating_add(1)
                    .saturating_mul(8)
                    <= super::super::APPLE_L1_DATA_BYTES
            {
                let checked = b.create_block();
                b.set_cold_block(checked);
                streams.validated_segments(b, table, out, seed, self.count, self.terms, checked);
                b.ins().return_(&[zero]);
                b.switch_to_block(checked);
            }

            let start = match offsets {
                Some(table) => b.ins().load(types::I64, flags, table, 0),
                None => zero,
            };
            let row = b.create_block();
            let store = b.create_block();
            let done = b.create_block();
            let ordinal = b.append_block_param(row, types::I64);
            let first = b.append_block_param(row, types::I64);
            let answer = b.append_block_param(store, types::F64);
            b.ins().jump(row, &[zero.into(), start.into()]);
            b.switch_to_block(row);
            let next = b.ins().iadd_imm(ordinal, 1);
            if cfg!(all(target_arch = "aarch64", target_endian = "little"))
                && let Some(table) = offsets
                && self.count >= 2
                && self.terms >= 4
            {
                let pair = b.create_block();
                let single = b.create_block();
                let two = b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThan, next, self.count as i64);
                b.ins().brif(two, pair, &[], single, &[]);
                b.switch_to_block(pair);
                let ptr = address(b, table, next);
                let ends = b.ins().load(types::I128, flags, ptr, 0);
                let (middle, end) = b.ins().isplit(ends);
                let [a, c] = streams.adjacent(b, [first, middle, end], seed, self.terms, single);
                let dest = address(b, out, ordinal);
                b.ins().store(MemFlags::new(), a, dest, 0);
                b.ins().store(MemFlags::new(), c, dest, 8);
                let after = b.ins().iadd_imm(ordinal, 2);
                let more = b
                    .ins()
                    .icmp_imm(IntCC::UnsignedLessThan, after, self.count as i64);
                b.ins()
                    .brif(more, row, &[after.into(), end.into()], done, &[]);
                b.switch_to_block(single);
            }
            let (end, capacity) = match self.segments {
                Segments::Fixed(width) => (b.ins().iadd_imm(first, width as i64), None),
                Segments::Offsets(_) => {
                    let ptr = address(b, offsets.expect("proved offsets"), next);
                    (b.ins().load(types::I64, flags, ptr, 0), Some(self.terms))
                }
            };
            let sum = streams.ordered(b, first, end, seed, capacity);
            b.ins().jump(store, &[sum.into()]);
            b.switch_to_block(store);
            let ptr = address(b, out, ordinal);
            b.ins().store(MemFlags::new(), answer, ptr, 0);
            let more = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, next, self.count as i64);
            b.ins()
                .brif(more, row, &[next.into(), end.into()], done, &[]);
            b.switch_to_block(done);
        }
        b.ins().return_(&[zero]);
        b.switch_to_block(decline);
        let miss = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[miss]);
    }
}
