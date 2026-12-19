//! Prove a binary64 product exact before combining it with its consuming sum.
//!
//! A normal nonzero seed of magnitude at least 2^-E is a multiple of
//! 2^(-E-52). Either signed zero is also a multiple. Rounded addition and
//! subtraction preserve this lattice: if the local spacing exceeds the
//! lattice spacing it is a coarser power of two, otherwise the exact sum
//! is representable. Multiplication by 2^k shifts the lattice by k.
//! Bound both ends of the exponent range, including *every* intermediate.
//! No rounding point may be removed after either bound expires.
use super::{CellValue, ENTRY_EXPONENT, FINITE_EXPONENT, NativeScalarOp, Operation, Plan, Proof};
use NativeScalarOp::{F64Add, F64Mul, F64Neg, F64Sub};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::{FunctionBuilder, Variable};
use std::collections::BTreeMap;

const LOW: u64 = ((FINITE_EXPONENT - ENTRY_EXPONENT) as u64) << 52;
const HIGH: u64 = ((FINITE_EXPONENT + ENTRY_EXPONENT) as u64) << 52;

fn power(node: &CellValue) -> Option<i32> {
    let CellValue::Constant(bits) = *node else {
        return None;
    };
    let exponent = (bits >> 52) & 0x7ff;
    (bits & ((1 << 52) - 1) == 0 && (1..0x7ff).contains(&exponent))
        .then_some(exponent as i32 - 1023)
}

fn scale(nodes: &[CellValue], a: usize, b: usize) -> Option<(i32, usize)> {
    power(&nodes[a])
        .map(|k| (k, b))
        .or_else(|| power(&nodes[b]).map(|k| (k, a)))
}

fn contract(nodes: &[CellValue], node: &CellValue) -> Option<[usize; 3]> {
    let CellValue::Binary(F64Add, [a, b]) = *node else {
        return None;
    };
    [(b, a), (a, b)].into_iter().find_map(|(product, addend)| {
        let CellValue::Binary(F64Mul, [x, y]) = nodes[product] else {
            return None;
        };
        // Keep cheap shared doublings as additions.
        (scale(nodes, x, y)?.0 < 0).then_some([x, y, addend])
    })
}

/// Count the maximum number of low-order bits any path can extend below
/// the current bank lattice. Charge the deepest intermediate, not just
/// the output. Only exact constant powers of two may scale a varying value.
fn precision_loss(nodes: &[CellValue]) -> Option<u32> {
    let mut losses = Vec::<u32>::with_capacity(nodes.len());
    for node in nodes {
        let loss = match *node {
            CellValue::Read(_) => 0,
            CellValue::Constant(bits) => {
                let mag = bits & (u64::MAX >> 1);
                if mag != 0 && !(LOW..HIGH).contains(&mag) {
                    return None;
                }
                0
            }
            CellValue::Unary(F64Neg, from) => losses[from],
            CellValue::Binary(F64Add | F64Sub, [a, b]) => losses[a].max(losses[b]),
            CellValue::Binary(F64Mul, [a, b]) => {
                let (power, input) = scale(nodes, a, b)?;
                losses[input].checked_add((-power).max(0) as u32)?
            }
            _ => return None,
        };
        losses.push(loss);
    }
    losses.into_iter().max()
}

/// Only the rounded *result* becomes an input to another writer. Charge
/// the larger unscaled intermediate bound on each reached map, but do not
/// carry a temporary exponent increase into every subsequent iteration.
fn stored_growth(nodes: &[CellValue], result: usize) -> Option<u32> {
    let mut exponents = Vec::<i32>::with_capacity(nodes.len());
    for node in nodes {
        let increase = match *node {
            // Seed and literal magnitudes are both inside the admitted
            // interval. A power-of-two scale has its own signed exponent.
            CellValue::Read(_) | CellValue::Constant(_) => 0,
            CellValue::Unary(F64Neg, from) => exponents[from],
            CellValue::Binary(F64Add | F64Sub, [a, b]) => {
                exponents[a].max(exponents[b]).checked_add(1)?
            }
            CellValue::Binary(F64Mul, [a, b]) => {
                let (power, input) = scale(nodes, a, b)?;
                exponents[input].checked_add(power)?
            }
            _ => return None,
        };
        exponents.push(increase);
    }
    Some((*exponents.get(result)?).max(0) as u32)
}

fn budget(plan: &Plan, proof: &Proof) -> Option<u64> {
    let (mut growth, mut stored, mut loss) = (0, 0, 0);
    let mut useful = false;
    for (_, action) in &proof.actions {
        match action {
            Operation::Map { replacement } => {
                let (_, grid) = super::super::numeric_phase_maps::fixed_grid(plan, replacement)?;
                for window in &grid.windows {
                    let nodes = &window.path.values;
                    growth = growth.max(super::rectangular_growth(nodes)?);
                    loss = loss.max(precision_loss(nodes)?);
                    stored = stored.max(stored_growth(nodes, window.path.result)?);
                    useful |= nodes.iter().any(|node| contract(nodes, node).is_some());
                }
            }
            Operation::Frame | Operation::Aggregate | Operation::ArrayCopy => {}
            _ => return None,
        }
    }
    // 2^-1074 is the least binary64 quantum, 2^1023 is finite.
    let headroom = (FINITE_EXPONENT - ENTRY_EXPONENT).checked_sub(growth)?;
    let writes = headroom.checked_div(stored).map_or(u32::MAX, |n| n + 1);
    let limit = writes.min((1074 - 52 - ENTRY_EXPONENT) / loss.max(1));
    (useful && limit >= 2).then_some(u64::from(limit))
}

/// Constructed only for fully initialized, private map banks with direct
/// fixed windows. Selector misses leave the phase before any generic write.
pub(in crate::native_artifact::program::codegen) struct ExactScales {
    remaining: Variable,
    steps: u64,
    banks: Vec<(Value, u64)>,
}

impl ExactScales {
    pub(in crate::native_artifact::program::codegen) fn start(
        b: &mut FunctionBuilder<'_>,
        plan: &Plan,
        proof: &Proof,
        banks: impl FnOnce(&mut FunctionBuilder<'_>) -> Vec<(Value, u64)>,
    ) -> Option<Self> {
        if !cfg!(target_arch = "aarch64") {
            return None;
        }
        let steps = budget(plan, proof)?;
        let remaining = b.declare_var(types::I64);
        let expired = b.ins().iconst(types::I64, 0);
        b.def_var(remaining, expired);
        Some(Self {
            remaining,
            steps,
            banks: banks(b),
        })
    }

    /// A failed range check keeps the remaining maps on their original
    /// checked code. Scans and renewals execute inside the numerical entry.
    pub(in crate::native_artifact::program::codegen) fn visit(
        &self,
        b: &mut FunctionBuilder<'_>,
    ) -> Value {
        let count = b.use_var(self.remaining);
        let refresh = b.create_block();
        let ready = b.create_block();
        let current = b.append_block_param(ready, types::I64);
        b.ins().brif(count, ready, &[count.into()], refresh, &[]);
        b.switch_to_block(refresh);
        let ok = admit(b, &self.banks);
        let steps = b.ins().iconst(types::I64, self.steps as i64);
        let failed = b.ins().iconst(types::I64, -1);
        let grant = b.ins().select(ok, steps, failed);
        b.ins().jump(ready, &[grant.into()]);
        b.switch_to_block(ready);
        let active = b.ins().icmp_imm(IntCC::SignedGreaterThan, current, 0);
        let used = b.ins().uextend(types::I64, active);
        let next = b.ins().isub(current, used);
        b.def_var(self.remaining, next);
        active
    }

    /// A common positive scale may stay outside a subtree of ordered sums.
    /// rectangular_growth already charged *zero* exponent reduction for
    /// every fractional coefficient, so the unscaled sums cannot overflow.
    /// Both scaled inputs share a lattice no finer than 2^-1074. If their
    /// sum is subnormal it is exact. Otherwise a binary shift translates
    /// rounding bins and preserves ties and their even significands. Each
    /// addition therefore rounds as before, including the sign of zero.
    pub(in crate::native_artifact::program::codegen) fn lower(
        &self,
        b: &mut FunctionBuilder<'_>,
        nodes: &[CellValue],
        at: usize,
        pending: &mut BTreeMap<usize, (u64, Value, Value)>,
        value: impl Fn(usize) -> Value,
    ) -> Option<Value> {
        let node = &nodes[at];
        if let CellValue::Binary(F64Mul, [a, c]) = *node {
            for (k, x) in [(a, c), (c, a)] {
                if let CellValue::Constant(bits) = nodes[k]
                    && bits < 1.0f64.to_bits()
                    && power(&nodes[k]).is_some()
                {
                    pending.insert(at, (bits, value(k), value(x)));
                    break;
                }
            }
        }
        if let CellValue::Binary(F64Add, [a, c]) = *node {
            let left = pending.get(&a).copied();
            let right = pending.get(&c).copied();
            if let (Some((x, k, l)), Some((y, _, r))) = (left, right)
                && x == y
            {
                let sum = b.ins().fadd(l, r);
                pending.insert(at, (x, k, sum));
                // Keep the ordinary value for escaping or unrelated uses.
                return Some(b.ins().fmul(k, sum));
            }
            for (term, other) in [(right, a), (left, c)] {
                if let Some((_, k, x)) = term {
                    return Some(b.ins().fma(k, x, value(other)));
                }
            }
        }
        let [x, y, z] = contract(nodes, node)?;
        Some(b.ins().fma(value(x), value(y), value(z)))
    }
}

fn admit(b: &mut FunctionBuilder<'_>, banks: &[(Value, u64)]) -> Value {
    let splat = |b: &mut FunctionBuilder<'_>, word: u64| {
        let value = b.ins().iconst(types::I64, word as i64);
        b.ins().splat(types::I64X2, value)
    };
    let mask = splat(b, i64::MAX as u64);
    let low = splat(b, LOW);
    let span = splat(b, HIGH - LOW);
    let zero = splat(b, 0);
    let mut failed = zero;
    for &(base, cells) in banks {
        let invalid = |b: &mut FunctionBuilder<'_>, words| {
            let magnitude = b.ins().band(words, mask);
            let index = b.ins().isub(magnitude, low);
            let outside = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, index, span);
            let nonzero = b.ins().icmp(IntCC::NotEqual, magnitude, zero);
            b.ins().band(outside, nonzero)
        };
        if cells >= 2 {
            let body = b.create_block();
            let done = b.create_block();
            let ptr = b.append_block_param(body, types::I64);
            let before = b.append_block_param(body, types::I64X2);
            let combined = b.append_block_param(done, types::I64X2);
            let end = b.ins().iadd_imm(base, ((cells & !1) * 8) as i64);
            b.ins().jump(body, &[base.into(), failed.into()]);
            b.switch_to_block(body);
            let pair = b.ins().load(types::I64X2, MemFlags::new(), ptr, 0);
            let bad = invalid(b, pair);
            let after = b.ins().bor(before, bad);
            let next = b.ins().iadd_imm(ptr, 16);
            let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
            b.ins().brif(
                more,
                body,
                &[next.into(), after.into()],
                done,
                &[after.into()],
            );
            b.switch_to_block(done);
            failed = combined;
        }
        if cells % 2 != 0 {
            let last = b.ins().iadd_imm(base, ((cells - 1) * 8) as i64);
            let word = b.ins().load(types::I64, MemFlags::new(), last, 0);
            let pair = b.ins().splat(types::I64X2, word);
            let bad = invalid(b, pair);
            failed = b.ins().bor(failed, bad);
        }
    }
    let any = b.ins().vany_true(failed);
    b.ins().icmp_imm(IntCC::Equal, any, 0)
}
