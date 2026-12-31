//! A pointwise source closure feeds each original ordered sum term directly.
//! Reuse the ordinary reduction traversal; no producer bank or runtime dispatch.
use super::{
    numeric_binary::address,
    numeric_product_epilogues::Epilogue,
    numeric_sum::{self, Terms},
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value};
use cranelift_frontend::FunctionBuilder;
impl Terms for Epilogue<'_> {
    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        self.term(b, row, column, index, vector)
    }

    fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        index: Value,
        sum: Value,
        vector: bool,
    ) {
        let result = self.finish_sum(b, sum, index, vector);
        let result = self
            .compact_tail
            .map_or(result, |tail| tail.apply(b, result, vector));
        let destination = address(b, output, index);
        b.ins().store(MemFlags::new(), result, destination, 0);
    }
}
pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    output: Value,
    count: Value,
    inner: Value,
    axis: usize,
    terms: &Epilogue<'_>,
    done: Block,
) {
    numeric_sum::emit_terms(b, output, count, inner, axis, terms, done);
}
