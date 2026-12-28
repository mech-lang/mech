//! Select which source checks must execute in a private, pure traversal.
//! The caller has already proved complete coverage and bounded shifts.
use super::*;

pub(super) fn required(nodes: &[Node]) -> BTreeSet<usize> {
    // covered[i] means every nonfinite value of i must reach a later
    // retained check. One such use suffices, even if there are other uses.
    let mut covered = vec![false; nodes.len()];
    let mut keep = BTreeSet::new();
    for (i, &node) in nodes.iter().enumerate().rev() {
        match node {
            Node::Check(x) => {
                if !covered[i] {
                    keep.insert(i);
                }
                covered[x] = true;
            }
            // A translation on the full periodic domain is bijective.
            Node::Shift(x, ..) if covered[i] => covered[x] = true,
            // These operations propagate every NaN and infinity, including
            // infinity times zero, which becomes NaN. Division can mask
            // a nonfinite denominator, so do not generalize by arity.
            Node::Binary(Op::F64Add | Op::F64Sub | Op::F64Mul, x, y) if covered[i] => {
                covered[x] = true;
                covered[y] = true;
            }
            _ => {}
        }
    }
    keep
}

// Preserve the highest exponent seen at any required finite check.
// Each FP64 exponent occupies a single 32-bit half. The other half
// is zeroed before taking the unsigned maximum. Any nonfinite input
// therefore wins even when a later operation produces a finite value.
#[derive(Clone, Copy)]
pub(super) struct Peak(cranelift_frontend::Variable);

impl Peak {
    pub(super) fn start(b: &mut FunctionBuilder<'_>, checks: &BTreeSet<usize>) -> Option<Self> {
        if checks.is_empty() {
            return None;
        }
        let peak = b.declare_var(types::I32X4);
        let zero = b.ins().iconst(types::I32, 0);
        let empty = b.ins().splat(types::I32X4, zero);
        b.def_var(peak, empty);
        Some(Self(peak))
    }

    pub(super) fn include(self, b: &mut FunctionBuilder<'_>, value: Value) {
        let flags = MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little);
        let bits = b.ins().bitcast(types::I64X2, MemFlags::new(), value);
        let mask = b.ins().iconst(types::I64, 0x7ff0000000000000);
        let mask = b.ins().splat(types::I64X2, mask);
        let fields = b.ins().band(bits, mask);
        let lanes = b.ins().bitcast(types::I32X4, flags, fields);
        let prior = b.use_var(self.0);
        let high = b.ins().umax(prior, lanes);
        b.def_var(self.0, high);
    }

    // Zero means replay the original checks. Otherwise E >= 1 bounds
    // every checked magnitude by 2^E, including signed zeros and subnormals.
    pub(super) fn finish(self, b: &mut FunctionBuilder<'_>) -> Value {
        let flags = MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little);
        let lanes = b.use_var(self.0);
        let high = b.ins().bitcast(types::I64X2, flags, lanes);
        let lo = b.ins().extractlane(high, 0);
        let hi = b.ins().extractlane(high, 1);
        let bits = b.ins().umax(lo, hi);
        let field = b.ins().ushr_imm(bits, 52);
        let finite = b.ins().icmp_imm(IntCC::UnsignedLessThan, field, 0x7ff);
        let exponent = b.ins().iadd_imm(field, -1022);
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        let e = b.ins().smax(exponent, one);
        b.ins().select(finite, e, zero)
    }
}

#[cfg(test)]
mod tests {
    use super::{Node::*, Op::*, *};

    #[test]
    fn a_checked_periodic_consumer_covers_both_operands() {
        for op in [F64Add, F64Sub, F64Mul] {
            let nodes = [
                Grid(0),
                Check(0),
                Shift(1, 2, -1),
                Grid(1),
                Check(3),
                Binary(op, 2, 4),
                Check(5),
            ];
            assert_eq!(required(&nodes), BTreeSet::from([6]));
        }
    }

    #[test]
    fn unchecked_result_preserves_all_upstream_checks() {
        let nodes = [Grid(0), Check(0), Grid(1), Check(2), Binary(F64Add, 1, 3)];
        assert_eq!(required(&nodes), BTreeSet::from([1, 3]));
    }

    #[test]
    fn a_finite_quotient_does_not_prove_a_finite_denominator() {
        let nodes = [
            Grid(0),
            Check(0),
            Constant(1),
            Binary(F64Div, 2, 1),
            Check(3),
        ];
        assert_eq!(required(&nodes), BTreeSet::from([1, 4]));
    }
}
