use super::*;
use crate::runtime::program::external::provider;
use crate::{RuntimeParticipantDecision, resource::RuntimeResidentProviderBinding};

pub(super) fn require_durable(
    binding: &RuntimeResidentProviderBinding,
    intent: RuntimeResourceWriteIntent,
) -> MResult<()> {
    let recovery = binding
        .participant(intent)?
        .ok_or_else(|| error("missing participant"))?;
    if !crate::runtime::extension::invoke_extension_value(
        format_args!("resource provider `{}`", binding.scheme()),
        "supports_durable_decisions",
        || recovery.supports_durable_decisions(),
    )? {
        return Err(error("participant lacks durable decision recovery"));
    }
    Ok(())
}

impl crate::MechRuntime {
    /// Settle only decisions from the trusted journal after process loss.
    /// This grants no authority to initiate a new operation.
    /// The host cannot specify a decision, action, target or replacement ID.
    /// Loading state and delivering sends still require normal admission.
    pub fn finish_resident_journal_decisions(
        &self,
        artifact: &ProgramArtifact,
        path: impl Into<std::path::PathBuf>,
        max_image_bytes: usize,
    ) -> MResult<()> {
        self.ensure_program_slot_available()?;
        let opening = OpeningJournal::open(
            JournalLocation::new(path.into(), max_image_bytes, false)?,
            artifact.revision(),
        )?;
        let mut image = opening
            .image
            .ok_or_else(|| error("missing decision record"))?;
        if image.decisions.is_empty() {
            return Ok(());
        }
        let turn = image
            .next_turn
            .checked_sub(1)
            .and_then(TurnId::new)
            .ok_or_else(sequence_exhausted)?;
        if turn.get() < image.through {
            return Err(error("decision precedes published state"));
        }
        let decision = if turn.get() == image.through {
            RuntimeParticipantDecision::Commit
        } else {
            RuntimeParticipantDecision::Abort
        };
        let nodes =
            mech_engine::resident::canonical_resource_effect_order(artifact).map_err(error)?;
        let mut actions = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (id, key) in &image.decisions {
            let ordinal = u32::try_from(id.sequence).map_err(error)?;
            if *id != resident_effect_id(image.instance, turn, ordinal)
                || key.is_empty()
                || !seen.insert(id.sequence)
            {
                return Err(error("participant decision identity mismatch"));
            }
            let node = *nodes
                .get(ordinal as usize)
                .ok_or_else(|| error("missing effect site"))?;
            let requirement = artifact
                .nodes()
                .get(node.get() as usize)
                .and_then(|n| n.as_operation())
                .and_then(|op| op.requirement)
                .ok_or_else(|| error("missing effect requirement"))?;
            let req = provider::resource_requirement(artifact, requirement, node)?;
            let intent = provider::write_intent(req).ok_or_else(|| error("expected mutation"))?;
            let binding = self.resources.resident_provider_binding(&req.base_uri)?;
            let contract = binding
                .semantic_write_contract(intent)?
                .ok_or_else(|| error("missing provider contract"))?;
            provider::compare_contract(artifact, node, contract)?;
            if !matches!(
                contract.interaction,
                ExternalInteraction::TransactionalExternal(
                    mech_core::TransactionalExternalContract {
                        protocol: TransactionalEffectProtocol::PrepareCommit
                    }
                )
            ) {
                return Err(error("site cannot recover isolated decisions"));
            }
            require_durable(&binding, intent)?;
            actions.push((binding, intent));
        }
        for (binding, intent) in actions {
            let (id, key) = image.decisions.remove(0);
            resolve_participant(&binding, intent, id, &key, decision)?;
            opening.store.save(&image, || Ok(()))?;
            opening.store.check()?;
        }
        Ok(())
    }
}
