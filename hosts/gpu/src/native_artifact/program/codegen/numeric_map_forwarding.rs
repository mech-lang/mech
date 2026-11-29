//! Compile-local representations for a complete checked vector replacement.
//! Two native banks never escape this function. Before every cold/terminal
//! boundary the latest complete representation is copied to its real Core
//! owner and its exact owner pointer is restored in the existing word bank.
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::prepare::{
    numeric_phase::matrix_maps::Replacement, numeric_plan::Operation, readonly_numeric::Proof,
    tail::Region,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, Variable};

/// Source-derived description only. It grants no view, budget, or publication
/// authority and is never serialized or accepted from a caller/image.
#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact) struct Recipe {
    array: usize,
    bytes: u32,
    width: u8,
    elements: u64,
    source_header: u32,
}
impl Recipe {
    pub(in crate::native_artifact) fn derive(region: &Region) -> Option<Self> {
        let proof = region.numeric.as_ref()?;
        if region.numeric_tree.is_some()
            || proof.phase.is_none()
            || proof.arrays.iter().any(|array| array.appends)
            || proof
                .actions
                .iter()
                .any(|(_, action)| matches!(action, Operation::Fallback))
        {
            return None;
        }
        let mut maps = proof.actions.iter().filter_map(|(site, action)| {
            if let Operation::Map { replacement } = action {
                Some((*site, replacement.as_ref()))
            } else {
                None
            }
        });
        let (_, replacement) = maps.next()?;
        if maps.next().is_some() {
            return None;
        }
        let source = &replacement.source;
        let array = proof.arrays.get(replacement.target)?;
        if !array.writable
            || !matches!(array.width, 1 | 2 | 4 | 8)
            || source.region.output_width != array.width
            || !source.region.range
            || source.region.rectangle.is_some()
            || source.region.reduction.is_some()
            || source.count != source.elements
            || source.extents[0].checked_mul(source.extents[1])? != source.elements
            || (source.extents[0] != 1 && source.extents[1] != 1)
        {
            return None;
        }
        let bytes = source.elements.checked_mul(u64::from(array.width))?;
        if bytes == 0 || bytes > 65536 {
            return None;
        }
        Some(Self {
            array: replacement.target,
            bytes: bytes as u32,
            width: array.width,
            elements: source.elements,
            source_header: source.region.header,
        })
    }
    fn matches(self, replacement: &Replacement) -> bool {
        self.array == replacement.target
            && self.source_header == replacement.source.region.header
            && self.elements == replacement.source.elements
            && self.width == replacement.source.region.output_width
    }
}

/// Opaque code-generation state. Only a successful complete map can install a
/// bank pointer. A failed attempt keeps the previous representation unchanged.
/// Core owner/resource/error authority stays in the unchanged phase runtime.
pub(super) struct Banks {
    recipe: Recipe,
    pointers: [Value; 2],
    home: Variable,
}
impl Banks {
    pub(super) fn new(b: &mut FunctionBuilder<'_>, recipe: Recipe) -> Self {
        let pointers = core::array::from_fn(|_| {
            let slot = b.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                recipe.bytes,
                3,
            ));
            b.ins().stack_addr(types::I64, slot, 0)
        });
        let home = b.declare_var(types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.def_var(home, zero);
        Self {
            recipe,
            pointers,
            home,
        }
    }
    pub(super) fn matches(&self, replacement: &Replacement) -> bool {
        self.recipe.matches(replacement)
    }
    fn current_is_bank(&self, b: &mut FunctionBuilder<'_>, current: Value) -> Value {
        let first = b.ins().icmp(IntCC::Equal, current, self.pointers[0]);
        let second = b.ins().icmp(IntCC::Equal, current, self.pointers[1]);
        b.ins().bor(first, second)
    }
    /// Select a destination disjoint from the complete current representation.
    /// A first-change factory may have replaced the heap owner since entry;
    /// capture that CURRENT real home, never the older immutable source view.
    pub(super) fn stage(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
    ) -> (Value, Value) {
        let view = shadow + proof.view(self.recipe.array);
        let current = words.read(b, view);
        let is_first = b.ins().icmp(IntCC::Equal, current, self.pointers[0]);
        let destination = b.ins().select(is_first, self.pointers[1], self.pointers[0]);
        let home = if let Some(bank) = proof.map_bank(self.recipe.array) {
            words.read(b, shadow + bank)
        } else {
            let prior = b.use_var(self.home);
            let private = self.current_is_bank(b, current);
            b.ins().select(private, prior, current)
        };
        b.def_var(self.home, home);
        (destination, home)
    }
    /// The retained Core publication home cannot overlap either native bank.
    /// Its complete span was independently guarded by the phase map emitter.
    pub(super) fn guard_home(&self, b: &mut FunctionBuilder<'_>, home: Value, miss: Block) {
        let end = b.ins().iadd_imm(home, i64::from(self.recipe.bytes));
        for bank in self.pointers {
            let bank_end = b.ins().iadd_imm(bank, i64::from(self.recipe.bytes));
            let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, bank);
            let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, bank_end, home);
            let separate = b.ins().bor(before, after);
            require(b, separate, miss);
        }
    }
    /// Guard every current read span before touching the next bank. This also
    /// protects retained captures if source admission ever broadens: an alias
    /// to the chosen bank declines BEFORE complement initialization.
    pub(super) fn guard_inputs(
        &self,
        b: &mut FunctionBuilder<'_>,
        destination: Value,
        matrices: &[[Value; 4]],
        widths: &[u8],
        miss: Block,
    ) -> Result<(), NativeCompileError> {
        if matrices.len() != widths.len() {
            return Err(backend("forwarded map lost read widths"));
        }
        let output_end = b.ins().iadd_imm(destination, i64::from(self.recipe.bytes));
        for (view, width) in matrices.iter().zip(widths) {
            if !matches!(*width, 1 | 2 | 4 | 8) {
                return Err(backend("forwarded map lost scalar read width"));
            }
            let factor = b.ins().iconst(types::I64, i64::from(*width));
            let (bytes, overflow) = b.ins().umul_overflow(view[1], factor);
            let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            require(b, valid, miss);
            let (end, overflow) = b.ins().uadd_overflow(view[0], bytes);
            let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            require(b, valid, miss);
            let empty = b.ins().icmp_imm(IntCC::Equal, view[1], 0);
            let nonnull = b.ins().icmp_imm(IntCC::NotEqual, view[0], 0);
            let valid = b.ins().bor(empty, nonnull);
            require(b, valid, miss);
            let before = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, end, destination);
            let after = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, output_end, view[0]);
            let separate = b.ins().bor(before, after);
            let separate = b.ins().bor(empty, separate);
            require(b, separate, miss);
        }
        Ok(())
    }
    /// Commit only after every selected output store/check has completed and
    /// the identity complement is initialized. No source operation follows
    /// this private pointer update before the normal source continuation.
    pub(super) fn commit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        pointer: Value,
    ) {
        words.write(b, shadow + proof.view(self.recipe.array), pointer);
        let one = b.ins().iconst(types::I64, 1);
        words.write(b, shadow + proof.private_flag(self.recipe.array), one);
    }
    /// Nonfallible materialization of a complete representation. No stack
    /// pointer reaches a snapshot, cold helper, ordinary continuation or exit.
    pub(super) fn flush(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
    ) -> Result<(), NativeCompileError> {
        let view = shadow + proof.view(self.recipe.array);
        let current = words.read(b, view);
        let forwarded = self.current_is_bank(b, current);
        let cold = b
            .current_block()
            .is_some_and(|block| b.func.layout.is_cold(block));
        let copy = b.create_block();
        let done = b.create_block();
        if cold {
            b.set_cold_block(copy);
            b.set_cold_block(done);
        }
        b.ins().brif(forwarded, copy, &[], done, &[]);
        b.switch_to_block(copy);
        let home = b.use_var(self.home);
        let zero = b.ins().iconst(types::I64, 0);
        let count = b.ins().iconst(types::I64, self.recipe.elements as i64);
        copy_span(b, current, home, zero, count, self.recipe.width)?;
        words.write(b, view, home);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        Ok(())
    }
}
fn require(b: &mut FunctionBuilder<'_>, good: Value, miss: Block) {
    let next = b.create_block();
    b.ins().brif(good, next, &[], miss, &[]);
    b.switch_to_block(next);
}

/// Integer, byte-preserving copy of one clipped initialized span. The caller
/// proves first+count<=extent and disjoint full backing spans before entry.
/// Vector loads stay wholly within the span; exact scalar tails touch no hole.
/// No runtime helper, allocation, floating operation or new source bill.
pub(super) fn copy_span(
    b: &mut FunctionBuilder<'_>,
    source: Value,
    destination: Value,
    first: Value,
    count: Value,
    width: u8,
) -> Result<(), NativeCompileError> {
    let ty = match width {
        1 => types::I8,
        2 => types::I16,
        4 => types::I32,
        8 => types::I64,
        _ => return Err(backend("forwarded copy lost exact width")),
    };
    let displacement = b.ins().imul_imm(first, i64::from(width));
    let source = b.ins().iadd(source, displacement);
    let destination = b.ins().iadd(destination, displacement);
    let bytes = b.ins().imul_imm(count, i64::from(width));
    let cold = b
        .current_block()
        .is_some_and(|block| b.func.layout.is_cold(block));
    let head = b.create_block();
    let packed = b.create_block();
    let tail = b.create_block();
    let cell = b.create_block();
    let done = b.create_block();
    if cold {
        for block in [head, packed, tail, cell, done] {
            b.set_cold_block(block);
        }
    }
    b.append_block_param(head, types::I64);
    b.append_block_param(tail, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let offset = b.block_params(head)[0];
    let remaining = b.ins().isub(bytes, offset);
    let vector = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 16);
    b.ins().brif(vector, packed, &[], tail, &[offset.into()]);
    b.switch_to_block(packed);
    let input = b.ins().iadd(source, offset);
    let output = b.ins().iadd(destination, offset);
    let bits = b.ins().load(types::I8X16, MemFlags::new(), input, 0);
    b.ins().store(MemFlags::new(), bits, output, 0);
    let next = b.ins().iadd_imm(offset, 16);
    b.ins().jump(head, &[next.into()]);
    b.switch_to_block(tail);
    let offset = b.block_params(tail)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, offset, bytes);
    b.ins().brif(more, cell, &[], done, &[]);
    b.switch_to_block(cell);
    let input = b.ins().iadd(source, offset);
    let output = b.ins().iadd(destination, offset);
    let bits = b.ins().load(ty, MemFlags::new(), input, 0);
    b.ins().store(MemFlags::new(), bits, output, 0);
    let next = b.ins().iadd_imm(offset, i64::from(width));
    b.ins().jump(tail, &[next.into()]);
    b.switch_to_block(done);
    Ok(())
}

#[cfg(all(test, feature = "jit"))]
#[path = "numeric_map_forwarding_tests.rs"]
mod tests;
