//! Ordered triangular traversal for antisymmetric row maps. The two
//! accumulators for an unordered pair see their terms in source order.
use super::*;
use cranelift_codegen::ir::{Block, Endianness};
use stream::{Pairs, Stream};

impl Code<'_> {
    /// Every worker checks the same immutable snapshot after the barrier.
    /// Equal finite weights make the numerator odd. With the proved
    /// positive bias these bounds keep squares, powers, divisions and
    /// all partial sums finite, even at the maximum admitted row count.
    pub(super) fn checked_weight(&mut self, p: &Stream, src: Value, miss: Block) -> Value {
        let stride = 8 * (p.width + 1);
        let weight = self.load(I64, src, stride - 8);
        let abs = self.f.ins().band_imm(weight, i64::MAX);
        let ok = self.f.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            abs,
            1e20f64.to_bits() as i64,
        );
        let begin = self.f.create_block();
        self.f.ins().brif(ok, begin, &[], miss, &[]);
        self.f.switch_to_block(begin);
        self.repeat(p.n, |c, i| {
            let row = c.at(src, i, stride);
            let w = c.load(I64, row, stride - 8);
            let mut valid = c.f.ins().icmp(IntCC::Equal, w, weight);
            for j in 0..p.width {
                let v = c.load(I64, row, 8 * j);
                let abs = c.f.ins().band_imm(v, i64::MAX);
                let small = c.f.ins().icmp_imm(
                    IntCC::UnsignedLessThanOrEqual,
                    abs,
                    1e30f64.to_bits() as i64,
                );
                valid = c.f.ins().band(valid, small);
            }
            let next = c.f.create_block();
            c.f.ins().brif(valid, next, &[], miss, &[]);
            c.f.switch_to_block(next);
        });
        let value = self.f.ins().bitcast(F64, MemFlags::new(), weight);
        self.f.ins().splat(F64X2, value)
    }

    /// Block (i,j) with i <= j follows (i,j-1) on its own worker and
    /// (i-1,j) on the preceding worker. Only this block may update the
    /// j accumulator between that acquire and our release. Epochs grow
    /// monotonically and fit under the entry's scalar visit limit.
    pub(super) fn paired_stream(
        &mut self,
        p: &Stream,
        pairs: Pairs,
        turn: Value,
        src: Value,
        sums: Value,
        weight: Value,
        update: impl Fn(&mut Self, Value),
    ) {
        let k = pairs.block;
        let blocks = p.n.div_ceil(k);
        let end = self.constant(blocks);
        let n = self.constant(p.n);
        let bias = self.f.ins().f64const(pairs.bias);
        let bias = self.f.ins().splat(F64X2, bias);
        let slots = self.offset(sums, p.n * p.width * 8 + 7);
        let slots = self.f.ins().band_imm(slots, -8);
        let mine = self.at(slots, self.worker, Pairs::COUNTER_STRIDE);
        let prev = self.offset(self.worker, self.workers - 1);
        let prev = self.f.ins().urem_imm(prev, self.workers as i64);
        let prev = self.at(slots, prev, Pairs::COUNTER_STRIDE);
        let head = self.f.create_block();
        let body = self.f.create_block();
        let done = self.f.create_block();
        let i = self.f.append_block_param(head, I64);
        self.f.ins().jump(head, &[self.worker.into()]);
        self.f.switch_to_block(head);
        let more = self.f.ins().icmp(IntCC::UnsignedLessThan, i, end);
        self.f.ins().brif(more, body, &[], done, &[]);
        self.f.switch_to_block(body);
        let lo = self.scaled(i, k);
        let hi = self.offset(lo, k);
        let hi = self.f.ins().umin(hi, n);
        let epoch = self.scaled(turn, blocks);
        let epoch = self.f.ins().iadd(epoch, i);
        let epoch = self.scaled(epoch, blocks);
        let first = self.f.ins().icmp_imm(IntCC::Equal, i, 0);
        self.range(i, end, |c, j| {
            let tick = c.f.ins().iadd(epoch, j);
            let tick = c.offset(tick, 1);
            if c.workers > 1 {
                let wait = c.f.create_block();
                let ready = c.f.create_block();
                let want = c.f.ins().iadd_imm(tick, -(blocks as i64));
                c.f.ins().brif(first, ready, &[], wait, &[]);
                c.f.switch_to_block(wait);
                let seen = c.f.ins().atomic_load(I64, MemFlags::new(), prev);
                let ok =
                    c.f.ins()
                        .icmp(IntCC::UnsignedGreaterThanOrEqual, seen, want);
                c.f.ins().brif(ok, ready, &[], wait, &[]);
                c.f.switch_to_block(ready);
            }
            let col = c.scaled(j, k);
            let limit = c.offset(col, k);
            let limit = c.f.ins().umin(limit, n);
            let a = c.f.ins().ushr_imm(lo, 1);
            let stop = c.f.ins().ushr_imm(hi, 1);
            let col = c.f.ins().ushr_imm(col, 1);
            let limit = c.f.ins().ushr_imm(limit, 1);
            c.range(a, stop, |c, r| {
                let start = c.f.ins().umax(r, col);
                c.pair_row(
                    p.width,
                    pairs.power,
                    src,
                    sums,
                    weight,
                    bias,
                    r,
                    start,
                    limit,
                );
            });
            if c.workers > 1 {
                c.f.ins().atomic_store(MemFlags::new(), tick, mine);
            }
        });
        // No later block can touch i after (i,last).
        let lo = self.f.ins().udiv_imm(lo, TILE as i64);
        let hi = self.f.ins().udiv_imm(hi, TILE as i64);
        self.range(lo, hi, |c, b| update(c, b));
        let next = self.offset(i, self.workers);
        self.f.ins().jump(head, &[next.into()]);
        self.f.switch_to_block(done);
    }

    /// Evaluate two source rows against a vector of two destinations.
    /// Transposing these four terms provides both reverse contributions
    /// without a second square root or division. An equal coordinate may
    /// produce +0 in both directions. Starting the fold at +0 makes the
    /// sign of an added zero unobservable under round-to-nearest.
    fn pair_row(
        &mut self,
        width: usize,
        power: usize,
        src: Value,
        sums: Value,
        weight: Value,
        bias: Value,
        row: Value,
        start: Value,
        end: Value,
    ) {
        let stride = (width + 1) * 8;
        let a = self.at(src, row, stride * 2);
        let dest = self.at(sums, row, width * 16);
        let mut points = Vec::new();
        let body = self.f.create_block();
        let done = self.f.create_block();
        let b = self.f.append_block_param(body, I64);
        let other = self.f.append_block_param(body, I64);
        let first = self.at(src, start, 2 * stride);
        let first_sum = self.at(sums, start, width * 16);
        let limit = self.at(src, end, 2 * stride);
        let mut init = vec![first.into(), first_sum.into()];
        let mut acc = Vec::new();
        for d in 0..width {
            let x = self.load(F64, a, 8 * d);
            let y = self.load(F64, a, 8 * d + stride);
            let x = self.f.ins().splat(F64X2, x);
            points.push(self.f.ins().insertlane(x, y, 1));
            init.push(self.load(F64X2, dest, 16 * d).into());
            acc.push(self.f.append_block_param(body, F64X2));
        }
        self.f.ins().jump(body, &init);
        self.f.switch_to_block(body);
        let terms = [0, stride].map(|offset| {
            let mut delta = Vec::new();
            let mut norm = None;
            for (d, &x) in points.iter().enumerate() {
                let y = self.load(F64, b, offset + 8 * d);
                let broadcast = self.f.ins().splat(F64X2, y);
                let diff = self.f.ins().fsub(broadcast, x);
                delta.push(diff);
                let square = self.f.ins().fmul(diff, diff);
                norm = Some(match norm {
                    None => square,
                    Some(prev) => self.f.ins().fadd(prev, square),
                });
            }
            let root = self.f.ins().sqrt(norm.unwrap());
            let base = self.f.ins().fadd(root, bias);
            let mut divisor = base;
            for _ in 1..power {
                divisor = self.f.ins().fmul(divisor, base);
            }
            for x in &mut delta {
                let num = self.f.ins().fmul(*x, weight);
                *x = self.f.ins().fdiv(num, divisor);
            }
            delta
        });
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        for (d, total) in acc.iter_mut().enumerate() {
            let [x, y] = [terms[0][d], terms[1][d]];
            let sum = self.f.ins().fadd(*total, x);
            *total = self.f.ins().fadd(sum, y);
            let [x, y] = [x, y].map(|v| self.f.ins().bitcast(I8X16, flags, v));
            let mut reverse = self.load(F64X2, other, d * 16);
            for high in [false, true] {
                let xy = self.zip(x, y, 8, high);
                let term = self.f.ins().bitcast(F64X2, flags, xy);
                reverse = self.f.ins().fsub(reverse, term);
            }
            self.store(reverse, other, d * 16);
        }
        let next = self.offset(b, 2 * stride);
        let next_sum = self.offset(other, width * 16);
        let mut args = vec![next.into(), next_sum.into()];
        for &v in &acc {
            args.push(v.into());
        }
        let more = self.f.ins().icmp(IntCC::UnsignedLessThan, next, limit);
        self.f.ins().brif(more, body, &args, done, &[]);
        self.f.switch_to_block(done);
        // On the diagonal, the first two-by-two tile includes both
        // directions already. Its temporary reverse store aliases dest,
        // is never read, and is overwritten by this forward fold.
        for (d, total) in acc.into_iter().enumerate() {
            self.store(total, dest, d * 16);
        }
    }
}
