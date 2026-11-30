//! Two source-closed ordered stages reuse their consumer contracts and kernels.
//! Only the initialized producer bank survives between stages; no publication.
use super::*;

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    recipe: &Candidate,
    stages: [ProductStage; 2],
    is_scalar: &impl Fn(NativeMatchValue) -> bool,
    row_pairs: bool,
    row_quartets: bool,
    cancelled: Block,
    done: Block,
) {
    // ABI48 ordered products do not inspect mode words. This source-proved
    // composition alone uses the final header's left_mode for the sealed
    // preceding-stage frame. The runtime pins and validates both exact frames.
    let first = get(b, frame, offset_of!(NumericBinaryFrame, left_mode));
    for (at, (stage, current)) in stages.into_iter().zip([first, frame]).enumerate() {
        let left = get(b, current, offset_of!(NumericBinaryFrame, left));
        let right = get(b, current, offset_of!(NumericBinaryFrame, right));
        let output = get(b, current, offset_of!(NumericBinaryFrame, output));
        let count = get(b, current, offset_of!(NumericBinaryFrame, count));
        let columns = get(b, current, offset_of!(NumericBinaryFrame, columns));
        let inner = get(b, current, offset_of!(NumericBinaryFrame, inner));
        let epilogue = Epilogue {
            recipe,
            leaves: leaves(b, current, recipe, is_scalar),
            cancelled,
            stage: Some(stage),
        };
        let next = if at == 0 { b.create_block() } else { done };
        super::super::numeric_product::emit_epilogue(
            b,
            left,
            right,
            output,
            count,
            columns,
            inner,
            &epilogue,
            row_pairs,
            row_quartets,
            next,
        );
        if at == 0 {
            b.switch_to_block(next);
        }
    }
}
