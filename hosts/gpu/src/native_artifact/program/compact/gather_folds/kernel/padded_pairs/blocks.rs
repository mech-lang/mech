//! Defer irregular suffixes of independent fixed rows. Each block fits
//! one bit per row in a register. The output remains private until every
//! marked prefix has been completed and every index has been checked.
use super::*;

pub(super) const ROWS: u64 = u64::BITS as u64;

impl Streams {
    pub(super) fn block_pairs(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        seed: Value,
        width: u64,
        count: u64,
    ) {
        let stride = (width * 8) as i64;
        let paired = count & !1;
        let count_bytes = b.ins().iconst(types::I64, (paired * 8) as i64);
        let limit = b.ins().iadd(output, count_bytes);
        let extent = b.ins().iconst(types::I64, (ROWS * 8) as i64);
        let zero = b.ins().iconst(types::I64, 0);
        let empty = b.ins().splat(types::I64X2, zero);
        let bias = b.ins().splat(types::F64X2, seed);
        let term = self.zero_product(b);
        let padding = b.ins().splat(types::F64X2, term);
        let bound = (self.length > 31).then(|| {
            let bound = b.ins().iconst(types::I64, self.length as i64);
            b.func.preserve_value_placement(bound);
            bound
        });
        let hint = read_ahead(width, count).map(|(rows, bytes)| {
            let cutoff = b.ins().iadd_imm(output, ((rows & !1) * 8) as i64);
            b.func.preserve_value_placement(cutoff);
            (cutoff, bytes as i64)
        });

        let block = b.create_block();
        let scan = b.create_block();
        let visit = b.create_block();
        let finish = b.create_block();
        let replay = b.create_block();
        let advance = b.create_block();
        let done = b.create_block();
        b.set_cold_block(replay);
        let [base_weights, base_keys, base_out] =
            [(); 3].map(|_| b.append_block_param(block, types::I64));
        let [weights, keys, out] = [(); 3].map(|_| b.append_block_param(scan, types::I64));
        let masks = b.append_block_param(scan, types::I64X2);
        let pending = b.append_block_param(visit, types::I64);
        b.ins().jump(
            block,
            &[self.weights.into(), self.keys.into(), output.into()],
        );
        b.switch_to_block(block);
        // The final block can have fewer than ROWS outputs. Bound the
        // length before adding it to the pointer, even at the end of a span.
        let remaining = b.ins().isub(limit, base_out);
        let length = b.ins().umin(remaining, extent);
        let end = b.ins().iadd(base_out, length);
        b.ins().jump(
            scan,
            &[
                base_weights.into(),
                base_keys.into(),
                base_out.into(),
                empty.into(),
            ],
        );

        b.switch_to_block(scan);
        Self::warm_pair(b, weights, keys, out, stride, hint);
        let second_weights = b.ins().iadd_imm(weights, stride);
        let second_keys = b.ins().iadd_imm(keys, stride);
        let rows = [[weights, keys], [second_weights, second_keys]];
        let flags = MemFlags::new().with_readonly();
        let [(lo_a, hi_a), (lo_b, hi_b)] =
            rows.map(|[base, _]| b.ins().load_f64x2_pair(types::F64X2, flags, base, 0));
        let first = rows.map(|[_, base]| load_pair(b, base, 0));
        let partial = self.paired_terms(b, bias, [lo_a, lo_b], &first, bound);
        let second = rows.map(|[_, base]| load_pair(b, base, 16));
        let sums = self.paired_terms(b, partial, [hi_a, hi_b], &second, bound);

        // Collapse the two raw suffix words of each row into its own
        // SIMD lane. No vector-to-integer branch is needed for a pair.
        let bits = rows.map(|row| Self::vector_padding_bits(b, row, PADDING_PREFIX..width));
        let [lo, hi] = OrderedRows::new(b).columns(b, bits);
        let [lo, hi] = [lo, hi].map(|v| b.ins().bitcast(types::I64X2, MemFlags::new(), v));
        let raw = b.ins().bor(lo, hi);
        let blank = b.ins().icmp(IntCC::Equal, raw, empty);
        // An ordered carry plus one signed zero is the exact result for
        // any positive number of identical padding terms. A nonfinite
        // zeroth value or unordered prefix leaves the row pending.
        let padded = f64_arithmetic(b, Op::F64Add, sums, padding);
        let ordered = b.ins().fcmp(FloatCC::Equal, padded, padded);
        let ready = b.ins().band(blank, ordered);
        let [yes, no] = [padded, sums].map(|v| b.ins().bitcast(types::I64X2, MemFlags::new(), v));
        let result = b.ins().bitselect(ready, yes, no);
        b.ins().store(MemFlags::new(), result, out, 0);
        // Each lane uses even bit positions. Subtracting an all-ones
        // predicate appends one. The maximum shift is 31 pairs.
        let active = b.ins().bnot(ready);
        let shifted = b.ins().ishl_imm(masks, 2);
        let updated = b.ins().isub(shifted, active);
        let tail_weights = b.ins().iadd_imm(weights, 2 * stride);
        let tail_keys = b.ins().iadd_imm(keys, 2 * stride);
        let tail_out = b.ins().iadd_imm(out, 16);
        let more = b.ins().icmp(IntCC::NotEqual, tail_out, end);
        let drain = b.create_block();
        b.ins().brif(
            more,
            scan,
            &[
                tail_weights.into(),
                tail_keys.into(),
                tail_out.into(),
                updated.into(),
            ],
            drain,
            &[],
        );

        b.switch_to_block(drain);
        let left = b.ins().extractlane(updated, 0);
        let right = b.ins().extractlane(updated, 1);
        let odd = b.ins().ishl_imm(left, 1);
        let all = b.ins().bor(odd, right);
        let next = b.create_block();
        b.ins().brif(all, visit, &[all.into()], next, &[]);

        b.switch_to_block(visit);
        // Bit zero denotes the last row written. No unused bit can be
        // set, including in the last partial block. The rows are disjoint
        // and only read immutable inputs. On any error the caller discards
        // this bank and replays from the original source cursor.
        let index = b.ins().ctz(pending);
        let distance = b.ins().iadd_imm(index, 1);
        let input_bytes = b.ins().imul_imm(distance, stride);
        let output_bytes = b.ins().ishl_imm(distance, 3);
        let row_weights = b.ins().isub(tail_weights, input_bytes);
        let row_keys = b.ins().isub(tail_keys, input_bytes);
        let dest = b.ins().isub(tail_out, output_bytes);
        let row = self.at_bases(row_weights, row_keys);
        let sum = b.ins().load(types::F64, MemFlags::new(), dest, 0);
        let ordered = b.ins().fcmp(FloatCC::Ordered, sum, sum);
        b.ins().brif(ordered, finish, &[], replay, &[]);
        b.switch_to_block(finish);
        let result = row.add_suffix(b, width, bound, sum);
        b.ins().store(MemFlags::new(), result, dest, 0);
        b.ins().jump(advance, &[]);
        b.switch_to_block(replay);
        // Restore the scalar choice of NaN payload before publication.
        row.fixed(b, dest, seed, width, 1, false, Some(term));
        b.ins().jump(advance, &[]);
        b.switch_to_block(advance);
        let less = b.ins().iadd_imm(pending, -1);
        let rest = b.ins().band(pending, less);
        b.ins().brif(rest, visit, &[rest.into()], next, &[]);
        b.switch_to_block(next);
        let more = b.ins().icmp(IntCC::NotEqual, tail_out, limit);
        b.ins().brif(
            more,
            block,
            &[tail_weights.into(), tail_keys.into(), tail_out.into()],
            done,
            &[],
        );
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
}
