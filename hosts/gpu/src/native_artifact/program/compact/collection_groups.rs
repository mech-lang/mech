//! A scalar push establishes the writable output, including its physical
//! ownership, growth and prefix-copy checks. Group only the following total
//! pointwise visits that fit in that very backing. The original latch and
//! all short tails stay in the source loop.
use super::{CheckedCollectionRead, Collections, Layout, NativeCompileError, Words};
use crate::native_artifact::{
    codegen::control::plan::CodePlan,
    program::{
        codegen::word_collections::constant_halfword_subtract,
        compact::checked_entry::resources::PhaseAccessAnchor,
    },
};
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

const VECTORS: usize = 8;
const ELEMENTS: i64 = VECTORS as i64 * 8;

impl Collections {
    pub(super) fn checked_group(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        collection: u32,
        next: &[Value],
        access: CheckedCollectionRead<'_>,
    ) -> Result<(), NativeCompileError> {
        let Some(region) = access.prepared.metadata().word_collections.iter().find(|region| {
            region.collection == collection
                && region.push as usize == access.site
                && access.sites.has_collection_read(region.iteration)
                && access.sites.physical_scope(Some(region.iteration)) == Some(region.iteration)
        }) else {
            return Ok(());
        };
        let code = CodePlan::Program(access.prepared);
        let Some(threshold) = constant_halfword_subtract(code, region) else {
            return Ok(());
        };
        let cursor = self.cursor(region.iteration)?;
        let index = b.use_var(cursor.index);
        let count = b.use_var(cursor.count);
        let length = next[1];
        let capacity = next[2];
        // The scalar cursor is still on the just-written element. Compare
        // remaining counts without adding to either extent near u64::MAX.
        let after = b.ins().iadd_imm(index, 1);
        let aligned = b.ins().icmp(IntCC::Equal, length, after);
        let mut ready = aligned;
        for extent in [count, capacity] {
            let valid = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, length, extent);
            let remaining = b.ins().isub(extent, length);
            let fits = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, ELEMENTS);
            let enough = b.ins().band(valid, fits);
            ready = b.ins().band(ready, enough);
        }
        let group = b.create_block();
        let done = b.create_block();
        b.ins().brif(ready, group, &[], done, &[]);
        b.switch_to_block(group);
        let source = words.read(b, layout.slot(region.source));
        let bytes = b.ins().imul_imm(length, 2);
        let input = b.ins().iadd(source, bytes);
        let output = b.ins().iadd(next[0], bytes);
        let threshold = b.ins().iconst(types::I16, i64::from(threshold));
        let threshold = b.ins().splat(types::I16X8, threshold);
        for lane in 0..VECTORS {
            let offset = (lane * 16) as i32;
            let word = b.ins().load(types::I16X8, MemFlags::new(), input, offset);
            let load = b.func.dfg.value_def(word).unwrap_inst();
            let result = b.ins().usub_sat(word, threshold);
            let store = b.ins().store(MemFlags::new(), result, output, offset);
            access.reads.push(PhaseAccessAnchor::collection_group(
                region.body, region.iteration, lane, load, input, None,
            )?);
            access.reads.push(PhaseAccessAnchor::collection_group(
                region.push, region.iteration, lane, store, output, Some(result),
            )?);
        }
        // The normal latch advances by one. Advance only the extra visits
        // here and publish exactly the initialized portion of this row.
        let end = b.ins().iadd_imm(length, ELEMENTS);
        let last = b.ins().iadd_imm(index, ELEMENTS);
        b.def_var(cursor.index, last);
        let row = &self.builders[collection as usize];
        b.def_var(row[1], end);
        b.def_var(row[4], end);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        Ok(())
    }
}
