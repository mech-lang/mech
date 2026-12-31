//! A checked magnitude invariant shared by a closed private map phase.
use crate::native_artifact::program::prepare::numeric_maps::dots::{CellProgram, CellValue};
use crate::native_artifact::program::prepare::readonly_numeric::{Operation, Proof};
use cranelift_codegen::ir::{
    ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarOp};
use std::collections::BTreeSet;

#[path = "numeric_exact_scales.rs"]
mod exact;
pub(super) use exact::ExactScales;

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
                    ((bits >> 52) as u32 - 1023) + u32::from(bits & ((1u64 << 52) - 1) != 0)
                };
                CellBound {
                    reads_bank: false,
                    exponent,
                }
            }
            CellValue::Read(_) => CellBound {
                reads_bank: true,
                exponent: 0,
            },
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
    direct_only: bool,
) -> Option<u64> {
    let mut maximum = None::<u32>;
    for (_, action) in &proof.actions {
        match action {
            Operation::Map { replacement } => {
                if !staged.contains(&replacement.target)
                    || !replacement
                        .arrays
                        .iter()
                        .all(|array| staged.contains(array) || captures.contains(array))
                    || replacement.source.region.rectangle.is_none()
                {
                    return None;
                }
                if let Some(cells) = CellProgram::derive(plan, &replacement.source.region) {
                    for path in &cells.paths {
                        let growth = rectangular_growth(&path.values)?;
                        maximum = Some(maximum.map_or(growth, |before| before.max(growth)));
                    }
                } else if direct_only {
                    // Every selector mismatch in this mode exits the phase
                    // before mutation, so a path from an unrestricted map
                    // cannot invalidate this induction. Identity cells add
                    // no growth. Check every other reached expression.
                    let (_, grid) = super::numeric_phase_maps::fixed_grid(plan, replacement)?;
                    for window in &grid.windows {
                        let growth = rectangular_growth(&window.path.values)?;
                        maximum = Some(maximum.map_or(growth, |before| before.max(growth)));
                    }
                } else {
                    return None;
                }
            }
            Operation::Frame
            | Operation::Aggregate
            | Operation::ArrayCopy
            | Operation::Fallback => {}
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
    pub(super) admitted: Value,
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
            let finite = admit_rectangles(b, banks, None, LIMIT_BITS);
            b.ins().jump(ready, &[finite.into()]);
            b.switch_to_block(ready);
            admitted
        } else {
            admit_rectangles(b, banks, None, LIMIT_BITS)
        };
        Self::start(b, admitted, steps)
    }

    /// Each source and its disjoint private destination have been admitted.
    pub(super) fn with_copied_seeds(
        b: &mut FunctionBuilder<'_>,
        banks: &[(Value, u64)],
        destinations: [Value; 3],
        steps: u64,
    ) -> Self {
        let admitted = admit_rectangles(b, banks, Some(destinations), LIMIT_BITS);
        Self::start(b, admitted, steps)
    }

    fn start(b: &mut FunctionBuilder<'_>, admitted: Value, steps: u64) -> Self {
        let amount = b.ins().iconst(types::I64, steps as i64);
        let zero = b.ins().iconst(types::I64, 0);
        let initial = b.ins().select(admitted, amount, zero);
        let remaining = b.declare_var(types::I64);
        b.def_var(remaining, initial);
        Self {
            remaining,
            steps,
            admitted,
        }
    }

    pub(super) fn needs_final_check(self, b: &mut FunctionBuilder<'_>) -> Value {
        // If admission failed, every window kept its original checked path.
        // A positive remainder proves even the last map was within budget.
        let remaining = b.use_var(self.remaining);
        let expired = b.ins().icmp_imm(IntCC::Equal, remaining, 0);
        b.ins().band(self.admitted, expired)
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

/// The high 32 magnitude bits suffice whenever they differ from the limit.
/// Scan large banks in packed groups, comparing the full encoding on the
/// uncommon equal-high-word path to keep the bound inclusive.
/// Scan the fully written result when each exact writer preserves
/// nonfinite values through its same-coordinate dependency.
pub(super) fn admit_finite_result(b: &mut FunctionBuilder<'_>, base: Value, cells: u64) -> Value {
    admit_rectangles(b, &[(base, cells)], None, f64::MAX.to_bits())
}

pub(super) fn admit_finite_group(b: &mut FunctionBuilder<'_>, banks: &[(Value, u64)]) -> Value {
    admit_rectangles(b, banks, None, f64::MAX.to_bits())
}

fn admit_rectangles(
    b: &mut FunctionBuilder<'_>,
    banks: &[(Value, u64)],
    seed_destinations: Option<[Value; 3]>,
    limit_bits: u64,
) -> Value {
    const CELLS_PER_GROUP: u64 = 8;
    if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
        || !banks.iter().any(|&(_, cells)| cells >= 4 * CELLS_PER_GROUP)
    {
        assert!(
            seed_destinations.is_none(),
            "seed copies require the packed scan"
        );
        return admit_through(b, banks, limit_bits);
    }

    let flags = MemFlags::new();
    let lanes = flags.with_endianness(Endianness::Little);
    let high_words: [u8; 16] = [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31];
    let shuffle = b
        .func
        .dfg
        .immediates
        .push(ConstantData::from(high_words.as_slice()));
    let sign_mask = b.ins().iconst(types::I32, i32::MAX as i64);
    let mask = b.ins().splat(types::I32X4, sign_mask);
    let pack = |b: &mut FunctionBuilder<'_>, low, high| {
        let low = b.ins().bitcast(types::I8X16, lanes, low);
        let high = b.ins().bitcast(types::I8X16, lanes, high);
        let words = b.ins().shuffle(low, high, shuffle);
        let words = b.ins().bitcast(types::I32X4, lanes, words);
        b.ins().band(words, mask)
    };

    let zero = b.ins().iconst(types::I32, 0);
    let mut maximum = b.ins().splat(types::I32X4, zero);
    for (at, &(base, count)) in banks.iter().enumerate() {
        let destination = seed_destinations.and_then(|views| views.get(at).copied());
        let full = count / CELLS_PER_GROUP;
        let (tail, tail_destination) = if full > 0 {
            let head = b.create_block();
            let done = b.create_block();
            let cursor = b.append_block_param(head, types::I64);
            let remaining = b.append_block_param(head, types::I64);
            let before = b.append_block_param(head, types::I32X4);
            let tail_base = b.append_block_param(done, types::I64);
            let result = b.append_block_param(done, types::I32X4);
            let groups = b.ins().iconst(types::I64, full as i64);
            let mut enter = [base, groups, maximum].map(Into::into).to_vec();
            let output = destination.map(|base| {
                enter.push(base.into());
                b.append_block_param(head, types::I64)
            });
            let tail_destination = destination.map(|_| b.append_block_param(done, types::I64));
            b.ins().jump(head, &enter);
            b.switch_to_block(head);
            let (first_low, first_high) = b.ins().load_f64x2_pair(types::F64X2, flags, cursor, 0);
            let (second_low, second_high) =
                b.ins().load_f64x2_pair(types::F64X2, flags, cursor, 32);
            if let Some(output) = output {
                b.ins()
                    .store_f64x2_pair(flags, first_low, first_high, output, 0);
                b.ins()
                    .store_f64x2_pair(flags, second_low, second_high, output, 32);
            }
            let first = pack(b, first_low, first_high);
            let second = pack(b, second_low, second_high);
            let group = b.ins().umax(first, second);
            let combined = b.ins().umax(before, group);
            let next = b.ins().iadd_imm(cursor, (CELLS_PER_GROUP * 8) as i64);
            let fewer = b.ins().iadd_imm(remaining, -1);
            let mut repeat = [next, fewer, combined].map(Into::into).to_vec();
            let mut finish = [next, combined].map(Into::into).to_vec();
            if let Some(output) = output {
                let next_output = b.ins().iadd_imm(output, (CELLS_PER_GROUP * 8) as i64);
                repeat.push(next_output.into());
                finish.push(next_output.into());
            }
            b.ins().brif(fewer, head, &repeat, done, &finish);
            b.switch_to_block(done);
            maximum = result;
            (tail_base, tail_destination)
        } else {
            (base, destination)
        };
        let remaining = count % CELLS_PER_GROUP;
        let mut offset = 0;
        if remaining >= 4 {
            let (low, high) = b.ins().load_f64x2_pair(types::F64X2, flags, tail, offset);
            if let Some(output) = tail_destination {
                b.ins().store_f64x2_pair(flags, low, high, output, offset);
            }
            let words = pack(b, low, high);
            maximum = b.ins().umax(maximum, words);
            offset += 32;
        }
        if remaining % 4 >= 2 {
            let pair = b.ins().load(types::F64X2, flags, tail, offset);
            if let Some(output) = tail_destination {
                b.ins().store(flags, pair, output, offset);
            }
            let words = pack(b, pair, pair);
            maximum = b.ins().umax(maximum, words);
            offset += 16;
        }
        if remaining % 2 != 0 {
            let bits = b.ins().load(types::I64, flags, tail, offset);
            if let Some(output) = tail_destination {
                b.ins().store(flags, bits, output, offset);
            }
            let high = b.ins().ushr_imm(bits, 32);
            let word = b.ins().ireduce(types::I32, high);
            let word = b.ins().band(word, sign_mask);
            let words = b.ins().splat(types::I32X4, word);
            maximum = b.ins().umax(maximum, words);
        }
    }

    let high_limit = b.ins().iconst(types::I32, (limit_bits >> 32) as i64);
    let limit = b.ins().splat(types::I32X4, high_limit);
    if limit_bits as u32 == u32::MAX {
        let exceeded = b.ins().icmp(IntCC::UnsignedGreaterThan, maximum, limit);
        let any = b.ins().vany_true(exceeded);
        return b.ins().icmp_imm(IntCC::Equal, any, 0);
    }
    let at_limit = b
        .ins()
        .icmp(IntCC::UnsignedGreaterThanOrEqual, maximum, limit);
    let needs_check = b.ins().vany_true(at_limit);
    let check = b.create_block();
    let ready = b.create_block();
    let admitted = b.append_block_param(ready, types::I8);
    let yes = b.ins().iconst(types::I8, 1);
    b.set_cold_block(check);
    b.ins().brif(needs_check, check, &[], ready, &[yes.into()]);
    b.switch_to_block(check);
    let too_large = b.ins().icmp(IntCC::UnsignedGreaterThan, maximum, limit);
    let declined = b.ins().vany_true(too_large);
    let exact = b.create_block();
    let no = b.ins().iconst(types::I8, 0);
    b.set_cold_block(exact);
    b.ins().brif(declined, ready, &[no.into()], exact, &[]);
    b.switch_to_block(exact);
    let bounded = admit_through(b, banks, limit_bits);
    b.ins().jump(ready, &[bounded.into()]);
    b.switch_to_block(ready);
    admitted
}

/// Banks are fully initialized loans whose complete fixed spans have been
/// admitted before calling the private phase. Check their raw magnitudes
/// once before admitting the invariant for every subsequent iteration.
pub(super) fn admit(b: &mut FunctionBuilder<'_>, banks: &[(Value, u64)]) -> Value {
    admit_through(b, banks, LIMIT_BITS)
}

/// Check the loaded register seeds with the same inclusive magnitude bound.
pub(super) fn admit_fixed_packs(
    b: &mut FunctionBuilder<'_>,
    packs: impl IntoIterator<Item = Value>,
) -> Value {
    let mask = b.ins().iconst(types::I64, i64::MAX);
    let limit = b.ins().iconst(types::I64, LIMIT_BITS as i64);
    let mask = b.ins().splat(types::I64X2, mask);
    let limit = b.ins().splat(types::I64X2, limit);
    let zero = b.ins().iconst(types::I64, 0);
    let mut exceeded = b.ins().splat(types::I64X2, zero);
    let lanes = MemFlags::new().with_endianness(Endianness::Little);
    for pack in packs {
        let bits = b.ins().bitcast(types::I64X2, lanes, pack);
        let magnitude = b.ins().band(bits, mask);
        let large = b.ins().icmp(IntCC::UnsignedGreaterThan, magnitude, limit);
        exceeded = b.ins().bor(exceeded, large);
    }
    let bad = b.ins().vany_true(exceeded);
    b.ins().icmp_imm(IntCC::Equal, bad, 0)
}

fn admit_through(b: &mut FunctionBuilder<'_>, banks: &[(Value, u64)], limit_bits: u64) -> Value {
    let scalar_mask = b.ins().iconst(types::I64, i64::MAX);
    let scalar_limit = b.ins().iconst(types::I64, limit_bits as i64);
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
