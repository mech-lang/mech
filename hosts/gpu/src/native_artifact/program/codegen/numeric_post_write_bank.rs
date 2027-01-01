//! The first-change owner stays pinned while a checked recurrence uses its
//! original map scratch across pivots. Failure only restores the source words.
use super::super::numeric_phase_maps;
use super::super::numeric_transaction::LoopBound;
use super::*;
use crate::native_artifact::program::prepare::numeric_phase::post_write::PostWrite;
use crate::native_artifact::program::prepare::readonly_numeric::Proof;

pub(super) struct WorkingBank {
    pub entry: Block,
    pub finish: Block,
    bounds: PostWrite,
}
impl WorkingBank {
    pub(super) fn new(b: &mut FunctionBuilder<'_>, bounds: PostWrite) -> Self {
        Self {
            entry: b.create_block(),
            finish: b.create_block(),
            bounds,
        }
    }
    fn require(b: &mut FunctionBuilder<'_>, valid: Value, decline: Block) {
        let next = b.create_block();
        b.ins().brif(valid, next, &[], decline, &[]);
        b.switch_to_block(next);
    }
    pub(super) fn materialize(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        proof: &Proof,
        shadow: usize,
        scratch: Value,
        original: Value,
        decline: Block,
        ready: Block,
        loops: &mut Vec<LoopBound>,
    ) -> Result<(), NativeCompileError> {
        let view = shadow + proof.view(self.bounds.array);
        let private = words.read(b, shadow + proof.private_flag(self.bounds.array));
        let owned = b.ins().icmp_imm(IntCC::Equal, private, 1);
        Self::require(b, owned, decline);
        for (lane, expected) in [
            self.bounds.elements,
            self.bounds.extents[0],
            self.bounds.extents[1],
        ]
        .into_iter()
        .enumerate()
        {
            let actual = words.read(b, view + 1 + lane);
            let good = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
            Self::require(b, good, decline);
        }
        let bytes = self.bytes();
        let nz = b.ins().icmp_imm(IntCC::NotEqual, original, 0);
        Self::require(b, nz, decline);
        let size = b.ins().iconst(types::I64, i64::from(bytes));
        let (end, over) = b.ins().uadd_overflow(original, size);
        let valid = b.ins().icmp_imm(IntCC::Equal, over, 0);
        Self::require(b, valid, decline);
        let scratch_end = b.ins().iadd(scratch, size);
        let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, scratch);
        let after = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, scratch_end, original);
        let separate = b.ins().bor(before, after);
        Self::require(b, separate, decline);
        numeric_phase_maps::initialize_scratch(b, original, scratch, bytes, 8, loops)?;
        words.write(b, view, scratch);
        b.ins().jump(ready, &[]);
        Ok(())
    }
    pub(super) fn commit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        proof: &Proof,
        shadow: usize,
        scratch: Value,
        original: Value,
        exit: Block,
        loops: &mut Vec<LoopBound>,
    ) -> Result<(), NativeCompileError> {
        numeric_phase_maps::initialize_scratch(b, scratch, original, self.bytes(), 8, loops)?;
        words.write(b, shadow + proof.view(self.bounds.array), original);
        b.ins().jump(exit, &[]);
        Ok(())
    }
    pub(super) fn bytes(&self) -> u32 {
        // PostWrite::derive checked this product against the map scratch limit.
        (self.bounds.elements * 8) as u32
    }
}
