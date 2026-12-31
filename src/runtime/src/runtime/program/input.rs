use mech_core::{MechError, MechErrorKind};
use std::collections::BTreeMap;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
use std::time::Instant;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use web_time::Instant;

#[derive(Debug)]
pub struct ResidentHostDrainOutcome {
    pub dequeued_packets: usize,
    pub matched_packets: usize,
    pub coalesced_packets: usize,
    pub ignored_packets: usize,
    pub turn: Option<crate::ResidentExternalTurnOutcome>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentHostTurnFailed {
    pub turn: crate::TurnId,
    pub status: &'static str,
    pub failure_count: usize,
    pub phase: Option<crate::TurnFailurePhase>,
    pub failures: Vec<String>,
}

impl ResidentHostTurnFailed {
    /// A rejected candidate never published state and may be followed by a
    /// later turn. Outcomes that advanced or indeterminately published state
    /// require host intervention instead.
    pub fn is_recoverable(&self) -> bool {
        self.status == "rejected"
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentHostTurnCause {
    pub phase: crate::TurnFailurePhase,
    pub kind: String,
    pub detail: String,
}

impl MechErrorKind for ResidentHostTurnCause {
    fn name(&self) -> &str {
        &self.kind
    }

    fn message(&self) -> String {
        format!(
            "resident turn failed during {:?}: {}",
            self.phase, self.detail
        )
    }
}

impl MechErrorKind for ResidentHostTurnFailed {
    fn name(&self) -> &str {
        "ResidentHostTurnFailed"
    }

    fn message(&self) -> String {
        let details = if self.failures.is_empty() {
            String::new()
        } else {
            format!(": {}", self.failures.join("; "))
        };
        format!(
            "resident host turn {} completed as {}{} with {} reported failures{}",
            self.turn.get(),
            self.status,
            self.phase
                .map(|phase| format!(" during {phase:?}"))
                .unwrap_or_default(),
            self.failure_count,
            details,
        )
    }
}

pub(crate) fn resident_host_turn_error(
    outcome: &crate::ResidentExternalTurnOutcome,
) -> Option<MechError> {
    let (failure, source) = match outcome {
        crate::ResidentExternalTurnOutcome::Accepted {
            delivery_failures, ..
        } if delivery_failures.is_empty() => return None,
        crate::ResidentExternalTurnOutcome::Accepted {
            turn,
            delivery_failures,
            ..
        } => (
            ResidentHostTurnFailed {
                turn: *turn,
                status: "accepted-with-delivery-failures",
                failure_count: delivery_failures.len(),
                phase: None,
                failures: delivery_failures
                    .iter()
                    .map(|failure| failure.message.clone())
                    .collect(),
            },
            None,
        ),
        crate::ResidentExternalTurnOutcome::Rejected {
            turn,
            phase,
            failure,
            ..
        } => (
            ResidentHostTurnFailed {
                turn: *turn,
                status: "rejected",
                failure_count: 1,
                phase: Some(*phase),
                failures: vec![format!("{}: {}", failure.kind, failure.message)],
            },
            Some(MechError::new(
                ResidentHostTurnCause {
                    phase: failure.phase,
                    kind: failure.kind.clone(),
                    detail: failure.message.clone(),
                },
                None,
            )),
        ),
        crate::ResidentExternalTurnOutcome::PublishedIndeterminate { turn, failures, .. } => (
            ResidentHostTurnFailed {
                turn: *turn,
                status: "published-indeterminate",
                failure_count: failures.len(),
                phase: None,
                failures: failures
                    .iter()
                    .map(|failure| failure.message.clone())
                    .collect(),
            },
            None,
        ),
    };
    let error = MechError::new(failure, None);
    Some(match source {
        Some(source) => error.with_source(source),
        None => error,
    })
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ResidentProductionProbe {
    /// Attempted version checks, including rejected samples.
    pub live_sample_checks: u64,
    /// Executed activation controls and evaluated arm guards.
    pub activation_firings: u64,
    pub activation_guards: u64,
    /// Materialized trigger payloads, split from guard and arm execution.
    /// Includes staged pending snapshots and emitted root snapshots.
    pub activation_snapshots: u64,
    pub resident_turns: u64,
    pub resident_rejections: u64,
    pub scene_effects_prepared: u64,
    pub scene_effects_delivered: u64,
    pub scene_effects_before_publication: u64,
    pub scene_effects_for_rejected_turns: u64,
}

impl ResidentProductionProbe {
    pub(crate) fn observe_activations(
        &mut self,
        (firings, guards, snapshots): (usize, usize, usize),
    ) {
        self.activation_firings = self.activation_firings.saturating_add(firings as u64);
        self.activation_guards = self.activation_guards.saturating_add(guards as u64);
        self.activation_snapshots = self.activation_snapshots.saturating_add(snapshots as u64);
    }

    pub(crate) fn observe_structural_delta(
        &mut self,
        before: super::external::ResidentExternalStructuralProbe,
        after: super::external::ResidentExternalStructuralProbe,
    ) {
        self.observe_activations((
            after
                .activation_firings
                .saturating_sub(before.activation_firings),
            after
                .activation_guards
                .saturating_sub(before.activation_guards),
            after
                .activation_snapshots
                .saturating_sub(before.activation_snapshots),
        ));
        self.live_sample_checks = self.live_sample_checks.saturating_add(
            after
                .live_sample_checks
                .saturating_sub(before.live_sample_checks) as u64,
        );
        self.scene_effects_before_publication =
            self.scene_effects_before_publication.saturating_add(
                after
                    .effects_delivered_before_publication
                    .saturating_sub(before.effects_delivered_before_publication)
                    as u64,
            );
        self.scene_effects_for_rejected_turns =
            self.scene_effects_for_rejected_turns.saturating_add(
                after
                    .effects_delivered_for_rejected_turns
                    .saturating_sub(before.effects_delivered_for_rejected_turns)
                    as u64,
            );
        self.scene_effects_prepared = self.scene_effects_prepared.saturating_add(
            after
                .scene_effects_prepared
                .saturating_sub(before.scene_effects_prepared) as u64,
        );
        self.scene_effects_delivered = self.scene_effects_delivered.saturating_add(
            after
                .scene_effects_delivered
                .saturating_sub(before.scene_effects_delivered) as u64,
        );
    }
}

impl crate::runtime::MechRuntime {
    pub fn resident_production_probe(&self) -> ResidentProductionProbe {
        self.resident_production_probe
    }

    pub(crate) fn drain_resident_host_inputs(
        &mut self,
        max_inputs: usize,
    ) -> mech_core::MResult<ResidentHostDrainOutcome> {
        #[cfg(feature = "runtime_bench_probes")]
        let admission_phase = mech_engine::resident::turn_profile::enter(
            mech_engine::resident::turn_profile::Phase::Admission,
        );
        self.revalidate_active_resident_grants()?;
        let continuation_ready = matches!(
            &self.active_program,
            super::ActiveProgramExecution::ResidentExternal(execution)
                if execution.coordinator.instance().continuation_wakeup().is_some()
        );
        if continuation_ready {
            // Continuations belong to the host turn that created them. Keep
            // later packets queued until that turn has either drained or
            // failed, so live input reads cannot observe a newer packet out
            // of order.
            self.drain_resident_continuations()?;
        }
        let (trigger_sources, input_sources) =
            if let super::ActiveProgramExecution::ResidentExternal(execution) = &self.active_program
            {
                (
                    execution.trigger_sources.clone(),
                    execution.input_sources.clone(),
                )
            } else {
                return Err(super::invalid_active_program(
                    "resident host draining requires an active external resident program",
                ));
            };
        let mut packets = Vec::new();
        let mut coalescing_group = None::<Option<crate::input::RuntimeHostInputCoalescingGroup>>;
        for _ in 0..max_inputs {
            let packet = {
                let mut guard = self.host_input_queue.lock().map_err(|_| {
                    crate::input::input_error(
                        "RuntimeIngressUnavailable",
                        "host input queue lock is poisoned",
                    )
                })?;
                let may_join = guard
                    .queue
                    .front()
                    .map(|packet| {
                        coalescing_group
                            .as_ref()
                            .map(|group| {
                                packet.sample_versions.is_empty()
                                    && group.as_ref() == packet.coalescing_group()
                            })
                            .unwrap_or(true)
                    })
                    .unwrap_or(false);
                may_join.then(|| guard.queue.pop_front()).flatten()
            };
            let Some(packet) = packet else { break };
            if coalescing_group.is_none() {
                coalescing_group = Some(packet.coalescing_group().cloned());
            }
            let versioned = !packet.sample_versions.is_empty();
            packets.push(packet);
            if versioned {
                break;
            }
        }

        let mut matched_packets = 0;
        let mut triggered_packets = 0;
        let mut latest_updates = BTreeMap::new();
        for packet in &packets {
            let mut matched = false;
            let mut triggered = false;
            for update in &packet.updates {
                if input_sources.iter().any(|source| source == &update.source) {
                    matched = true;
                    latest_updates.insert(update.source.clone(), update.value.clone());
                }
                if trigger_sources
                    .iter()
                    .any(|source| source == &update.source)
                {
                    triggered = true;
                }
            }
            matched_packets += usize::from(matched);
            triggered_packets += usize::from(triggered);
        }
        let latest_updates = latest_updates
            .into_iter()
            .map(|(source, value)| crate::RuntimeHostInputUpdate { source, value })
            .collect::<Vec<_>>();
        let ignored_packets = packets.len().saturating_sub(matched_packets);
        let coalesced_packets = triggered_packets.saturating_sub(1);
        let turn = if triggered_packets == 0 {
            if !latest_updates.is_empty() {
                let super::ActiveProgramExecution::ResidentExternal(execution) =
                    &mut self.active_program
                else {
                    unreachable!("resident route checked before ingress dequeue")
                };
                if let Err(error) = execution.coordinator.sample_host_updates(&latest_updates) {
                    self.restore_resident_host_packets(packets)?;
                    return Err(error);
                }
            }
            None
        } else {
            let max_turn_duration_ms = self.config.limits.max_turn_duration_ms;
            let turn_started = Instant::now();
            let admission = {
                let super::ActiveProgramExecution::ResidentExternal(execution) =
                    &mut self.active_program
                else {
                    unreachable!("resident route checked before ingress dequeue")
                };
                // A versioned packet owns a turn. Preserve source identity
                // across the existing admission and one-use capture boundary.
                match execution.coordinator.admit_host_samples(
                    &latest_updates,
                    packets.first().map(|p| &p.sample_versions),
                ) {
                    Ok(admission) => admission,
                    Err(error) => {
                        self.restore_resident_host_packets(packets)?;
                        return Err(error);
                    }
                }
            };
            let super::ActiveProgramExecution::ResidentExternal(execution) =
                &mut self.active_program
            else {
                unreachable!("resident route checked before ingress dequeue")
            };
            #[cfg(feature = "runtime_bench_probes")]
            drop(admission_phase);
            let before = execution.coordinator.structural_probe();
            let turn = execution
                .coordinator
                .execute_admitted_host_turn(admission, move |_| {
                    super::super::limits::enforce_turn_duration_limit(
                        max_turn_duration_ms,
                        turn_started,
                    )
                })?;
            let after = execution.coordinator.structural_probe();
            self.resident_production_probe
                .observe_structural_delta(before, after);
            match &turn {
                crate::ResidentExternalTurnOutcome::Accepted { .. } => {
                    self.program_execution_info.resident_accepted_turns = self
                        .program_execution_info
                        .resident_accepted_turns
                        .saturating_add(1);
                    self.resident_production_probe.resident_turns = self
                        .resident_production_probe
                        .resident_turns
                        .saturating_add(1);
                }
                crate::ResidentExternalTurnOutcome::PublishedIndeterminate { .. } => {
                    self.program_execution_info.resident_accepted_turns = self
                        .program_execution_info
                        .resident_accepted_turns
                        .saturating_add(1);
                    self.resident_production_probe.resident_turns = self
                        .resident_production_probe
                        .resident_turns
                        .saturating_add(1);
                }
                crate::ResidentExternalTurnOutcome::Rejected { .. } => {
                    self.program_execution_info.resident_rejected_turns = self
                        .program_execution_info
                        .resident_rejected_turns
                        .saturating_add(1);
                    self.resident_production_probe.resident_rejections = self
                        .resident_production_probe
                        .resident_rejections
                        .saturating_add(1);
                }
            }
            Some(turn)
        };

        self.program_execution_info.ignored_host_packets = self
            .program_execution_info
            .ignored_host_packets
            .saturating_add(ignored_packets as u64);
        self.program_execution_info.coalesced_host_packets = self
            .program_execution_info
            .coalesced_host_packets
            .saturating_add(coalesced_packets as u64);

        if matches!(
            turn,
            Some(crate::ResidentExternalTurnOutcome::Accepted { .. })
        ) {
            self.drain_resident_continuations()?;
        }

        Ok(ResidentHostDrainOutcome {
            dequeued_packets: packets.len(),
            matched_packets,
            coalesced_packets,
            ignored_packets,
            turn,
        })
    }

    fn restore_resident_host_packets(
        &self,
        packets: Vec<crate::RuntimeHostInput>,
    ) -> mech_core::MResult<()> {
        let mut guard = self.host_input_queue.lock().map_err(|_| {
            crate::input::input_error(
                "RuntimeIngressUnavailable",
                "host input queue lock is poisoned while restoring resident admission",
            )
        })?;
        for packet in packets.into_iter().rev() {
            guard.queue.push_front(packet);
        }
        Ok(())
    }
}
