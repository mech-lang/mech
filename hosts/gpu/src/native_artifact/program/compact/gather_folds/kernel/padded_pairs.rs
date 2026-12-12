//! Share the checked prefix between the ordinary and padded fixed-row paths.
use super::{PADDING_PREFIX, Streams, load_pair, read_ahead};
use crate::native_artifact::{
    compiler::f64_arithmetic, program::codegen::ordered_rows::OrderedRows,
};
use cranelift_codegen::ir::{
    InstBuilder, MemFlags, Value,
    condcodes::{FloatCC, IntCC},
    types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp as Op;

impl Streams {
    fn pair_read_ahead(
        b: &mut FunctionBuilder<'_>,
        output: Value,
        width: u64,
        count: u64,
    ) -> Option<(Value, i64)> {
        read_ahead(width, count).and_then(|(rows, bytes)| {
            let paired = rows & !1;
            (paired != 0).then(|| {
                let cutoff = b.ins().iadd_imm(output, (paired * 8) as i64);
                b.func.preserve_value_placement(cutoff);
                (cutoff, bytes as i64)
            })
        })
    }

    fn hint_pair(
        b: &mut FunctionBuilder<'_>,
        hint: Option<(Value, i64)>,
        out: Value,
        bases: [Value; 2],
        stride: i64,
    ) {
        if let Some((cutoff, bytes)) = hint {
            let warm = b.create_block();
            let next = b.create_block();
            let in_span = b.ins().icmp(IntCC::UnsignedLessThan, out, cutoff);
            b.ins().brif(in_span, warm, &[], next, &[]);
            b.switch_to_block(warm);
            // Hint only when both future rows are inside the linear spans.
            for distance in [bytes, bytes + stride] {
                for base in bases {
                    let future = b.ins().iadd_imm(base, distance);
                    b.ins().prefetch_read(future);
                }
            }
            b.ins().jump(next, &[]);
            b.switch_to_block(next);
        }
    }

    pub(super) fn full_width_pairs(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        seed: Value,
        width: u64,
        count: u64,
    ) {
        debug_assert!(width.is_multiple_of(2) && count >= 2);
        let row = b.create_block();
        let publish = b.create_block();
        let exceptional = b.create_block();
        let advance = b.create_block();
        let done = b.create_block();
        b.set_cold_block(exceptional);
        let [weights, keys, out] = [(); 3].map(|_| b.append_block_param(row, types::I64));
        let [tail_weights, tail_keys, tail_out] =
            [(); 3].map(|_| b.append_block_param(done, types::I64));
        let last = b.ins().iadd_imm(output, ((count / 2 - 1) * 16) as i64);
        let stride = (width * 8) as i64;
        let hint = Self::pair_read_ahead(b, output, width, count);
        let bound = (self.length > 31).then(|| {
            let limit = b.ins().iconst(types::I64, self.length as i64);
            b.func.preserve_value_placement(limit);
            limit
        });
        let seeds = b.ins().splat(types::F64X2, seed);
        b.func.preserve_value_placement(last);
        b.ins()
            .jump(row, &[self.weights.into(), self.keys.into(), output.into()]);
        b.switch_to_block(row);
        Self::hint_pair(b, hint, out, [weights, keys], stride);

        // Execute two full, independent rows. Each group checks its keys
        // before any dependent load and advances both sums in source order.
        let weight_bases = [weights, b.ins().iadd_imm(weights, stride)];
        let key_bases = [keys, b.ins().iadd_imm(keys, stride)];
        let flags = MemFlags::new().with_readonly();
        let mut sums = seeds;
        for lane in (0..width).step_by(2) {
            let offset = (lane * 8) as i32;
            let terms = weight_bases.map(|base| b.ins().load(types::F64X2, flags, base, offset));
            let indices = key_bases.map(|base| load_pair(b, base, offset));
            sums = self.paired_terms(b, sums, terms, &indices, bound);
        }
        let first = b.ins().extractlane(sums, 0);
        let second = b.ins().extractlane(sums, 1);
        let ordered = b.ins().fcmp(FloatCC::Ordered, first, second);
        b.ins().brif(ordered, publish, &[], exceptional, &[]);

        b.switch_to_block(publish);
        b.ins().store(MemFlags::new(), sums, out, 0);
        b.ins().jump(advance, &[]);

        b.switch_to_block(exceptional);
        // Preserve scalar NaN selection before either result is visible.
        self.at_bases(weights, keys)
            .fixed(b, out, seed, width, 2, false, None);
        b.ins().jump(advance, &[]);

        b.switch_to_block(advance);
        let weights = b.ins().iadd_imm(weights, 2 * stride);
        let keys = b.ins().iadd_imm(keys, 2 * stride);
        let tail = b.ins().iadd_imm(out, 16);
        let more = b.ins().icmp(IntCC::NotEqual, out, last);
        let args = [weights, keys, tail].map(Into::into);
        b.ins().brif(more, row, &args, done, &args);
        b.switch_to_block(done);
        if count % 2 != 0 {
            self.at_bases(tail_weights, tail_keys)
                .fixed(b, tail_out, seed, width, 1, false, None);
        }
    }

    pub(super) fn padded_pairs(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        seed: Value,
        width: u64,
        count: u64,
    ) {
        let row = b.create_block();
        let done = b.create_block();
        let [weights, keys, out] = [(); 3].map(|_| b.append_block_param(row, types::I64));
        let [tail_weights, tail_keys, tail_out] =
            [(); 3].map(|_| b.append_block_param(done, types::I64));
        let last = b.ins().iadd_imm(output, ((count / 2 - 1) * 16) as i64);
        let stride = (width * 8) as i64;
        let hint = Self::pair_read_ahead(b, output, width, count);
        let term = self.zero_product(b);
        let bound = (self.length > 31).then(|| {
            let limit = b.ins().iconst(types::I64, self.length as i64);
            b.func.preserve_value_placement(limit);
            limit
        });
        let bias = b.ins().splat(types::F64X2, seed);
        let zero_terms = b.ins().splat(types::F64X2, term);
        let unordered_term = b.ins().fcmp(FloatCC::Unordered, term, term);
        let unordered_term = b.ins().uextend(types::I64, unordered_term);
        let unordered_term = b.ins().splat(types::I64X2, unordered_term);
        b.func.preserve_value_placement(last);
        b.ins()
            .jump(row, &[self.weights.into(), self.keys.into(), output.into()]);
        b.switch_to_block(row);
        Self::hint_pair(b, hint, out, [weights, keys], stride);

        let second_weights = b.ins().iadd_imm(weights, stride);
        let second_keys = b.ins().iadd_imm(keys, stride);
        let streams = [
            self.at_bases(weights, keys),
            self.at_bases(second_weights, second_keys),
        ];
        // Begin the checked gathers before probing the remaining words.
        // Keep the second pair in registers so a failed padding test can
        // use the very same weights and keys for the ordinary prefix.
        let flags = MemFlags::new().with_readonly();
        let [(first_a, next_a), (first_b, next_b)] = streams
            .each_ref()
            .map(|row| b.ins().load_f64x2_pair(types::F64X2, flags, row.weights, 0));
        let first_keys = streams.each_ref().map(|row| load_pair(b, row.keys, 0));
        let first_sum = self.paired_terms(b, bias, [first_a, first_b], &first_keys, bound);
        let next_weights = [next_a, next_b];
        let next_keys = streams.each_ref().map(|row| load_pair(b, row.keys, 16));
        let bits = streams.each_ref().map(|row| {
            Self::vector_padding_bits(b, [row.weights, row.keys], PADDING_PREFIX..width)
        });
        let either = b.ins().bor(bits[0], bits[1]);
        let either = b.ins().bor(either, unordered_term);

        let check_weights = b.create_block();
        let early = b.create_block();
        let second_pair = b.create_block();
        let classify = b.create_block();
        let exceptional = b.create_block();
        b.set_cold_block(exceptional);
        let ordinary = b.create_block();
        let padded = b.create_block();
        let padded_sum = b.append_block_param(padded, types::F64X2);
        let publish = b.create_block();
        let result = b.append_block_param(publish, types::F64X2);
        let next = b.create_block();

        // Any nonzero key needs the ordinary prefix. When both key pairs
        // are zero, test the weights and the rest of the suffix together
        // before speculating an early result.
        let [left, right] = next_keys.map(|[a, c]| b.ins().bor(a, c));
        let key_bits = b.ins().bor(left, right);
        b.ins().brif(key_bits, second_pair, &[], check_weights, &[]);

        b.switch_to_block(check_weights);
        let [left, right] =
            next_weights.map(|weight| b.ins().bitcast(types::I64X2, MemFlags::new(), weight));
        let weight_bits = b.ins().bor(left, right);
        let raw = b.ins().bor(either, weight_bits);
        let active = b.ins().vany_true(raw);
        b.ins().brif(active, second_pair, &[], early, &[]);

        b.switch_to_block(early);
        let first = b.ins().extractlane(first_sum, 0);
        let second = b.ins().extractlane(first_sum, 1);
        let ordered = b.ins().fcmp(FloatCC::Ordered, first, second);
        b.ins()
            .brif(ordered, padded, &[first_sum.into()], exceptional, &[]);

        b.switch_to_block(second_pair);
        let sums = self.paired_terms(b, first_sum, next_weights, &next_keys, bound);
        let first = b.ins().extractlane(sums, 0);
        let second = b.ins().extractlane(sums, 1);
        let ordered = b.ins().fcmp(FloatCC::Ordered, first, second);
        b.ins().brif(ordered, classify, &[], exceptional, &[]);

        b.switch_to_block(classify);
        let any = b.ins().vany_true(either);
        b.ins().brif(any, ordinary, &[], padded, &[sums.into()]);

        b.switch_to_block(padded);
        let pair = f64_arithmetic(b, Op::F64Add, padded_sum, zero_terms);
        b.ins().jump(publish, &[pair.into()]);

        b.switch_to_block(ordinary);
        let results = std::array::from_fn::<_, 2, _>(|lane| {
            let bits = b.ins().bor(bits[lane], unordered_term);
            let any = b.ins().vany_true(bits);
            let sum = [first, second][lane];
            streams[lane].finish_suffix(b, width, bound, sum, term, any)
        });
        let pair = b.ins().scalar_to_vector(types::F64X2, results[0]);
        let pair = b.ins().insertlane(pair, results[1], 1);
        b.ins().jump(publish, &[pair.into()]);

        b.switch_to_block(publish);
        b.ins().store(MemFlags::new(), result, out, 0);
        b.ins().jump(next, &[]);

        b.switch_to_block(exceptional);
        // Re-evaluate unordered prefix carries using the original scalar
        // accumulation. This preserves the chosen NaN before publication.
        streams[0].fixed(b, out, seed, width, 2, false, Some(term));
        b.ins().jump(next, &[]);

        b.switch_to_block(next);
        let weights = b.ins().iadd_imm(weights, 2 * stride);
        let keys = b.ins().iadd_imm(keys, 2 * stride);
        let tail = b.ins().iadd_imm(out, 16);
        let more = b.ins().icmp(IntCC::NotEqual, out, last);
        let args = [weights, keys, tail].map(Into::into);
        b.ins().brif(more, row, &args, done, &args);
        b.switch_to_block(done);
        if count % 2 != 0 {
            self.at_bases(tail_weights, tail_keys).fixed(
                b,
                tail_out,
                seed,
                width,
                1,
                false,
                Some(term),
            );
        }
    }

    fn paired_terms(
        &self,
        b: &mut FunctionBuilder<'_>,
        sum: Value,
        weights: [Value; 2],
        keys: &[[Value; 2]; 2],
        bound: Option<Value>,
    ) -> Value {
        self.check_keys(b, keys.as_flattened(), bound);
        let products = [0, 1].map(|row| self.pair_products(b, weights[row], &keys[row]));
        OrderedRows::new(b).apply(b, Op::F64Add, sum, products)
    }

    fn finish_suffix(
        &self,
        b: &mut FunctionBuilder<'_>,
        width: u64,
        bound: Option<Value>,
        mut sum: Value,
        term: Value,
        active: Value,
    ) -> Value {
        let run = b.create_block();
        let padding = b.create_block();
        let done = b.create_block();
        let result = b.append_block_param(done, types::F64);
        b.ins().brif(active, run, &[], padding, &[]);
        b.switch_to_block(padding);
        // The prefix is ordered, and a zero mask also proves a finite
        // zero product. One addition accounts for the sign of zero.
        let padded = f64_arithmetic(b, Op::F64Add, sum, term);
        b.ins().jump(done, &[padded.into()]);

        b.switch_to_block(run);
        let flags = MemFlags::new().with_readonly();
        let mut lane = PADDING_PREFIX;
        while lane + 3 < width {
            let offset = (lane * 8) as i32;
            let (low, high) = b
                .ins()
                .load_f64x2_pair(types::F64X2, flags, self.weights, offset);
            let keys = [offset, offset + 16].map(|at| load_pair(b, self.keys, at));
            self.check_keys(b, keys.as_flattened(), bound);
            sum = self.add_pair(b, low, &keys[0], sum);
            sum = self.add_pair(b, high, &keys[1], sum);
            lane += 4;
        }
        if lane + 1 < width {
            let offset = (lane * 8) as i32;
            let keys = load_pair(b, self.keys, offset);
            self.check_keys(b, &keys, bound);
            let weights = b.ins().load(types::F64X2, flags, self.weights, offset);
            sum = self.add_pair(b, weights, &keys, sum);
            lane += 2;
        }
        if lane < width {
            let offset = (lane * 8) as i32;
            let key = b.ins().load(types::I64, flags, self.keys, offset);
            sum = self.terms(b, self.weights, &[key], offset, sum);
        }
        b.ins().jump(done, &[sum.into()]);
        b.switch_to_block(done);
        result
    }

    fn at_bases(&self, weights: Value, keys: Value) -> Self {
        Self {
            weights,
            keys,
            values: self.values,
            length: self.length,
            decline: self.decline,
        }
    }
}
