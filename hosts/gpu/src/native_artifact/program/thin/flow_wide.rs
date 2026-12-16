//! Exact two-word representation and reduction for thin U128 rows.
use super::{D, Flow, Helper, Id, IntCC, NativeProgramLibraryTemplate, P, Result, S, U64, U128, Value, types};
use cranelift_codegen::ir::InstBuilder;

pub(super) fn is_word_row(body: &S, kind: &S) -> bool {
    matches!(body, S::Matrix { element, dimensions }
        if element.as_ref() == kind && dimensions.len() == 2
            && dimensions.contains(&D::Constant(1)))
}

pub(super) fn is_flat_word_matrix(body: &S, kind: &S) -> bool {
    is_word_row(body, kind)
        || (super::shapes::open_words(body)
            && matches!(body, S::Matrix { element, .. } if element.as_ref() == kind))
}

// These vectors have one ordinary u64 storage lane per element. Their
// immutable views share the same length, stride and checked index rules.
// Floating matrices can have deferred sparse storage and are excluded.
pub(super) fn is_direct_word_vector(body: &S) -> bool {
    is_flat_word_matrix(body, &U64)
        || is_word_row(body, &S::Bool)
        || is_word_row(body, &S::Index)
        || is_word_row(body, &super::I64)
}

pub(super) fn is_widening_conversion(template: &NativeProgramLibraryTemplate) -> bool {
    if template.primitive() != P::MatrixConversion {
        return false;
    }
    let [source] = template.inputs() else { return false };
    let target = template.output();
    is_flat_word_matrix(source.body(), &U64)
        && is_flat_word_matrix(target.body(), &U128)
        && matches!((source.body(), target.body()),
            (S::Matrix { dimensions: from, .. }, S::Matrix { dimensions: to, .. }) if from == to)
        && source.dimension_parameters() == target.dimension_parameters()
}

impl Flow<'_, '_, '_> {
    pub(super) fn sum_wide(&mut self, row: Id) -> Result<[Value; 2]> {
        let handle = self.word(row)?;
        let length = self.body.raw(Helper::Length, &[handle])?;
        let pointer = self.body.handle(Helper::Data, &[handle])?;
        let test = self.body.b.create_block();
        let element = self.body.b.create_block();
        let done = self.body.b.create_block();
        let cursor = self.body.b.append_block_param(test, types::I64);
        let low = self.body.b.append_block_param(test, types::I64);
        let high = self.body.b.append_block_param(test, types::I64);
        let out_low = self.body.b.append_block_param(done, types::I64);
        let out_high = self.body.b.append_block_param(done, types::I64);
        let zero = self.iconst(0);
        self.body.b.ins().jump(test, &[zero.into(), zero.into(), zero.into()]);
        self.body.b.switch_to_block(test);
        let more = self.body.b.ins().icmp(IntCC::UnsignedLessThan, cursor, length);
        self.body.b.ins().brif(more, element, &[], done, &[low.into(), high.into()]);
        self.body.b.switch_to_block(element);
        let upper_index = self.body.b.ins().iadd_imm(cursor, 1);
        let lower = self.native_word_at(pointer, cursor);
        let upper = self.native_word_at(pointer, upper_index);
        let (low, carry) = self.body.b.ins().uadd_overflow(low, lower);
        let carry = self.body.b.ins().uextend(types::I64, carry);
        let (high, overflow) = self.body.b.ins().uadd_overflow(high, upper);
        let (high, carry_overflow) = self.body.b.ins().uadd_overflow(high, carry);
        let overflow = self.body.b.ins().bor(overflow, carry_overflow);
        self.body.reject(overflow, self.body.overflow);
        let next = self.body.b.ins().iadd_imm(cursor, 2);
        self.body.b.ins().jump(test, &[next.into(), low.into(), high.into()]);
        self.body.b.switch_to_block(done);
        Ok([out_low, out_high])
    }
}
