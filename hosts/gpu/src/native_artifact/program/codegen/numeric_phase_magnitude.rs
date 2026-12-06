//! A checked magnitude invariant shared by a closed private map phase.
use crate::native_artifact::program::prepare::numeric_maps::dots::{CellProgram, CellValue};
use crate::native_artifact::program::prepare::readonly_numeric::{Operation, Proof};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarOp};
use std::collections::BTreeSet;

const LIMIT_BITS: u64 = (1023 + 512) << 52;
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
