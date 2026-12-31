//! Closed affine involutions over an already admitted private phase array.
//! This recipe grants no mutable view, resource credit or publication authority.
use super::matrix_maps::Replacement;
use crate::native_artifact::program::prepare::numeric_maps::dots::{
    CellPath, CellProgram, CellValue, Expr, Index,
};
use crate::native_artifact::program::prepare::readonly_numeric::Proof;
use mech_engine::native_artifact::{
    NativeProgramArtifactPlan as Plan, NativeScalarKind as Kind, NativeScalarOp as Op,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum Read {
    Current,
    Reflected,
}
pub(in crate::native_artifact) struct Recipe {
    pub cutoff: u32,
    pub active: CellPath,
    pub endpoint: CellPath,
    pub reads: Vec<Read>,
}
fn coordinate(index: &Index) -> bool {
    matches!(index.expr, Expr::Coordinate(0)) && index.dependencies == [true, false]
}
fn reflected(index: &Index) -> Option<u32> {
    let Expr::Binary {
        op: Op::U64Sub,
        left,
        right,
    } = &index.expr
    else {
        return None;
    };
    let Expr::Capture(cutoff) = left.expr else {
        return None;
    };
    (left.dependencies == [false, false] && coordinate(right)).then_some(cutoff)
}
// A path denotes a subset of the three possible orderings of i and k.
// Prove the partition regardless of guard ordering or redundant comparisons.
const BEFORE: u8 = 1;
const AT: u8 = 2;
const AFTER: u8 = 4;

fn domain(ops: impl IntoIterator<Item = Op>) -> Option<u8> {
    ops.into_iter().try_fold(BEFORE | AT | AFTER, |mask, op| {
        let allowed = match op {
            Op::U64Lt => BEFORE,
            Op::U64Le => BEFORE | AT,
            Op::U64Eq => AT,
            Op::U64Ne => BEFORE | AFTER,
            Op::U64Ge => AT | AFTER,
            Op::U64Gt => AFTER,
            _ => return None,
        };
        Some(mask & allowed)
    })
}
fn scalar_expression(plan: &Plan, path: &CellPath) -> bool {
    path.result < path.values.len()
        && path
            .values
            .iter()
            .enumerate()
            .all(|(at, value)| match value {
                CellValue::Constant(_) => true,
                CellValue::Capture(id) => plan
                    .values()
                    .get(*id as usize)
                    .is_some_and(|v| v.scalar_kind() == Some(Kind::F64)),
                CellValue::Read(read) => *read < path.reads.len(),
                CellValue::Unary(Op::F64Neg | Op::F64Sqrt, input) => *input < at,
                CellValue::Binary(Op::F64Add | Op::F64Sub | Op::F64Mul | Op::F64Div, inputs) => {
                    inputs.iter().all(|&input| input < at)
                }
                _ => false,
            })
}
impl Recipe {
    pub fn derive(plan: &Plan, proof: &Proof, replacement: &Replacement) -> Option<Self> {
        let source = &replacement.source;
        let array = proof.arrays.get(replacement.target)?;
        if !array.writable
            || array.width != 8
            || replacement.arrays.as_slice() != [replacement.target]
            || source.region.matrices.len() != 1
            || source.region.rectangle.is_some()
            || source.count < 2
            || source.count != source.elements
            || source.extents[0].checked_mul(source.extents[1])? != source.elements
            || (source.extents[0] != 1 && source.extents[1] != 1)
            || super::reductions::constant(plan, source.first)? != 1
        {
            return None;
        }
        let last = super::reductions::constant(plan, source.last)?;
        if last
            .checked_sub(1)?
            .checked_add(u64::from(source.inclusive))?
            != source.count
        {
            return None;
        }
        // This closure rejects hidden effects, unaccounted checked integer work,
        // FP observers/conversions and every non-total scalar operation.
        let program = CellProgram::derive(plan, &source.region)?;
        if program.paths.len() != 3 {
            return None;
        }
        let cutoff = program
            .paths
            .iter()
            .flat_map(|p| &p.reads)
            .filter_map(|r| {
                (r.matrix == 0 && r.indices.len() == 1)
                    .then(|| reflected(&r.indices[0]))
                    .flatten()
            })
            .next()?;
        if !source.region.captures.contains(&cutoff)
            || plan.values().get(cutoff as usize)?.scalar_kind() != Some(Kind::U64)
        {
            return None;
        }
        let mut regions = [None; 3];
        for path in &program.paths {
            if path
                .predicates
                .iter()
                .any(|p| p.axis != 0 || p.bound != cutoff)
            {
                return None;
            }
            let index = match domain(path.predicates.iter().map(|p| p.op))? {
                BEFORE => 0,
                AT => 1,
                AFTER => 2,
                _ => return None,
            };
            if regions[index].replace(path).is_some() {
                return None;
            }
        }
        let [Some(active), Some(endpoint), Some(identity)] = regions else {
            return None;
        };
        if !endpoint.reads.is_empty()
            || !scalar_expression(plan, endpoint)
            || !scalar_expression(plan, active)
            || identity.result != 0
            || identity.values.as_slice() != [CellValue::Read(0)]
            || identity.reads.len() != 1
            || identity.reads[0].matrix != 0
            || identity.reads[0].indices.len() != 1
            || !coordinate(&identity.reads[0].indices[0])
        {
            return None;
        }
        let reads = active
            .reads
            .iter()
            .map(|read| {
                if read.matrix != 0 || read.indices.len() != 1 {
                    return None;
                }
                let index = &read.indices[0];
                if coordinate(index) {
                    Some(Read::Current)
                } else if reflected(index) == Some(cutoff) {
                    Some(Read::Reflected)
                } else {
                    None
                }
            })
            .collect::<Option<Vec<_>>>()?;
        reads.contains(&Read::Reflected).then(|| Self {
            cutoff,
            active: active.clone(),
            endpoint: endpoint.clone(),
            reads,
        })
    }
}

#[cfg(test)]
mod predicate_tests {
    use super::*;
    #[test]
    fn reordered_guards_prove_the_same_domains() {
        use Op::*;
        assert_eq!(domain([U64Ne, U64Le]), Some(BEFORE));
        assert_eq!(domain([U64Le, U64Ge]), Some(AT));
        assert_eq!(domain([U64Ne, U64Ge]), Some(AFTER));
        assert_eq!(domain([U64Eq, U64Gt]), Some(0));
        assert_eq!(domain([U64Le]), Some(BEFORE | AT));
        assert_eq!(domain([F64Lt]), None);
    }
}
