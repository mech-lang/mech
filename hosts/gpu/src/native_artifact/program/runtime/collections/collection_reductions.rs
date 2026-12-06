//! A preadmitted U64 reduction at the fresh outer header. The normal
//! collection finish owns final geometry, publication and the capability sink.
use super::*;
use crate::native_artifact::program::prepare::collection_reductions::{Operation, Region};
use mech_engine::resident::collection_reductions::{
    self as counts, CountInputs, CountWork, Selection,
};

impl State {
    pub(in crate::native_artifact::program::runtime) fn reduce_collection(
        &mut self,
        ctx: &mut CollectionExecution<'_, '_, '_, '_>,
        region: Region,
        remaining: u64,
    ) -> Result<bool, Error> {
        let id = region.collection;
        let i = region.iteration as usize;
        let Some(source) = self.sources[i].as_ref() else {
            return Err(invalid("count without a live generator"));
        };
        if ctx.worker().is_some()
            || remaining == 0
            || remaining != source.count
            || ctx.progress().get(i * 2) != Some(&remaining)
            || ctx.progress().get(i * 2 + 1) != Some(&1)
            || source.index_offset != 0
            || source.element.is_some()
        {
            return Ok(false);
        }
        let backing = source.backing.clone();
        if matches!(region.operation, Operation::PresentU64) {
            let SourceBacking::Value(keys) = &backing else {
                return Ok(false);
            };
            let schemas = &ctx.descriptor().metadata().schemas;
            let Some(elements) = counts::OptionalU64s::new(keys, schemas) else {
                return Ok(false);
            };
            if elements.element_count() as u64 != remaining {
                return Err(invalid("optional generator geometry differs"));
            }
            self.account(ctx, id, 0, mul(remaining, 2)?)?;
            let accepted = elements.present().count();
            self.fill_packed_words(ctx, id, accepted, |output| {
                output.extend(elements.present());
            })?;
            return Ok(true);
        }
        let keys_owner = ctx.arena_copy_current(region.keys.get())?;
        if matches!(
            region.operation,
            Operation::Gather | Operation::AdjacentChanges
        ) {
            let Some(keys) = counts::strings(&keys_owner) else {
                return Ok(false);
            };
            let selection = match (region.operation, &backing) {
                (Operation::Gather, SourceBacking::Value(indices)) => {
                    let ValueData::Matrix(matrix) = indices.data() else {
                        return Ok(false);
                    };
                    let indices = match matrix.elements() {
                        mech_core::snapshot::SequenceView::Index(indices)
                        | mech_core::snapshot::SequenceView::U64(indices) => indices,
                        _ => return Ok(false),
                    };
                    if indices.len() as u64 != remaining {
                        return Ok(false);
                    }
                    Selection::Gather(indices)
                }
                (Operation::AdjacentChanges, SourceBacking::U64Range { start: 2 })
                    if keys.len().checked_sub(1) == Some(remaining as usize) =>
                {
                    Selection::Changes
                }
                _ => return Ok(false),
            };
            return self.select_strings(ctx, region, keys, selection, remaining);
        }
        let SourceBacking::Value(probes) = &backing else {
            return Ok(false);
        };
        let descriptor = ctx.descriptor();
        let def = &descriptor.metadata().plan.collections()[id as usize];
        let origin = def.origin();
        let overflow = || invalid("collection count work overflows");
        let (probe_count, plan) = match region.operation {
            Operation::Count(kind) => {
                let Some(inputs) = CountInputs::new(kind, &keys_owner, probes) else {
                    return Ok(false);
                };
                if inputs.probe_count() as u64 != remaining {
                    return Err(invalid("count generator geometry differs"));
                }
                let plan = inputs.prepare(
                    |work| match work {
                        CountWork::Metadata(work) => self.account(ctx, id, 0, work),
                        CountWork::Compare(work) => {
                            self.account(ctx, id, 0, work)?;
                            ctx.library()
                                .charge(work, work)
                                .map_err(|error| Error::Collection { origin, error })
                        }
                    },
                    overflow,
                )?;
                (inputs.probe_count(), Some(plan))
            }
            Operation::Repeat(_) => {
                let Some(probes) = counts::strings(probes) else {
                    return Ok(false);
                };
                if probes.len() as u64 != remaining {
                    return Err(invalid("repeat generator geometry differs"));
                }
                (probes.len(), None)
            }
            _ => unreachable!("remaining collection reductions were handled before counting"),
        };
        self.fill_packed_words(ctx, id, probe_count, |output| {
            let repeated = match region.operation {
                Operation::Repeat(word) => word,
                _ => 0,
            };
            output.resize(probe_count, repeated);
            if let Some(plan) = plan {
                plan.fill(output);
            }
        })?;
        Ok(true)
    }

    fn fill_packed_words(
        &mut self,
        ctx: &mut CollectionExecution<'_, '_, '_, '_>,
        id: u32,
        len: usize,
        fill: impl FnOnce(&mut Vec<u64>),
    ) -> Result<(), Error> {
        let descriptor = ctx.descriptor();
        let def = &descriptor.metadata().plan.collections()[id as usize];
        let origin = def.origin();
        let count = len as u64;
        let bytes = mul(count, 8)?;
        let live = add(self.live_bytes, bytes)?;
        let output = &descriptor.metadata().plan.values()[def.output().get() as usize];
        let nodes = add(
            self.retained_nodes()?,
            data::output_nodes(output.definition().body(), count)?,
        )?;
        let builder = self.builder(id)?;
        if builder.values.len() != 0
            || builder.values.capacity() != 0
            || builder.reservation.capacity_bytes() != 0
            || builder.values.packed_width() != Some(8)
        {
            return Err(invalid("reduction requires a fresh U64 builder"));
        }
        let output_bytes = builder.values.output_bytes(
            bytes,
            count,
            len,
            output.definition().dimension_parameters().len(),
        )?;
        let limits = ctx.limits();
        check(
            origin,
            Dimension::OutputElements,
            count,
            limits.max_output_elements,
        )?;
        check(
            origin,
            Dimension::OutputBytes,
            output_bytes,
            limits.max_output_bytes,
        )?;
        check(
            origin,
            Dimension::TemporaryBytes,
            live,
            limits.max_temporary_bytes,
        )?;
        check(
            origin,
            Dimension::RetainedNodes,
            nodes,
            limits.max_retained_nodes,
        )?;
        self.account(ctx, id, bytes, add(mul(bytes, 16)?, 128)?)?;
        let builder = self.builder(id)?;
        let _replacement = ctx.library().memory_budget().reserve_nodes(1)?;
        builder.reservation.resize_capacity(bytes)?;
        builder.values.reserve(len)?;
        let data::CollectedValues::U64(output) = &mut builder.values else {
            return Err(invalid("reduction output has another kind"));
        };
        fill(output);
        if output.len() != len {
            return Err(invalid("packed reduction output length differs"));
        }
        builder.payload_bytes = bytes;
        self.live_bytes = live;
        Ok(())
    }
}

impl State {
    fn select_strings(
        &mut self,
        ctx: &mut CollectionExecution<'_, '_, '_, '_>,
        region: Region,
        keys: &[Box<str>],
        selection: Selection<'_>,
        iterations: u64,
    ) -> Result<bool, Error> {
        let id = region.collection;
        let descriptor = ctx.descriptor();
        let def = &descriptor.metadata().plan.collections()[id as usize];
        let origin = def.origin();
        let output = &descriptor.metadata().plan.values()[def.output().get() as usize];
        self.account(ctx, id, 0, add(mul(iterations, 8)?, keys.len() as u64)?)?;
        if matches!(selection, Selection::Changes) {
            let longest = counts::maximum_key_bytes(keys, &[]);
            let comparisons = mul(mul(iterations, 2)?, longest)?;
            self.account(ctx, id, 0, comparisons)?;
            ctx.library()
                .charge(comparisons, comparisons)
                .map_err(|error| Error::Collection { origin, error })?;
        }
        let mut count = 0_u64;
        let mut payload = 0_u64;
        if !selection.visit(keys, |text| {
            count = add(count, 1)?;
            payload = add(payload, text.len() as u64)?;
            Ok::<(), Error>(())
        })? {
            return Ok(false);
        }
        let size = usize::try_from(count)
            .map_err(|_| invalid("String projection exceeds address space"))?;
        let nodes = add(
            self.retained_nodes()?,
            data::output_nodes(output.definition().body(), count)?,
        )?;
        let limits = ctx.limits();
        let live_before = self.live_bytes;
        let builder = self.builder(id)?;
        if !matches!(builder.values, data::CollectedValues::Draft(_))
            || builder.values.capacity() != 0
            || builder.reservation.capacity_bytes() != 0
        {
            return Err(invalid("String projection requires fresh draft storage"));
        }
        let projected = data::CollectedValues::ProjectedStrings(Box::default());
        let bytes = projected.backing_bytes(size, payload)?;
        let live = add(live_before, bytes)?;
        let encoded = projected.output_bytes(
            payload,
            count,
            size,
            output.definition().dimension_parameters().len(),
        )?;
        check(
            origin,
            Dimension::OutputElements,
            count,
            limits.max_output_elements,
        )?;
        check(
            origin,
            Dimension::OutputBytes,
            encoded,
            limits.max_output_bytes,
        )?;
        check(
            origin,
            Dimension::TemporaryBytes,
            live,
            limits.max_temporary_bytes,
        )?;
        check(
            origin,
            Dimension::RetainedNodes,
            nodes,
            limits.max_retained_nodes,
        )?;
        self.account(ctx, id, payload, add(mul(bytes, 16)?, 128)?)?;
        let memory = ctx.library().memory_budget();
        let nodes = memory.reserve_nodes(count)?;
        let _replacement = memory.reserve_nodes(1)?;
        let builder = self.builder(id)?;
        builder.reservation.resize_capacity(bytes)?;
        let mut strings = Vec::new();
        strings
            .try_reserve_exact(size)
            .map_err(|_| invalid("String projection allocation failed"))?;
        let mut strings = super::allocation::exact_capacity(
            strings,
            size,
            "String projection exceeds admitted capacity",
        )?;
        selection.visit(keys, |text| {
            if strings.len() == size {
                return Err(invalid("String projection exceeds admitted length"));
            }
            let mut copy = String::new();
            copy.try_reserve_exact(text.len())
                .map_err(|_| invalid("String projection allocation failed"))?;
            if copy.capacity() != text.len() {
                return Err(invalid("String projection capacity exceeds admission"));
            }
            copy.push_str(text);
            strings.push(copy.into_boxed_str());
            Ok::<(), Error>(())
        })?;
        builder.values = data::CollectedValues::ProjectedStrings(strings.into_boxed_slice());
        builder.nodes.merge(nodes)?;
        builder.payload_bytes = payload;
        self.live_bytes = live;
        Ok(true)
    }
}
