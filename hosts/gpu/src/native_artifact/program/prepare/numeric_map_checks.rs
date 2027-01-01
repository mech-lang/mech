//! Finite-value facts for a single observed path. A private result can
//! replay the original source if its final value or any uncovered check
//! fails. This certificate alone never permits writing to an input.
use super::*;
use mech_engine::native_artifact::NativeScalarOp::*;

pub(in crate::native_artifact::program) fn uncovered(
    plan: &Plan,
    sites: &[u32],
    result: u32,
) -> BTreeSet<u32> {
    let mut covered = BTreeSet::from([result]);
    let mut keep = BTreeSet::new();
    for &site in sites.iter().rev() {
        match plan.blocks()[site as usize].action() {
            Action::Scalar(Scalar::Copy { output, source }) => {
                if covered.remove(&output.get()) {
                    covered.insert(source.get());
                }
            }
            Action::Scalar(Scalar::Primitive {
                output,
                op,
                operands,
            }) => {
                let reaches_result = covered.remove(&output.get());
                match op {
                    F64RequireFinite => {
                        if !reaches_result {
                            keep.insert(site);
                        }
                        covered.insert(operands[0].get());
                    }
                    // An infinity times zero becomes NaN. A quotient can
                    // instead hide infinity in its denominator.
                    F64Add | F64Sub | F64Mul | F64Neg | F64Sqrt if reaches_result => {
                        covered.extend(operands.iter().map(|id| id.get()));
                    }
                    F64Div if reaches_result => {
                        covered.insert(operands[0].get());
                    }
                    _ => {}
                }
            }
            Action::LibraryCall { output, .. } => {
                covered.remove(&output.get());
            }
            _ => {}
        }
    }
    keep
}

// A dot contains fewer than 2^64 products bounded by a power of two.
// Sequential addition cannot cross this bound. Beyond 2^53 equal maximal
// terms rounding to nearest stops increasing the partial sum.
pub(in crate::native_artifact::program) fn product(a: i64, b: i64) -> Option<i64> {
    let e = a.checked_add(b)?.checked_add(64)?;
    (e <= 1023).then_some(e)
}

// If |x| <= 2^a and |y| <= 2^b, each returned upper bound is an
// exactly representable power of two. Rounding cannot exceed it.
pub(in crate::native_artifact::program) fn binary(
    op: mech_engine::native_artifact::NativeScalarOp,
    a: i64,
    b: i64,
) -> Option<i64> {
    let e = match op {
        F64Add | F64Sub => a.max(b) + 1,
        F64Mul => a + b,
        _ => return None,
    };
    (e <= 1023).then_some(e)
}

pub(in crate::native_artifact::program) fn limit(fits: impl Fn(i64) -> Option<()>) -> Option<i64> {
    fits(0)?;
    let (mut lo, mut hi) = (0, 1024);
    while hi - lo > 1 {
        let mid = (hi + lo) / 2;
        if fits(mid).is_some() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(lo)
}
