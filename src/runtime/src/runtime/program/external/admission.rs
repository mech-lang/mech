use mech_core::{
    ApplicationRequirement, MResult, MechError, MechErrorKind, compare_application_requirements,
};
use mech_engine::ApplicationRequirementTable;
#[cfg(feature = "resident-routing")]
use mech_engine::ProgramArtifact;
use std::sync::Arc;

use crate::{
    CapabilityId, CapabilityRequest, ResidentExternalAuthority, RuntimeAuthorityScope,
    RuntimeCapabilityOperation, RuntimeResourceKey, runtime::MechRuntime,
};

use super::super::{ResidentRouteFailureClass, route_failure};

#[derive(Clone, Debug)]
pub(crate) struct ResidentAdmissionGrant {
    requirement: ApplicationRequirement,
    request: CapabilityRequest,
    capability: CapabilityId,
    admitted: Arc<dyn crate::Capability>,
    authority_scope: RuntimeAuthorityScope,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ResidentAdmissionProof {
    grants: Arc<[ResidentAdmissionGrant]>,
}

impl ResidentExternalAuthority for ResidentAdmissionProof {
    fn publication_locks(&self) -> MResult<Vec<Arc<std::sync::RwLock<()>>>> {
        let mut locks = Vec::new();
        for grant in self.grants.iter() {
            let lock = crate::runtime::extension::invoke_extension_value(
                "capability",
                "resident_publication_lock",
                || grant.admitted.resident_publication_lock(),
            )?;
            if let Some(lock) = lock {
                locks.push(lock);
            }
        }
        Ok(locks)
    }

    fn authorize(&self, requirement: &ApplicationRequirement) -> MResult<()> {
        let index = self
            .grants
            .binary_search_by(|grant| {
                compare_application_requirements(&grant.requirement, requirement)
            })
            .map_err(|_| {
                MechError::new(
                    ResidentGrantInvalid {
                        reason: "requirement is absent from the admitted resident grant set"
                            .to_owned(),
                    },
                    None,
                )
            })?;
        // Runtime admission pins the kernel selection for the exclusive turn.
        // Provider code can still revoke the capability's own live policy.
        let grant = &self.grants[index];
        grant.check_identity_and_limit()?;
        let decision =
            crate::runtime::extension::invoke_extension("capability", "preview_check", || {
                grant.admitted.preview_check(&grant.request)
            })?;
        if !decision.allowed {
            return Err(denied(format!(
                "resident authorization denied for {requirement:?}"
            )));
        }
        Ok(())
    }
}

impl ResidentAdmissionGrant {
    fn check_identity_and_limit(&self) -> MResult<()> {
        if !self.authority_scope.contains(self.capability) {
            return Err(denied(
                "stored authority scope no longer contains its capability",
            ));
        }
        let max_uses =
            crate::runtime::extension::invoke_extension_value("capability", "max_uses", || {
                self.admitted.max_uses()
            })?;
        if max_uses.is_some() {
            return Err(denied(
                "finite-use capabilities cannot authorize a resident session",
            ));
        }
        Ok(())
    }
}

impl ResidentAdmissionProof {
    pub(crate) fn revalidate(&self, runtime: &MechRuntime) -> MResult<()> {
        #[cfg(feature = "runtime_bench_probes")]
        let _phase = mech_engine::resident::turn_profile::enter(
            mech_engine::resident::turn_profile::Phase::Grants,
        );
        for grant in self.grants.iter() {
            let capability = runtime
                .get_capability(grant.capability)?
                .ok_or_else(|| denied("stored capability is no longer available"))?;
            if !Arc::ptr_eq(&grant.admitted, &capability) {
                return Err(denied("stored capability was replaced"));
            }
            grant.check_identity_and_limit()?;
            let mut context = runtime.runtime_context()?;
            context.authority = RuntimeAuthorityScope::allow_list([grant.capability]);
            let selected = runtime
                .preview_capability_for_execution(&context, &grant.request)
                .map_err(|error| {
                    denied(format!(
                        "resident capability revalidation failed for {:?}: {error:?}",
                        grant.requirement,
                    ))
                })?;
            if selected != grant.capability {
                return Err(denied(
                    "resident capability revalidation selected a different capability",
                ));
            }
        }
        Ok(())
    }
}

impl MechRuntime {
    #[cfg(feature = "resident-routing")]
    pub(crate) fn build_resident_authority(
        &self,
        artifact: &ProgramArtifact,
    ) -> MResult<ResidentAdmissionProof> {
        self.build_requirement_authority(artifact.requirements())
    }

    /// Admit the complete canonical requirement table, including unused ports.
    /// Metadata carries no permission: every invocation selects and revalidates
    /// capabilities against this runtime's current authority.
    pub(crate) fn build_requirement_authority(
        &self,
        table: &ApplicationRequirementTable,
    ) -> MResult<ResidentAdmissionProof> {
        let context = self.runtime_context()?;
        let mut grants = Vec::with_capacity(table.len());
        for (_, requirement) in table.iter() {
            let ApplicationRequirement::Resource(resource) = requirement else {
                return Err(route_failure(
                    ResidentRouteFailureClass::SemanticUnsupported,
                    "resident host-function requirements are unsupported",
                ));
            };
            let key = RuntimeResourceKey::new(&resource.base_uri, &resource.path)?;
            let operation = RuntimeCapabilityOperation::from_name(resource.operation.clone())?;
            let request = CapabilityRequest::from_keys(
                &context.subject,
                operation.name(),
                key.capability_resource(),
            );
            let capability = self
                .preview_capability_for_execution(&context, &request)
                .map_err(|error| {
                    route_failure(
                        ResidentRouteFailureClass::AuthorizationDenied,
                        format!("resident requirement authorization denied: {error:?}"),
                    )
                })?;
            let admitted = self
                .get_capability(capability)?
                .ok_or_else(|| denied("preview selected an unavailable capability"))?;
            let max_uses = crate::runtime::extension::invoke_extension_value(
                "capability",
                "max_uses",
                || admitted.max_uses(),
            )?;
            if max_uses.is_some() {
                return Err(route_failure(
                    ResidentRouteFailureClass::AuthorizationDenied,
                    "finite-use capabilities cannot authorize a resident session",
                ));
            }
            grants.push(ResidentAdmissionGrant {
                requirement: requirement.clone(),
                request,
                capability,
                admitted,
                authority_scope: context.authority.clone(),
            });
        }
        let grant_set = ResidentAdmissionProof {
            grants: grants.into(),
        };
        grant_set.revalidate(self)?;
        Ok(grant_set)
    }

    /// Check the installed observation and its live grant before an input
    /// driver samples its provider. Ingress rechecks the packet at admission.
    #[cfg(feature = "resident-routing")]
    pub fn authorize_resident_input(&self, source: &crate::RuntimeHostInputSource) -> MResult<()> {
        let super::super::ActiveProgramExecution::ResidentExternal(active) = &self.active_program
        else {
            return Err(denied("no external resident input plan"));
        };
        if !active.input_sources.contains(source) {
            return Err(denied(
                "source is not a driven observation in the installed artifact",
            ));
        }
        active.grants.revalidate(self)
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn revalidate_active_resident_grants(&self) -> MResult<()> {
        let super::super::ActiveProgramExecution::ResidentExternal(execution) =
            &self.active_program
        else {
            return Ok(());
        };
        execution.grants.revalidate(self)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResidentGrantInvalid {
    pub reason: String,
}

impl MechErrorKind for ResidentGrantInvalid {
    fn name(&self) -> &str {
        "ResidentGrantInvalid"
    }

    fn message(&self) -> String {
        self.reason.clone()
    }
}

fn denied(reason: impl Into<String>) -> MechError {
    route_failure(ResidentRouteFailureClass::AuthorizationDenied, reason)
}
