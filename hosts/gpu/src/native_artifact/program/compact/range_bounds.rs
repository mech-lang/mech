//! A periodic traversal may consume its last-use peer before the last
//! source check. Bound every stage first, including the pointwise join.
//! On a miss the original inputs are still available for source replay.
use super::*;
use crate::native_artifact::program::prepare::numeric_maps::checks;
use mech_engine::native_artifact::{NativeProgramArtifactPlan as Plan, NativeScalarKind as Kind};

#[derive(Clone, Copy)]
pub(super) struct Bound(i64);

impl Bound {
    pub fn derive(plan: &Plan, stages: &[(&Region, Option<NativeScalarOp>)]) -> Option<Self> {
        use NativeScalarOp::*;
        let float = |id| plan.values()[id as usize].scalar_kind() == Some(Kind::F64);
        let exponent = checks::limit(|input| {
            let mut prior = input;
            for &(region, combine) in stages {
                // A read can come from the previous stage or an external
                // source. Use the larger of their bounds for either.
                let mut values: BTreeMap<_, _> = region
                    .captures
                    .iter()
                    .filter(|&&id| float(id))
                    .map(|&id| (id, input))
                    .collect();
                for &site in &region.steps {
                    let (output, power) = match plan.blocks()[site as usize].action() {
                        Action::LibraryCall { output, .. } => (*output, prior.max(input)),
                        Action::Scalar(Scalar::Copy { source, output }) if float(output.get()) => {
                            (*output, *values.get(&source.get())?)
                        }
                        Action::Scalar(Scalar::Primitive {
                            op,
                            operands,
                            output,
                        }) if float(output.get()) => {
                            let x = *values.get(&operands[0].get())?;
                            let power = match (*op, &operands[..]) {
                                (F64RequireFinite, [_]) => x,
                                (op, [_, y]) => checks::binary(op, x, *values.get(&y.get())?)?,
                                _ => return None,
                            };
                            (*output, power)
                        }
                        _ => continue,
                    };
                    // Multiple definitions are distinct arms of a join.
                    let slot = values.entry(output.get()).or_insert(power);
                    *slot = (*slot).max(power);
                }
                prior = *values.get(&region.result)?;
                if let Some(op) = combine {
                    prior = checks::binary(op, prior, input)?;
                }
            }
            Some(())
        })?;
        Some(Self(exponent))
    }

    pub fn matrix(self, b: &mut FunctionBuilder<'_>, data: Value, len: Value, decline: Block) {
        super::super::check_magnitudes(b, data, len, Some(self.0), decline);
    }

    pub fn scalar(self, b: &mut FunctionBuilder<'_>, word: Value, decline: Block) {
        let magnitude = b.ins().band_imm(word, i64::MAX);
        let ok = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            magnitude,
            (1023 + self.0) << 52,
        );
        guard(b, ok, decline, INVALID);
    }
}
