//! Keep two independent forward reductions in one register inside a column tile.
use super::{Products, address, broadcast, indices};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    Block, BlockArg, ConstantData, Endianness, Immediate, InstBuilder, MemFlags, Value,
    condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

pub(in crate::native_artifact::program::codegen) fn split_product_lanes(
    b: &mut FunctionBuilder<'_>,
) -> [Immediate; 2] {
    [0, 8].map(|part| {
        // Low lanes and high lanes of the two independent row products.
        let bytes: Vec<u8> = (part..part + 8).chain(part + 16..part + 24).collect();
        b.func.dfg.immediates.push(ConstantData::from(bytes))
    })
}

impl Products {
    /// Each ordered forward dot is complete within one band. The reverse
    /// dot continues in its own destination and resumes at the next row.
    pub(super) fn bands<const PACKS: usize>(
        &self,
        b: &mut FunctionBuilder<'_>,
        rows: Value,
        height: usize,
    ) {
        let zero = b.ins().iconst(types::I64, 0);
        let width = (PACKS * 2) as i64;
        let panels = b.ins().udiv_imm(self.columns, width);
        let remaining = b.ins().iadd_imm(panels, -1);
        let head = b.create_block();
        let first = b.append_block_param(head, types::I64);
        let done = b.create_block();
        b.ins().jump(head, &[zero.into()]);
        b.switch_to_block(head);
        let next = b.ins().iadd_imm(first, height as i64);
        let end = b.ins().umin(next, rows);
        let count = b.ins().isub(end, first);
        let resume = b.ins().icmp_imm(IntCC::NotEqual, first, 0);
        let start = b.ins().imul(first, self.columns);
        let band = Products {
            matrix: address(b, self.matrix, start),
            forward: address(b, self.forward, first),
            y: address(b, self.y, first),
            ..*self
        };
        band.paired_rows::<PACKS, true, true>(b, zero, count, Some(resume));
        indices(b, remaining, |b, tile| {
            let tile = b.ins().iadd_imm(tile, 1);
            let column = b.ins().imul_imm(tile, width);
            band.paired_rows::<PACKS, false, true>(b, column, count, Some(resume));
        });
        let more = b.ins().icmp(IntCC::UnsignedLessThan, end, rows);
        b.ins().brif(more, head, &[end.into()], done, &[]);
        b.switch_to_block(done);
    }

    /// COMPLETE_ROWS requires a positive even height from the caller's shape guard.
    pub(super) fn paired_rows<const PACKS: usize, const FIRST: bool, const COMPLETE_ROWS: bool>(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        rows: Value,
        resume: Option<Value>,
    ) {
        let pitch = b.ins().imul_imm(self.columns, 8);
        let matrix = address(b, self.matrix, column);
        let weights = address(b, self.x, column);
        let reverse = address(b, self.reverse, column);
        let x: [Value; PACKS] = std::array::from_fn(|i| {
            b.ins()
                .load(types::F64X2, MemFlags::new(), weights, i as i32 * 16)
        });
        let zero = b.ins().f64const(0.0);
        let zero_pair = broadcast(b, zero, true);
        let pair_count = b.ins().ushr_imm(rows, 1);
        let leading = b.create_block();
        let fringe = (!COMPLETE_ROWS).then(|| (b.create_block(), b.create_block()));
        let done = b.create_block();
        for _ in 0..3 {
            b.append_block_param(leading, types::I64);
            if let Some((tail, _)) = fringe {
                b.append_block_param(tail, types::I64);
            }
        }
        b.append_block_param(leading, types::I64);
        for _ in 0..PACKS {
            b.append_block_param(leading, types::F64X2);
            if let Some((tail, _)) = fringe {
                b.append_block_param(tail, types::F64X2);
            }
            b.append_block_param(done, types::F64X2);
        }
        if let Some(resume) = resume {
            debug_assert!(COMPLETE_ROWS);
            let reload = b.create_block();
            let initial = b.create_block();
            b.ins().brif(resume, reload, &[], initial, &[]);
            b.switch_to_block(reload);
            let mut prior: Vec<BlockArg> = [matrix, self.forward, self.y, pair_count]
                .map(Into::into)
                .to_vec();
            for i in 0..PACKS {
                let sum = b
                    .ins()
                    .load(types::F64X2, MemFlags::new(), reverse, i as i32 * 16);
                prior.push(sum.into());
            }
            b.ins().jump(leading, &prior);
            b.switch_to_block(initial);
        }
        let state: Vec<BlockArg> = [matrix, self.forward, self.y]
            .into_iter()
            .map(BlockArg::from)
            .chain([zero_pair; PACKS].map(BlockArg::from))
            .collect();
        let mut paired = state.clone();
        paired.insert(3, pair_count.into());
        if let Some((tail, _)) = fringe {
            b.ins().brif(pair_count, leading, &paired, tail, &state);
        } else {
            b.ins().jump(leading, &paired);
        }

        b.switch_to_block(leading);
        let params = b.block_params(leading).to_vec();
        let (matrix, forward, y, left) = (params[0], params[1], params[2], params[3]);
        let next_row = b.ins().iadd(matrix, pitch);
        let factors = b.ins().load(types::F64X2, MemFlags::new(), y, 0);
        let [y0, y1] = [0, 1].map(|lane| {
            let factor = b.ins().extractlane(factors, lane);
            broadcast(b, factor, true)
        });
        let mut forward_sum = if FIRST {
            zero_pair
        } else {
            b.ins().load(types::F64X2, MemFlags::new(), forward, 0)
        };
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let by_column = split_product_lanes(b);
        let sums: [BlockArg; PACKS] = std::array::from_fn(|pack| {
            let at = pack as i32 * 16;
            let a = b.ins().load(types::F64X2, MemFlags::new(), matrix, at);
            let c = b.ins().load(types::F64X2, MemFlags::new(), next_row, at);
            let contribution = f64_arithmetic(b, F64Mul, a, y0);
            let sum = f64_arithmetic(b, F64Add, params[4 + pack], contribution);
            let contribution = f64_arithmetic(b, F64Mul, c, y1);
            let sum = f64_arithmetic(b, F64Add, sum, contribution);
            let a = f64_arithmetic(b, F64Mul, a, x[pack]);
            let c = f64_arithmetic(b, F64Mul, c, x[pack]);
            let a = b.ins().bitcast(types::I8X16, flags, a);
            let c = b.ins().bitcast(types::I8X16, flags, c);
            for mask in by_column {
                let term = b.ins().shuffle(a, c, mask);
                let term = b.ins().bitcast(types::F64X2, flags, term);
                forward_sum = f64_arithmetic(b, F64Add, forward_sum, term);
            }
            sum.into()
        });
        b.ins().store(MemFlags::new(), forward_sum, forward, 0);
        let matrix = b.ins().iadd(next_row, pitch);
        let forward = b.ins().iadd_imm(forward, 16);
        let y = b.ins().iadd_imm(y, 16);
        let left = b.ins().iadd_imm(left, -1);
        let next: Vec<BlockArg> = [matrix, forward, y]
            .into_iter()
            .map(BlockArg::from)
            .chain(sums)
            .collect();
        let mut paired = next.clone();
        paired.insert(3, left.into());
        if let Some((tail, one)) = fringe {
            b.ins().brif(left, leading, &paired, tail, &next);

            b.switch_to_block(tail);
            let params = b.block_params(tail).to_vec();
            let (matrix, forward, y) = (params[0], params[1], params[2]);
            let sums: Vec<BlockArg> = params[3..].iter().copied().map(BlockArg::from).collect();
            let odd = b.ins().band_imm(rows, 1);
            b.ins().brif(odd, one, &[], done, &sums);

            // Keep the original ordered row for an odd matrix height.
            b.switch_to_block(one);
            let factor = b.ins().load(types::F64, MemFlags::new(), y, 0);
            let factor = broadcast(b, factor, true);
            let mut forward_sum = if FIRST {
                zero
            } else {
                b.ins().load(types::F64, MemFlags::new(), forward, 0)
            };
            let sums: [BlockArg; PACKS] = std::array::from_fn(|pack| {
                let cell = b
                    .ins()
                    .load(types::F64X2, MemFlags::new(), matrix, pack as i32 * 16);
                let term = f64_arithmetic(b, F64Mul, cell, factor);
                let sum = f64_arithmetic(b, F64Add, params[3 + pack], term);
                let terms = f64_arithmetic(b, F64Mul, cell, x[pack]);
                for lane in [0, 1] {
                    let term = b.ins().extractlane(terms, lane);
                    forward_sum = f64_arithmetic(b, F64Add, forward_sum, term);
                }
                sum.into()
            });
            b.ins().store(MemFlags::new(), forward_sum, forward, 0);
            b.ins().jump(done, &sums);
        } else {
            b.ins().brif(left, leading, &paired, done, &next[3..]);
        }
        b.switch_to_block(done);
        let result = b.block_params(done).to_vec();
        for (pack, value) in result.into_iter().enumerate() {
            b.ins()
                .store(MemFlags::new(), value, reverse, pack as i32 * 16);
        }
    }

    /// Use a complete even-width tile only when six-row groups reduce the
    /// auxiliary traffic of the remaining column schedule. The exact wider
    /// column path has already had the opportunity to consume the rectangle.
    pub(super) fn exact_row_groups(&self, b: &mut FunctionBuilder<'_>, rows: Value, done: Block) {
        let groups = b.ins().udiv_imm(rows, 6);
        let covered = b.ins().imul_imm(groups, 6);
        let full_rows = b.ins().icmp(IntCC::Equal, covered, rows);
        let multiple = b
            .ins()
            .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, groups, 2);
        let odd_columns = b.ins().band_imm(self.columns, 1);
        let full_columns = b.ins().icmp_imm(IntCC::Equal, odd_columns, 0);
        let column_tiles = b.ins().ushr_imm(self.columns, 3);
        let tail = b.ins().ushr_imm(self.columns, 1);
        let tail = b.ins().band_imm(tail, 3);
        let column_tiles = b.ins().iadd(column_tiles, tail);
        // Include factor reads and both directions' partially accumulated
        // results. The admitted matrix span bounds these products and sums.
        let repeated_y = b.ins().imul_imm(column_tiles, 3);
        let repeated_y = b.ins().iadd_imm(repeated_y, -1);
        let column_words = b.ins().imul(rows, repeated_y);
        let fixed_columns = b.ins().imul_imm(self.columns, 2);
        let column_words = b.ins().iadd(column_words, fixed_columns);
        let repeated_x = b.ins().imul_imm(groups, 3);
        let repeated_x = b.ins().iadd_imm(repeated_x, -1);
        let row_words = b.ins().imul(self.columns, repeated_x);
        let fixed_rows = b.ins().imul_imm(rows, 2);
        let row_words = b.ins().iadd(row_words, fixed_rows);
        let cheaper = b
            .ins()
            .icmp(IntCC::UnsignedLessThan, row_words, column_words);
        let exact = b.ins().band(full_rows, full_columns);
        let profitable = b.ins().band(multiple, cheaper);
        let selected = b.ins().band(exact, profitable);
        let blocked = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(selected, blocked, &[], ordinary, &[]);
        b.switch_to_block(blocked);
        let zero = b.ins().iconst(types::I64, 0);
        self.six_rows::<true>(b, zero);
        let more = b.ins().iadd_imm(groups, -1);
        indices(b, more, |b, group| {
            let group = b.ins().iadd_imm(group, 1);
            let row = b.ins().imul_imm(group, 6);
            self.six_rows::<false>(b, row);
        });
        b.ins().jump(done, &[]);
        b.switch_to_block(ordinary);
    }

    /// Hold three forward row pairs across all columns. The reverse vector
    /// carries source-ordered partials between successive row groups.
    fn six_rows<const FIRST: bool>(&self, b: &mut FunctionBuilder<'_>, row: Value) {
        let pitch = b.ins().imul_imm(self.columns, 8);
        let offset = b.ins().imul(row, self.columns);
        let matrix = address(b, self.matrix, offset);
        let y = address(b, self.y, row);
        let forward = address(b, self.forward, row);
        let pairs = b.ins().ushr_imm(self.columns, 1);
        let factors: [Value; 3] = std::array::from_fn(|piece| {
            b.ins()
                .load(types::F64X2, MemFlags::new(), y, piece as i32 * 16)
        });
        let row_offsets: [Value; 6] =
            std::array::from_fn(|row| b.ins().imul_imm(pitch, row as i64));
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let masks = split_product_lanes(b);
        let zero = b.ins().f64const(0.0);
        let zero = b.ins().splat(types::F64X2, zero);
        let body = b.create_block();
        let finished = b.create_block();
        for _ in 0..4 {
            b.append_block_param(body, types::I64);
        }
        for _ in 0..3 {
            b.append_block_param(body, types::F64X2);
            b.append_block_param(finished, types::F64X2);
        }
        b.ins().jump(
            body,
            &[matrix, self.x, self.reverse, pairs, zero, zero, zero].map(Into::into),
        );
        b.switch_to_block(body);
        let [matrix, x, reverse, remaining, first, second, third] =
            <[Value; 7]>::try_from(b.block_params(body)).unwrap();
        let weight = b.ins().load(types::F64X2, MemFlags::new(), x, 0);
        let mut suffix = if FIRST {
            zero
        } else {
            b.ins().load(types::F64X2, MemFlags::new(), reverse, 0)
        };
        let [first, second, third] = std::array::from_fn(|group| {
            let cells: [Value; 2] = std::array::from_fn(|lane| {
                let start = b.ins().iadd(matrix, row_offsets[2 * group + lane]);
                let value = b.ins().load(types::F64X2, MemFlags::new(), start, 0);
                let factor = b.ins().extractlane(factors[group], lane as u8);
                let factor = broadcast(b, factor, true);
                let product = f64_arithmetic(b, F64Mul, value, factor);
                suffix = f64_arithmetic(b, F64Add, suffix, product);
                let ordered = f64_arithmetic(b, F64Mul, value, weight);
                b.ins().bitcast(types::I8X16, flags, ordered)
            });
            let mut sum = [first, second, third][group];
            for mask in masks {
                let terms = b.ins().shuffle(cells[0], cells[1], mask);
                let terms = b.ins().bitcast(types::F64X2, flags, terms);
                sum = f64_arithmetic(b, F64Add, sum, terms);
            }
            sum
        });
        b.ins().store(MemFlags::new(), suffix, reverse, 0);
        let matrix = b.ins().iadd_imm(matrix, 16);
        let x = b.ins().iadd_imm(x, 16);
        let reverse = b.ins().iadd_imm(reverse, 16);
        let remaining = b.ins().iadd_imm(remaining, -1);
        b.ins().brif(
            remaining,
            body,
            &[matrix, x, reverse, remaining, first, second, third].map(Into::into),
            finished,
            &[first, second, third].map(Into::into),
        );
        b.switch_to_block(finished);
        let values = <[Value; 3]>::try_from(b.block_params(finished)).unwrap();
        for (index, sum) in values.into_iter().enumerate() {
            b.ins()
                .store(MemFlags::new(), sum, forward, index as i32 * 16);
        }
    }
}
