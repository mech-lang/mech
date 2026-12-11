//! Pair independent contributions to a floating fold. Only the cell
//! expressions are packed. Each carried value still receives every term
//! separately, in its original order.
use super::{Address, Arm, Inputs, Kernel, Op, Word};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;

mod conditional;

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
        let mut initial = vec![start.into()];
        initial.extend(seeds.iter().copied().map(BlockArg::Value));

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
            let mut sums = seeds
                .iter()
                .map(|_| b.append_block_param(body, types::F64))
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
                self.accumulate(b, k, inputs, &cells, &mut sums);
            }
            let next = b.ins().iadd_imm(at, width);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, stop);
            let mut args = vec![next.into()];
            args.extend(sums.into_iter().map(BlockArg::Value));
            b.ins().brif(more, body, &args, done, &args[1..]);
            b.seal_block(body);
            b.switch_to_block(partial);
            b.seal_block(partial);
        }
        let values = k.reduce(b, cursor, end, seeds, inputs, ordinary);
        let values = values.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        b.ins().jump(done, &values);
        b.switch_to_block(done);
        b.seal_block(done);
        b.block_params(done).to_vec()
    }

    fn accumulate(
        &self,
        b: &mut FunctionBuilder<'_>,
        k: &Kernel,
        inputs: &Inputs,
        cells: &[Value],
        sums: &mut [Value],
    ) {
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
                    let raw = b.ins().iconst(types::I64, bits as i64);
                    splat(b, raw)
                }
                Word::FoldExternal(v) => splat(b, inputs.external[&v.get()]),
                Word::FoldExpression(j) => values[j - self.prefix].expect("independent term"),
                _ => unreachable!("checked packed operand"),
            });
            values[i] = Some(f64_arithmetic(b, op.op, left, right));
        }
        for (sum, &(op, term)) in sums.iter_mut().zip(&self.reductions) {
            let pair = values[term].expect("packed contribution");
            for lane in 0u8..2 {
                let value = b.ins().extractlane(pair, lane);
                *sum = f64_arithmetic(b, op, *sum, value);
            }
        }
    }
}

fn checked_pairs(
    b: &mut FunctionBuilder<'_>,
    width: i64,
    addr: Value,
    limit: Value,
    ordinary: Block,
) -> Vec<(i32, [Value; 2])> {
    let flags = MemFlags::new();
    // Admission and divisibility guarantee every key in the group
    // is initialized. A failed check resumes the untouched carrier
    // before any indirect access, preserving the first error.
    let mut pairs = Vec::new();
    for displacement in (0..(width * 8) as i32).step_by(16) {
        let raw = b.ins().load(types::I128, flags, addr, displacement);
        let (low, high) = b.ins().isplit(raw);
        pairs.push((displacement, [low, high]));
    }
    let valid = if width == 2 {
        let [low, high] = pairs[0].1;
        let largest = b.ins().umax(low, high);
        b.ins().icmp(IntCC::UnsignedLessThan, largest, limit)
    } else {
        let mut valid = b.ins().iconst(types::I8, 1);
        for &(_, keys) in &pairs {
            for key in keys {
                let ok = b.ins().icmp(IntCC::UnsignedLessThan, key, limit);
                valid = b.ins().band(valid, ok);
            }
        }
        valid
    };
    let admitted = b.create_block();
    b.ins().brif(valid, admitted, &[], ordinary, &[]);
    b.switch_to_block(admitted);
    b.seal_block(admitted);
    pairs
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
    fn guarded_terms_cannot_depend_on_the_condition_or_an_earlier_sum() {
        let mut arm = Arm {
            ops: vec![
                Expression {
                    op: Op::F64Mul,
                    inputs: vec![Bits(0), Bits(0)],
                },
                Expression {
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
    fn only_independent_terms_feed_ordered_carriers() {
        let binary = |op, a, b| Expression {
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
