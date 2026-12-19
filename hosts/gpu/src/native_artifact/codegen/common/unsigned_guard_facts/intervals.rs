//! Bounded unsigned value queries at one CFG location. Facts describe the
//! actual SSA values and must dominate the use; no memory contents are assumed.
use super::*;
use cranelift_codegen::dominator_tree::DominatorTree;
use cranelift_codegen::flowgraph::ControlFlowGraph;

type Facts = BTreeMap<Value, Vec<(Block, u64)>>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Range {
    pub low: u64,
    pub high: u64,
}
impl Range {
    fn full() -> Self {
        Self {
            low: 0,
            high: u64::MAX,
        }
    }
    fn exact(value: u64) -> Self {
        Self {
            low: value,
            high: value,
        }
    }
    fn unsigned_extreme(self, other: Self, opcode: O) -> Option<Self> {
        match opcode {
            O::Umin => Some(Self {
                low: self.low.min(other.low),
                high: self.high.min(other.high),
            }),
            O::Umax => Some(Self {
                low: self.low.max(other.low),
                high: self.high.max(other.high),
            }),
            _ => None,
        }
    }
}

fn selected_extreme(f: &Function, arg: Value, a: Value, b: Value) -> Option<O> {
    let (comparison, left, right) = comparison(f, arg, true, 8)?;
    let matches = |operand: Operand, value| {
        let value = f.dfg.resolve_aliases(value);
        operand.value() == Some(value)
            || operand
                .constant(f)
                .is_some_and(|literal| constant(f, value) == Some(literal))
    };
    let comparison = if matches(left, a) && matches(right, b) {
        comparison
    } else if matches(left, b) && matches(right, a) {
        comparison.swap_args()
    } else {
        return None;
    };
    match comparison {
        IntCC::UnsignedLessThan | IntCC::UnsignedLessThanOrEqual => Some(O::Umin),
        IntCC::UnsignedGreaterThan | IntCC::UnsignedGreaterThanOrEqual => Some(O::Umax),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Query<'a> {
    pub function: &'a Function,
    pub cfg: &'a ControlFlowGraph,
    pub domtree: &'a DominatorTree,
    pub known: &'a BTreeMap<Value, u64>,
    pub upper: &'a Facts,
    pub lower: &'a Facts,
    pub at: Block,
    pub modular_addition: bool,
    pub extrema: bool,
}
impl Query<'_> {
    pub fn operand(&self, operand: Operand) -> Range {
        match operand {
            Operand::Constant(value) => Range::exact(value),
            Operand::Value(value) => {
                let mut steps = 128;
                self.value(value, 16, &mut steps)
            }
        }
    }

    fn value(&self, value: Value, depth: usize, steps: &mut usize) -> Range {
        let f = self.function;
        let value = f.dfg.resolve_aliases(value);
        let ty = f.dfg.value_type(value);
        if !ty.is_int() || ty.bits() > 64 {
            return Range::full();
        }
        let bits = ty.bits();
        let mask = if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        };
        let mut range = Range {
            low: 0,
            high: intrinsic_upper_bound(f, value, 1),
        };
        if let Some(D::UnaryImm {
            opcode: O::Iconst,
            imm,
        }) = definition(f, value)
        {
            range = Range::exact(imm.bits() as u64 & mask);
        } else if depth != 0 && *steps != 0 {
            *steps -= 1;
            if let Some(data) = definition(f, value) {
                let args = data.arguments(&f.dfg.value_lists);
                let mut get = |i: usize| self.value(args[i], depth - 1, steps);
                let inferred = match *data {
                    D::BinaryImm64 { opcode, arg, imm } => {
                        let a = self.value(arg, depth - 1, steps);
                        Self::binary(
                            opcode,
                            a,
                            Range::exact(imm.bits() as u64 & mask),
                            bits,
                            self.modular_addition,
                        )
                    }
                    D::Binary { opcode, .. } => {
                        let a = get(0);
                        let b = get(1);
                        self.extrema
                            .then(|| a.unsigned_extreme(b, opcode))
                            .flatten()
                            .or_else(|| Self::binary(opcode, a, b, bits, self.modular_addition))
                    }
                    D::Unary {
                        opcode: O::Uextend, ..
                    } => Some(get(0)),
                    D::Unary {
                        opcode: O::Ireduce, ..
                    } => {
                        let source = get(0);
                        (source.high <= mask).then_some(source)
                    }
                    D::Ternary {
                        opcode: O::Select, ..
                    } => {
                        let a = get(1);
                        let b = get(2);
                        let extreme = self
                            .extrema
                            .then(|| selected_extreme(f, args[0], args[1], args[2]))
                            .flatten();
                        extreme
                            .and_then(|opcode| a.unsigned_extreme(b, opcode))
                            .or(Some(Range {
                                low: a.low.min(b.low),
                                high: a.high.max(b.high),
                            }))
                    }
                    _ => None,
                };
                if let Some(inferred) = inferred {
                    range.low = range.low.max(inferred.low);
                    range.high = range.high.min(inferred.high);
                }
            } else if let ValueDef::Param(block, slot) = f.dfg.value_def(value)
                && let Some(inferred) = self.incoming(block, slot, depth - 1, steps)
            {
                range.low = range.low.max(inferred.low);
                range.high = range.high.min(inferred.high);
            }
        }
        if let Some(&high) = self.known.get(&value) {
            range.high = range.high.min(high);
        }
        for &(origin, high) in self.upper.get(&value).into_iter().flatten() {
            if self.domtree.block_dominates(origin, self.at) {
                range.high = range.high.min(high);
            }
        }
        for &(origin, low) in self.lower.get(&value).into_iter().flatten() {
            if self.domtree.block_dominates(origin, self.at) {
                range.low = range.low.max(low);
            }
        }
        // Contradictory facts can arise on an unreachable success edge.
        // Decline the query instead of using an empty interval as a proof.
        if range.low > range.high {
            Range::full()
        } else {
            range
        }
    }

    fn incoming(&self, block: Block, slot: usize, depth: usize, steps: &mut usize) -> Option<Range> {
        let f = self.function;
        if Some(block) == f.layout.entry_block() {
            return None;
        }
        let mut joined: Option<Range> = None;
        for predecessor in self.cfg.pred_iter(block) {
            if !self.domtree.is_reachable(predecessor.block) {
                continue;
            }
            // A predecessor's bound applies to its argument on that edge.
            // Union all incoming ranges before applying the result at the join.
            let query = Self {
                at: predecessor.block,
                ..*self
            };
            for call in f.dfg.insts[predecessor.inst]
                .branch_destination(&f.dfg.jump_tables, &f.dfg.exception_tables)
            {
                if call.block(&f.dfg.value_lists) != block {
                    continue;
                }
                *steps = steps.checked_sub(1)?;
                let argument = call.args(&f.dfg.value_lists).nth(slot)?.as_value()?;
                let range = query.value(argument, depth, steps);
                joined = Some(joined.map_or(range, |prior| Range {
                    low: prior.low.min(range.low),
                    high: prior.high.max(range.high),
                }));
                if joined == Some(Range::full()) {
                    return joined;
                }
            }
        }
        joined
    }

    fn binary(opcode: O, a: Range, b: Range, bits: u32, modular_addition: bool) -> Option<Range> {
        let mask = if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        };
        let cover = |v: u64| {
            if v == 0 {
                0
            } else {
                u64::MAX >> v.leading_zeros()
            }
        };
        let (low, high) = match opcode {
            O::Iadd | O::IaddImm if modular_addition => {
                // Both inputs are ranges of actual unsigned bit patterns. The
                // mathematical sum occupies [low, high]. Modulo reduction is
                // monotone precisely when that whole interval has one wrap
                // count. A split interval stays unknown. This includes the
                // subtraction form IaddImm(-k) after a dominating a>=k guard.
                let low = u128::from(a.low) + u128::from(b.low);
                let high = u128::from(a.high) + u128::from(b.high);
                if (low >> bits) != (high >> bits) {
                    return None;
                }
                ((low as u64) & mask, (high as u64) & mask)
            }
            O::Iadd | O::IaddImm => (a.low.checked_add(b.low)?, a.high.checked_add(b.high)?),
            O::Imul | O::ImulImm => (a.low.checked_mul(b.low)?, a.high.checked_mul(b.high)?),
            O::Umulhi => (
                ((u128::from(a.low) * u128::from(b.low)) >> bits) as u64,
                ((u128::from(a.high) * u128::from(b.high)) >> bits) as u64,
            ),
            O::Isub if a.low >= b.high => (a.low - b.high, a.high - b.low),
            O::Band | O::BandImm => (0, a.high.min(b.high)),
            O::Bor | O::BorImm | O::Bxor | O::BxorImm => (0, cover(a.high) | cover(b.high)),
            O::Udiv | O::UdivImm if b.low == b.high && b.low != 0 => {
                (a.low / b.low, a.high / b.low)
            }
            O::Urem | O::UremImm if b.low == b.high && b.low != 0 => (0, a.high.min(b.low - 1)),
            O::Ushr | O::UshrImm if b.low == b.high && b.low < u64::from(bits) => {
                (a.low >> b.low, a.high >> b.low)
            }
            O::Ishl | O::IshlImm if b.low == b.high && b.low < u64::from(bits) => {
                (0, (cover(a.high) << b.low) & mask)
            }
            _ => return None,
        };
        (high <= mask).then_some(Range { low, high })
    }
}

pub(super) fn decide(cond: IntCC, a: Range, b: Range) -> Option<bool> {
    let (yes, no) = match cond {
        IntCC::UnsignedLessThan => (a.high < b.low, a.low >= b.high),
        IntCC::UnsignedLessThanOrEqual => (a.high <= b.low, a.low > b.high),
        IntCC::UnsignedGreaterThan => (a.low > b.high, a.high <= b.low),
        IntCC::UnsignedGreaterThanOrEqual => (a.low >= b.high, a.high < b.low),
        IntCC::Equal => (a.low == a.high && a == b, a.high < b.low || b.high < a.low),
        IntCC::NotEqual => return decide(IntCC::Equal, a, b).map(|v| !v),
        _ => return None,
    };
    if yes {
        Some(true)
    } else if no {
        Some(false)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modular_sum_intervals_enclose_every_small_width_result_and_reject_split_wraps() {
        // Exhaust every pair of intervals over a four-bit domain. Smaller
        // domains exercise the same u128 carry proof used for all64bits.
        for low_a in 0..16 {
            for high_a in low_a..16 {
                for low_b in 0..16 {
                    for high_b in low_b..16 {
                        let a = Range {
                            low: low_a,
                            high: high_a,
                        };
                        let b = Range {
                            low: low_b,
                            high: high_b,
                        };
                        let got = Query::binary(O::Iadd, a, b, 4, true);
                        if (low_a + low_b) / 16 != (high_a + high_b) / 16 {
                            assert!(got.is_none());
                        } else {
                            let got = got.unwrap();
                            for x in low_a..=high_a {
                                for y in low_b..=high_b {
                                    let result = (x + y) & 15;
                                    assert!(got.low <= result && result <= got.high);
                                }
                            }
                        }
                    }
                }
            }
        }
        for bits in [8, 16, 32, 64] {
            let mask = if bits == 64 {
                u64::MAX
            } else {
                (1u64 << bits) - 1
            };
            for k in [1, 2, 3, 7] {
                let b = Range::exact(mask - k + 1);
                let a = Range { low: k, high: 127 };
                assert_eq!(
                    Query::binary(O::IaddImm, a, b, bits, true),
                    Some(Range {
                        low: 0,
                        high: 127 - k
                    })
                );
                assert_eq!(Query::binary(O::IaddImm, a, b, bits, false), None);
                assert_eq!(
                    Query::binary(O::IaddImm, Range { low: 0, high: 127 }, b, bits, true),
                    None
                );
            }
        }
    }
}
