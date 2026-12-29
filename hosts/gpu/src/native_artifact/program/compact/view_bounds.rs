//! Keep a magnitude bound only across an exact copy of an FP64 view.
//! The endpoints are the owner lanes of two typed views. A matching
//! owner alone says nothing about which elements those views address.
use super::layout::{ARRAY_OWNER, ARRAY_WORDS, Layout};
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeScalarAggregateAction as Aggregate,
};

fn complete(src: usize, mut field: impl FnMut(usize) -> Option<usize>) -> bool {
    (0..ARRAY_WORDS).all(|i| field(i) == Some(src + i))
}

pub(super) fn copies_view(action: &Aggregate, layout: &Layout, dst: usize, src: usize) -> bool {
    let output = match action {
        Aggregate::Copy { output, .. }
        | Aggregate::Project { output, .. }
        | Aggregate::Pack { output, .. } => output.get(),
        Aggregate::Observe { .. } => return false,
    };
    let Some(start) = dst.checked_sub(layout.slot(output) + ARRAY_OWNER) else {
        return false;
    };
    if start + ARRAY_WORDS > layout.ty(output).words {
        return false;
    }
    complete(src - ARRAY_OWNER, |i| {
        let index = start + i;
        let (source, lane) = match action {
            Aggregate::Copy { source, .. } => (source, index),
            Aggregate::Project { source, offset, .. } => (source, offset.checked_add(index)?),
            Aggregate::Pack { words, .. } => match words.get(index)? {
                Word::Field(source, offset) => (source, *offset),
                Word::Scalar(_) | Word::Constant(_) => return None,
            },
            Aggregate::Observe { .. } => return None,
        };
        (lane < layout.ty(source.get()).words).then(|| layout.slot(source.get()) + lane)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_partial_replaced_or_reordered_fields_even_with_the_same_owner() {
        let base = 27;
        assert!(complete(base, |i| Some(base + i)));
        for changed in 0..ARRAY_WORDS {
            assert!(!complete(base, |i| (i != changed).then_some(base + i)));
            assert!(!complete(base, |i| Some(
                base + i + usize::from(i == changed)
            )));
        }
        assert!(!complete(base, |i| Some(
            base + if i < 2 { 1 - i } else { i }
        )));
    }
}
