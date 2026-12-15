//! Validate immutable input descriptors once per call for a fixed gather span.
use super::super::{Flow, Plan};
use super::{Address, Kernel, Limit, Words, fixed_input_shape, span};
use cranelift_codegen::ir::{InstBuilder, Value, types};
use cranelift_frontend::FunctionBuilder;

/// A predicate local to the current function. Never read a payload or take a
/// failure edge at entry: even an invalid descriptor can be on an unused path.
pub(super) struct Admission {
    pub(super) valid: Value,
    pub(super) last_ordinal: u64,
}

impl Kernel {
    /// Every active index into the table is ordinal * stride + cursor.
    /// Restrict the ordinal so even the last cursor fits the initialized table.
    /// This simultaneously proves both checked arithmetic operations.
    pub(super) fn fixed_rows(&self, plan: &Plan, flow: &Flow) -> Option<(u64, Vec<(usize, u64)>)> {
        let gather = self.gather?;
        let Limit::Constant(end) = self.limit else {
            return None;
        };
        let last = end.checked_sub(1).filter(|&n| n != 0)?;
        let mut extents = Vec::with_capacity(self.streams.len());
        let mut last_ordinal = u64::MAX;
        for (&source, &slot) in &self.streams {
            // Layout assigns each array value disjoint words. Only direct
            // inputs with no definition anywhere keep this descriptor over
            // every edge, including reentry through ordinary checked code.
            if !flow.inputs.contains(&source) || flow.defs.iter().any(|defs| defs.contains(&source))
            {
                return None;
            }
            let [rows, cols] = fixed_input_shape(plan, source)?;
            if rows != 1 && cols != 1 {
                return None;
            }
            let extent = rows.checked_mul(cols)?;
            if extent == 0 || extent > (isize::MAX / 8) as u64 {
                return None;
            }
            if source == gather.table.get() {
                let bound = extent.checked_sub(last)?.checked_div(gather.stride)?;
                last_ordinal = last_ordinal.min(bound);
            }
            for read in self.reads.iter().filter(|read| read.source.get() == source) {
                match read.address {
                    Address::Fixed(index) if index == gather.row => {
                        last_ordinal = last_ordinal.min(extent - 1);
                    }
                    Address::Fixed(Limit::Constant(i)) if (1..=extent).contains(&i) => {}
                    Address::Cursor if last <= extent => {}
                    Address::Indirect if self.key_extent? <= extent => {}
                    _ => return None,
                }
            }
            extents.push((slot, extent));
        }
        (last_ordinal != u64::MAX).then_some((last_ordinal, extents))
    }

    pub(in super::super) fn admit_inputs(
        &mut self,
        plan: &Plan,
        flow: &Flow,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
    ) {
        let rebase_cursor = super::paired::PackedRange::supports_rebased_cursor(self);
        let origins = super::paired::OriginPair::prove(self)
            .map(|pair| (self.accumulators.len(), pair.two_pairs(self)));
        if let Some(outer) = &mut self.outer {
            outer.admit_schedule(b, words, &self.streams, &self.reads, rebase_cursor, origins);
        }
        let Some((last_ordinal, extents)) = self.fixed_rows(plan, flow) else {
            return;
        };
        let zero = b.ins().iconst(types::I64, 0);
        let mut valid = b.ins().iconst(types::I8, 1);
        for (slot, extent) in extents {
            let last = b.ins().iconst(types::I64, extent as i64);
            let bytes = b.ins().iconst(types::I64, (extent * 8) as i64);
            let check = span(b, words, slot, zero, bytes, last);
            valid = b.ins().band(valid, check.valid);
        }
        self.admission = Some(Admission {
            valid,
            last_ordinal,
        });
    }

    pub(in super::super) fn admitted_rows(&self) -> Option<u64> {
        self.admission.as_ref().map(|a| a.last_ordinal + 1)
    }
}
