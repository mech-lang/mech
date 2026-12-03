//! Keep two independent forward reductions in one register inside a column tile.
use super::{Products, address, broadcast};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    BlockArg, ConstantData, Endianness, InstBuilder, MemFlags, Value,
    types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp::{F64Add, F64Mul};

impl Products {
    /// COMPLETE_ROWS requires a positive even height from the caller's shape guard.
    pub(super) fn paired_rows<const PACKS: usize, const FIRST: bool, const COMPLETE_ROWS: bool>(
        &self,
        b: &mut FunctionBuilder<'_>,
        column: Value,
        rows: Value,
    ) {
        let pitch = b.ins().imul_imm(self.columns, 8);
        let matrix = address(b, self.matrix, column);
        let weights = address(b, self.x, column);
        let reverse = address(b, self.reverse, column);
        let x: [Value; PACKS] = std::array::from_fn(|i| {
            b.ins().load(types::F64X2, MemFlags::new(), weights, i as i32 * 16)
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
        let state: Vec<BlockArg> = [matrix, self.forward, self.y]
            .into_iter().map(BlockArg::from).chain([zero_pair; PACKS].map(BlockArg::from)).collect();
        let mut paired = state.clone();
        paired.insert(3,pair_count.into());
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
        let by_column = [0, 8].map(|part| {
            // Low lanes and high lanes of the two independent row products.
            let bytes: Vec<u8> = (part..part + 8).chain(part + 16..part + 24).collect();
            b.func.dfg.immediates.push(ConstantData::from(bytes))
        });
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
            .into_iter().map(BlockArg::from).chain(sums).collect();
        let mut paired = next.clone();
        paired.insert(3,left.into());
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
                let cell = b.ins().load(types::F64X2, MemFlags::new(), matrix, pack as i32 * 16);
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
            b.ins().store(MemFlags::new(), value, reverse, pack as i32 * 16);
        }
    }
}
