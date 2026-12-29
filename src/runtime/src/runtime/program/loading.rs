use std::sync::Arc;
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
use std::time::Instant;
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
use web_time::Instant;

#[cfg(feature = "resident-routing-source")]
use mech_core::MechSourceCode;
use mech_core::{ApplicationRequirement, MResult, MechError, ReactiveInstanceId, ResourceIntent};
use mech_engine::{
    BindingDeclaration, ProgramArtifact, decode_program_artifact_bytecode_v1,
    resident::{
        ActivationFacts, ResidentActivationOptions, ResidentExternalAdmission,
        ResidentIntegrityMode, prepare_resident_activation,
    },
};

#[cfg(feature = "resident-routing-source")]
use super::compiler::ExecutableProgram;
#[cfg(feature = "resident-routing-source")]
use crate::{ModuleBuildOptions, SourceRequest};
use crate::{
    ResidentExternalCoordinator, ResidentExternalLimits, RuntimeResourceReadRequest,
    RuntimeResourceWriteIntent, runtime::MechRuntime,
};

use super::diagnostics::activation_failure_for_artifact;
use super::value::{initial_prepared_value, initial_value};
use super::{
    ActiveProgramExecution, ResidentExternalExecution, ResidentPureExecution,
    ResidentRouteFailureClass, RuntimeProgramExecutionInfo, RuntimeProgramLoadOutcome,
    RuntimeProgramRoute, invalid_active_program, route_failure,
};

#[derive(Clone, Copy)]
enum InitialValueProjection {
    FirstPublishedOutput,
    #[cfg(feature = "resident-routing-source")]
    InteractiveRootResult,
}

fn initial_output_index(
    artifact: &ProgramArtifact,
    projection: InitialValueProjection,
) -> Option<usize> {
    match projection {
        InitialValueProjection::FirstPublishedOutput => {
            (!artifact.outputs().is_empty()).then_some(0)
        }
        #[cfg(feature = "resident-routing-source")]
        InitialValueProjection::InteractiveRootResult => {
            super::value::program_result_output_index(artifact)
        }
    }
}

impl MechRuntime {
    /// Choose optional graph rewrites for subsequent source compilations.
    /// Admission and the active instance are unaffected.
    #[cfg(all(
        feature = "compiler",
        feature = "resident-routing-source",
        not(feature = "no_std")
    ))]
    pub fn set_graph_optimizations(&mut self, passes: mech_engine::draft16::Optimizations) {
        self.graph_options = passes;
    }

    /// Select an already checked target from a linked callback slot.
    #[cfg(feature = "resident-routing")]
    pub fn select_callback(&mut self, slot: &str, module: &str, export: &str) -> MResult<()> {
        self.revalidate_active_resident_grants()?;
        let incompatible = |_| {
            route_failure(
                ResidentRouteFailureClass::SemanticUnsupported,
                format!("no compatible linked replacement {module}/{export} for {slot}"),
            )
        };
        match &mut self.active_program {
            ActiveProgramExecution::ResidentPure(active) => active
                .instance
                .select_callback(slot, module, export)
                .map_err(incompatible),
            ActiveProgramExecution::ResidentExternal(active) => {
                preflight_callback_sites(&self.resources, &active.artifact)?;
                active
                    .coordinator
                    .select_callback(slot, module, export, incompatible)
            }
            ActiveProgramExecution::None => Err(invalid_active_program(
                "callback selection requires an active program",
            )),
        }
    }

    #[cfg(feature = "resident-routing-source")]
    pub fn load_source_program(
        &mut self,
        source: &str,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_source_program_with_ieee_intermediates(source, false, durability)
    }

    /// Select floating-point intermediate semantics for this source load only.
    /// The selected checks are part of the compiled artifact.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_source_program_with_ieee_intermediates(
        &mut self,
        source: &str,
        enabled: bool,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_production_with_projection(
            durability,
            InitialValueProjection::FirstPublishedOutput,
            |runtime| {
                Ok(runtime
                    .compiler_view()?
                    .with_ieee_intermediates(enabled)
                    .compile_inline_executable(source, false)?
                    .artifact)
            },
        )
    }

    /// Compile and activate source with every named root symbol retained as a
    /// live resident output. Interactive hosts use this projection so symbol
    /// inspection reads the active instance instead of reconstructing a
    /// planning-time candidate.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_interactive_source_program(
        &mut self,
        source: &str,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_production_with_projection(
            durability,
            InitialValueProjection::InteractiveRootResult,
            |runtime| {
                Ok(runtime
                    .compiler_view()?
                    .compile_inline_executable(source, true)?
                    .artifact)
            },
        )
    }

    #[cfg(feature = "resident-routing-source")]
    fn resolve_program_request(
        &mut self,
        request: SourceRequest,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<crate::ResolvedSource> {
        self.ensure_program_slot_available()?;
        super::ensure_supported_durability(durability)?;
        self.resolve_source(request.clone())?.ok_or_else(|| {
            route_failure(
                ResidentRouteFailureClass::InvalidArtifact,
                format!("root source `{}` was not found", request.specifier),
            )
        })
    }

    #[cfg(feature = "resident-routing-source")]
    pub fn load_root_program(
        &mut self,
        request: SourceRequest,
        module_options: ModuleBuildOptions<'_>,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_resolved_program(
            request,
            module_options,
            durability,
            InitialValueProjection::FirstPublishedOutput,
            None,
        )
    }

    /// Compile one source root and all imports with the requested arithmetic
    /// policy. A bytecode root already fixes its checks and rejects overrides.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_root_program_with_ieee_intermediates(
        &mut self,
        request: SourceRequest,
        module_options: ModuleBuildOptions<'_>,
        enabled: bool,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_resolved_program(
            request,
            module_options,
            durability,
            InitialValueProjection::FirstPublishedOutput,
            Some(enabled),
        )
    }

    /// Compile and activate a rooted source graph through the canonical
    /// frontend, preserving retained nominal declaration provenance and every
    /// named root symbol needed by live hosts.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_canonical_root_program(
        &mut self,
        request: SourceRequest,
        module_options: ModuleBuildOptions<'_>,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_resolved_program(
            request,
            module_options,
            durability,
            InitialValueProjection::InteractiveRootResult,
            None,
        )
    }

    /// Compile and activate a rooted source graph with every root symbol
    /// retained for live interactive inspection.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_interactive_root_program(
        &mut self,
        request: SourceRequest,
        module_options: ModuleBuildOptions<'_>,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_resolved_program(
            request,
            module_options,
            durability,
            InitialValueProjection::InteractiveRootResult,
            None,
        )
    }

    #[cfg(feature = "resident-routing-source")]
    fn load_resolved_program(
        &mut self,
        request: SourceRequest,
        module_options: ModuleBuildOptions<'_>,
        durability: crate::ResidentDurabilityPolicy,
        projection: InitialValueProjection,
        ieee_intermediates: Option<bool>,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        let root = self.resolve_program_request(request, durability)?;
        let interactive = matches!(projection, InitialValueProjection::InteractiveRootResult);
        self.load_production_with_projection(durability, projection, |runtime| match &root.source {
            MechSourceCode::String(_) => {
                let mut compiler = runtime.compiler_view()?;
                if let Some(enabled) = ieee_intermediates {
                    compiler = compiler.with_ieee_intermediates(enabled);
                }
                Ok(compiler.compile_root_executable(root, interactive, module_options)?.artifact)
            }
            MechSourceCode::ByteCode(_) if ieee_intermediates.is_some() => Err(route_failure(
                ResidentRouteFailureClass::SemanticUnsupported,
                "floating-point intermediate semantics are fixed in bytecode and cannot be overridden",
            )),
            MechSourceCode::ByteCode(bytecode) => {
                runtime.enforce_source_byte_limit(bytecode.len() as u64)?;
                runtime.decode_artifact(bytecode)
            }
            _ => Err(route_failure(
                ResidentRouteFailureClass::SemanticUnsupported,
                "root source kind is not resident-routable",
            )),
        })
    }

    /// Activate a detached product with this runtime's own live grants.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_executable(
        &mut self,
        product: ExecutableProgram,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_production_with_projection(
            durability,
            if product.interactive {
                InitialValueProjection::InteractiveRootResult
            } else {
                InitialValueProjection::FirstPublishedOutput
            },
            |_| Ok(product.artifact),
        )
    }

    #[cfg(feature = "resident-routing")]
    pub fn load_bytecode_program(
        &mut self,
        bytecode: &[u8],
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.enforce_source_byte_limit(u64::try_from(bytecode.len()).unwrap_or(u64::MAX))?;
        self.load_production_with(durability, |runtime| runtime.decode_artifact(bytecode))
    }

    /// Activates an immutable compiler product through the same resident
    /// validation, authority, transaction, and publication path as source and
    /// bytecode loading.
    ///
    /// This is used when an application compiler must first install a host
    /// derived from a sibling artifact, such as a resident compute region.
    #[cfg(feature = "resident-routing")]
    pub fn load_compiled_program(
        &mut self,
        artifact: ProgramArtifact,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_production_with(durability, |_| Ok(Arc::new(artifact)))
    }

    /// Plans and loads one strictly admitted retained document through the
    /// resident route. The retained revision is the only source authority.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_document_program(
        &mut self,
        document: &crate::SourceDocument,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_production_with_projection(
            durability,
            InitialValueProjection::FirstPublishedOutput,
            |runtime| {
                Ok(runtime
                    .compiler_view()?
                    .compile_executable(document, false, None)?
                    .artifact)
            },
        )
    }

    /// Activates a retained canonical document while retaining its root
    /// symbols for an interactive host.
    #[cfg(feature = "resident-routing-source")]
    pub fn load_interactive_document_program(
        &mut self,
        document: &crate::SourceDocument,
        durability: crate::ResidentDurabilityPolicy,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        self.load_production_with_projection(
            durability,
            InitialValueProjection::InteractiveRootResult,
            |runtime| {
                Ok(runtime
                    .compiler_view()?
                    .compile_executable(document, true, None)?
                    .artifact)
            },
        )
    }
    fn load_production_with<Resident>(
        &mut self,
        durability: crate::ResidentDurabilityPolicy,
        resident: Resident,
    ) -> MResult<RuntimeProgramLoadOutcome>
    where
        Resident: FnOnce(&mut Self) -> MResult<Arc<ProgramArtifact>>,
    {
        self.load_production_with_projection(
            durability,
            InitialValueProjection::FirstPublishedOutput,
            resident,
        )
    }

    fn load_production_with_projection<Resident>(
        &mut self,
        durability: crate::ResidentDurabilityPolicy,
        initial_value_projection: InitialValueProjection,
        resident: Resident,
    ) -> MResult<RuntimeProgramLoadOutcome>
    where
        Resident: FnOnce(&mut Self) -> MResult<Arc<ProgramArtifact>>,
    {
        self.ensure_program_slot_available()?;
        super::ensure_supported_durability(durability)?;
        let result = self.config.limits.resident_limits().with(|| {
            let artifact = resident(self)?;
            self.install_resident_artifact(
                artifact,
                durability,
                initial_value_projection,
                ResidentExternalLimits::default(),
            )
        });
        if result.is_err() && matches!(self.active_program, ActiveProgramExecution::None) {
            self.program_execution_info = RuntimeProgramExecutionInfo::default();
        }
        result
    }

    #[cfg(feature = "resident-routing-source")]
    fn compiler_view(&self) -> MResult<super::ProgramCompilerView<'_>> {
        let view = super::ProgramCompilerView::new(
            Arc::clone(&self.function_catalog),
            self.source_resolver.as_ref(),
            &self.resources,
            &self.module_builder,
            &self.host_interfaces,
            &self.module_manifests,
            self.config.limits.max_steps_per_turn_as_usize()?,
            self.config.limits.max_source_bytes,
            #[cfg(all(feature = "compiler", not(feature = "no_std")))]
            self.graph_options,
        );
        Ok(view)
    }

    #[cfg(feature = "resident-routing")]
    fn decode_artifact(&self, bytecode: &[u8]) -> MResult<Arc<ProgramArtifact>> {
        let artifact = decode_program_artifact_bytecode_v1(bytecode).map_err(|error| {
            route_failure(
                ResidentRouteFailureClass::InvalidBytecode,
                format!("invalid bytecode-v1 ProgramArtifact: {error:?}"),
            )
        })?;
        Ok(Arc::new(artifact))
    }

    #[cfg(feature = "resident-routing")]
    fn install_resident_artifact(
        &mut self,
        artifact: Arc<ProgramArtifact>,
        durability: crate::ResidentDurabilityPolicy,
        initial_value_projection: InitialValueProjection,
        limits: ResidentExternalLimits,
    ) -> MResult<RuntimeProgramLoadOutcome> {
        if !artifact.compute_regions().is_empty() {
            return Err(super::unsupported_route(
                "a program with a compute region must be compiled as a mixed application and installed with a configured compute host",
            ));
        }
        artifact
            .check_host_callbacks(&self.function_catalog)
            .map_err(|message| {
                route_failure(ResidentRouteFailureClass::SemanticUnsupported, message)
            })?;
        let external = !artifact.requirements().is_empty();
        #[cfg(feature = "resident-recovery")]
        let journal = if durability == crate::ResidentDurabilityPolicy::SynchronousDurable {
            if !external {
                return Err(route_failure(
                    ResidentRouteFailureClass::InternalFailure,
                    "synchronous durability requires a resident external coordinator",
                ));
            }
            let location = self.resident_journal.take().ok_or_else(|| {
                route_failure(
                    ResidentRouteFailureClass::InternalFailure,
                    "configure a resident recovery journal before loading",
                )
            })?;
            Some(super::external::OpeningJournal::open(
                location,
                artifact.revision(),
            )?)
        } else {
            if self.resident_journal.is_some() {
                return Err(invalid_active_program(
                    "a configured journal requires synchronous durability",
                ));
            }
            None
        };
        let activation_options = ResidentActivationOptions {
            memory_budget: self.resident_memory_budget.clone(),
            integrity: ResidentIntegrityMode::Checked,
            external: if external {
                ResidentExternalAdmission::StructuralOnly
            } else {
                ResidentExternalAdmission::Deny
            },
        };

        // Provider availability, authority, and planned observation shapes are
        // established before resident preflight. Dynamic matrix schemas need
        // their concrete provider-owned shape parameters to build storage,
        // but those ephemeral facts are not part of durable program identity.
        let (activation_facts, authority) = if external {
            self.preflight_provider_contract_presence(&artifact)?;
            let authority = self.build_resident_authority(&artifact)?;
            preflight_callback_sites(&self.resources, &artifact)?;
            let facts = self.plan_resident_activation_facts(&artifact)?;
            (facts, Some(authority))
        } else {
            (ActivationFacts::default(), None)
        };

        let prepared_activation = prepare_resident_activation(
            &artifact,
            &self.function_catalog,
            &activation_facts,
            activation_options,
        )
        .map_err(|error| {
            route_failure(
                ResidentRouteFailureClass::SemanticUnsupported,
                format!(
                    "OperationUnavailableForTarget({:?}) at {:?} ({:?}): {}",
                    error.target, error.node, error.operation, error.reason,
                ),
            )
        })?;
        if !external && !prepared_activation.plan().inputs.is_empty() {
            let names = artifact
                .inputs()
                .iter()
                .map(|input| {
                    mech_engine::decode_source_input_name(&input.name)
                        .unwrap_or_else(|| input.name.clone())
                })
                .collect::<Vec<_>>()
                .join(", ");
            return Err(super::unsupported_route(format!(
                "pure production resident programs cannot require turn inputs: {names}",
            )));
        }

        if let Some(authority) = authority.as_ref() {
            crate::bind_external_requirements(
                prepared_activation.plan(),
                &artifact,
                &self.resources,
                authority,
            )
            .map_err(classify_provider_preflight)?;
        }

        #[cfg(feature = "resident-routing-source")]
        if matches!(
            initial_value_projection,
            InitialValueProjection::InteractiveRootResult
        ) && artifact.requirements().is_empty()
            && artifact.inputs().is_empty()
            && artifact.slots().is_empty()
            && artifact.nodes().is_empty()
            && artifact.bindings().is_empty()
            && artifact.outputs().is_empty()
            && artifact.constraints().is_empty()
        {
            // Canonical interactive preparation may retain declarations, but
            // an admitted graph with no work must not activate an instance,
            // start a driver, or manufacture an accepted turn.
            return Ok(RuntimeProgramLoadOutcome {
                route: RuntimeProgramRoute::None,
                initial_value: crate::RuntimeValueSnapshot::empty(),
                info: RuntimeProgramExecutionInfo::default(),
            });
        }

        #[cfg(not(feature = "resident-recovery"))]
        let instance_id = self.allocate_resident_instance()?;
        #[cfg(feature = "resident-recovery")]
        let instance_id = match &journal {
            Some(opening) => opening.instance(),
            None => self.allocate_resident_instance()?,
        };
        let mut instance = prepared_activation
            .realize(instance_id)
            .map_err(|error| activation_failure_for_artifact(&artifact, error))?;

        let requirement_count = artifact.requirements().len();
        let observation_count = instance.plan.inputs.len();
        let effect_count = instance.plan.external_effect_count();
        let mut info = RuntimeProgramExecutionInfo {
            route: if external {
                RuntimeProgramRoute::ResidentExternal
            } else {
                RuntimeProgramRoute::ResidentPure
            },
            program_revision: Some(artifact.revision()),
            plan_generation: Some(instance.plan.plan_generation),
            layout_generation: Some(instance.plan.layout_generation),
            requirement_count,
            observation_count,
            effect_count,
            ..RuntimeProgramExecutionInfo::default()
        };

        let initial_output = initial_output_index(&artifact, initial_value_projection);
        let prepared_initial;
        let active = if external {
            let authority = authority.expect("external authority was built");
            // Restoration reuses normal retained binding. The journal
            // upgrades it before the first observation or publication.
            #[cfg(feature = "resident-recovery")]
            let durability = if journal.is_some() {
                crate::ResidentDurabilityPolicy::Retained
            } else {
                durability
            };
            let mut coordinator = ResidentExternalCoordinator::new_live(
                instance,
                Arc::clone(&artifact),
                &self.resources,
                &authority,
                durability,
                limits,
            )?;
            let trigger_sources = coordinator.trigger_sources()?;
            let input_sources = coordinator.input_sources()?;
            self.ensure_exact_resident_input_drivers(&input_sources)?;
            #[cfg(feature = "resident-recovery")]
            let restored = match journal {
                Some(opening) => coordinator.attach_journal(opening, &mut info)?,
                None => false,
            };
            #[cfg(not(feature = "resident-recovery"))]
            let restored = false;
            let bootstrap = if restored {
                Ok(None)
            } else {
                self.bootstrap_external(&mut coordinator, &mut info, initial_output)
            };
            let retain = coordinator.needs_recovery();
            let execution = ActiveProgramExecution::ResidentExternal(ResidentExternalExecution {
                artifact,
                coordinator,
                trigger_sources,
                input_sources,
                grants: authority,
            });
            prepared_initial = match bootstrap {
                Ok(value) => value,
                Err(error) => {
                    // Acceptance can precede a dispatch error. Interrupted
                    // cancellation also has an outstanding provider decision.
                    // Keep the original IDs reachable via the recovery APIs.
                    if retain {
                        self.active_program = execution;
                        self.program_execution_info = info;
                    }
                    return Err(error);
                }
            };
            execution
        } else {
            let max_turn_duration_ms = self.config.limits.max_turn_duration_ms;
            let turn_started = Instant::now();
            let prepared = instance.prepare_initial_turn(&[]).map_err(|error| {
                route_failure(
                    ResidentRouteFailureClass::ActivationFailure,
                    format!("initial pure resident turn failed: {error:?}"),
                )
            })?;
            if let Err(error) = super::super::limits::enforce_turn_duration_limit(
                max_turn_duration_ms,
                turn_started,
            ) {
                prepared.abort();
                return Err(error);
            }
            prepared_initial = if prepared.will_have_ready_continuation() {
                None
            } else {
                Some(initial_prepared_value(&prepared, initial_output)?)
            };
            prepared.publish().map_err(|error| {
                route_failure(
                    ResidentRouteFailureClass::ActivationFailure,
                    format!("initial pure resident publication failed: {error:?}"),
                )
            })?;
            info.resident_accepted_turns = 1;
            ActiveProgramExecution::ResidentPure(ResidentPureExecution { artifact, instance })
        };
        self.active_program = active;
        self.program_execution_info = info;
        if let Err(error) = self.drain_resident_continuations() {
            if matches!(self.active_program, ActiveProgramExecution::ResidentPure(_)) {
                self.active_program = ActiveProgramExecution::None;
                self.program_execution_info = RuntimeProgramExecutionInfo::default();
            }
            return Err(error);
        }
        let initial_snapshot = match prepared_initial {
            Some(snapshot) => Ok(snapshot),
            _ => match &self.active_program {
                ActiveProgramExecution::ResidentPure(execution) => {
                    initial_value(&execution.instance, initial_output)
                }
                ActiveProgramExecution::ResidentExternal(execution) => {
                    initial_value(execution.coordinator.instance(), initial_output)
                }
                ActiveProgramExecution::None => unreachable!(),
            },
        };
        let initial_snapshot = match initial_snapshot {
            Ok(snapshot) => snapshot,
            Err(error) => {
                if matches!(self.active_program, ActiveProgramExecution::ResidentPure(_)) {
                    self.active_program = ActiveProgramExecution::None;
                    self.program_execution_info = RuntimeProgramExecutionInfo::default();
                }
                return Err(error);
            }
        };
        let info = self.program_execution_info.clone();
        Ok(RuntimeProgramLoadOutcome {
            route: info.route,
            initial_value: initial_snapshot,
            info,
        })
    }

    fn bootstrap_external(
        &mut self,
        coordinator: &mut ResidentExternalCoordinator,
        info: &mut RuntimeProgramExecutionInfo,
        initial_output: Option<usize>,
    ) -> MResult<Option<crate::RuntimeValueSnapshot>> {
        let has_driverless_trigger = coordinator.has_driverless_trigger_observation()?;
        let max_turn_duration_ms = self.config.limits.max_turn_duration_ms;
        let mut snapshot = None;
        if coordinator.initial_publication_required() {
            let turn_started = Instant::now();
            let admission = coordinator.admit_turn()?;
            let outcome = coordinator.execute_admitted_initial_turn(admission, |prepared| {
                super::super::limits::enforce_turn_duration_limit(
                    max_turn_duration_ms,
                    turn_started,
                )?;
                if !prepared.will_have_ready_continuation() {
                    snapshot = Some(initial_prepared_value(prepared, initial_output)?);
                }
                Ok(())
            })?;
            Self::record_loading_outcome(info, &outcome, "effect-only resident activation")?;
        }
        self.drain_loading_external_continuations(coordinator, info)?;
        if has_driverless_trigger {
            let turn_started = Instant::now();
            let admission = coordinator.admit_turn()?;
            let outcome = coordinator.execute_admitted_provider_turn(admission, |_| {
                super::super::limits::enforce_turn_duration_limit(
                    max_turn_duration_ms,
                    turn_started,
                )
            })?;
            Self::record_loading_outcome(info, &outcome, "driverless resident observation")?;
            // The provider turn supersedes the dormant initial snapshot.
            snapshot = None;
            self.drain_loading_external_continuations(coordinator, info)?;
        }
        Ok(snapshot)
    }

    fn record_loading_outcome(
        info: &mut RuntimeProgramExecutionInfo,
        outcome: &crate::ResidentExternalTurnOutcome,
        stage: &str,
    ) -> MResult<()> {
        // Count the publication independently of its eventual delivery.
        let count = match outcome {
            crate::ResidentExternalTurnOutcome::Rejected { .. } => {
                &mut info.resident_rejected_turns
            }
            crate::ResidentExternalTurnOutcome::Accepted { .. }
            | crate::ResidentExternalTurnOutcome::PublishedIndeterminate { .. } => {
                &mut info.resident_accepted_turns
            }
        };
        *count = count.saturating_add(1);
        if let Some(error) = super::resident_host_turn_error(outcome) {
            return Err(route_failure(
                ResidentRouteFailureClass::ActivationFailure,
                format!("{stage} did not complete cleanly: {error:?}"),
            ));
        }
        Ok(())
    }

    fn drain_loading_external_continuations(
        &mut self,
        coordinator: &mut ResidentExternalCoordinator,
        info: &mut RuntimeProgramExecutionInfo,
    ) -> MResult<()> {
        let max_work = self.config.limits.max_steps_per_turn_as_usize()?;
        let max_turn_duration_ms = self.config.limits.max_turn_duration_ms;
        for _ in 0..max_work {
            let Some(wakeup) = coordinator.instance().continuation_wakeup() else {
                return Ok(());
            };
            if !coordinator.instance().accepts_continuation_wakeup(wakeup) {
                continue;
            }
            let turn_started = Instant::now();
            let admission = coordinator.admit_turn()?;
            let before = coordinator.structural_probe();
            let outcome = coordinator.execute_admitted_continuation_turn(admission, |_| {
                super::super::limits::enforce_turn_duration_limit(
                    max_turn_duration_ms,
                    turn_started,
                )
            })?;
            let after = coordinator.structural_probe();
            self.resident_production_probe
                .observe_structural_delta(before, after);
            match &outcome {
                crate::ResidentExternalTurnOutcome::Rejected { .. } => {
                    self.resident_production_probe.resident_rejections = self
                        .resident_production_probe
                        .resident_rejections
                        .saturating_add(1);
                }
                crate::ResidentExternalTurnOutcome::Accepted { .. }
                | crate::ResidentExternalTurnOutcome::PublishedIndeterminate { .. } => {
                    self.resident_production_probe.resident_turns = self
                        .resident_production_probe
                        .resident_turns
                        .saturating_add(1);
                }
            }
            Self::record_loading_outcome(info, &outcome, "initial resident continuation")?;
        }
        if coordinator.instance().continuation_wakeup().is_some() {
            return Err(route_failure(
                ResidentRouteFailureClass::ActivationFailure,
                "resident continuation wakeup limit exhausted".to_owned(),
            ));
        }
        Ok(())
    }

    fn ensure_exact_resident_input_drivers(
        &self,
        sources: &[crate::RuntimeHostInputSource],
    ) -> MResult<()> {
        for source in sources {
            let mut owners = 0usize;
            for driver in &self.input_drivers[..self.attached_input_driver_count] {
                if crate::runtime::extension::invoke_extension_value(
                    "host input driver",
                    "drives",
                    || driver.drives(source),
                )? {
                    owners += 1;
                }
            }
            match owners {
                1 => {}
                0 => {
                    return Err(route_failure(
                        ResidentRouteFailureClass::ProviderUnavailable,
                        format!(
                            "no active input driver owns resident trigger `{}/{}`",
                            source.base_uri(),
                            source.path(),
                        ),
                    ));
                }
                _ => {
                    return Err(route_failure(
                        ResidentRouteFailureClass::ProviderContractMismatch,
                        format!(
                            "resident trigger `{}/{}` has {owners} input drivers; exactly one is required",
                            source.base_uri(),
                            source.path(),
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    pub(super) fn ensure_program_slot_available(&self) -> MResult<()> {
        if !self.active_transactions.is_empty() {
            return Err(invalid_active_program(
                "a runtime transaction is active; finish it before loading a program",
            ));
        }
        if matches!(self.active_program, ActiveProgramExecution::None) {
            Ok(())
        } else {
            Err(invalid_active_program(
                "one runtime may own only one resident program; unload it first",
            ))
        }
    }

    fn allocate_resident_instance(&mut self) -> MResult<ReactiveInstanceId> {
        let index = self.next_resident_instance;
        self.next_resident_instance =
            self.next_resident_instance.checked_add(1).ok_or_else(|| {
                route_failure(
                    ResidentRouteFailureClass::ActivationFailure,
                    "resident instance identity exhausted",
                )
            })?;
        Ok(ReactiveInstanceId::new(index, 0))
    }

    fn preflight_provider_contract_presence(&self, artifact: &ProgramArtifact) -> MResult<()> {
        for (_, requirement) in artifact.requirements().iter() {
            let ApplicationRequirement::Resource(request) = requirement else {
                return Err(super::unsupported_route(
                    "resident host-function requirements are unsupported",
                ));
            };
            let binding = self
                .resources
                .resident_provider_binding(&request.base_uri)
                .map_err(classify_provider_preflight)?;
            let contract = match request.intent {
                ResourceIntent::Read => binding
                    .semantic_read_contract()
                    .map_err(classify_provider_preflight)?,
                ResourceIntent::Assign => binding
                    .semantic_write_contract(RuntimeResourceWriteIntent::Assign)
                    .map_err(classify_provider_preflight)?,
                ResourceIntent::Consume => binding
                    .semantic_write_contract(RuntimeResourceWriteIntent::Consume)
                    .map_err(classify_provider_preflight)?,
                ResourceIntent::Send => binding
                    .semantic_write_contract(RuntimeResourceWriteIntent::Send)
                    .map_err(classify_provider_preflight)?,
            };
            if contract.is_none() {
                return Err(route_failure(
                    ResidentRouteFailureClass::ProviderContractMismatch,
                    format!(
                        "provider for `{}` has no semantic contract for {:?}",
                        request.base_uri, request.intent,
                    ),
                ));
            }
        }
        Ok(())
    }

    fn plan_resident_activation_facts(
        &self,
        artifact: &ProgramArtifact,
    ) -> MResult<ActivationFacts> {
        plan_resident_activation_facts(&self.resources, artifact)
    }
}

/// Decoding and replacing an implementation must re-admit all possible
/// payloads, including paths unused by the currently selected alternative.
fn preflight_callback_sites(
    resources: &crate::RuntimeResourceRegistry,
    artifact: &ProgramArtifact,
) -> MResult<()> {
    if !artifact.nodes().iter().any(|n| {
        n.as_operation()
            .is_some_and(|op| op.operation.is_guarded_write())
    }) {
        return Ok(());
    }
    crate::preflight_artifact_resource_schemas(artifact, |site| {
        if !site.guarded_write {
            return Ok(crate::ResourceSchemaPreflight::Validated);
        }
        let request = site.request;
        let intent = super::external::write_intent(request)
            .expect("artifact validation requires a guarded write");
        let provider = resources.resident_provider_binding(&request.base_uri)?;
        crate::validate_artifact_resource_schema_contract(
            &site,
            provider.semantic_write_contract(intent)?,
        )?;
        resources.preflight_write_schema(
            crate::RuntimeResourceWritePreflightRequest {
                base_uri: request.base_uri.clone(),
                path: request.path.clone(),
                context_name: request.context_name.clone(),
                operation: crate::RuntimeCapabilityOperation::from_name(request.operation.clone())?,
                intent,
            },
            site.schema,
        )
    })
    .map_err(classify_provider_preflight)?;
    Ok(())
}

/// Provider-owned planning snapshots shared by loading and target preflight.
/// This reads only the provider's effect-free plan_read boundary.
pub(super) fn plan_resident_activation_facts(
    resources: &crate::RuntimeResourceRegistry,
    artifact: &ProgramArtifact,
) -> MResult<ActivationFacts> {
    let mut facts = if artifact.requirements().is_empty() {
        ActivationFacts::default()
    } else {
        ActivationFacts::for_resource_values()
    };
    for node in artifact.nodes() {
        let Some(requirement) = node
            .as_operation()
            .and_then(|operation| operation.requirement)
        else {
            continue;
        };
        let Some(ApplicationRequirement::Resource(request)) =
            artifact.requirements().get(requirement)
        else {
            continue;
        };
        if request.intent != ResourceIntent::Read {
            continue;
        }
        let mut dynamic_outputs = Vec::new();
        for binding_index in node.output_bindings.clone() {
            let Some(BindingDeclaration::Output { target, .. }) =
                artifact.bindings().get(binding_index as usize)
            else {
                return Err(route_failure(
                    ResidentRouteFailureClass::InvalidArtifact,
                    "resident observation has an invalid output binding",
                ));
            };
            let declaration = artifact.slots().get(target.get() as usize).ok_or_else(|| {
                route_failure(
                    ResidentRouteFailureClass::InvalidArtifact,
                    "resident observation output slot is out of range",
                )
            })?;
            let schema = artifact
                .schemas()
                .entry(declaration.schema)
                .ok_or_else(|| {
                    route_failure(
                        ResidentRouteFailureClass::InvalidArtifact,
                        "resident observation output schema is out of range",
                    )
                })?;
            if !schema.schema().dimension_parameters().is_empty() {
                dynamic_outputs.push((*target, schema));
            }
        }
        if dynamic_outputs.is_empty() {
            continue;
        }
        let binding = resources
            .resident_provider_binding(&request.base_uri)
            .map_err(classify_provider_preflight)?;
        let planned = binding
            .plan_read(RuntimeResourceReadRequest {
                base_uri: request.base_uri.clone(),
                path: request.path.clone(),
                context_name: request.context_name.clone(),
            })
            .map_err(classify_provider_preflight)?;
        for (target, schema) in dynamic_outputs {
            if schema.key() != planned.schema_key() {
                return Err(route_failure(
                    ResidentRouteFailureClass::ProviderContractMismatch,
                    "provider planning value does not match the declared observation schema",
                ));
            }
            schema
                .schema()
                .instantiate_shape(
                    planned
                        .shape()
                        .parameter_values()
                        .to_vec()
                        .into_boxed_slice(),
                )
                .map_err(|error| {
                    route_failure(
                        ResidentRouteFailureClass::ProviderContractMismatch,
                        format!(
                            "provider planning value has an invalid observation shape: {error:?}"
                        ),
                    )
                })?;
            let shapes = if schema
                .schema()
                .dimension_parameters()
                .iter()
                .any(|parameter| parameter.lifetime() == mech_core::DimensionLifetime::Turn)
            {
                &mut facts.slot_shape_seeds
            } else {
                &mut facts.slot_shapes
            };
            if let Some(existing) = shapes.insert(target, planned.shape().clone())
                && existing != *planned.shape()
            {
                return Err(route_failure(
                    ResidentRouteFailureClass::ProviderContractMismatch,
                    "provider planning values disagree about an observation slot shape",
                ));
            }
        }
    }
    Ok(facts)
}
fn classify_provider_preflight(error: MechError) -> MechError {
    let kind = error.kind_name();
    let class = match kind.as_str() {
        "ResidentProviderContractMismatch" => ResidentRouteFailureClass::ProviderContractMismatch,
        "UnsupportedResidentExternalRequirement" => ResidentRouteFailureClass::SemanticUnsupported,
        "ResidentExternalBindingInvalid" => ResidentRouteFailureClass::InvalidArtifact,
        _ => ResidentRouteFailureClass::ProviderUnavailable,
    };
    route_failure(
        class,
        format!("resident provider preflight failed: {error:?}"),
    )
}

#[cfg(all(
    test,
    feature = "full_compiler",
    feature = "resident-routing-source",
    feature = "full_source"
))]
#[path = "tests/writer_capacity.rs"]
mod writer_capacity;
