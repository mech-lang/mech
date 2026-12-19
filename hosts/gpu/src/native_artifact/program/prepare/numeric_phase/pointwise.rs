//! Compile-time SSA slice over independent values supplied by a schedule.
//! Inputs occupy 0..N. The remaining slots are the source operations in order.
//! The private constructor rejects hidden dependencies, dead computations and
//! exceptional intermediates that a final finiteness check could miss.
use mech_engine::native_artifact::NativeScalarOp as Op;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::native_artifact) struct Pointwise<const N: usize> {
    steps: Vec<(Op, [usize; 2])>,
}

impl<const N: usize> Pointwise<N> {
    pub(in crate::native_artifact) fn prove(
        steps: Vec<(Op, [usize; 2])>,
        result: usize,
        divisor_input: Option<usize>,
    ) -> Option<Self> {
        let slots = N.checked_add(steps.len())?;
        if steps.is_empty() || result != slots - 1 {
            return None;
        }
        let mut live = vec![false; slots];
        live[result] = true;
        for (at, &(op, [left, right])) in steps.iter().enumerate().rev() {
            let destination = N + at;
            if !live[destination] || left >= destination || right >= destination {
                return None;
            }
            match op {
                Op::F64Add | Op::F64Sub | Op::F64Mul => {}
                // A computed infinite divisor could turn a failed intermediate
                // into finite zero. Only a schedule-approved input may divide.
                Op::F64Div if right < N && Some(right) == divisor_input => {}
                _ => return None,
            }
            live[left] = true;
            live[right] = true;
        }
        live[..N].iter().all(|&used| used).then_some(Self { steps })
    }

    pub(in crate::native_artifact) fn lower<T: Copy>(
        &self,
        inputs: [T; N],
        mut binary: impl FnMut(Op, T, T) -> T,
    ) -> T {
        let mut slots = Vec::with_capacity(N + self.steps.len());
        slots.extend(inputs);
        for &(op, [left, right]) in &self.steps {
            slots.push(binary(op, slots[left], slots[right]));
        }
        slots[slots.len() - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Op::*;

    #[test]
    fn noncommuting_inputs_and_shared_subexpressions_keep_their_order() {
        let proof = Pointwise::<3>::prove(
            vec![(F64Sub, [1, 0]), (F64Mul, [3, 3]), (F64Sub, [2, 4])],
            5,
            None,
        )
        .unwrap();
        let actual = proof.lower([3, 7, 11], |op, a, b| match op {
            F64Sub => a - b,
            F64Mul => a * b,
            _ => unreachable!(),
        });
        assert_eq!(actual, -5);
    }

    #[test]
    fn fail_closed_on_incomplete_or_unchecked_slices() {
        let prove = Pointwise::<2>::prove;
        assert!(prove(vec![(F64Sub, [0, 0])], 2, None).is_none());
        assert!(prove(vec![(F64Add, [0, 2])], 2, None).is_none());
        assert!(prove(vec![(F64Add, [0, 1]), (F64Mul, [0, 1])], 3, None).is_none());
        assert!(prove(vec![(F64Add, [0, 1]), (F64Div, [1, 2])], 3, Some(1)).is_none());
        assert!(prove(vec![(F64Div, [0, 1])], 2, None).is_none());
        assert!(prove(vec![(F64Div, [0, 1])], 2, Some(1)).is_some());
        assert!(prove(vec![(U64Add, [0, 1])], 2, None).is_none());
    }
}

impl Pointwise<2> {
    pub(in crate::native_artifact) fn is_ordered_product(&self) -> bool {
        self.steps.as_slice() == [(Op::F64Mul, [0, 1])]
    }
}
