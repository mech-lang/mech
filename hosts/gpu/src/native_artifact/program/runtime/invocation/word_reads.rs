//! Original selected typed reads returning words into native scalar storage.
use super::{Error, Invocation, invalid};
use mech_engine::native_artifact::{NativeIterationAction as Action, NativeScalarKind};

impl Invocation<'_, '_, '_> {
    pub(super) fn scalar_matrix_element_call(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        let descriptor = self.descriptor;
        let Some(call) = descriptor.metadata().calls[site].as_ref() else {
            return Ok(None);
        };
        let Some((kind, selector)) = call.scalar_matrix_access_kinds() else {
            return Ok(None);
        };
        let Action::LibraryCall {
            operands, output, ..
        } = descriptor.metadata().plan.blocks()[site].action()
        else {
            return Err(invalid("scalar matrix read outside selected call"));
        };
        if words.len() != operands.len()
            || words.first() != Some(&0)
            || descriptor.metadata().plan.values()[operands[0].get() as usize]
                .scalar_kind()
                .is_some()
            || operands[1..].iter().any(|value| {
                descriptor.metadata().plan.values()[value.get() as usize].scalar_kind()
                    != Some(selector)
            })
            || descriptor.metadata().plan.values()[output.get() as usize].scalar_kind()
                != Some(kind)
        {
            return Err(invalid("scalar matrix read native transport differs"));
        }
        if self.has_uninventoried_private_owners() {
            return Ok(None);
        }
        let coexistence = self.selected_join_coexistence(None)?;
        let source = self
            .state
            .arena
            .borrow_current(operands[0].get(), &mut self.state.control.work)?;
        let word = call
            .scalar_matrix_element(
                source,
                &words[1..],
                self.limits,
                &self.state.library,
                coexistence,
            )
            .map_err(|error| Error::Library {
                origin: descriptor.metadata().plan.blocks()[site].origin(),
                error,
            })?;
        Ok(Some(word))
    }

    pub(super) fn record_scalar_field_call(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        let descriptor = self.descriptor;
        let Some(call) = descriptor.metadata().calls[site].as_ref() else {
            return Ok(None);
        };
        let Some(kind) = call.record_scalar_field_kind() else {
            return Ok(None);
        };
        let Action::LibraryCall {
            operands, output, ..
        } = descriptor.metadata().plan.blocks()[site].action()
        else {
            return Err(invalid("record scalar outside selected call"));
        };
        if operands.len() != 2
            || words != [0, 0]
            || operands.iter().any(|value| {
                descriptor.metadata().plan.values()[value.get() as usize]
                    .scalar_kind()
                    .is_some()
            })
            || descriptor.metadata().plan.values()[output.get() as usize].scalar_kind()
                != Some(kind)
        {
            return Err(invalid("record scalar native transport differs"));
        }
        if self.has_uninventoried_private_owners() {
            return Ok(None);
        }
        let coexistence = self.selected_join_coexistence(None)?;
        let source = self
            .state
            .arena
            .borrow_current(operands[0].get(), &mut self.state.control.work)?;
        let selector = self
            .state
            .arena
            .borrow_current(operands[1].get(), &mut self.state.control.work)?;
        let word = call
            .record_scalar_field(
                source,
                selector,
                self.limits,
                &self.state.library,
                coexistence,
            )
            .map_err(|error| Error::Library {
                origin: descriptor.metadata().plan.blocks()[site].origin(),
                error,
            })?;
        Ok(Some(word))
    }

    pub(super) fn unsigned_matrix_length_call(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        self.matrix_length_call_impl::<true>(site, words)
    }

    pub(in crate::native_artifact::program::runtime) fn matrix_length_call(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        self.matrix_length_call_impl::<false>(site, words)
    }

    fn matrix_length_call_impl<const UNSIGNED_ONLY: bool>(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        let descriptor = self.descriptor;
        let Some(call) = descriptor.metadata().calls[site].as_ref() else {
            return Ok(None);
        };
        if !(if UNSIGNED_ONLY {
            call.supports_unsigned_matrix_length()
        } else {
            call.supports_matrix_length()
        }) {
            return Ok(None);
        }
        let Action::LibraryCall {
            operands, output, ..
        } = descriptor.metadata().plan.blocks()[site].action()
        else {
            return Err(invalid("matrix length outside its selected call"));
        };
        if operands.len() != 1
            || words != [0]
            || descriptor.metadata().plan.values()[operands[0].get() as usize]
                .scalar_kind()
                .is_some()
            || descriptor.metadata().plan.values()[output.get() as usize].scalar_kind()
                != Some(NativeScalarKind::U64)
        {
            return Err(invalid("matrix length native transport differs"));
        }
        if self.has_uninventoried_private_owners() {
            return Ok(None);
        }
        let coexistence = self.selected_join_coexistence(None)?;
        let source = self
            .state
            .arena
            .borrow_current(operands[0].get(), &mut self.state.control.work)?;
        let word = call
            .matrix_length(source, self.limits, &self.state.library, coexistence)
            .map_err(|error| Error::Library {
                origin: descriptor.metadata().plan.blocks()[site].origin(),
                error,
            })?;
        Ok(Some(word))
    }

    pub(super) fn unsigned_matrix_element_call(
        &mut self,
        site: usize,
        words: &[u64],
    ) -> Result<Option<u64>, Error> {
        let descriptor = self.descriptor;
        let Some(call) = descriptor.metadata().calls[site].as_ref() else {
            return Ok(None);
        };
        if !call.supports_unsigned_matrix_element() {
            return Ok(None);
        }
        let Action::LibraryCall {
            operands, output, ..
        } = descriptor.metadata().plan.blocks()[site].action()
        else {
            return Err(invalid("word read outside its selected call"));
        };
        if operands.len() != 2
            || words.len() != 2
            || words[0] != 0
            || descriptor.metadata().plan.values()[operands[0].get() as usize]
                .scalar_kind()
                .is_some()
            || descriptor.metadata().plan.values()[operands[1].get() as usize].scalar_kind()
                != Some(NativeScalarKind::U64)
            || !descriptor.metadata().plan.values()[output.get() as usize]
                .scalar_kind()
                .is_some_and(|kind| kind.unsigned_maximum().is_some())
        {
            return Err(invalid("word read native transport differs"));
        }
        // Private windows/loans need their own owner census. Keep their existing
        // canonical route until this read strategy has the corresponding proof.
        if self.has_uninventoried_private_owners() {
            return Ok(None);
        }
        let coexistence = self.selected_join_coexistence(None)?;
        let source = self
            .state
            .arena
            .borrow_current(operands[0].get(), &mut self.state.control.work)?;
        let word = call
            .unsigned_matrix_element(
                source,
                words[1],
                self.limits,
                &self.state.library,
                coexistence,
            )
            .map_err(|error| Error::Library {
                origin: descriptor.metadata().plan.blocks()[site].origin(),
                error,
            })?;
        // Like a U64 structural observation, this is already a native word.
        // A later canonical use/publication constructs its actual Value there.
        Ok(Some(word))
    }
}
