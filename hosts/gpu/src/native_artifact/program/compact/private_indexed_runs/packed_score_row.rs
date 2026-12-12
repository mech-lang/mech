//! Evaluate four scores with an integer prefix maximum. The scalar row
//! emitter owns all nonadmitted cells and retains exact failure origins.
use super::{Kernel, NEIGHBORS, offset_pointer};
use cranelift_codegen::ir::{
    Block, ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;

const LANES: u64 = 4;
const SEED_LIMIT: i64 = 1 << 30;

fn splat(b: &mut FunctionBuilder<'_>, value: i64) -> Value {
    let word = b.ins().iconst(types::I32, value);
    b.ins().splat(types::I32X4, word)
}

fn shuffle_words(b: &mut FunctionBuilder<'_>, first: Value, rest: Value, bytes: [u8; 16]) -> Value {
    let flags = MemFlags::new().with_endianness(Endianness::Little);
    let mask = b.func.dfg.immediates.push(ConstantData::from(&bytes[..]));
    let first = b.ins().bitcast(types::I8X16, flags, first);
    let rest = b.ins().bitcast(types::I8X16, flags, rest);
    let shifted = b.ins().shuffle(first, rest, mask);
    b.ins().bitcast(types::I32X4, flags, shifted)
}

// Insert the last one or two lanes of the first pack before the second.
fn prepend(b: &mut FunctionBuilder<'_>, first: Value, rest: Value, lanes: u8) -> Value {
    let mask = std::array::from_fn(|at| 16 - 4 * lanes + at as u8);
    shuffle_words(b, first, rest, mask)
}

impl Kernel {
    pub(super) fn uses_packed_scores(&self) -> bool {
        let largest = [self.equal, self.unequal, self.up, self.left]
            .map(i64::unsigned_abs)
            .into_iter()
            .max()
            .expect("four row adjustments");
        // A score descends from a seed plus at most one adjustment per
        // column. Also reserve room for the local four-lane bias and the
        // independent candidate before undoing that bias.
        let steps = u128::from(self.last_column) + u128::from(LANES);
        cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && self.last_column > 4 * LANES
            && steps * u128::from(largest) <= SEED_LIMIT as u128
    }

    pub(super) fn emit_packed_scores(
        &self,
        b: &mut FunctionBuilder<'_>,
        [ordinal, diagonal, left]: [Value; 3],
        previous: Value,
        current: Value,
        directions: Value,
        columns: Value,
        row_byte: Value,
        scalar: Block,
        resume: Block,
    ) {
        debug_assert!(self.uses_packed_scores());
        let packed = b.create_block();
        let compute = b.create_block();
        let replay = b.create_block();
        let finish = b.create_block();
        let at = b.append_block_param(packed, types::I64);
        // The last lane of each carried vector supplies the next group.
        let prior_diagonal = b.append_block_param(packed, types::I32X4);
        let prior_left = b.append_block_param(packed, types::I32X4);
        let limit = (self.last_column - (LANES - 1)) as i64;
        let full = b.ins().icmp_imm(IntCC::UnsignedLessThan, ordinal, limit);
        // Wrapping addition maps the admitted signed interval to an
        // unsigned prefix, including the two I64 endpoints on rejection.
        let d = b.ins().iadd_imm(diagonal, SEED_LIMIT);
        let l = b.ins().iadd_imm(left, SEED_LIMIT);
        let initial = b.ins().bor(d, l);
        let seeds = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, initial, 2 * SEED_LIMIT);
        let ready = b.ins().band(full, seeds);
        let diagonal_narrow = b.ins().ireduce(types::I32, diagonal);
        let left_narrow = b.ins().ireduce(types::I32, left);
        let diagonal_seed = b.ins().splat(types::I32X4, diagonal_narrow);
        let left_seed = b.ins().splat(types::I32X4, left_narrow);

        let equal = splat(b, self.equal);
        let unequal = splat(b, self.unequal);
        let up_step = splat(b, self.up);
        let margin = splat(b, SEED_LIMIT);
        let bottom = splat(b, i64::from(i32::MIN));
        let direction_codes = self.codes.map(|code| splat(b, i64::from(code)));
        let bytes = [1, 2, 3, 4]
            .map(|lane| (self.left * lane) as i32)
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .collect::<Vec<_>>();
        let offsets = b.func.dfg.constants.insert(ConstantData::from(&bytes[..]));
        let offsets = b.ins().vconst(types::I32X4, offsets);
        let row_bytes = b.ins().splat(types::I8X16, row_byte);
        b.ins().brif(
            ready,
            packed,
            &[ordinal.into(), diagonal_seed.into(), left_seed.into()],
            scalar,
            &[ordinal.into(), diagonal.into(), left.into()],
        );

        b.switch_to_block(packed);
        let flags = MemFlags::new();
        let bits = flags.with_endianness(Endianness::Little);
        let source = offset_pointer(b, previous, at, 8);
        let (a, c) = b.ins().load_f64x2_pair(types::F64X2, flags, source, 0);
        let a = b.ins().bitcast(types::I64X2, bits, a);
        let c = b.ins().bitcast(types::I64X2, bits, c);
        let up = b.ins().snarrow(a, c);
        // Values outside I32 saturate away from the admitted interval.
        // Check the whole group before writing either result array.
        let biased = b.ins().iadd(up, margin);
        let zero = splat(b, 0);
        let negative = b.ins().icmp(IntCC::SignedLessThan, biased, zero);
        let failed = b.ins().vany_true(negative);
        b.ins().brif(failed, replay, &[], compute, &[]);
        b.switch_to_block(replay);
        b.seal_block(replay);
        let diagonal = b.ins().extractlane(prior_diagonal, (LANES - 1) as u8);
        let left = b.ins().extractlane(prior_left, (LANES - 1) as u8);
        let diagonal = b.ins().sextend(types::I64, diagonal);
        let left = b.ins().sextend(types::I64, left);
        b.ins()
            .jump(scalar, &[at.into(), diagonal.into(), left.into()]);
        b.switch_to_block(compute);
        b.seal_block(compute);

        let diagonal = prepend(b, prior_diagonal, up, 1);
        let column_address = b.ins().iadd(columns, at);
        let letters = b.ins().load(types::I32, flags, column_address, -1);
        let letters = b.ins().scalar_to_vector(types::I32X4, letters);
        let letters = b.ins().bitcast(types::I8X16, bits, letters);
        let same = b.ins().icmp(IntCC::Equal, letters, row_bytes);
        let same = b.ins().swiden_low(same);
        let same = b.ins().swiden_low(same);
        let delta = b.ins().bitselect(same, equal, unequal);
        let diagonal = b.ins().iadd(diagonal, delta);
        let above = b.ins().iadd(up, up_step);

        let bias_free = b.ins().smax(diagonal, above);
        let independent = b.ins().isub(bias_free, offsets);
        let earlier = prepend(b, bottom, independent, 1);
        let maxima = b.ins().smax(independent, earlier);
        let earlier = prepend(b, bottom, maxima, 2);
        let maxima = b.ins().smax(maxima, earlier);
        // Broadcast the final score directly within the vector bank.
        let last_lane = std::array::from_fn(|byte| 12 + (byte % 4) as u8);
        let left = shuffle_words(b, prior_left, prior_left, last_lane);
        let maxima = b.ins().smax(maxima, left);
        let scores = b.ins().iadd(maxima, offsets);

        // The original recurrence takes the max of two independent
        // neighbors and the previous output plus the shared left step.
        // Compare the predecessor in the same unbiased coordinates.
        let left_candidates = prepend(b, prior_left, maxima, 1);
        let [diagonal_rank, up_rank, left_rank] = NEIGHBORS.map(|neighbor| {
            self.priority
                .iter()
                .position(|&n| n == neighbor)
                .expect("proved priority")
        });
        let diagonal_test = if diagonal_rank < up_rank {
            IntCC::SignedGreaterThanOrEqual
        } else {
            IntCC::SignedGreaterThan
        };
        let diagonal_wins = b.ins().icmp(diagonal_test, diagonal, above);
        let [diagonal_code, up_code, left_code] = direction_codes;
        let independent_code = b.ins().bitselect(diagonal_wins, diagonal_code, up_code);
        let left_wins = match left_rank {
            0 => b.ins().icmp(
                IntCC::SignedGreaterThanOrEqual,
                left_candidates,
                independent,
            ),
            2 => b
                .ins()
                .icmp(IntCC::SignedGreaterThan, left_candidates, independent),
            _ => {
                let later = b
                    .ins()
                    .icmp(IntCC::SignedGreaterThan, left_candidates, independent);
                let earlier = b.ins().icmp(
                    IntCC::SignedGreaterThanOrEqual,
                    left_candidates,
                    independent,
                );
                let ranks = if diagonal_rank < up_rank {
                    [later, earlier]
                } else {
                    [earlier, later]
                };
                b.ins().bitselect(diagonal_wins, ranks[0], ranks[1])
            }
        };
        let codes = b.ins().bitselect(left_wins, left_code, independent_code);

        let output = offset_pointer(b, current, at, 8);
        let low = b.ins().swiden_low(scores);
        let high = b.ins().swiden_high(scores);
        let low = b.ins().bitcast(types::F64X2, bits, low);
        let high = b.ins().bitcast(types::F64X2, bits, high);
        b.ins().store_f64x2_pair(flags, low, high, output, 0);
        let codes = b.ins().uunarrow(codes, codes);
        let codes = b.ins().uunarrow(codes, codes);
        let codes = b.ins().bitcast(types::I32X4, bits, codes);
        let codes = b.ins().extractlane(codes, 0);
        let trace = b.ins().iadd(directions, at);
        b.ins().store(flags, codes, trace, 0);

        let next = b.ins().iadd_imm(at, LANES as i64);
        let full = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, limit);
        b.ins().brif(
            full,
            packed,
            &[next.into(), up.into(), scores.into()],
            finish,
            &[],
        );
        b.seal_block(packed);

        b.switch_to_block(finish);
        b.seal_block(finish);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, self.last_column as i64);
        let nd = b.ins().extractlane(up, (LANES - 1) as u8);
        let nl = b.ins().extractlane(scores, (LANES - 1) as u8);
        let nd = b.ins().sextend(types::I64, nd);
        let nl = b.ins().sextend(types::I64, nl);
        b.ins().brif(
            more,
            scalar,
            &[next.into(), nd.into(), nl.into()],
            resume,
            &[next.into()],
        );
    }
}
