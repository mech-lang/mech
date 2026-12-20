//! Pack independent cursor pairs into 128-bit lanes on AArch64. The existing
//! batch proof excludes side effects, traps, and cross-lane data dependencies.
//! Nonselected branch errors are masked. Any selected error transfers control
//! to the same ordered scalar replay as the interleaved scalar emitter.
use super::super::super::numeric_bounds::Scale;
use super::super::{ValueData, backend};
use super::{
    Action, ArithmeticArm, Batch, Field, Flow, Id, IntCC, LANES, Op, Result, S, Scalar, Step,
    Value, Variable, types,
};
use cranelift_codegen::ir::InstBuilder;

struct Pair {
    slots: Vec<Option<Value>>,
    zero: Value,
}

impl Pair {
    fn new(f: &mut Flow<'_, '_, '_>) -> Self {
        let zero = f.iconst(0);
        let zero = f.body.b.ins().splat(types::I64X2, zero);
        Self {
            slots: vec![None; f.plan.values().len()],
            zero,
        }
    }

    fn bind(&mut self, id: Id, value: Value) {
        self.slots[id.get() as usize] = Some(value);
    }

    fn get(&self, f: &mut Flow<'_, '_, '_>, id: Id) -> Result<Value> {
        if let Some(val) = self.slots[id.get() as usize] {
            return Ok(val);
        }
        // Values outside the loop are shared. Batches already exclude varying
        // captures through an intermediate of the outer generator.
        let lane = f.scalar_lane(id)?;
        let ty = if f.body.b.func.dfg.value_type(lane) == types::F64 {
            types::F64X2
        } else {
            types::I64X2
        };
        let v = f.body.b.ins().splat(ty, lane);
        Ok(if *f.schema(id).body() == S::Bool {
            f.body.b.ins().icmp(IntCC::NotEqual, v, self.zero)
        } else {
            v
        })
    }

    fn scalar(&mut self, f: &mut Flow<'_, '_, '_>, at: u32) -> Result<Value> {
        use Op::*;
        let Action::Scalar(Scalar::Primitive {
            op,
            operands,
            output,
        }) = f.plan.blocks()[at as usize].action()
        else {
            return Err(backend("inconsistent packed cursor plan"));
        };
        let x = self.get(f, operands[0])?;
        let y = if operands.len() == 2 {
            self.get(f, operands[1])?
        } else {
            self.zero
        };
        // The common batch proof requires bounded products and float-to-word
        // conversions. Only additions/subtractions inside an arm may wrap.
        let mut failed = self.zero;
        let value = match op {
            U64ToF64 => f.body.b.ins().fcvt_from_uint(types::F64X2, x),
            F64ToU64 => f.body.b.ins().fcvt_to_uint_sat(types::I64X2, x),
            F64Sqrt => f.body.b.ins().sqrt(x),
            F64Mul => f.body.b.ins().fmul(x, y),
            F64Add => f.body.b.ins().fadd(x, y),
            F64Sub => f.body.b.ins().fsub(x, y),
            U64Mul => {
                if let Some((side, scale)) = f.scalar_proofs[at as usize].scale {
                    let (factor, value) = if side == 0 { (x, y) } else { (y, x) };
                    match scale {
                        Scale::Shift(0) => value,
                        Scale::Shift(bits) => f.body.b.ins().ishl_imm(value, i64::from(bits)),
                        Scale::Bit => {
                            // Unsigned zero or one expands to all-zero or all-one bits.
                            let mask = f.body.b.ins().ineg(factor);
                            f.body.b.ins().band(value, mask)
                        }
                    }
                } else {
                    f.body.b.ins().imul(x, y)
                }
            }
            U64Add => {
                let sum = f.body.b.ins().iadd(x, y);
                if !f.scalar_proofs[at as usize].arithmetic {
                    failed = f.body.b.ins().icmp(IntCC::UnsignedLessThan, sum, x);
                }
                sum
            }
            U64Sub => {
                if !f.scalar_proofs[at as usize].arithmetic {
                    failed = f.body.b.ins().icmp(IntCC::UnsignedLessThan, x, y);
                }
                f.body.b.ins().isub(x, y)
            }
            U64Div | U64Rem => {
                let Some(ValueData::U64(d)) = f.constant(operands[1]) else {
                    return Err(backend("inconsistent packed cursor plan"));
                };
                let divisor = *d;
                if *op == U64Div {
                    f.body
                        .b
                        .ins()
                        .ushr_imm(x, i64::from(divisor.trailing_zeros()))
                } else {
                    let mask = f.iconst(divisor - 1);
                    let mask = f.body.b.ins().splat(types::I64X2, mask);
                    f.body.b.ins().band(x, mask)
                }
            }
            U64Eq => f.body.b.ins().icmp(IntCC::Equal, x, y),
            U64Ne => f.body.b.ins().icmp(IntCC::NotEqual, x, y),
            U64Lt => f.body.b.ins().icmp(IntCC::UnsignedLessThan, x, y),
            U64Le => f.body.b.ins().icmp(IntCC::UnsignedLessThanOrEqual, x, y),
            U64Gt => f.body.b.ins().icmp(IntCC::UnsignedGreaterThan, x, y),
            U64Ge => f.body.b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, x, y),
            BoolAnd => f.body.b.ins().band(x, y),
            BoolOr => f.body.b.ins().bor(x, y),
            _ => return Err(backend("unsupported packed cursor operation")),
        };
        self.bind(*output, value);
        Ok(failed)
    }

    fn arm(&mut self, f: &mut Flow<'_, '_, '_>, arm: &ArithmeticArm) -> Result<(Value, Value)> {
        let mut failed = self.zero;
        let (ops, result) = arm.expression();
        for &at in ops {
            let err = self.scalar(f, at)?;
            failed = f.body.b.ins().bor(failed, err);
        }
        Ok((self.get(f, result)?, failed))
    }
}

impl Batch {
    // Variable divisors and other architectures keep the scalar emitter.
    // Arm expressions only admit add/subtract and proven multiplication.
    pub(super) fn supports_pairs(&self, f: &Flow<'_, '_, '_>) -> bool {
        cfg!(target_arch = "aarch64") && LANES.is_multiple_of(2) && self.steps.iter().all(|step| {
            let Step::Scalar(at)=step else {return true};
            match f.plan.blocks()[*at as usize].action() {
                Action::Scalar(Scalar::Primitive { op:Op::U64Div|Op::U64Rem, operands,.. }) =>
                    matches!(f.constant(operands[1]), Some(ValueData::U64(d)) if d.is_power_of_two()),
                _ => true
            }
        })
    }

    pub(super) fn paired(
        &self,
        f: &mut Flow<'_, '_, '_>,
        states: &[(Variable, Vec<Value>)],
    ) -> Result<(Value, Value, Vec<Value>)> {
        let mut pack = Pair::new(f);
        let mut failed = pack.zero;
        let mut done = f.body.b.ins().bnot(pack.zero);
        let mut indices = Vec::with_capacity(LANES);
        for pair in states.chunks_exact(2) {
            pack.slots.fill(None);
            let mut fields = Vec::with_capacity(self.inputs.len());
            for j in 0..self.inputs.len() {
                let mut field = |lane: usize| {
                    if j == self.varying {
                        f.body.b.use_var(pair[lane].0)
                    } else {
                        pair[lane].1[j]
                    }
                };
                let (a, b) = (field(0), field(1));
                let value = f.body.b.ins().splat(types::I64X2, a);
                fields.push(if a == b {
                    value
                } else {
                    f.body.b.ins().insertlane(value, b, 1)
                });
            }
            for step in &self.steps {
                match step {
                    Step::Scalar(site) => match f.plan.blocks()[*site as usize].action() {
                        Action::Structural { path, output, .. } => {
                            let [Field::TupleItem { ordinal }] = path.as_ref() else {
                                return Err(backend("inconsistent packed cursor plan"));
                            };
                            pack.bind(*output, fields[*ordinal as usize]);
                        }
                        _ => {
                            let error = pack.scalar(f, *site)?;
                            failed = f.body.b.ins().bor(failed, error);
                        }
                    },
                    Step::Select(c, a, b) => {
                        let cond = pack.get(f, *c)?;
                        let (x, left) = pack.arm(f, a)?;
                        let (y, right) = pack.arm(f, b)?;
                        let bad = f.body.b.ins().bitselect(cond, left, right);
                        failed = f.body.b.ins().bor(failed, bad);
                        pack.bind(a.output, f.body.b.ins().bitselect(cond, x, y));
                    }
                }
            }
            let stop = pack.get(f, self.stop)?;
            let stop = if self.on_true {
                stop
            } else {
                f.body.b.ins().bnot(stop)
            };
            let next = pack.get(f, self.advance)?;
            let held = f.body.b.ins().bitselect(stop, fields[self.varying], next);
            let finished = if let Some(slot) = self.cutoff {
                f.body
                    .b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, held, fields[slot])
            } else {
                stop
            };
            done = f.body.b.ins().band(done, finished);
            for (lane, (cursor, _)) in pair.iter().enumerate() {
                let word = f.body.b.ins().extractlane(held, lane as u8);
                f.body.b.def_var(*cursor, word);
                indices.push(word);
            }
        }
        Ok((
            f.body.b.ins().vall_true(done),
            f.body.b.ins().vany_true(failed),
            indices,
        ))
    }
}
