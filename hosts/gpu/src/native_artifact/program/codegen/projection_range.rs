//! A bitwise sufficient condition for the complete current ordered projection.
use super::{AdmittedProjection, ProjectionWork};
use cranelift_codegen::ir::{Block, BlockArg, InstBuilder, MemFlags, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

impl AdmittedProjection {
    /// The caller proved exact, aligned F64 banks, a one-based pivot within
    /// both axes, disjoint owners, and a fixed number of rows no greater than 24.
    pub(super) fn choose_range(
        &self,
        b: &mut FunctionBuilder<'_>,
        incoming: cranelift_codegen::ir::Value,
        certified: Block,
        checked: Block,
        record: &mut impl FnMut(&mut FunctionBuilder<'_>, ProjectionWork),
    ) {
        let nonempty = b.create_block();
        let active = b.ins().icmp_imm(IntCC::UnsignedLessThan, self.pivot, self.columns as i64);
        let no_fact = b.ins().iconst(types::I64, 0);
        b.ins().brif(active, nonempty, &[], certified, &[no_fact.into()]);
        b.switch_to_block(nonempty);

        // The top exponent bit is clear for every magnitude below two,
        // including signed zero and subnormals. The sign bit is irrelevant.
        let mut factors = b.ins().iconst(types::I64, 0);
        for row in 0..self.rows {
            let bits = b.ins().load(types::I64, MemFlags::new(), self.q, (row * 8) as i32);
            factors = b.ins().bor(factors, bits);
        }
        record(b, ProjectionWork::ReadFactors);
        let top_exponent_bit = 1_i64 << 62;
        let large = b.ins().band_imm(factors, top_exponent_bit);
        let start = b.create_block();
        b.ins().brif(large, checked, &[], start, &[]);
        b.switch_to_block(start);

        // The high word contains the number of remaining bounded updates.
        // The low word is the one-based pivot that defines the proved suffix.
        // At m <= 24, |A| <= S and |q| < 2 give |dot_i| <= 2*i*S:
        // each such bound is exactly representable in every rounding mode.
        // |next A| <= (4*m+1)*S <= 2^7*S. Stop before the exponent exceeds 1023.
        let credits = b.ins().ushr_imm(incoming, 32);
        let minimum = b.ins().band_imm(incoming, 0xffff_ffff);
        let covers = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, self.pivot, minimum);
        let available = b.ins().icmp_imm(IntCC::NotEqual, credits, 0);
        let reuse = b.ins().band(available, covers);
        let reused = b.create_block();
        let seed = b.create_block();
        b.ins().brif(reuse, reused, &[], seed, &[]);
        b.switch_to_block(reused);
        let remain = b.ins().iadd_imm(credits, -1);
        let shifted = b.ins().ishl_imm(remain, 32);
        let next = b.ins().bor(shifted, self.pivot);
        record(b, ProjectionWork::RangeReused);
        b.ins().jump(certified, &[next.into()]);
        b.switch_to_block(seed);

        // For an F64 word, exponent >= 1536 iff bits 62 and 61 are
        // both set. A pairwise AND is essential: bits from different cells
        // must never combine into a rejected exponent.
        let vectors = types::I64X2;
        let groups = self.rows.min(4) as usize;
        let header = b.create_block();
        let tail = b.create_block();
        b.append_block_param(header, types::I64);
        for _ in 0..groups {
            b.append_block_param(header, vectors);
        }
        let last = b.ins().iconst(types::I64, (self.columns - 2) as i64);
        let zero = b.ins().iconst(types::I64, 0);
        let zero = b.ins().splat(vectors, zero);
        let mut initial = vec![last.into()];
        initial.extend((0..groups).map(|_| BlockArg::from(zero)));
        b.ins().jump(header, &initial);
        b.switch_to_block(header);
        let column = b.block_params(header)[0];
        let mut flags = b.block_params(header)[1..].to_vec();
        let source = Self::advance(b, self.a, column);
        for row in 0..self.rows {
            let offset = (row * self.columns * 8) as i32;
            let words = b.ins().load(vectors, MemFlags::new(), source, offset);
            let shifted = b.ins().ishl_imm(words, 1);
            let adjacent = b.ins().band(words, shifted);
            let group = &mut flags[row as usize % groups];
            *group = b.ins().bor(*group, adjacent);
        }
        // Read backward in pairs ending at the last column. An odd suffix
        // additionally checks its left neighbor, which is inside the same row
        // because pivot >= 1. No unselected value enters the arithmetic.
        let more = b.ins().icmp(IntCC::UnsignedGreaterThan, column, self.pivot);
        let prior = b.ins().iadd_imm(column, -2);
        let mut next = vec![prior.into()];
        next.extend(flags.iter().copied().map(BlockArg::from));
        b.ins().brif(more, header, &next, tail, &[]);
        b.switch_to_block(tail);
        let bits = flags.into_iter().reduce(|a,c| b.ins().bor(a,c)).unwrap();
        let top = b.ins().iconst(types::I64, top_exponent_bit);
        let top = b.ins().splat(vectors, top);
        let large = b.ins().band(bits, top);
        let any = b.ins().vany_true(large);
        record(b, ProjectionWork::ReadMatrix);
        const REMAINING_AFTER_SEED: i64 = (1023 - 513) / 7 - 1;
        let next = b.ins().bor_imm(self.pivot, REMAINING_AFTER_SEED << 32);
        b.ins().brif(any, checked, &[], certified, &[next.into()]);
    }
}
