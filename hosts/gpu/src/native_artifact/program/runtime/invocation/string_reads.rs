//! Selected text projections and predicates; control flow stays generated.
use super::{Error, Invocation, invalid};
use mech_core::{MemoryObjectOwner, ResourceDemand, ValueData};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive, NativeIterationAction as Action, NativeScalarKind,
};

impl Invocation<'_, '_, '_> {
    pub(super) fn joined_text_word(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        let metadata = self.descriptor.metadata();
        let block = &metadata.plan.blocks()[site];
        let Action::LibraryCall {
            operands, output, ..
        } = block.action()
        else {
            return Err(invalid("text query outside its selected library call"));
        };
        let call = metadata.calls[site]
            .as_ref()
            .ok_or_else(|| invalid("text query lacks selected factory"))?;
        if !matches!(words, [0] | [0, 0])
            || operands.iter().any(|value| {
                metadata.plan.values()[value.get() as usize]
                    .scalar_kind()
                    .is_some()
            })
            || metadata.plan.values()[output.get() as usize].scalar_kind()
                != Some(NativeScalarKind::U64)
        {
            return Err(invalid("text query native transport differs"));
        }
        if self.has_uninventoried_private_owners() {
            return Ok(None);
        }
        let coexistence = self.selected_join_coexistence(None)?;
        let arena = &self.state.arena;
        let work = &mut self.state.control.work;
        let source = arena.borrow_current(operands[0].get(), work)?;
        let order = operands
            .get(1)
            .map(|value| arena.borrow_current(value.get(), work))
            .transpose()?;
        call.joined_text_word(source, order, self.limits, &self.state.library, coexistence)
            .map(Some)
            .map_err(|error| Error::Library {
                origin: block.origin(),
                error,
            })
    }

    /// Selected scalar String predicates consume two admitted arena owners and
    /// produce a native Bool word. No dynamic call binding or Bool snapshot is needed.
    pub(super) fn string_comparison(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        let metadata = self.descriptor.metadata();
        let block = &metadata.plan.blocks()[site];
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = block.action()
        else {
            return Err(invalid("String predicate outside its selected call"));
        };
        let [left, right] = operands.as_ref() else {
            return Err(invalid("String predicate requires two operands"));
        };
        let negate = match template.primitive() {
            NativeCollectionPrimitive::StringEqual => false,
            NativeCollectionPrimitive::StringNotEqual => true,
            _ => return Err(invalid("String predicate has another selected factory")),
        };
        if words != [0, 0]
            || metadata.plan.values()[output.get() as usize].scalar_kind()
                != Some(NativeScalarKind::Bool)
        {
            return Err(invalid("String predicate native transport differs"));
        }
        let Some(geometry) = self.retained_caller_geometry(site)? else {
            return Ok(None);
        };
        let demand = ResourceDemand {
            output_elements: 1,
            turn_peak_bytes: geometry
                .live_bytes
                .checked_add(8)
                .ok_or_else(|| invalid("String predicate capacity overflow"))?,
            retained_nodes: geometry.live_nodes,
            ..ResourceDemand::default()
        };
        // Keep the canonical path and its precise diagnostic when capacity is tight.
        if mech_core::first_call_memory_budget_violation(
            MemoryObjectOwner::NodeOutput {
                node: block.origin().node(),
                port: 0,
            },
            demand,
            8,
            0,
            self.limits,
        )
        .is_some()
        {
            return Ok(None);
        }
        let left = self
            .state
            .arena
            .copy_current(left.get(), &mut self.state.control.work)?;
        let right = self
            .state
            .arena
            .copy_current(right.get(), &mut self.state.control.work)?;
        let (ValueData::String(left), ValueData::String(right)) = (left.data(), right.data())
        else {
            return Err(invalid("String predicate received a non-String owner"));
        };
        let bytes = u64::try_from(left.len().max(right.len()).max(1))
            .map_err(|_| invalid("String predicate work overflow"))?;
        self.state
            .library
            .charge(bytes, bytes)
            .map_err(|error| Error::Collection {
                origin: block.origin(),
                error,
            })?;
        Ok(Some(u64::from((left == right) ^ negate)))
    }

    pub(super) fn string_matrix_element_call(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<bool, Error> {
        let metadata = self.descriptor.metadata();
        let Some(call) = metadata.calls[site].as_ref() else {
            return Err(invalid("String read lacks selected factory"));
        };
        let Action::LibraryCall {
            operands, output, ..
        } = metadata.plan.blocks()[site].action()
        else {
            return Err(invalid("String read outside selected library action"));
        };
        if operands.len() != 2
            || words.len() != 2
            || words[0] != 0
            || !call.supports_string_matrix_element()
            || metadata.plan.values()[operands[0].get() as usize]
                .scalar_kind()
                .is_some()
            || metadata.plan.values()[operands[1].get() as usize].scalar_kind()
                != Some(NativeScalarKind::U64)
            || metadata.plan.values()[output.get() as usize]
                .scalar_kind()
                .is_some()
        {
            return Err(invalid("String read native transport differs"));
        }
        let Some(geometry) = self.retained_caller_geometry(site)? else {
            return Ok(false);
        };
        let source = self
            .state
            .arena
            .copy_current(operands[0].get(), &mut self.state.control.work)?;
        let memory = self.state.library.memory_budget();
        let source_bytes = source
            .memory_budget_retained_bytes(&memory)
            .ok_or_else(|| invalid("String source is not admitted"))?;
        let source_nodes = source
            .memory_budget_retained_nodes(&memory)
            .ok_or_else(|| invalid("String source nodes are not admitted"))?;
        let coexistence = ResourceDemand {
            turn_peak_bytes: geometry
                .live_bytes
                .checked_sub(source_bytes)
                .ok_or_else(|| invalid("String source exceeds caller bytes"))?,
            retained_nodes: geometry
                .live_nodes
                .checked_sub(source_nodes)
                .ok_or_else(|| invalid("String source exceeds caller nodes"))?,
            ..ResourceDemand::default()
        };
        let result = call
            .string_matrix_element(
                &source,
                words[1],
                self.limits,
                &self.state.library,
                coexistence,
            )
            .map_err(|error| Error::Library {
                origin: metadata.plan.blocks()[site].origin(),
                error,
            })?;
        let Some(result) = result else {
            return Ok(false);
        };
        self.state
            .arena
            .put(output.get(), &result, &mut self.state.control.work)?;
        self.state.consumed = true;
        Ok(true)
    }
}
