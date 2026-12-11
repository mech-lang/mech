//! Compute two fixed-width padded rows with a shared test and ordered lanes.
use super::{PADDING_PREFIX, Padding, Streams, load_pair, read_ahead};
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
        let hint = read_ahead(width, count).and_then(|(rows, bytes)| {
            // Only issue a paired hint when both future rows are in the
            // initialized linear span. At most one final hint is omitted.
            let paired = rows & !1;
            (paired != 0).then(|| {
                let cutoff = b.ins().iadd_imm(output, (paired * 8) as i64);
                b.func.preserve_value_placement(cutoff);
                (cutoff, bytes as i64)
            })
        });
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
        if let Some((cutoff, bytes)) = hint {
            let warm = b.create_block();
            let next = b.create_block();
            let in_span = b.ins().icmp(IntCC::UnsignedLessThan, out, cutoff);
            b.ins().brif(in_span, warm, &[], next, &[]);
            b.switch_to_block(warm);
            for distance in [bytes, bytes + stride] {
                for base in [weights, keys] {
                    let future = b.ins().iadd_imm(base, distance);
                    b.ins().prefetch_read(future);
                }
            }
            b.ins().jump(next, &[]);
            b.switch_to_block(next);
        }

        let second_weights = b.ins().iadd_imm(weights, stride);
        let second_keys = b.ins().iadd_imm(keys, stride);
        let bits = [[weights, keys], [second_weights, second_keys]]
            .map(|bases| Self::vector_padding_bits(b, bases, PADDING_PREFIX..width));
        let either = b.ins().bor(bits[0], bits[1]);
        let either = b.ins().bor(either, unordered_term);
        let any = b.ins().vany_true(either);
        let ordinary = b.create_block();
        let padded = b.create_block();
        let next = b.create_block();
        b.ins().brif(any, ordinary, &[], padded, &[]);

        b.switch_to_block(padded);
        let sums = self.padded_prefix(
            b,
            [weights, second_weights],
            [keys, second_keys],
            bias,
            bound,
        );
        // Preserve the original checked row path for unordered carries
        // and zero products. Only ordered lanes may skip repeated zeros.
        let first = b.ins().extractlane(sums, 0);
        let second = b.ins().extractlane(sums, 1);
        let both = b.ins().fcmp(FloatCC::Ordered, first, second);
        let publish = b.create_block();
        b.ins().brif(both, publish, &[], ordinary, &[]);
        b.switch_to_block(publish);
        let pair = f64_arithmetic(b, Op::F64Add, sums, zero_terms);
        b.ins().store(MemFlags::new(), pair, out, 0);
        b.ins().jump(next, &[]);

        b.switch_to_block(ordinary);
        // Keep the two row masks from the shared test. A mixed or
        // unordered pair uses the original checked row arithmetic.
        let reuse = Padding {
            product: term,
            masks: Some(bits),
        };
        self.at_bases(weights, keys)
            .fixed(b, out, seed, width, 2, false, Some(reuse));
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
            let reuse = Padding {
                product: term,
                masks: None,
            };
            self.at_bases(tail_weights, tail_keys).fixed(
                b,
                tail_out,
                seed,
                width,
                1,
                false,
                Some(reuse),
            );
        }
    }

    fn padded_prefix(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: [Value; 2],
        keys: [Value; 2],
        mut sum: Value,
        bound: Option<Value>,
    ) -> Value {
        let flags = MemFlags::new().with_readonly();
        let weights = weights.map(|base| {
            let (low, high) = b.ins().load_f64x2_pair(types::F64X2, flags, base, 0);
            [low, high]
        });
        let rows = OrderedRows::new(b);
        for pair in 0..2 {
            let offset = (pair * 16) as i32;
            let keys = keys.map(|base| load_pair(b, base, offset));
            self.check_keys(b, keys.as_flattened(), bound);
            let products = [0, 1].map(|row| self.pair_products(b, weights[row][pair], &keys[row]));
            sum = rows.apply(b, Op::F64Add, sum, products);
        }
        sum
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
