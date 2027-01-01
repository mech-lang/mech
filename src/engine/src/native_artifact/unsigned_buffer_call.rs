//! Same-plan last-use candidates for selected packed buffer operations and
//! scalar matrix assignments. Exact kinds remain the selected call's proof.
//! Runtime exclusivity and the original current-visit checks remain mandatory.
use super::{
    NativeCollectionPrimitive as Primitive, NativeIterationAction as Action,
    NativeMatchAction as Scalar, NativeMatchValue as Value, NativeProgramArtifactPlan as Plan,
    NativeProgramFacts as Facts,
};
#[path = "unsigned_buffer_aliases.rs"]
mod aliases;

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct NativeUnsignedBufferCall {
    site: u32,
    source: Option<Value>,
    sublist: Option<Value>,
    owned_source_slots: Box<[Value]>,
}
super::program_image_proofs::image_struct!(NativeUnsignedBufferCall {
    site: u32,
    source: Option<Value>,
    sublist: Option<Value>,
    owned_source_slots: Box<[Value]>,
});
impl NativeUnsignedBufferCall {
    pub fn site(&self) -> u32 {
        self.site
    }
    pub fn source(&self) -> Option<Value> {
        self.source
    }
    pub fn sublist(&self) -> Option<Value> {
        self.sublist
    }
    pub fn owned_source_slots(&self) -> &[Value] {
        &self.owned_source_slots
    }
}
impl Plan {
    /// Recover both homes from a checked copy or a selected row opening.
    /// The latter preserves cells and geometry. Source liveness and current
    /// ownership still have to be established at each use.
    pub fn array_copy(&self, site: usize) -> Option<(Value, Value)> {
        let values = self.values();
        match self.blocks().get(site)?.action() {
            Action::Scalar(Scalar::Copy { source, output })
                if values[output.get() as usize].scalar_kind().is_none() =>
            {
                Some((*source, *output))
            }
            #[cfg(feature = "convert")]
            Action::LibraryCall {
                operands,
                output,
                template,
            } => {
                let [source] = operands.as_ref() else {
                    return None;
                };
                template
                    .opens_row(
                        values[source.get() as usize].definition(),
                        values[output.get() as usize].definition(),
                    )
                    .then_some((*source, *output))
            }
            _ => None,
        }
    }

    /// A fresh derived cache, not serialized ownership or source-site authority.
    pub fn unsigned_buffer_calls(&self) -> Vec<Option<NativeUnsignedBufferCall>> {
        self.facts().unsigned_buffer_calls()
    }
}
impl Facts<'_> {
    pub fn unsigned_buffer_calls(&self) -> Vec<Option<NativeUnsignedBufferCall>> {
        let facts = self;
        let plan = facts.plan();
        if !plan.blocks().iter().any(|block| matches!(block.action(), Action::LibraryCall { template, .. }
            if matches!(template.primitive(), Primitive::MatrixIndexedReplace | Primitive::MatrixCellReplace | Primitive::SequenceWithCapacity | Primitive::SequenceReserve | Primitive::SequenceAppend | Primitive::SequenceAppendLeBytes | Primitive::SequenceAppendSublist | Primitive::SequenceClear))) {
            return Vec::new();
        }
        plan.blocks()
            .iter()
            .enumerate()
            .map(|(site, block)| {
                let Action::LibraryCall {
                    template, operands, ..
                } = block.action()
                else {
                    return None;
                };
                let source = match template.primitive() {
                    Primitive::SequenceWithCapacity => None,
                    Primitive::MatrixIndexedReplace
                    | Primitive::MatrixCellReplace
                    | Primitive::SequenceReserve
                    | Primitive::SequenceAppend
                    | Primitive::SequenceAppendLeBytes
                    | Primitive::SequenceAppendSublist
                    | Primitive::SequenceClear => Some(*operands.first()?),
                    _ => return None,
                };
                let sublist = (template.primitive() == Primitive::SequenceAppendSublist)
                    .then(|| operands.get(1).copied())
                    .flatten();
                let owned_source_slots = source
                    .filter(|source| can_retire(facts, *source, site as u32))
                    .and_then(|source| aliases::possible(facts, source).ok())
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|value| can_retire(facts, *value, site as u32))
                    .collect();
                Some(NativeUnsignedBufferCall {
                    site: site as u32,
                    source,
                    sublist,
                    owned_source_slots,
                })
            })
            .collect()
    }
}

fn can_retire(facts: &Facts<'_>, value: Value, frontier: u32) -> bool {
    // A completed return/seed/latch is not a future read of the old visit.
    // Preserve exact control order and all opaque ownership frontiers, sharing
    // the same mechanical query as existing private-frame retirement.
    !facts
        .old_value_has_future_reads(value, frontier)
        .unwrap_or(true)
}
