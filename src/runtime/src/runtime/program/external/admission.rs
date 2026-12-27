use mech_core::{
    ApplicationRequirement, MResult, MechError, MechErrorKind, compare_application_requirements,
};
use mech_engine::ApplicationRequirementTable;
#[cfg(feature = "resident-routing")]
use mech_engine::ProgramArtifact;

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
    authority_scope: RuntimeAuthorityScope,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct ResidentAdmissionProof {
    grants: Box<[ResidentAdmissionGrant]>,
}

impl ResidentExternalAuthority for ResidentAdmissionProof {
    fn authorize(&self, requirement: &ApplicationRequirement) -> MResult<()> {
        // Grants preserve the validated requirement table's canonical order.
        if self
            .grants
            .binary_search_by(|grant| {
                compare_application_requirements(&grant.requirement, requirement)
            })
            .is_ok()
        {
            Ok(())
        } else {
            Err(MechError::new(
                ResidentGrantInvalid {
                    reason: "requirement is absent from the admitted resident grant set".to_owned(),
                },
                None,
            ))
        }
    }
}

impl ResidentAdmissionProof {
    /// Preserve the admitted grant through a Platform resource operation.
    /// Re-selecting from ambient authority during delivery could charge a
    /// different, finite-use capability added after the turn was accepted.
    #[cfg(all(feature = "compiler", feature = "resident-routing-source", not(feature = "no_std")))]
    pub(crate) fn platform_context(
        &self,
        runtime: &MechRuntime,
        base_uri: &str,
        path: &str,
        intent: mech_core::ResourceIntent,
    ) -> MResult<crate::RuntimeContext> {
        self.revalidate(runtime)?;
        let (grant, resource) = self
            .grants
            .iter()
            .filter_map(|grant| match &grant.requirement {
                ApplicationRequirement::Resource(resource)
                    if resource.intent == intent
                        && resource.base_uri == base_uri
                        && mech_core::type_system::turn::path_covers(&resource.path, path) =>
                {
                    Some((grant, resource))
                }
                _ => None,
            })
            .max_by_key(|(_, resource)| (resource.path == path, resource.path.len()))
            .ok_or_else(|| denied("operation is absent from the admitted Platform grants"))?;

        let mut context = runtime.runtime_context()?;
        context.authority = RuntimeAuthorityScope::allow_list([grant.capability]);
        if resource.path != path {
            // An open callback can require a pattern. Check its concrete
            // path under the same grant before letting the provider see it.
            let key = RuntimeResourceKey::new(base_uri, path)?;
            let request = CapabilityRequest::from_keys(
                &context.subject,
                &resource.operation,
                key.capability_resource(),
            );
            if runtime.preview_capability_for_execution(&context, &request)? != grant.capability {
                return Err(denied("Platform access selected a different capability"));
            }
        }
        Ok(context)
    }

    pub(crate) fn revalidate(&self, runtime: &MechRuntime) -> MResult<()> {
        #[cfg(feature = "runtime_bench_probes")]
        let _phase = mech_engine::resident::turn_profile::enter(
            mech_engine::resident::turn_profile::Phase::Grants,
        );
        for grant in &self.grants {
            if !grant.authority_scope.contains(grant.capability) {
                return Err(denied(
                    "stored authority scope no longer contains its capability",
                ));
            }
            let capability = runtime
                .get_capability(grant.capability)?
                .ok_or_else(|| denied("stored capability is no longer available"))?;
            let max_uses = crate::runtime::extension::invoke_extension_value(
                "capability",
                "max_uses",
                || capability.max_uses(),
            )?;
            if max_uses.is_some() {
                return Err(denied(
                    "finite-use capabilities cannot authorize a resident session",
                ));
            }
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
                authority_scope: context.authority.clone(),
            });
        }
        let grant_set = ResidentAdmissionProof {
            grants: grants.into_boxed_slice(),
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
