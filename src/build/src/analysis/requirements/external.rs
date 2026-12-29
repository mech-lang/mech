use std::collections::BTreeSet;

use mech_core::{
    ApplicationRequirement, BytecodeExternalContractResolver, BytecodeHostCallContract,
    BytecodeResourceReadContract, BytecodeResourceWriteContract, MResult, MechError, NodeId,
    ResourceIntent, Value, ValueData, validate_stable_value_update,
};
use mech_runtime::{
    ArtifactResourceSchemaSite, ResourceSchemaPreflight, RuntimeCapabilityOperation, RuntimeConfig,
    RuntimeResourceWriteCommand, RuntimeResourceWriteIntent, RuntimeResourceWritePreflightRequest,
    validate_artifact_resource_schema_contract,
};

use crate::{
    NativeHostFunctionContext, NativeRuntimeConfig,
    error::{NativeBuildErrorKind, native_build_error},
    host::NativeHostCatalog,
};

use super::actor::NativeActorPlanning;
use super::{
    ApplicationRequirementAnalysis, MaterializedConfiguredHost, materialize_configured_hosts,
    normalize_native_runtime_config, planned_resource_request, resolve_resource_owner,
    runtime_resource_grant_target, validate_resource_authorization,
};
use crate::plan::{PlannedApplicationRequirement, PlannedResourceGrantKey, PlannedResourceOwner};

pub(crate) struct NativeBytecodeContractResolver<'catalog> {
    host_catalog: &'catalog NativeHostCatalog,
    materialized: Vec<MaterializedConfiguredHost<'catalog>>,
    normalized_config: Option<NativeRuntimeConfig>,
    actor: NativeActorPlanning,
    selected_host_instances: BTreeSet<String>,
    planned: Vec<PlannedApplicationRequirement>,
    run_grants: Vec<PlannedResourceGrantKey>,
    live: bool,
}

impl<'catalog> NativeBytecodeContractResolver<'catalog> {
    pub(crate) fn new(
        requirements: &[ApplicationRequirement],
        runtime_config: Option<&NativeRuntimeConfig>,
        host_catalog: &'catalog NativeHostCatalog,
        target: Option<&str>,
    ) -> MResult<Self> {
        let normalized_config = runtime_config
            .map(normalize_native_runtime_config)
            .transpose()?;
        let needs_resources = requirements
            .iter()
            .any(|requirement| matches!(requirement, ApplicationRequirement::Resource(_)));
        if !needs_resources
            && normalized_config
                .as_ref()
                .is_some_and(|config| !config.hosts.is_empty() || !config.run_grants.is_empty())
        {
            return Err(native_build_error(
                NativeBuildErrorKind::NativeRuntimeConfigUnsupported {
                    reason: "host instances and run grants cannot be addressed by a build plan without resource requirements"
                        .to_owned(),
                },
                None,
            ));
        }
        let materialized = if needs_resources {
            materialize_configured_hosts(
                normalized_config.as_ref().ok_or_else(|| {
                    native_build_error(
                        NativeBuildErrorKind::NativeRuntimeConfigMissing {
                            requirement: "resource requirement".to_owned(),
                        },
                        None,
                    )
                })?,
                host_catalog,
                target,
            )?
        } else {
            Vec::new()
        };
        let actor = NativeActorPlanning::new(normalized_config.as_ref());

        Ok(Self {
            host_catalog,
            materialized,
            normalized_config,
            actor,
            selected_host_instances: BTreeSet::new(),
            planned: Vec::new(),
            run_grants: Vec::new(),
            live: false,
        })
    }

    pub(crate) fn finish(mut self) -> MResult<ApplicationRequirementAnalysis> {
        let actor_bootstrap = self.actor.finish(self.live)?;
        if self.selected_host_instances.is_empty()
            && self
                .normalized_config
                .as_ref()
                .is_some_and(|config| !config.hosts.is_empty() || !config.run_grants.is_empty())
        {
            return Err(native_build_error(
                NativeBuildErrorKind::NativeRuntimeConfigUnsupported {
                    reason: "host instances and run grants cannot be addressed by a build plan without resource requirements"
                        .to_owned(),
                },
                None,
            ));
        }

        self.planned.sort();
        self.planned.dedup();
        self.run_grants.sort();
        self.run_grants.dedup();
        let mut hosts = self
            .materialized
            .iter()
            .filter(|host| self.selected_host_instances.contains(&host.config.name))
            .map(MaterializedConfiguredHost::planned)
            .collect::<Vec<_>>();
        hosts.sort_by(|lhs, rhs| (&lhs.name, &lhs.provider).cmp(&(&rhs.name, &rhs.provider)));

        Ok(ApplicationRequirementAnalysis {
            runtime_config: self
                .normalized_config
                .as_ref()
                .map(|config| config.runtime.clone())
                .unwrap_or_else(RuntimeConfig::default),
            actor_bootstrap,
            application_requirements: self.planned,
            hosts,
            run_grants: self.run_grants,
            live: self.live,
        })
    }

    fn record_resource_requirement(
        &mut self,
        request: &mech_core::ExecutionResourceRequest,
        owner: PlannedResourceOwner,
        grant: PlannedResourceGrantKey,
    ) {
        self.selected_host_instances
            .insert(owner.host_instance.clone());
        self.run_grants.push(grant);
        self.live |= request.delivery == mech_core::ResourceDelivery::Live;
        self.planned.push(PlannedApplicationRequirement::Resource {
            request: planned_resource_request(request, &owner.host_context),
            owner,
        });
    }

    pub(crate) fn plan_artifact_resource_read(
        &mut self,
        node: NodeId,
        request: &mech_core::ExecutionResourceRequest,
    ) -> MResult<Value> {
        self.plan_resource_read(request, NativeContractSite::ArtifactNode(node))
    }

    pub(crate) fn plan_artifact_resource_write(
        &mut self,
        node: NodeId,
        request: &mech_core::ExecutionResourceRequest,
        source: &Value,
    ) -> MResult<()> {
        self.plan_resource_write(request, source, NativeContractSite::ArtifactNode(node))
    }

    pub(crate) fn validate_artifact_resource_contract(
        &self,
        site: &ArtifactResourceSchemaSite<'_>,
    ) -> MResult<()> {
        let owner = resolve_resource_owner(site.request, &self.materialized)?;
        let provider = match site.request.intent {
            ResourceIntent::Consume => {
                return Err(NativeContractSite::ArtifactNode(site.node)
                    .invalid("a consuming input needs a resident participant".into()));
            }
            ResourceIntent::Read => owner.provider.semantic_read_contract(),
            ResourceIntent::Assign => owner
                .provider
                .semantic_write_contract(RuntimeResourceWriteIntent::Assign),
            ResourceIntent::Send => owner
                .provider
                .semantic_write_contract(RuntimeResourceWriteIntent::Send),
        };
        validate_artifact_resource_schema_contract(site, provider)
    }

    pub(crate) fn preflight_artifact_resource_write(
        &mut self,
        site: &ArtifactResourceSchemaSite<'_>,
    ) -> MResult<ResourceSchemaPreflight> {
        self.validate_artifact_resource_contract(site)?;
        let request = site.request;
        let intent = match request.intent {
            ResourceIntent::Assign => RuntimeResourceWriteIntent::Assign,
            ResourceIntent::Send => RuntimeResourceWriteIntent::Send,
            ResourceIntent::Read | ResourceIntent::Consume => {
                return Err(NativeContractSite::ArtifactNode(site.node)
                    .invalid("write schema carries an input intent".into()));
            }
        };
        let operation = RuntimeCapabilityOperation::from_name(request.operation.clone())?;
        let (admission, owner, grant) = {
            let owner = resolve_resource_owner(request, &self.materialized)?;
            let configured_grants = self
                .normalized_config
                .as_ref()
                .map(|config| config.run_grants.as_slice())
                .unwrap_or_default();
            let grant = validate_resource_authorization(request, &owner, configured_grants)?;
            let admission = owner
                .provider
                .preflight_write_schema(
                    RuntimeResourceWritePreflightRequest {
                        base_uri: request.base_uri.clone(),
                        path: request.path.clone(),
                        context_name: owner.context.name.clone(),
                        operation,
                        intent,
                    },
                    site.schema,
                )
                .map_err(|error| {
                    NativeContractSite::ArtifactNode(site.node)
                        .invalid(format!(
                            "resource write/send `{}/{}` rejected its payload schema: {}",
                            request.base_uri,
                            request.path,
                            error.display_message(),
                        ))
                        .with_source(error)
                })?;
            (admission, owner.planned_owner(), grant)
        };
        self.record_resource_requirement(request, owner, grant);
        Ok(admission)
    }

    pub(crate) fn planning_step_limit(&self) -> MResult<usize> {
        self.normalized_config
            .as_ref()
            .map(|config| &config.runtime)
            .unwrap_or(&RuntimeConfig::default())
            .limits
            .max_steps_per_turn_as_usize()
    }

    fn plan_resource_read(
        &mut self,
        request: &mech_core::ExecutionResourceRequest,
        site: NativeContractSite,
    ) -> MResult<Value> {
        let (planned, owner, grant, requires_input_driver, driven_live) = {
            let owner = resolve_resource_owner(request, &self.materialized)?;
            let configured_grants = self
                .normalized_config
                .as_ref()
                .map(|config| config.run_grants.as_slice())
                .unwrap_or_default();
            let grant = validate_resource_authorization(request, &owner, configured_grants)?;
            let read_request = mech_runtime::RuntimeResourceReadRequest {
                base_uri: request.base_uri.clone(),
                path: request.path.clone(),
                context_name: owner.context.name.clone(),
            };
            // Artifact Live delivery denotes a captured observation. Some
            // providers capture their initial snapshot without a host driver;
            // driven observations must still resolve the exact input source.
            let requires_input_driver = request.delivery == mech_core::ResourceDelivery::Live
                && owner
                    .provider
                    .observation_requires_input_driver(&read_request);
            let planned = owner.provider.plan_read(read_request).map_err(|error| {
                native_build_error(
                    NativeBuildErrorKind::NativeResourcePathInvalid {
                        target: runtime_resource_grant_target(&grant),
                        path: request.path.clone(),
                    },
                    None,
                )
                .with_source(error)
            })?;
            let driven_live = if requires_input_driver {
                owner.has_input_driver_for(request).map_err(|error| {
                    site.invalid(format!(
                        "live resource read `{}/{}` has an invalid input source: {}",
                        request.base_uri,
                        request.path,
                        error.display_message(),
                    ))
                    .with_source(error)
                })?
            } else {
                false
            };
            (
                planned,
                owner.planned_owner(),
                grant,
                requires_input_driver,
                driven_live,
            )
        };
        if requires_input_driver && !driven_live {
            return Err(site.invalid(format!(
                "live resource read `{}/{}` is not driven by its materialized native host",
                request.base_uri, request.path,
            )));
        }
        self.record_resource_requirement(request, owner, grant);
        Ok(planned)
    }

    fn plan_resource_write(
        &mut self,
        request: &mech_core::ExecutionResourceRequest,
        source: &Value,
        site: NativeContractSite,
    ) -> MResult<()> {
        self.plan_resource_write_contract(request, Some(source), site)
    }

    fn plan_resource_write_contract(
        &mut self,
        request: &mech_core::ExecutionResourceRequest,
        source: Option<&Value>,
        site: NativeContractSite,
    ) -> MResult<()> {
        let intent = match request.intent {
            ResourceIntent::Assign => RuntimeResourceWriteIntent::Assign,
            ResourceIntent::Send => RuntimeResourceWriteIntent::Send,
            ResourceIntent::Read | ResourceIntent::Consume => {
                return Err(site.invalid("resource write carries an input intent".to_owned()));
            }
        };
        let operation =
            RuntimeCapabilityOperation::from_name(request.operation.clone()).map_err(|error| {
                site.invalid(format!(
                    "invalid resource operation `{}`",
                    request.operation
                ))
                .with_source(error)
            })?;
        let (owner, grant) = {
            let owner = resolve_resource_owner(request, &self.materialized)?;
            let configured_grants = self
                .normalized_config
                .as_ref()
                .map(|config| config.run_grants.as_slice())
                .unwrap_or_default();
            let grant = validate_resource_authorization(request, &owner, configured_grants)?;
            owner
                .provider
                .preflight_write(RuntimeResourceWritePreflightRequest {
                    base_uri: request.base_uri.clone(),
                    path: request.path.clone(),
                    context_name: owner.context.name.clone(),
                    operation: operation.clone(),
                    intent,
                })
                .map_err(|error| {
                    native_build_error(
                        NativeBuildErrorKind::NativeResourcePathInvalid {
                            target: runtime_resource_grant_target(&grant),
                            path: request.path.clone(),
                        },
                        None,
                    )
                    .with_source(error)
                })?;
            if let Some(source) = source {
                owner
                    .provider
                    .plan_write(RuntimeResourceWriteCommand {
                        base_uri: request.base_uri.clone(),
                        path: request.path.clone(),
                        context_name: owner.context.name.clone(),
                        operation,
                        value: source.clone(),
                        intent,
                    })
                    .map_err(|error| {
                        site.invalid(format!(
                            "resource write/send `{}/{}` rejected its payload: {}",
                            request.base_uri,
                            request.path,
                            error.display_message(),
                        ))
                        .with_source(error)
                    })?;
            }
            (owner.planned_owner(), grant)
        };
        self.record_resource_requirement(request, owner, grant);
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum NativeContractSite {
    Instruction(u32),
    ArtifactNode(NodeId),
}

impl NativeContractSite {
    fn invalid(self, reason: String) -> MechError {
        match self {
            Self::Instruction(instruction) => application_instruction_error(instruction, reason),
            Self::ArtifactNode(node) => native_build_error(
                NativeBuildErrorKind::NativeProgramArtifactInvalid {
                    reason: format!("external node {} is invalid: {reason}", node.get()),
                },
                None,
            ),
        }
    }
}

impl BytecodeExternalContractResolver for NativeBytecodeContractResolver<'_> {
    fn validate_host_call(&mut self, contract: BytecodeHostCallContract<'_>) -> MResult<Value> {
        let linkage = self
            .host_catalog
            .function(&contract.request.name)
            .ok_or_else(|| {
                native_build_error(
                    NativeBuildErrorKind::NativeHostFunctionLinkageMissing {
                        name: contract.request.name.clone(),
                    },
                    None,
                )
            })?;
        let planned = match linkage.context {
            NativeHostFunctionContext::ActorTurn => self.actor.plan(
                contract.instruction,
                &contract.request.name,
                contract.arguments,
            )?,
            NativeHostFunctionContext::Standalone => {
                return Err(application_instruction_error(
                    contract.instruction,
                    format!(
                        "host function `{}` has no trusted native planning contract",
                        contract.request.name,
                    ),
                ));
            }
        };
        validate_stable_value_update(contract.output_seed, &planned).map_err(|error| {
            application_instruction_error(
                contract.instruction,
                format!(
                    "host function `{}` destination has seed kind {:?}, but trusted planning returns {:?}: {}",
                    contract.request.name,
                    contract.output_seed.data().kind(),
                    planned.data().kind(),
                    error.display_message(),
                ),
            )
            .with_source(error)
        })?;
        self.planned
            .push(PlannedApplicationRequirement::HostFunction {
                name: contract.request.name.clone(),
                context: linkage.context,
                package: linkage.package.to_owned(),
                crate_name: linkage.crate_name.to_owned(),
                installer_path: linkage.installer_path.to_owned(),
                cargo_features: linkage
                    .cargo_features
                    .iter()
                    .map(|feature| (*feature).to_owned())
                    .collect(),
            });
        Ok(planned)
    }

    fn validate_resource_read(
        &mut self,
        contract: BytecodeResourceReadContract<'_>,
    ) -> MResult<Value> {
        self.plan_resource_read(
            contract.request,
            NativeContractSite::Instruction(contract.instruction),
        )
    }

    fn validate_resource_write(
        &mut self,
        contract: BytecodeResourceWriteContract<'_>,
    ) -> MResult<()> {
        if !matches!(contract.output_seed.data(), ValueData::Tuple(values) if values.is_empty()) {
            return Err(application_instruction_error(
                contract.instruction,
                format!(
                    "resource write/send destination must have an Empty seed, found {:?}",
                    contract.output_seed.data().kind(),
                ),
            ));
        }
        self.plan_resource_write(
            contract.request,
            contract.source,
            NativeContractSite::Instruction(contract.instruction),
        )
    }
}

pub(super) fn application_instruction_error(
    instruction: u32,
    reason: impl Into<String>,
) -> MechError {
    native_build_error(
        NativeBuildErrorKind::NativeApplicationInstructionInvalid {
            instruction,
            reason: reason.into(),
        },
        None,
    )
}
