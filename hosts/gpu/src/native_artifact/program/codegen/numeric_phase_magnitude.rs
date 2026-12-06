//! A checked magnitude invariant shared by a closed private map phase.
use crate::native_artifact::program::prepare::numeric_maps::dots::{CellProgram, CellValue};
use crate::native_artifact::program::prepare::readonly_numeric::{Operation, Proof};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarOp};
use std::collections::BTreeSet;

const ENTRY_EXPONENT: u32 = 512;
const FINITE_EXPONENT: u32 = 1023;
const LIMIT_BITS: u64 = ((FINITE_EXPONENT + ENTRY_EXPONENT) as u64) << 52;
const LIMIT: f64 = f64::from_bits(LIMIT_BITS);

pub(super) fn closed_maps(plan: &Plan, proof: &Proof, staged: &BTreeSet<usize>) -> bool {
    let mut maps = 0;
    for (_, action) in &proof.actions {
        match action {
            Operation::Map { replacement } => {
                if !staged.contains(&replacement.target)
                    || !replacement
                        .arrays
                        .iter()
                        .all(|array| staged.contains(array))
                    || replacement.source.region.rectangle.is_some()
                {
                    return false;
                }
                let Some(cells) = CellProgram::derive(plan, &replacement.source.region) else {
                    return false;
                };
                if !cells
                    .paths
                    .iter()
                    .all(|path| bounded(&path.values, path.result))
                {
                    return false;
                }
                maps += 1;
            }
            Operation::Write { .. }
            | Operation::CellWrite { .. }
            | Operation::Append { .. }
            | Operation::AppendLeBytes { .. } => return false,
            _ => {}
        }
    }
    maps != 0
}

fn bounded(nodes: &[CellValue], result: usize) -> bool {
    use NativeScalarOp::{F64Add, F64Mul, F64Neg, F64Sub};
    let mut magnitudes = Vec::<f64>::new();
    for node in nodes {
        let length = match *node {
            CellValue::Constant(bits) => f64::from_bits(bits).abs(),
            CellValue::Read(_) => LIMIT,
            CellValue::Unary(F64Neg, operand) => magnitudes[operand],
            CellValue::Binary(F64Add | F64Sub, [a, b]) => (magnitudes[a] + magnitudes[b]).next_up(),
            CellValue::Binary(F64Mul, [a, b]) => (magnitudes[a] * magnitudes[b]).next_up(),
            CellValue::CompareSelect { arms: [a, b], .. } => magnitudes[a].max(magnitudes[b]),
            _ => return false,
        };
        // Each bound rounds outward and covers the full source expression,
        // including checked computations whose result is otherwise unused.
        if !length.is_finite() {
            return false;
        }
        magnitudes.push(length);
    }
    magnitudes[result] <= LIMIT
}

#[derive(Clone, Copy)]
struct CellBound {
    reads_bank: bool,
    exponent: u32,
}

/// Bound each reached F64 operation by a power of two. For a bank read
/// bounded by 2^input, a varying expression is bounded by 2^(input +
/// exponent). A constant expression has no input exponent.
fn rectangular_growth(nodes: &[CellValue]) -> Option<u32> {
    use NativeScalarOp::{F64Add, F64Mul, F64Neg, F64Sub};
    let mut bounds = Vec::<CellBound>::new();
    let mut maximum = 0;
    for node in nodes {
        let bound = match *node {
            CellValue::Constant(bits) => {
                let absolute = f64::from_bits(bits).abs();
                if !absolute.is_finite() {
                    return None;
                }
                let bits = absolute.to_bits();
                let exponent = if absolute <= 1.0 {
                    0
                } else {
                    ((bits >> 52) as u32 - 1023)
                        + u32::from(bits & ((1u64 << 52) - 1) != 0)
                };
                CellBound { reads_bank: false, exponent }
            }
            CellValue::Read(_) => CellBound { reads_bank: true, exponent: 0 },
            CellValue::Unary(F64Neg, from) => bounds[from],
            CellValue::Binary(F64Add | F64Sub, [a, b]) => CellBound {
                reads_bank: bounds[a].reads_bank || bounds[b].reads_bank,
                exponent: bounds[a].exponent.max(bounds[b].exponent).checked_add(1)?,
            },
            CellValue::Binary(F64Mul, [a, b]) => {
                if bounds[a].reads_bank && bounds[b].reads_bank {
                    return None;
                }
                CellBound {
                    reads_bank: bounds[a].reads_bank || bounds[b].reads_bank,
                    exponent: bounds[a].exponent.checked_add(bounds[b].exponent)?,
                }
            }
            CellValue::CompareSelect { arms: [a, b], .. } => CellBound {
                reads_bank: bounds[a].reads_bank || bounds[b].reads_bank,
                exponent: bounds[a].exponent.max(bounds[b].exponent),
            },
            _ => return None,
        };
        maximum = maximum.max(bound.exponent);
        bounds.push(bound);
    }
    Some(maximum)
}

/// Each map can grow the current shared exponent by at most the
/// maximum of its cell bounds. A representable power-of-two bound is also
/// an upper bound after rounding. Retain the checks once this window ends.
pub(super) fn rectangular_budget(
    plan: &Plan,
    proof: &Proof,
    staged: &BTreeSet<usize>,
    captures: &BTreeSet<usize>,
) -> Option<u64> {
    let mut maximum = None::<u32>;
    for (_, action) in &proof.actions {
        match action {
            Operation::Map { replacement } => {
                if !staged.contains(&replacement.target)
                    || !replacement.arrays.iter().all(|array| {
                        staged.contains(array) || captures.contains(array)
                    })
                    || replacement.source.region.rectangle.is_none()
                {
                    return None;
                }
                let cells = CellProgram::derive(plan, &replacement.source.region)?;
                for path in &cells.paths {
                    let growth = rectangular_growth(&path.values)?;
                    maximum = Some(maximum.map_or(growth, |before| before.max(growth)));
                }
            }
            Operation::Frame | Operation::Aggregate | Operation::ArrayCopy | Operation::Fallback => {}
            _ => return None,
        }
    }
    let steps = (FINITE_EXPONENT - ENTRY_EXPONENT) / maximum?.max(1);
    // A full input scan only pays for a sequence of admitted maps.
    (steps >= 2).then_some(u64::from(steps))
}

#[derive(Clone, Copy)]
pub(super) struct FiniteMaps {
    remaining: Variable,
    pub steps: u64,
}

impl FiniteMaps {
    pub(super) fn at_entry(
        b: &mut FunctionBuilder<'_>,
        banks: &[(Value, u64)],
        steps: u64,
        capture_guard: Option<Value>,
    ) -> Self {
        let admitted = if let Some(guard) = capture_guard {
            let scan = b.create_block();
            let ready = b.create_block();
            let admitted = b.append_block_param(ready, types::I8);
            let declined = b.ins().iconst(types::I8, 0);
            b.ins().brif(guard, scan, &[], ready, &[declined.into()]);
            b.switch_to_block(scan);
            let finite = admit(b, banks);
            b.ins().jump(ready, &[finite.into()]);
            b.switch_to_block(ready);
            admitted
        } else {
            admit(b, banks)
        };
        let amount = b.ins().iconst(types::I64, steps as i64);
        let zero = b.ins().iconst(types::I64, 0);
        let initial = b.ins().select(admitted, amount, zero);
        let remaining = b.declare_var(types::I64);
        b.def_var(remaining, initial);
        Self { remaining, steps }
    }

    pub(super) fn visit(self, b: &mut FunctionBuilder<'_>) -> Value {
        let before = b.use_var(self.remaining);
        let active = b.ins().icmp_imm(IntCC::NotEqual, before, 0);
        let decrement = b.ins().uextend(types::I64, active);
        let after = b.ins().isub(before, decrement);
        b.def_var(self.remaining, after);
        active
    }
}

/// Banks are fully initialized loans whose complete fixed spans have been
/// admitted before calling the private phase. Check their raw magnitudes
/// once before admitting the invariant for every subsequent iteration.
pub(super) fn admit(b: &mut FunctionBuilder<'_>, banks: &[(Value, u64)]) -> Value {
    let scalar_mask = b.ins().iconst(types::I64, i64::MAX);
    let scalar_limit = b.ins().iconst(types::I64, LIMIT_BITS as i64);
    let packed_mask = b.ins().splat(types::I64X2, scalar_mask);
    let packed_limit = b.ins().splat(types::I64X2, scalar_limit);
    let zero = b.ins().iconst(types::I64, 0);
    let mut exceeded = b.ins().splat(types::I64X2, zero);
    let mut scalar = b.ins().iconst(types::I8, 0);
    for &(base, count) in banks {
        if count >= 2 {
            let pairs = b.ins().iconst(types::I64, (count / 2) as i64);
            let chunks = b.create_block();
            let done = b.create_block();
            let cursor = b.append_block_param(chunks, types::I64);
            let remaining = b.append_block_param(chunks, types::I64);
            let previous = b.append_block_param(chunks, types::I64X2);
            let incoming = exceeded;
            exceeded = b.append_block_param(done, types::I64X2);
            b.ins()
                .jump(chunks, &[base.into(), pairs.into(), incoming.into()]);
            b.switch_to_block(chunks);
            let bits = b.ins().load(types::I64X2, MemFlags::new(), cursor, 0);
            let magnitude = b.ins().band(bits, packed_mask);
            let large = b
                .ins()
                .icmp(IntCC::UnsignedGreaterThan, magnitude, packed_limit);
            let found = b.ins().bor(previous, large);
            let next = b.ins().iadd_imm(cursor, 16);
            let fewer = b.ins().iadd_imm(remaining, -1);
            b.ins().brif(
                fewer,
                chunks,
                &[next.into(), fewer.into(), found.into()],
                done,
                &[found.into()],
            );
            b.switch_to_block(done);
        }
        if count % 2 != 0 {
            let last = b
                .ins()
                .load(types::I64, MemFlags::new(), base, ((count - 1) * 8) as i32);
            let magnitude = b.ins().band(last, scalar_mask);
            let large = b
                .ins()
                .icmp(IntCC::UnsignedGreaterThan, magnitude, scalar_limit);
            scalar = b.ins().bor(scalar, large);
        }
    }
    let any = b.ins().vany_true(exceeded);
    let bad = b.ins().bor(any, scalar);
    b.ins().icmp_imm(IntCC::Equal, bad, 0)
}
