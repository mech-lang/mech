//! Facts about values on the successful continuation of a linear operation.
//! A full interval represents unknown data. No proof can remove a producer.
use super::{Arg, Body, Result, Step, range::ADJACENT_POSITION_LIMIT};
use crate::native_artifact::program::thin::{LoopArg, RangeResult, WordRange};
use cranelift_codegen::ir::{InstBuilder, Value};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp;

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub(super) low: u64,
    pub(super) high: u64,
}

impl Bounds {
    pub(super) const FULL: Self = Self {
        low: 0,
        high: u64::MAX,
    };

    pub(super) fn of(argument: Arg, words: &[Self]) -> Self {
        match argument {
            Arg::Literal(n) => Self { low: n, high: n },
            Arg::Register(index) => words[index],
        }
    }

    fn arithmetic(self, op: NativeScalarOp, right: Self) -> Option<Self> {
        match op {
            NativeScalarOp::U64Add => {
                let high = self.high.checked_add(right.high)?;
                Some(Self {
                    low: self.low + right.low,
                    high,
                })
            }
            NativeScalarOp::U64Sub if self.low >= right.high => Some(Self {
                low: self.low - right.high,
                high: self.high - right.low,
            }),
            NativeScalarOp::U64Mul => {
                let high = self.high.checked_mul(right.high)?;
                Some(Self {
                    low: self.low * right.low,
                    high,
                })
            }
            _ => None,
        }
    }

    // Both the vector projection and the joined-line fallback guard extent.
    // The seed contributes one mapped byte but no adjacent comparison.
    pub(super) const ADJACENT: [Self; 3] = [
        Self {
            low: 1,
            high: ADJACENT_POSITION_LIMIT,
        },
        Self {
            low: 0,
            high: ADJACENT_POSITION_LIMIT - 1,
        },
        Self {
            low: 0,
            high: u8::MAX as u64,
        },
    ];

    pub(super) fn ordinal(range: &WordRange, words: &[Self]) -> Self {
        let low = Self::of(range.first, words).low;
        let high = Self::of(range.last, words).high;
        let high = high.saturating_sub(u64::from(!range.inclusive));
        if high < low {
            Self::FULL
        } else {
            Self { low, high }
        }
    }

    pub(super) fn result(step: &Step, prior: &[Step], words: &[Self]) -> Self {
        match *step {
            Step::Alias(arg) => Self::of(arg, words),
            Step::AdjacentCount { .. } => Self::ADJACENT[1],
            Step::LoadWord {
                slice: Arg::Register(i),
                byte_offset: offset @ (0 | 8 | 16),
            } if matches!(prior[i], Step::MappedAdjacent { .. }) => {
                Self::ADJACENT[(offset / 8) as usize]
            }
            Step::SelectedFirst(Arg::Register(i)) => {
                // Selection has already checked nonemptiness. An arbitrary
                // yield expression need not be in the generator's domain.
                if let Step::FilterRange(range) = &prior[i]
                    && range.result == RangeResult::First
                    && matches!(range.yielded, LoopArg::Ordinal)
                {
                    return Self::ordinal(range, words);
                }
                Self::FULL
            }
            _ => Self::FULL,
        }
    }

    pub(super) fn proven(
        b: &mut FunctionBuilder<'_>,
        op: NativeScalarOp,
        (a, x): (Value, Self),
        (c, y): (Value, Self),
    ) -> Option<(Value, Self)> {
        let interval = x.arithmetic(op, y)?;
        let word = match op {
            NativeScalarOp::U64Add => b.ins().iadd(a, c),
            NativeScalarOp::U64Sub => b.ins().isub(a, c),
            NativeScalarOp::U64Mul => b.ins().imul(a, c),
            _ => return None,
        };
        Some((word, interval))
    }
}

impl Body<'_, '_> {
    pub(super) fn word_arithmetic(
        &mut self,
        op: NativeScalarOp,
        left: Arg,
        right: Arg,
        words: &[Bounds],
    ) -> Result<(Value, Bounds)> {
        let a = (self.arg(left), Bounds::of(left, words));
        let c = (self.arg(right), Bounds::of(right, words));
        if let Some(result) = Bounds::proven(&mut self.b, op, a, c) {
            Ok(result)
        } else {
            Ok((self.step(&Step::Arithmetic(op, left, right))?, Bounds::FULL))
        }
    }
}
