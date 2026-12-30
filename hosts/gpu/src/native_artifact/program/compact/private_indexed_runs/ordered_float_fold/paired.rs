//! Pair independent contributions to a floating fold. Adjacent independent
//! reductions with the same operation can share an accumulator vector.
//! Each result still receives every term separately, in its original order.
use super::{Address, Arm, Inputs, Kernel, Op, Word};
use crate::native_artifact::{
    compiler::f64_arithmetic, program::codegen::ordered_rows::OrderedRows,
};
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Type, Value, condcodes::IntCC, immediates::Ieee64, types,
};
use cranelift_frontend::FunctionBuilder;

mod conditional;
mod origins;
pub(super) use conditional::PackedRange;
pub(super) use origins::OriginPair;

pub(super) struct Plan<'a> {
    arm: &'a Arm,
    prefix: usize,
    reductions: Vec<(Op, usize)>,
    is_update: Vec<bool>,
}

impl<'a> Plan<'a> {
    fn derive(arm: &'a Arm, lanes: &[usize], prefix: usize) -> Option<Self> {
        if lanes.is_empty() || lanes.len() != arm.outputs.len() {
            return None;
        }
        let mut is_update = vec![false; arm.ops.len()];
        let mut reductions = Vec::with_capacity(lanes.len());
        for (&lane, &out) in lanes.iter().zip(&arm.outputs) {
            let Word::FoldExpression(index) = out else {
                return None;
            };
            let index = index.checked_sub(prefix)?;
            let update = arm.ops.get(index)?;
            let [Word::Carrier(left), Word::FoldExpression(term)] = update.inputs.as_slice() else {
                return None;
            };
            let term = term.checked_sub(prefix)?;
            if *left != lane
                || !matches!(update.op, Op::F64Add | Op::F64Sub)
                || term >= index
                || is_update[index]
            {
                return None;
            }
            is_update[index] = true;
            reductions.push((update.op, term));
        }
        // An update is terminal. Reject a carried dependency in a product,
        // a nested update, and every expression using an updated sum.
        if reductions.iter().any(|&(_, term)| is_update[term]) {
            return None;
        }
        for (i, op) in arm.ops.iter().enumerate() {
            if is_update[i] {
                continue;
            }
            if !matches!(op.op, Op::F64Add | Op::F64Sub | Op::F64Mul | Op::F64Div)
                || op.inputs.len() != 2
            {
                return None;
            }
            for &word in &op.inputs {
                match word {
                    Word::FoldCell(_) | Word::FoldExternal(_) | Word::Bits(_) => {}
                    Word::FoldExpression(n) => {
                        let local = n.checked_sub(prefix)?;
                        if local >= i || is_update[local] {
                            return None;
                        }
                    }
                    _ => return None,
                }
            }
        }
        // A product and its ordered add/subtract cannot turn an infinity
        // or NaN back into a finite sum. A checked intermediate with no
        // such path to a published lane must retain its scalar guard.
        if arm.ops.iter().any(|op| op.checked) {
            if prefix != 0 {
                return None;
            }
            let mut visible = is_update.clone();
            for i in (0..arm.ops.len()).rev() {
                let op = &arm.ops[i];
                if op.checked && !visible[i] {
                    return None;
                }
                if visible[i] && op.op != Op::F64Div {
                    for &input in &op.inputs {
                        if let Word::FoldExpression(j) = input {
                            visible[j] = true;
                        }
                    }
                }
            }
        }
        Some(Self {
            arm,
            prefix,
            reductions,
            is_update,
        })
    }

    pub(super) fn prove(k: &'a Kernel) -> Option<Self> {
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || k.gather.is_none()
            || k.outer.is_some()
            || k.branch.is_some()
            || !k.prefix.is_empty()
        {
            return None;
        }
        let [arm] = k.arms.as_slice() else {
            return None;
        };
        Self::derive(arm, &k.accumulators, 0)
    }

    pub(super) fn reduce(
        &self,
        k: &Kernel,
        b: &mut FunctionBuilder<'_>,
        span: std::ops::Range<Value>,
        seeds: &[Value],
        inputs: &Inputs,
        ordinary: Block,
    ) -> Vec<Value> {
        let (cursor, end) = (span.start, span.end);
        let flags = MemFlags::new();
        let done = b.create_block();
        for _ in seeds {
            b.append_block_param(done, types::F64);
        }
        let remaining = b.ins().isub(end, cursor);
        let start = b.ins().iadd_imm(cursor, -1);
        let stop = b.ins().iadd_imm(end, -1);
        // The proof above excludes all dependencies between carried sums.
        // Adjacent adds or adjacent subtracts can therefore share a register
        // across all pairs. Preserve a scalar for an unmatched operation.
        let packed = group_seeds(b, seeds, &self.reductions);
        let rows = (packed.len() < seeds.len()).then(|| OrderedRows::new(b));
        let mut initial = vec![start.into()];
        initial.extend(packed.iter().copied().map(BlockArg::Value));
        let finish = b.create_block();
        let result: Vec<_> = packed
            .iter()
            .map(|&v| {
                let ty = b.func.dfg.value_type(v);
                b.append_block_param(finish, ty)
            })
            .collect();

        // A full fixed row can use two SIMD pairs per trip. Test the actual
        // remaining length as well: ordinary reentry may start mid-row.
        // A shorter even suffix keeps the one-pair loop. Odd lengths use
        // the original checked scalar fold.
        let widths: &[i64] = if k.admission.is_some()
            && matches!(k.limit, super::Limit::Constant(end) if end > 1 && (end - 1).is_multiple_of(4))
        {
            &[4, 2]
        } else {
            &[2]
        };
        for &width in widths {
            let body = b.create_block();
            let partial = b.create_block();
            let at = b.append_block_param(body, types::I64);
            let mut sums = packed
                .iter()
                .map(|&v| {
                    let ty = b.func.dfg.value_type(v);
                    b.append_block_param(body, ty)
                })
                .collect::<Vec<_>>();
            let tail = b.ins().band_imm(remaining, width - 1);
            b.ins().brif(tail, partial, &[], body, &initial);
            b.switch_to_block(body);
            let offset = b.ins().ishl_imm(at, 3);
            let addr = b
                .ins()
                .iadd(inputs.keys.expect("proved key stream"), offset);
            let limit = inputs.key_limit.expect("proved gather limit");
            let pairs = checked_pairs(b, width, addr, limit, ordinary);
            for (displacement, keys) in pairs {
                let mut cells = Vec::with_capacity(k.reads.len());
                for (read, &fixed) in k.reads.iter().zip(&inputs.stable) {
                    let base = inputs.pointers[&read.source.get()];
                    let pair = match read.address {
                        Address::Indirect => {
                            let [a, c] = keys.map(|key| {
                                let bytes = b.ins().ishl_imm(key, 3);
                                let ptr = b.ins().iadd(base, bytes);
                                b.ins().load(types::F64, flags, ptr, 0)
                            });
                            let low = b.ins().scalar_to_vector(types::F64X2, a);
                            b.ins().insertlane(low, c, 1)
                        }
                        Address::Cursor => {
                            let p = b.ins().iadd(base, offset);
                            b.ins().load(types::F64X2, flags, p, displacement)
                        }
                        Address::Fixed(_) => splat(b, fixed.expect("fixed cell")),
                    };
                    cells.push(pair);
                }
                self.accumulate(b, k, inputs, &cells, &mut sums, rows.as_ref());
            }
            let next = b.ins().iadd_imm(at, width);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
            let mut args = vec![next.into()];
            args.extend(sums.into_iter().map(BlockArg::Value));
            b.ins().brif(more, body, &args, finish, &args[1..]);
            b.seal_block(body);
            b.switch_to_block(partial);
            b.seal_block(partial);
        }
        let values = k.reduce(b, cursor, end, seeds, inputs, ordinary);
        let values = values.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        b.ins().jump(done, &values);

        // Only extract after the final successful iteration. A failed key
        // check still resumes from the original, untouched scalar state.
        b.switch_to_block(finish);
        b.seal_block(finish);
        let mut unpacked = Vec::with_capacity(seeds.len());
        for value in result {
            if b.func.dfg.value_type(value) == types::F64X2 {
                for lane in 0..2 {
                    unpacked.push(BlockArg::Value(b.ins().extractlane(value, lane)));
                }
            } else {
                unpacked.push(BlockArg::Value(value));
            }
        }
        b.ins().jump(done, &unpacked);
        b.switch_to_block(done);
        b.seal_block(done);
        let sums = b.block_params(done).to_vec();
        if self.arm.ops.iter().any(|op| op.checked) {
            for &sum in &sums {
                let bits = b.ins().bitcast(types::I64, flags, sum);
                super::require_finite(b, bits, ordinary);
            }
        }
        sums
    }

    // Each lane is a separate row. Complete groups check every key before
    // an indirect read. The terms still enter each row's accumulator one
    // at a time in source order.
    pub(super) fn reduce_rows(
        &self,
        k: &Kernel,
        b: &mut FunctionBuilder<'_>,
        terms: u64,
        row_stride_bytes: i64,
        streaming: bool,
        seeds: &[Value],
        inputs: &Inputs,
        retry: Block,
    ) -> Vec<Value> {
        debug_assert!(terms >= 2 && terms.is_multiple_of(2));
        // Keep the larger group within the available integer and vector
        // registers. Its eight keys stay live through the combined check.
        let width = if streaming
            && terms.is_multiple_of(4)
            && k.reads.len() <= 6
            && k.reads
                .iter()
                .filter(|read| read.address == Address::Indirect)
                .count()
                <= 3
            && self.arm.ops.len() <= 28
        {
            4
        } else {
            2
        };
        let flags = MemFlags::new();
        let row_base = inputs.keys.expect("proved first row");
        let wide_bases = (width == 4).then(|| {
            let next_base = b.ins().iadd_imm(row_base, row_stride_bytes);
            [row_base, next_base]
        });
        let first = b.ins().iconst(types::I64, 0);
        let body = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(body, types::I64);
        let mut sums = seeds
            .iter()
            .map(|_| b.append_block_param(body, types::F64X2))
            .collect::<Vec<_>>();
        let initial = std::iter::once(first.into())
            .chain(
                seeds
                    .iter()
                    .map(|&seed| BlockArg::Value(b.ins().splat(types::F64X2, seed))),
            )
            .collect::<Vec<_>>();
        b.ins().jump(body, &initial);
        b.switch_to_block(body);
        let offset = if wide_bases.is_some() {
            at
        } else {
            b.ins().ishl_imm(at, 3)
        };
        let pairs = if let Some(bases) = wide_bases {
            bases.map(|row| {
                let address = b.ins().iadd(row, offset);
                vec![load_key_pair(b, address, 0), load_key_pair(b, address, 16)]
            })
        } else {
            let keys = b.ins().iadd(row_base, offset);
            let across = b.ins().iadd_imm(keys, row_stride_bytes);
            [keys, across].map(|address| vec![load_key_pair(b, address, 0)])
        };
        let keys = pairs.iter().flatten().copied().collect::<Vec<_>>();
        guard_keys(b, &keys, inputs.key_limit.expect("proved key limit"), retry);

        for term in 0..width {
            let mut cells = Vec::with_capacity(k.reads.len());
            for (read, &fixed) in k.reads.iter().zip(&inputs.stable) {
                let base = inputs.pointers[&read.source.get()];
                let value = match read.address {
                    Address::Indirect => {
                        let [a, c] = pairs.each_ref().map(|row| {
                            let key = row[term / 2][term % 2];
                            let bytes = b.ins().ishl_imm(key, 3);
                            let ptr = b.ins().iadd(base, bytes);
                            b.ins().load(types::F64, flags, ptr, 0)
                        });
                        let low = b.ins().scalar_to_vector(types::F64X2, a);
                        b.ins().insertlane(low, c, 1)
                    }
                    Address::Cursor => {
                        let address = b.ins().iadd(base, offset);
                        let item = b.ins().load(types::F64, flags, address, (term * 8) as i32);
                        b.ins().splat(types::F64X2, item)
                    }
                    Address::Fixed(_) => fixed.expect("proved fixed row values"),
                };
                cells.push(value);
            }
            let values = self.evaluate(b, k, inputs, &cells, types::F64X2);
            for (sum, &(op, term)) in sums.iter_mut().zip(&self.reductions) {
                *sum = f64_arithmetic(b, op, *sum, values[term].expect("packed contribution"));
            }
        }
        let units = if wide_bases.is_some() { 8 } else { 1 };
        let next = b.ins().iadd_imm(at, (width * units) as i64);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, (terms * units as u64) as i64);
        let advance = std::iter::once(next.into())
            .chain(sums.iter().copied().map(BlockArg::Value))
            .collect::<Vec<_>>();
        b.ins().brif(more, body, &advance, done, &[]);
        b.seal_block(body);
        b.switch_to_block(done);
        b.seal_block(done);
        if self.arm.ops.iter().any(|op| op.checked) {
            for &pair in &sums {
                for lane in 0..2 {
                    let sum = b.ins().extractlane(pair, lane);
                    let bits = b.ins().bitcast(types::I64, MemFlags::new(), sum);
                    super::require_finite(b, bits, retry);
                }
            }
        }
        sums
    }

    fn evaluate(
        &self,
        b: &mut FunctionBuilder<'_>,
        k: &Kernel,
        inputs: &Inputs,
        cells: &[Value],
        ty: Type,
    ) -> Vec<Option<Value>> {
        let from_bits = |b: &mut FunctionBuilder<'_>, bits| {
            if ty == types::F64 {
                b.ins().bitcast(types::F64, MemFlags::new(), bits)
            } else {
                splat(b, bits)
            }
        };
        let mut values = vec![None; self.arm.ops.len()];
        for (i, op) in self.arm.ops.iter().enumerate() {
            if self.is_update[i] {
                continue;
            }
            let [left, right] = [op.inputs[0], op.inputs[1]].map(|word| match word {
                Word::FoldCell(read) => {
                    cells[k
                        .reads
                        .iter()
                        .position(|&r| r == read)
                        .expect("proved read")]
                }
                Word::Bits(bits) => {
                    let value = b.ins().f64const(Ieee64::with_bits(bits));
                    if ty == types::F64 {
                        value
                    } else {
                        b.ins().splat(ty, value)
                    }
                }
                Word::FoldExternal(v) => from_bits(b, inputs.external[&v.get()]),
                Word::FoldExpression(j) => values[j - self.prefix].expect("independent term"),
                _ => unreachable!("checked packed operand"),
            });
            values[i] = Some(f64_arithmetic(b, op.op, left, right));
        }
        values
    }

    fn accumulate(
        &self,
        b: &mut FunctionBuilder<'_>,
        k: &Kernel,
        inputs: &Inputs,
        cells: &[Value],
        sums: &mut [Value],
        rows: Option<&OrderedRows>,
    ) {
        let values = self.evaluate(b, k, inputs, cells, types::F64X2);
        let mut terms = self
            .reductions
            .iter()
            .map(|&(op, term)| (op, values[term].expect("packed contribution")));
        for sum in sums {
            let (op, pair) = terms.next().expect("proved accumulator");
            if b.func.dfg.value_type(*sum) == types::F64X2 {
                let (other, second) = terms.next().expect("second independent accumulator");
                debug_assert_eq!(other, op);
                *sum = rows
                    .expect("packed reductions")
                    .apply(b, op, *sum, [pair, second]);
                continue;
            }
            for lane in 0u8..2 {
                let value = b.ins().extractlane(pair, lane);
                *sum = f64_arithmetic(b, op, *sum, value);
            }
        }
        debug_assert!(terms.next().is_none());
    }

    fn accumulate_one(
        &self,
        b: &mut FunctionBuilder<'_>,
        k: &Kernel,
        inputs: &Inputs,
        cells: &[Value],
        sums: &mut [Value],
    ) {
        let values = self.evaluate(b, k, inputs, cells, types::F64);
        let mut terms = self
            .reductions
            .iter()
            .map(|&(op, term)| (op, values[term].expect("checked independent contribution")));
        for sum in sums {
            let (op, mut term) = terms.next().expect("proved accumulator");
            if b.func.dfg.value_type(*sum) == types::F64X2 {
                let (other, second) = terms.next().expect("second independent accumulator");
                debug_assert_eq!(other, op);
                term = pack_pair(b, term, second);
            }
            *sum = f64_arithmetic(b, op, *sum, term);
        }
        debug_assert!(terms.next().is_none());
    }
}

fn pack_pair(b: &mut FunctionBuilder<'_>, first: Value, second: Value) -> Value {
    let low = b.ins().scalar_to_vector(types::F64X2, first);
    b.ins().insertlane(low, second, 1)
}

fn group_seeds(
    b: &mut FunctionBuilder<'_>,
    seeds: &[Value],
    reductions: &[(Op, usize)],
) -> Vec<Value> {
    debug_assert_eq!(seeds.len(), reductions.len());
    let mut packed = Vec::with_capacity(seeds.len());
    let mut at = 0;
    while at < seeds.len() {
        let mut seed = seeds[at];
        if at + 1 < seeds.len() && reductions[at].0 == reductions[at + 1].0 {
            seed = pack_pair(b, seed, seeds[at + 1]);
            at += 1;
        }
        packed.push(seed);
        at += 1;
    }
    packed
}

fn checked_pairs(
    b: &mut FunctionBuilder<'_>,
    width: i64,
    addr: Value,
    limit: Value,
    ordinary: Block,
) -> Vec<(i32, [Value; 2])> {
    let pairs = (0..(width * 8) as i32)
        .step_by(16)
        .map(|displacement| (displacement, load_key_pair(b, addr, displacement)))
        .collect::<Vec<_>>();
    let keys = pairs.iter().map(|&(_, pair)| pair).collect::<Vec<_>>();
    guard_keys(b, &keys, limit, ordinary);
    pairs
}

fn load_key_pair(b: &mut FunctionBuilder<'_>, base: Value, displacement: i32) -> [Value; 2] {
    let raw = b
        .ins()
        .load(types::I128, MemFlags::new(), base, displacement);
    let (low, high) = b.ins().isplit(raw);
    [low, high]
}

fn guard_keys(b: &mut FunctionBuilder<'_>, pairs: &[[Value; 2]], limit: Value, ordinary: Block) {
    // Admission and divisibility guarantee every key in the group
    // is initialized. A failed check resumes the untouched carrier
    // before any indirect access, preserving the first error.
    let valid = if let [[low, high]] = pairs {
        let largest = b.ins().umax(*low, *high);
        b.ins().icmp(IntCC::UnsignedLessThan, largest, limit)
    } else {
        let mut valid = b.ins().iconst(types::I8, 1);
        for &key in pairs.iter().flatten() {
            let ok = b.ins().icmp(IntCC::UnsignedLessThan, key, limit);
            valid = b.ins().band(valid, ok);
        }
        valid
    };
    let admitted = b.create_block();
    b.ins().brif(valid, admitted, &[], ordinary, &[]);
    b.switch_to_block(admitted);
    b.seal_block(admitted);
}

fn splat(b: &mut FunctionBuilder<'_>, bits: Value) -> Value {
    let item = b.ins().bitcast(types::F64, MemFlags::new(), bits);
    b.ins().splat(types::F64X2, item)
}

#[cfg(test)]
mod tests {
    use super::super::Expression;
    use super::*;
    use Word::{Bits, Carrier, FoldExpression as Expr};

    #[test]
    fn neighboring_reductions_only_share_matching_operations() {
        use cranelift_codegen::ir::Function;
        use cranelift_frontend::FunctionBuilderContext;
        let mut function = Function::new();
        let mut context = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut function, &mut context);
        let entry = b.create_block();
        b.switch_to_block(entry);
        let seeds = (0..6)
            .map(|i| b.ins().f64const(i as f64))
            .collect::<Vec<_>>();
        use Op::{F64Add as Add, F64Sub as Sub};
        let packed = group_seeds(
            &mut b,
            &seeds,
            &[(Add, 0), (Sub, 1), (Sub, 3), (Add, 3), (Add, 0), (Add, 1)],
        );
        assert_eq!(packed.len(), 4);
        assert_eq!((packed[0], packed[3]), (seeds[0], seeds[5]));
        assert_eq!(b.func.dfg.value_type(packed[1]), types::F64X2);
        assert_eq!(b.func.dfg.value_type(packed[2]), types::F64X2);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }

    #[test]
    fn guarded_terms_cannot_depend_on_the_condition_or_an_earlier_sum() {
        let mut arm = Arm {
            ops: vec![
                Expression {
                    checked: false,
                    op: Op::F64Mul,
                    inputs: vec![Bits(0), Bits(0)],
                },
                Expression {
                    checked: false,
                    op: Op::F64Add,
                    inputs: vec![Carrier(1), Expr(3)],
                },
            ],
            outputs: vec![Expr(4)],
        };
        assert!(Plan::derive(&arm, &[1], 3).is_some());
        arm.ops[1].inputs[1] = Expr(1);
        assert!(Plan::derive(&arm, &[1], 3).is_none());
        arm.ops[1].inputs[1] = Expr(3);
        for term in [Expr(2), Expr(3), Expr(4), Carrier(1)] {
            arm.ops[0].inputs[0] = term;
            assert!(Plan::derive(&arm, &[1], 3).is_none());
        }
        arm.outputs[0] = Expr(0);
        assert!(Plan::derive(&arm, &[1], 3).is_none());
    }

    #[test]
    fn paired_folds_require_checked_intermediates_to_reach_a_sum() {
        let checked = |op, a, b| Expression {
            checked: true,
            op,
            inputs: vec![a, b],
        };
        let mut arm = Arm {
            ops: vec![
                checked(Op::F64Mul, Bits(f64::MAX.to_bits()), Bits(2.0f64.to_bits())),
                checked(Op::F64Mul, Bits(1.0f64.to_bits()), Expr(0)),
                checked(Op::F64Add, Carrier(1), Expr(1)),
            ],
            outputs: vec![Expr(2)],
        };
        assert!(Plan::derive(&arm, &[1], 0).is_some());
        // An infinite denominator can produce a finite zero.
        arm.ops[1].op = Op::F64Div;
        assert!(Plan::derive(&arm, &[1], 0).is_none());
        // An unused checked operation can also fail.
        arm.ops[1].op = Op::F64Mul;
        arm.ops[1].inputs[1] = Bits(0);
        assert!(Plan::derive(&arm, &[1], 0).is_none());
    }

    #[test]
    fn only_independent_terms_feed_ordered_carriers() {
        let binary = |op, a, b| Expression {
            checked: false,
            op,
            inputs: vec![a, b],
        };
        let mut arm = Arm {
            ops: vec![
                binary(Op::F64Div, Bits(1.0f64.to_bits()), Bits(0)),
                binary(Op::F64Sub, Carrier(4), Expr(0)),
                binary(Op::F64Mul, Expr(0), Expr(0)),
                binary(Op::F64Add, Carrier(7), Expr(2)),
            ],
            outputs: vec![Expr(1), Expr(3)],
        };
        let prove = |arm: &Arm| Plan::derive(arm, &[4, 7], 0).is_some();
        assert!(prove(&arm));
        assert!(Plan::derive(&arm, &[7, 4], 0).is_none());
        assert!(Plan::derive(&arm, &[4], 0).is_none());
        arm.outputs[1] = Expr(1);
        assert!(Plan::derive(&arm, &[4, 4], 0).is_none());
        arm.outputs[1] = Bits(0);
        assert!(!prove(&arm));
        arm.outputs[1] = Expr(3);
        for term in [Carrier(4), Expr(1), Expr(2), Expr(4)] {
            arm.ops[2].inputs[0] = term;
            assert!(!prove(&arm));
        }
        arm.ops[2].inputs[0] = Expr(0);
        arm.ops[2].op = Op::F64Lt;
        assert!(!prove(&arm));
        arm.ops[2].op = Op::F64Mul;
        arm.ops[3].inputs[1] = Expr(1);
        assert!(!prove(&arm));
        arm.ops[3].inputs[1] = Expr(2);
        arm.ops[3].op = Op::F64Mul;
        assert!(!prove(&arm));
    }
}
