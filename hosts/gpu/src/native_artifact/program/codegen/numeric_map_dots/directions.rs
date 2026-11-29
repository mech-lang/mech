use super::{Expr, Index, Operand};
use mech_engine::native_artifact::NativeScalarOp;
// A signed coefficient is only a compile-time fact about the already closed
// checked expression. Unknown runtime factors or arithmetic overflow retain
// the old emission; every original endpoint/subexpression check still runs.
fn literal(index: &Index) -> Option<u64> {
    match &index.expr {
        Expr::Constant(n) => Some(*n),
        Expr::Binary { op, left, right } => {
            let (a, c) = (literal(left)?, literal(right)?);
            match op {
                NativeScalarOp::U64Add => a.checked_add(c),
                NativeScalarOp::U64Sub => a.checked_sub(c),
                NativeScalarOp::U64Mul => a.checked_mul(c),
                _ => None,
            }
        }
        _ => None,
    }
}
fn coefficient(index: &Index, axis: usize) -> Option<i128> {
    match &index.expr {
        Expr::Coordinate(at) => Some(if usize::from(*at) == axis { 1 } else { 0 }),
        Expr::Constant(_) | Expr::Capture(_) => Some(0),
        Expr::Binary { op, left, right } => {
            let (a, c) = (coefficient(left, axis)?, coefficient(right, axis)?);
            match op {
                NativeScalarOp::U64Add => a.checked_add(c),
                NativeScalarOp::U64Sub => a.checked_sub(c),
                NativeScalarOp::U64Mul if a == 0 && c == 0 => Some(0),
                NativeScalarOp::U64Mul if a == 0 => c.checked_mul(i128::from(literal(left)?)),
                NativeScalarOp::U64Mul if c == 0 => a.checked_mul(i128::from(literal(right)?)),
                _ => None,
            }
        }
    }
}
pub(super) fn decreasing_inner(operand: &Operand) -> bool {
    // Nonpositive selector coefficients with one negative coefficient imply
    // decreasing physical positions in an admitted row-major affine segment.
    // Mixed selector signs depend on geometry and keep their previous path.
    operand
        .indices
        .iter()
        .try_fold(false, |negative, index| {
            let coefficient = coefficient(index, 0)?;
            (coefficient <= 0).then_some(negative || coefficient < 0)
        })
        .unwrap_or(false)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn coordinate(axis: u8) -> Index {
        Index {
            expr: Expr::Coordinate(axis),
            dependencies: std::array::from_fn(|at| at == usize::from(axis)),
        }
    }
    fn constant(n: u64) -> Index {
        Index {
            expr: Expr::Constant(n),
            dependencies: [false; 2],
        }
    }
    fn capture(id: u32) -> Index {
        Index {
            expr: Expr::Capture(id),
            dependencies: [false; 2],
        }
    }
    fn binary(op: NativeScalarOp, a: Index, c: Index) -> Index {
        let dependencies = std::array::from_fn(|axis| a.dependencies[axis] || c.dependencies[axis]);
        Index {
            expr: Expr::Binary {
                op,
                left: Box::new(a),
                right: Box::new(c),
            },
            dependencies,
        }
    }
    fn operand(indices: Vec<Index>) -> Operand {
        Operand { matrix: 0, indices }
    }
    #[test]
    fn ordered_dot_direction_coefficients_checked_constants_captures_cancellation_and_mixed_selectors()
     {
        use NativeScalarOp::{U64Add as Add, U64Mul as Mul, U64Sub as Sub};
        let x = coordinate(0);
        let y = coordinate(1);
        let backwards = binary(Sub, capture(7), x.clone());
        assert_eq!(coefficient(&backwards, 0), Some(-1));
        assert!(decreasing_inner(&operand(vec![backwards.clone()])));
        assert!(!decreasing_inner(&operand(vec![binary(
            Sub,
            x.clone(),
            constant(1)
        )])));
        assert!(decreasing_inner(&operand(vec![binary(
            Sub,
            capture(7),
            binary(Mul, x.clone(), constant(2))
        )])));
        assert!(decreasing_inner(&operand(vec![binary(
            Add,
            binary(Sub, capture(7), binary(Mul, x.clone(), constant(2))),
            x.clone()
        )])));
        assert!(!decreasing_inner(&operand(vec![binary(
            Sub,
            capture(7),
            binary(Mul, x.clone(), capture(8))
        )])));
        assert!(!decreasing_inner(&operand(vec![binary(
            Sub,
            x.clone(),
            x.clone()
        )])));
        assert!(decreasing_inner(&operand(vec![
            backwards.clone(),
            y.clone()
        ])));
        assert!(decreasing_inner(&operand(vec![y, backwards.clone()])));
        assert!(!decreasing_inner(&operand(vec![x.clone(), backwards])));
        let overflow = binary(Mul, binary(Mul, x, constant(u64::MAX)), constant(u64::MAX));
        assert_eq!(coefficient(&overflow, 0), None);
        assert!(!decreasing_inner(&operand(vec![overflow])));
        assert_eq!(literal(&binary(Add, constant(u64::MAX), constant(1))), None);
        assert_eq!(literal(&binary(Sub, constant(0), constant(1))), None);
        assert_eq!(literal(&binary(Mul, constant(u64::MAX), constant(2))), None);
    }
}
