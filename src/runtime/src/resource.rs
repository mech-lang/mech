use std::collections::{HashMap, HashSet};
#[cfg(any(test, feature = "runtime"))]
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use mech_core::{MResult, MechError, MechErrorKind, OperationContractDeclaration, Schema, Value};

use crate::extension::catch_extension;
#[cfg(any(test, feature = "runtime"))]
use crate::extension::invoke_extension;
#[cfg(any(
    feature = "resident-external",
    all(feature = "runtime", feature = "string")
))]
use crate::extension::invoke_extension_value;
use crate::{
    PreparedRuntimeEffect, RuntimeCapabilityOperation, RuntimeCompensatableEffect,
    RuntimeEffectCost, RuntimeEffectMetadata, RuntimeEffectSource,
};

#[cfg(all(
    feature = "runtime",
    feature = "string",
    feature = "canonical-native-resources"
))]
#[path = "resource_text_delivery.rs"]
mod text_delivery;

#[cfg(any(test, feature = "runtime"))]
pub(crate) fn checked_resource_input(value: Value) -> MResult<Value> {
    if value.data().has_finite_components() {
        Ok(value)
    } else {
        Err(MechError::new(NonFiniteResourceInput, None))
    }
}

#[cfg(any(test, feature = "runtime"))]
#[derive(Clone, Debug)]
struct NonFiniteResourceInput;

#[cfg(any(test, feature = "runtime"))]
impl MechErrorKind for NonFiniteResourceInput {
    fn name(&self) -> &str {
        "RuntimeResourceNonFiniteInput"
    }

    fn message(&self) -> String {
        "resource input contains a non-finite floating-point component".to_owned()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeResourceReadRequest {
    pub base_uri: String,
    pub path: String,
    pub context_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeResourceWriteIntent {
    Assign,
    Send,
    /// Isolated mutation with a reply, never an outbox delivery.
    Consume,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeResourceWritePreflightRequest {
    pub base_uri: String,
    pub path: String,
    pub context_name: String,
    pub operation: RuntimeCapabilityOperation,
    pub intent: RuntimeResourceWriteIntent,
}

/// Static payload-schema admission is separate from validation of a real value.
/// Every admitted write still passes through the provider's `prepare_write`
/// before it can be published or delivered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceSchemaPreflight {
    /// The provider checked the payload's declared structure. Value-dependent
    /// constraints, including dynamic members and numeric domains, remain live.
    Validated,
    /// The provider cannot establish the payload's structure from its schema.
    /// Planning retains that uncertainty; execution must validate the real value.
    DeferredToRuntime,
}

#[derive(Clone, Debug)]
pub struct RuntimeResourceWriteCommand {
    pub base_uri: String,
    pub path: String,
    pub context_name: String,
    pub operation: RuntimeCapabilityOperation,
    pub value: Value,
    pub intent: RuntimeResourceWriteIntent,
}

impl RuntimeResourceWriteCommand {
    /// Binds a validated write command to the transaction-owned identity that
    /// providers use for idempotent preparation and delivery.
    pub fn bind_effect(
        self,
        effect_id: crate::RuntimeEffectId,
        idempotency_key: String,
    ) -> RuntimeResourceWriteRequest {
        RuntimeResourceWriteRequest {
            base_uri: self.base_uri,
            path: self.path,
            context_name: self.context_name,
            operation: self.operation,
            value: self.value,
            intent: self.intent,
            effect_id,
            idempotency_key,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RuntimeResourceWriteRequest {
    pub base_uri: String,
    pub path: String,
    pub context_name: String,
    pub operation: RuntimeCapabilityOperation,
    pub value: Value,
    pub intent: RuntimeResourceWriteIntent,
    pub effect_id: crate::RuntimeEffectId,
    pub idempotency_key: String,
}

/// The decision is final before this operation is called, even if the
/// original grant has since been revoked. Recovery may only finish the
/// matching prepared operation. It must never create a new reservation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeParticipantDecision {
    Abort,
    Commit,
}

pub trait RuntimeParticipantRecovery {
    /// A restart-capable participant persists resolved identities. It can
    /// also prove absence when cancellation races the original preparation.
    /// Opting in means an Abort for a never-created preparation is an
    /// idempotent no-op. A matching Commit must still require preparation.
    fn supports_durable_decisions(&self) -> bool {
        false
    }

    /// Resolve the original preparation idempotently. Reject mismatched
    /// identities, unprepared commits and conflicting decisions. A lost
    /// reply may cause another call with the same identity and decision.
    fn resolve(
        &self,
        id: crate::RuntimeEffectId,
        idempotency_key: &str,
        decision: RuntimeParticipantDecision,
    ) -> MResult<()>;
}

/// Identity is assigned before contacting the participant. An abort of
/// an identity that never completed preparation must be an idempotent no-op.
#[derive(Debug, Clone)]
pub struct RuntimeConsumeRequest {
    pub source: RuntimeResourceReadRequest,
    pub id: crate::RuntimeEffectId,
    pub idempotency_key: String,
}

pub trait RuntimeConsumingParticipant: RuntimeParticipantRecovery {
    /// Reserve the next item in program order, returning its isolated reply.
    /// Only a matching commit may remove the reserved item.
    fn prepare_consume(&self, request: RuntimeConsumeRequest) -> MResult<Value>;
}

/// Provider evidence about one previously attempted delivery. An error or
/// timeout by itself is never proof that the receiver did nothing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum RuntimeDeliveryStatus {
    #[default]
    Unknown,
    Delivered,
    /// The attempt did not take effect and cannot do so in the future.
    NotDelivered,
}

use mech_core::type_system::temporal::ObservationBinding;

pub trait RuntimeResourceProvider: std::fmt::Debug {
    fn scheme(&self) -> &str;

    fn base_uris(&self) -> Vec<String> {
        Vec::new()
    }

    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        None
    }

    /// The complete observation bindings offered at registration. The
    /// runtime verifies each protected port against versioned_event again
    /// when linking an artifact. Registration never reads the provider.
    fn activation_observations(&self) -> Vec<ObservationBinding> {
        Vec::new()
    }

    /// Identify a packet-only producer by defining module and event. There
    /// is no fallback snapshot on this port. A protected payload must carry
    /// a positive version increasing on commitment. Retrying an uncommitted
    /// payload may reuse its version. Ordinary observations default to None.
    fn versioned_event(&self, _request: &RuntimeResourceReadRequest) -> Option<(&str, &str)> {
        None
    }

    /// Whether a resident observation is activated only by matching host-input
    /// packets. Snapshot providers return `false` so activation captures the
    /// value directly from [`Self::read`] for the initial turn.
    fn observation_requires_input_driver(&self, _request: &RuntimeResourceReadRequest) -> bool {
        true
    }

    fn semantic_write_contract(
        &self,
        _intent: RuntimeResourceWriteIntent,
    ) -> Option<&'static OperationContractDeclaration> {
        None
    }

    /// Declares sets of provider base URIs that identify the same protected
    /// resource. This is compatibility metadata, not general URI rewriting.
    fn equivalent_base_uri_groups(&self) -> Vec<Vec<String>> {
        Vec::new()
    }

    fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        Err(MechError::new(
            RuntimeResourceReadNotPlannable {
                scheme: self.scheme().to_string(),
                base_uri: request.base_uri,
                path: request.path,
            },
            None,
        ))
    }

    fn read(&self, request: RuntimeResourceReadRequest) -> MResult<Value>;

    /// Effect-free opt-in for a dedicated one-shot text source. Ordinary
    /// providers keep their immutable cached-snapshot semantics. Returning
    /// true is a host lifecycle promise, not another capability or URI.
    #[cfg(all(feature = "runtime", feature = "string"))]
    fn supports_single_use_text_capture(&self, _request: &RuntimeResourceReadRequest) -> bool {
        false
    }

    /// Lend the authorized one-shot reader exactly once, synchronously. Do not
    /// read before/after `capture`, retain it, or replay it on failure. The
    /// runtime owns UTF-8 validation, byte caps, scratch, error ordering and the
    /// receiver; this method grants no authority to run Mech or publish effects.
    #[cfg(all(feature = "runtime", feature = "string"))]
    fn with_single_use_text_reader(
        &self,
        _request: RuntimeResourceReadRequest,
        _capture: &mut dyn FnMut(&mut dyn std::io::Read) -> MResult<()>,
    ) -> MResult<()> {
        Err(MechError::new(
            crate::NativeResourceBindingError {
                reason: "provider does not support dedicated one-shot text capture".into(),
            },
            None,
        ))
    }

    /// Map capture failures to this provider's ordinary diagnostic vocabulary.
    /// Native-consumer failures never pass through this hook or lose their kind.
    #[cfg(all(feature = "runtime", feature = "string"))]
    fn text_capture_error(
        &self,
        _request: &RuntimeResourceReadRequest,
        error: crate::RuntimeTextCaptureError<std::convert::Infallible>,
    ) -> MechError {
        MechError::new(
            crate::NativeResourceBindingError {
                reason: error.to_string(),
            },
            None,
        )
    }

    fn preflight_write(&self, request: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        Err(MechError::new(
            RuntimeResourceWriteUnsupported {
                scheme: self.scheme().to_string(),
                base_uri: request.base_uri,
                path: request.path,
            },
            None,
        ))
    }

    /// Effect-free admission of a declared payload schema without constructing
    /// an example value or evaluating resource observations. The default keeps
    /// existing providers compatible and explicitly defers their payload check.
    fn preflight_write_schema(
        &self,
        request: RuntimeResourceWritePreflightRequest,
        _payload_schema: &Schema,
    ) -> MResult<ResourceSchemaPreflight> {
        self.preflight_write(request)?;
        Ok(ResourceSchemaPreflight::DeferredToRuntime)
    }

    /// Effect-free native/source planning hook that validates both the target
    /// and the value a write or send would carry. Providers with typed payloads
    /// must override this method; the default retains path/intent validation.
    fn plan_write(&self, request: RuntimeResourceWriteCommand) -> MResult<()> {
        self.preflight_write(RuntimeResourceWritePreflightRequest {
            base_uri: request.base_uri,
            path: request.path,
            context_name: request.context_name,
            operation: request.operation,
            intent: request.intent,
        })
    }

    fn prepare_write(
        &self,
        request: RuntimeResourceWriteRequest,
    ) -> MResult<PreparedRuntimeEffect> {
        Err(MechError::new(
            RuntimeResourceWriteUnsupported {
                scheme: self.scheme().to_string(),
                base_uri: request.base_uri,
                path: request.path,
            },
            None,
        ))
    }

    /// A typed consuming operation cannot be serviced by a snapshot read.
    fn resident_consumer(&self) -> Option<&dyn RuntimeConsumingParticipant> {
        None
    }

    /// Required at live binding for isolated prepare/commit operations.
    /// Returning this handle is an effect-free protocol declaration.
    fn resident_participant(
        &self,
        _intent: RuntimeResourceWriteIntent,
    ) -> Option<&dyn RuntimeParticipantRecovery> {
        None
    }

    /// Inspect the original ID and key without issuing another operation.
    /// Only return a definitive answer for that exact identity.
    fn resident_delivery_status(
        &self,
        _id: crate::RuntimeEffectId,
        _idempotency_key: &str,
    ) -> MResult<RuntimeDeliveryStatus> {
        Ok(RuntimeDeliveryStatus::Unknown)
    }

    /// A true answer guarantees deduplication against earlier attempts with
    /// the same effect ID and idempotency key, including lost acknowledgments.
    fn supports_resident_idempotency(&self, _intent: RuntimeResourceWriteIntent) -> bool {
        false
    }
}

#[derive(Debug)]
struct RuntimeResourceProviderEntry {
    scheme: String,
    #[cfg(feature = "resident-external")]
    observations: Rc<[ObservationBinding]>,
    bases: Vec<String>,
    #[cfg(any(test, feature = "runtime"))]
    equivalent_base_uri_groups: Vec<Vec<String>>,
    #[cfg(any(test, feature = "runtime"))]
    provider: Rc<dyn RuntimeResourceProvider>,
}

#[derive(Clone)]
#[cfg(feature = "resident-external")]
pub(crate) struct RuntimeResidentProviderBinding {
    scheme: String,
    observations: Rc<[ObservationBinding]>,
    provider: Rc<dyn RuntimeResourceProvider>,
}

#[cfg(feature = "resident-external")]
impl std::fmt::Debug for RuntimeResidentProviderBinding {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RuntimeResidentProviderBinding")
            .field("scheme", &self.scheme)
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "resident-external")]
impl RuntimeResidentProviderBinding {
    pub(crate) fn scheme(&self) -> &str {
        &self.scheme
    }

    pub(crate) fn semantic_read_contract(
        &self,
    ) -> MResult<Option<&'static OperationContractDeclaration>> {
        invoke_extension_value(
            format_args!("resource provider `{}`", self.scheme),
            "semantic_read_contract",
            || self.provider.semantic_read_contract(),
        )
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        invoke_extension(
            format_args!("resource provider `{}`", self.scheme),
            "plan_read",
            || self.provider.plan_read(request),
        )
        .and_then(checked_resource_input)
    }

    pub(crate) fn semantic_write_contract(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> MResult<Option<&'static OperationContractDeclaration>> {
        invoke_extension_value(
            format_args!("resource provider `{}`", self.scheme),
            "semantic_write_contract",
            || match intent {
                RuntimeResourceWriteIntent::Consume => self
                    .provider
                    .resident_consumer()
                    .map(|_| crate::resource_consume_contract()),
                _ => self.provider.semantic_write_contract(intent),
            },
        )
    }

    pub(crate) fn attests_activation(
        &self,
        request: &RuntimeResourceReadRequest,
        activation: (&str, &str),
        producer: (&str, &str),
    ) -> bool {
        self.observations.iter().any(|binding| {
            binding.base_uri == request.base_uri
                && binding.path == request.path
                && (binding.activation.0.as_str(), binding.activation.1.as_str()) == activation
                && (binding.producer.0.as_str(), binding.producer.1.as_str()) == producer
        })
    }

    pub(crate) fn versioned_event(
        &self,
        request: &RuntimeResourceReadRequest,
    ) -> MResult<Option<(&str, &str)>> {
        invoke_extension_value(
            format_args!("resource provider `{}`", self.scheme),
            "versioned_event",
            || self.provider.versioned_event(request),
        )
    }

    pub(crate) fn observation_requires_input_driver(
        &self,
        request: &RuntimeResourceReadRequest,
    ) -> MResult<bool> {
        invoke_extension_value(
            format_args!("resource provider `{}`", self.scheme),
            "observation_requires_input_driver",
            || self.provider.observation_requires_input_driver(request),
        )
    }

    pub(crate) fn prepare_consume(&self, request: RuntimeConsumeRequest) -> MResult<Value> {
        invoke_extension(
            format_args!("resource provider {}", self.scheme),
            "prepare_consume",
            || {
                self.provider
                    .resident_consumer()
                    .ok_or_else(|| {
                        MechError::new(
                            RuntimeResourceWriteUnsupported {
                                scheme: self.scheme.to_string(),
                                base_uri: request.source.base_uri.clone(),
                                path: request.source.path.clone(),
                            },
                            None,
                        )
                    })?
                    .prepare_consume(request)
            },
        )
    }

    pub(crate) fn participant(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> MResult<Option<&dyn RuntimeParticipantRecovery>> {
        invoke_extension_value(
            format_args!("resource provider `{}`", self.scheme),
            "resident_participant",
            || match intent {
                RuntimeResourceWriteIntent::Consume => self
                    .provider
                    .resident_consumer()
                    .map(|p| p as &dyn RuntimeParticipantRecovery),
                _ => self.provider.resident_participant(intent),
            },
        )
    }

    pub(crate) fn delivery_status(
        &self,
        id: crate::RuntimeEffectId,
        key: &str,
    ) -> MResult<RuntimeDeliveryStatus> {
        invoke_extension(
            format_args!("resource provider `{}`", self.scheme),
            "resident_delivery_status",
            || self.provider.resident_delivery_status(id, key),
        )
    }

    pub(crate) fn supports_idempotency(&self, intent: RuntimeResourceWriteIntent) -> MResult<bool> {
        invoke_extension_value(
            format_args!("resource provider `{}`", self.scheme),
            "supports_resident_idempotency",
            || self.provider.supports_resident_idempotency(intent),
        )
    }

    pub(crate) fn read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        invoke_extension(
            format_args!("resource provider `{}`", self.scheme),
            "read",
            || self.provider.read(request),
        )
        .and_then(checked_resource_input)
    }

    pub(crate) fn prepare_write(
        &self,
        request: RuntimeResourceWriteRequest,
    ) -> MResult<PreparedRuntimeEffect> {
        invoke_extension(
            format_args!("resource provider `{}`", self.scheme),
            "prepare_write",
            || self.provider.prepare_write(request),
        )
    }
}

#[derive(Debug, Default)]
pub struct RuntimeResourceRegistry {
    providers: Vec<RuntimeResourceProviderEntry>,
}

impl RuntimeResourceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(feature = "resident-routing-source")]
    pub(crate) fn registered_bases(&self) -> impl Iterator<Item = &str> {
        self.providers
            .iter()
            .flat_map(|entry| entry.bases.iter().map(String::as_str))
    }

    #[cfg(feature = "resident-routing-source")]
    pub(crate) fn activation_observations(&self) -> impl Iterator<Item = &ObservationBinding> {
        self.providers.iter().flat_map(|p| p.observations.iter())
    }

    pub fn register_provider(&mut self, provider: Box<dyn RuntimeResourceProvider>) -> MResult<()> {
        let (scheme, bases, equivalent_groups, observations) =
            catch_extension("resource provider", "registration metadata", || {
                (
                    provider.scheme().to_string(),
                    provider.base_uris(),
                    provider.equivalent_base_uri_groups(),
                    provider.activation_observations(),
                )
            })
            .map_err(|panic| panic.into_error())?;
        if scheme.is_empty() {
            return Err(MechError::new(
                RuntimeResourceInvalidUri {
                    uri: String::new(),
                    reason: "resource provider scheme cannot be empty".to_string(),
                },
                None,
            ));
        }

        let bases = normalize_provider_bases(&scheme, bases)?;
        let mut declared = std::collections::BTreeSet::new();
        for obs in &observations {
            if !bases.contains(&obs.base_uri)
                || obs.path.is_empty()
                || obs.activation.0.is_empty()
                || obs.activation.1.is_empty()
                || obs.producer.0.is_empty()
                || obs.producer.1.is_empty()
                || !declared.insert((&obs.activation, &obs.base_uri, &obs.path))
            {
                return Err(MechError::new(
                    RuntimeResourceInvalidUri {
                        uri: obs.base_uri.clone(),
                        reason: "ambiguous or incomplete provider observation binding".to_owned(),
                    },
                    None,
                ));
            }
        }
        #[cfg(any(test, feature = "runtime"))]
        let equivalent_base_uri_groups =
            normalize_provider_equivalence_groups(&scheme, &bases, equivalent_groups)?;
        #[cfg(not(any(test, feature = "runtime")))]
        // Registration still rejects malformed equivalence metadata when the
        // runtime consumer is absent, but there is no live registry path that
        // needs to retain the normalized groups in this profile.
        drop(normalize_provider_equivalence_groups(
            &scheme,
            &bases,
            equivalent_groups,
        )?);

        for base in &bases {
            if self
                .providers
                .iter()
                .any(|entry| entry.bases.iter().any(|existing| existing == base))
            {
                return Err(MechError::new(
                    RuntimeResourceProviderConflict {
                        scheme: scheme.clone(),
                    },
                    None,
                ));
            }
        }

        if bases.is_empty()
            && self
                .providers
                .iter()
                .any(|entry| entry.scheme == scheme && entry.bases.is_empty())
        {
            return Err(MechError::new(
                RuntimeResourceProviderConflict {
                    scheme: scheme.clone(),
                },
                None,
            ));
        }

        self.providers.push(RuntimeResourceProviderEntry {
            scheme,
            #[cfg(feature = "resident-external")]
            observations: observations.into(),
            bases,
            #[cfg(any(test, feature = "runtime"))]
            equivalent_base_uri_groups,
            #[cfg(any(test, feature = "runtime"))]
            provider: Rc::from(provider),
        });
        Ok(())
    }

    #[cfg(any(test, feature = "runtime"))]
    pub(crate) fn has_provider(&self, scheme: &str) -> bool {
        self.providers.iter().any(|entry| entry.scheme == scheme)
    }

    #[cfg(any(test, feature = "runtime"))]
    pub(crate) fn equivalent_base_uris_for(&self, base_uri: &str) -> MResult<Vec<String>> {
        let normalized = canonicalize_resource_base_uri(base_uri)?;
        let Some(entry) = self
            .providers
            .iter()
            .find(|entry| entry.bases.iter().any(|base| base == &normalized))
        else {
            return Ok(vec![normalized]);
        };
        Ok(entry
            .equivalent_base_uri_groups
            .iter()
            .find(|group| group.iter().any(|base| base == &normalized))
            .cloned()
            .unwrap_or_else(|| vec![normalized]))
    }

    /// Returns the stable transaction-journal identity for a provider base URI.
    ///
    /// Equivalent bases share the first normalized member declared by their
    /// provider. Bases outside an equivalence group retain their own identity.
    #[cfg(any(test, feature = "runtime"))]
    pub(crate) fn staged_resource_identity_for(&self, base_uri: &str) -> MResult<String> {
        let normalized = canonicalize_resource_base_uri(base_uri)?;
        let equivalent_base_uris = self.equivalent_base_uris_for(&normalized)?;
        Ok(equivalent_base_uris
            .into_iter()
            .next()
            .unwrap_or(normalized))
    }

    #[cfg(any(test, feature = "runtime"))]
    fn provider_entry_for(&self, scheme: &str, uri: &str) -> Option<&RuntimeResourceProviderEntry> {
        self.providers
            .iter()
            .filter(|entry| {
                entry.scheme == scheme
                    && entry
                        .bases
                        .iter()
                        .any(|base| resource_base_matches(base, uri))
            })
            .max_by_key(|entry| {
                entry
                    .bases
                    .iter()
                    .filter(|base| resource_base_matches(base, uri))
                    .map(|base| base.len())
                    .max()
                    .unwrap_or(0)
            })
            .or_else(|| {
                self.providers
                    .iter()
                    .find(|entry| entry.scheme == scheme && entry.bases.is_empty())
            })
    }

    #[cfg(feature = "resident-external")]
    pub(crate) fn resident_provider_binding(
        &self,
        base_uri: &str,
    ) -> MResult<RuntimeResidentProviderBinding> {
        let scheme = resource_uri_scheme(base_uri)?.to_string();
        let target = self.provider_entry_for(&scheme, base_uri).ok_or_else(|| {
            MechError::new(
                RuntimeResourceProviderNotFound {
                    scheme: scheme.clone(),
                    uri: base_uri.to_owned(),
                },
                None,
            )
        })?;
        Ok(RuntimeResidentProviderBinding {
            scheme,
            provider: Rc::clone(&target.provider),
            observations: Rc::clone(&target.observations),
        })
    }

    #[cfg(any(test, feature = "runtime"))]
    pub(crate) fn read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        let scheme = resource_uri_scheme(&request.base_uri)?;
        let Some(entry) = self.provider_entry_for(scheme, &request.base_uri) else {
            return Err(MechError::new(
                RuntimeResourceProviderNotFound {
                    scheme: scheme.to_owned(),
                    uri: request.base_uri,
                },
                None,
            ));
        };
        invoke_extension(
            format_args!("resource provider `{}`", entry.scheme),
            "read",
            || entry.provider.read(request),
        )
        .and_then(checked_resource_input)
    }

    #[cfg(any(
        feature = "resident-routing-source",
        all(feature = "runtime", feature = "string")
    ))]
    pub(crate) fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        let scheme = resource_uri_scheme(&request.base_uri)?;
        let Some(entry) = self.provider_entry_for(scheme, &request.base_uri) else {
            return Err(MechError::new(
                RuntimeResourceProviderNotFound {
                    scheme: scheme.to_owned(),
                    uri: request.base_uri,
                },
                None,
            ));
        };
        invoke_extension(
            format_args!("resource provider `{}`", entry.scheme),
            "plan_read",
            || entry.provider.plan_read(request),
        )
        .and_then(checked_resource_input)
    }

    #[cfg(any(
        feature = "resident-routing-source",
        all(feature = "runtime", feature = "string")
    ))]
    pub(crate) fn plan_write(&self, request: RuntimeResourceWriteCommand) -> MResult<()> {
        let scheme = resource_uri_scheme(&request.base_uri)?;
        let Some(entry) = self.provider_entry_for(scheme, &request.base_uri) else {
            return Err(MechError::new(
                RuntimeResourceProviderNotFound {
                    scheme: scheme.to_owned(),
                    uri: request.base_uri,
                },
                None,
            ));
        };
        invoke_extension(
            format_args!("resource provider `{}`", entry.scheme),
            "plan_write",
            || entry.provider.plan_write(request),
        )
    }

    #[cfg(feature = "resident-routing")]
    pub(crate) fn preflight_write_schema(
        &self,
        request: RuntimeResourceWritePreflightRequest,
        payload_schema: &Schema,
    ) -> MResult<ResourceSchemaPreflight> {
        let scheme = resource_uri_scheme(&request.base_uri)?;
        let Some(entry) = self.provider_entry_for(scheme, &request.base_uri) else {
            return Err(MechError::new(
                RuntimeResourceProviderNotFound {
                    scheme: scheme.to_owned(),
                    uri: request.base_uri,
                },
                None,
            ));
        };
        invoke_extension(
            format_args!("resource provider `{}`", entry.scheme),
            "preflight_write_schema",
            || {
                entry
                    .provider
                    .preflight_write_schema(request, payload_schema)
            },
        )
    }

    /// Effect-free admission for the native snapshot-text resource route.
    #[cfg(all(feature = "runtime", feature = "string"))]
    pub(crate) fn preflight_native_text_resource(
        &self,
        request: &mech_core::ExecutionResourceRequest,
    ) -> MResult<()> {
        use mech_core::{ResourceIntent, ValueData};
        let invalid = |reason: &str| {
            MechError::new(
                crate::NativeResourceBindingError {
                    reason: reason.into(),
                },
                None,
            )
        };
        let scheme = resource_uri_scheme(&request.base_uri)?.to_string();
        let entry = self
            .provider_entry_for(&scheme, &request.base_uri)
            .ok_or_else(|| {
                MechError::new(
                    RuntimeResourceProviderNotFound {
                        scheme: scheme.clone(),
                        uri: request.base_uri.clone(),
                    },
                    None,
                )
            })?;
        match request.intent {
            ResourceIntent::Read => {
                let contract = invoke_extension_value(
                    format_args!("resource provider `{scheme}`"),
                    "semantic_read_contract",
                    || entry.provider.semantic_read_contract(),
                )?;
                if contract != Some(crate::resource_observation_contract()) {
                    return Err(invalid(
                        "native text read requires a snapshot observation contract",
                    ));
                }
                let read = RuntimeResourceReadRequest {
                    base_uri: request.base_uri.clone(),
                    path: request.path.clone(),
                    context_name: request.context_name.clone(),
                };
                let requires_driver = invoke_extension_value(
                    format_args!("resource provider `{scheme}`"),
                    "observation_requires_input_driver",
                    || entry.provider.observation_requires_input_driver(&read),
                )?;
                if requires_driver {
                    return Err(invalid(
                        "native snapshot observations cannot require a live input driver",
                    ));
                }
                let planned = self.plan_read(read)?;
                if !matches!(planned.data(), ValueData::String(_)) {
                    return Err(invalid("native text read requires a planned string value"));
                }
            }
            ResourceIntent::Send => {
                let contract = invoke_extension_value(
                    format_args!("resource provider `{scheme}`"),
                    "semantic_write_contract",
                    || {
                        entry
                            .provider
                            .semantic_write_contract(RuntimeResourceWriteIntent::Send)
                    },
                )?;
                // The existing at-most-once, signal-input contract is also
                // used by terminal output. Other effect protocols need their
                // own native admission rather than weakened delivery rules.
                if contract != Some(crate::compute_effect_contract()) {
                    return Err(invalid(
                        "native text send requires an at-most-once effect contract without idempotency",
                    ));
                }
                self.plan_write(RuntimeResourceWriteCommand {
                    base_uri: request.base_uri.clone(),
                    path: request.path.clone(),
                    context_name: request.context_name.clone(),
                    operation: RuntimeCapabilityOperation::Write,
                    intent: RuntimeResourceWriteIntent::Send,
                    value: crate::RuntimeHostInputValue::String(String::new()).into_value()?,
                })?;
            }
            ResourceIntent::Consume => {
                return Err(invalid(
                    "native ports require a resident participant for consumption",
                ));
            }
            ResourceIntent::Assign => {
                return Err(invalid("native ports do not support assignment"));
            }
        }
        Ok(())
    }

    #[cfg(any(test, feature = "runtime"))]
    pub(crate) fn prepare_write(
        &self,
        request: RuntimeResourceWriteRequest,
    ) -> MResult<PreparedRuntimeEffect> {
        let scheme = resource_uri_scheme(&request.base_uri)?;
        let Some(entry) = self.provider_entry_for(scheme, &request.base_uri) else {
            return Err(MechError::new(
                RuntimeResourceProviderNotFound {
                    scheme: scheme.to_owned(),
                    uri: request.base_uri,
                },
                None,
            ));
        };
        invoke_extension(
            format_args!("resource provider `{}`", entry.scheme),
            "prepare_write",
            || entry.provider.prepare_write(request),
        )
    }
}

#[derive(Clone, Debug, Default)]
pub struct InMemoryDocsProvider {
    documents: Arc<Mutex<HashMap<String, HashMap<String, Value>>>>,
}

impl InMemoryDocsProvider {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(
        &mut self,
        base_uri: impl Into<String>,
        path: impl Into<String>,
        value: Value,
    ) -> MResult<()> {
        let base_uri = base_uri.into();
        let path = path.into();
        let scheme = resource_uri_scheme(&base_uri)?;
        if scheme != "docs" {
            return Err(MechError::new(
                RuntimeResourceInvalidUri {
                    uri: base_uri,
                    reason: "in-memory docs resources require the `docs` scheme".to_string(),
                },
                None,
            ));
        }
        if path.is_empty() {
            return Err(MechError::new(
                RuntimeResourceInvalidUri {
                    uri: base_uri,
                    reason: "resource path cannot be empty".to_string(),
                },
                None,
            ));
        }
        self.documents
            .lock()
            .map_err(|_| in_memory_docs_lock_error(&base_uri))?
            .entry(base_uri)
            .or_default()
            .insert(path, value);
        Ok(())
    }

    pub fn with_value(
        mut self,
        base_uri: impl Into<String>,
        path: impl Into<String>,
        value: Value,
    ) -> MResult<Self> {
        self.insert(base_uri, path, value)?;
        Ok(self)
    }

    fn snapshot_value(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        let documents = self
            .documents
            .lock()
            .map_err(|_| in_memory_docs_lock_error(&request.base_uri))?;
        let Some(document) = documents.get(&request.base_uri) else {
            return Err(MechError::new(
                RuntimeResourcePathNotFound {
                    base_uri: request.base_uri,
                    path: request.path,
                },
                None,
            ));
        };
        let Some(value) = document.get(&request.path) else {
            return Err(MechError::new(
                RuntimeResourcePathNotFound {
                    base_uri: request.base_uri,
                    path: request.path,
                },
                None,
            ));
        };
        Ok(value.clone())
    }
}

impl RuntimeResourceProvider for InMemoryDocsProvider {
    fn scheme(&self) -> &str {
        "docs"
    }

    fn base_uris(&self) -> Vec<String> {
        self.documents
            .lock()
            .map(|documents| documents.keys().cloned().collect())
            .unwrap_or_default()
    }

    fn semantic_read_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(crate::resource_observation_contract())
    }

    fn semantic_write_contract(
        &self,
        intent: RuntimeResourceWriteIntent,
    ) -> Option<&'static OperationContractDeclaration> {
        (intent == RuntimeResourceWriteIntent::Assign)
            .then(crate::prepare_commit_compensate_contract)
    }

    fn read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        self.snapshot_value(request)
    }

    fn plan_read(&self, request: RuntimeResourceReadRequest) -> MResult<Value> {
        // In-memory documents are deterministic build inputs. Planning reads a
        // detached snapshot directly from the configured document set without
        // entering the provider's runtime `read` operation.
        self.snapshot_value(request)
    }

    fn preflight_write(&self, request: RuntimeResourceWritePreflightRequest) -> MResult<()> {
        if request.intent == RuntimeResourceWriteIntent::Send {
            return Err(MechError::new(
                RuntimeResourceWriteUnsupported {
                    scheme: self.scheme().to_string(),
                    base_uri: request.base_uri,
                    path: request.path,
                },
                None,
            ));
        }

        let scheme = resource_uri_scheme(&request.base_uri)?;
        if scheme != "docs" {
            return Err(MechError::new(
                RuntimeResourceInvalidUri {
                    uri: request.base_uri,
                    reason: "in-memory docs resources require the `docs` scheme".to_string(),
                },
                None,
            ));
        }

        if request.path.is_empty() {
            return Err(MechError::new(
                RuntimeResourceInvalidUri {
                    uri: request.base_uri,
                    reason: "resource path cannot be empty".to_string(),
                },
                None,
            ));
        }

        Ok(())
    }

    fn prepare_write(
        &self,
        request: RuntimeResourceWriteRequest,
    ) -> MResult<PreparedRuntimeEffect> {
        self.preflight_write(RuntimeResourceWritePreflightRequest {
            base_uri: request.base_uri.clone(),
            path: request.path.clone(),
            context_name: request.context_name.clone(),
            operation: request.operation.clone(),
            intent: request.intent,
        })?;

        Ok(PreparedRuntimeEffect::Compensatable(Box::new(
            InMemoryDocsWriteEffect {
                documents: self.documents.clone(),
                base_uri: request.base_uri,
                path: request.path,
                value: request.value,
                previous: None,
                base_existed: false,
                applied: false,
            },
        )))
    }
}

#[derive(Debug)]
struct InMemoryDocsWriteEffect {
    documents: Arc<Mutex<HashMap<String, HashMap<String, Value>>>>,
    base_uri: String,
    path: String,
    value: Value,
    previous: Option<Value>,
    base_existed: bool,
    applied: bool,
}

impl RuntimeCompensatableEffect for InMemoryDocsWriteEffect {
    fn metadata(&self) -> RuntimeEffectMetadata {
        RuntimeEffectMetadata::new(
            RuntimeEffectSource::ResourceProvider {
                scheme: "docs".to_string(),
            },
            "write",
        )
        .with_resource(format!("{}/{}", self.base_uri, self.path))
        .with_cost(RuntimeEffectCost { bytes: 0, items: 1 })
    }

    fn apply(&mut self) -> MResult<()> {
        let mut documents = self
            .documents
            .lock()
            .map_err(|_| in_memory_docs_lock_error(&self.base_uri))?;
        self.base_existed = documents.contains_key(&self.base_uri);
        self.previous = documents
            .entry(self.base_uri.clone())
            .or_default()
            .insert(self.path.clone(), self.value.clone());
        self.applied = true;
        Ok(())
    }

    fn compensate(&mut self) -> MResult<()> {
        if !self.applied {
            return Ok(());
        }
        let mut documents = self
            .documents
            .lock()
            .map_err(|_| in_memory_docs_lock_error(&self.base_uri))?;
        match self.previous.take() {
            Some(previous) => {
                documents
                    .entry(self.base_uri.clone())
                    .or_default()
                    .insert(self.path.clone(), previous);
            }
            None => {
                let remove_base = if let Some(document) = documents.get_mut(&self.base_uri) {
                    document.remove(&self.path);
                    !self.base_existed && document.is_empty()
                } else {
                    false
                };
                if remove_base {
                    documents.remove(&self.base_uri);
                }
            }
        }
        self.applied = false;
        Ok(())
    }
}

fn in_memory_docs_lock_error(base_uri: &str) -> MechError {
    MechError::new(
        RuntimeResourceInvalidUri {
            uri: base_uri.to_string(),
            reason: "in-memory docs resource lock is poisoned".to_string(),
        },
        None,
    )
}

fn normalize_provider_bases(scheme: &str, bases: Vec<String>) -> MResult<Vec<String>> {
    let mut normalized = Vec::new();
    let mut seen = HashSet::new();
    for base in bases {
        let canonical = canonicalize_resource_base_uri(&base)?;
        let base_scheme = resource_uri_scheme(&canonical)?;
        if base_scheme != scheme {
            return Err(MechError::new(
                RuntimeResourceInvalidUri {
                    uri: base,
                    reason: format!("resource provider base URI scheme must be `{scheme}`",),
                },
                None,
            ));
        }
        if seen.insert(canonical.clone()) {
            normalized.push(canonical);
        }
    }
    Ok(normalized)
}

fn normalize_provider_equivalence_groups(
    scheme: &str,
    bases: &[String],
    groups: Vec<Vec<String>>,
) -> MResult<Vec<Vec<String>>> {
    if !groups.is_empty() && bases.is_empty() {
        return Err(MechError::new(
            RuntimeResourceInvalidUri {
                uri: format!("{scheme}://"),
                reason:
                    "resource provider without advertised bases cannot declare equivalent base URIs"
                        .to_string(),
            },
            None,
        ));
    }

    let mut normalized_groups = Vec::new();
    let mut grouped_bases = HashSet::new();
    for group in groups {
        if group.is_empty() {
            return Err(MechError::new(
                RuntimeResourceInvalidUri {
                    uri: format!("{scheme}://"),
                    reason: "resource provider equivalent base URI group cannot be empty"
                        .to_string(),
                },
                None,
            ));
        }

        let mut normalized_group = Vec::new();
        let mut seen_in_group = HashSet::new();
        for member in group {
            let canonical = canonicalize_resource_base_uri(&member)?;
            let member_scheme = resource_uri_scheme(&canonical)?;
            if member_scheme != scheme {
                return Err(MechError::new(
                    RuntimeResourceInvalidUri {
                        uri: member,
                        reason: format!(
                            "equivalent resource provider base URI scheme must be `{scheme}`",
                        ),
                    },
                    None,
                ));
            }
            if !bases.iter().any(|base| base == &canonical) {
                return Err(MechError::new(
          RuntimeResourceInvalidUri {
            uri: member,
            reason: "equivalent resource provider base URI must be advertised by the same provider".to_string(),
          },
          None,
        ));
            }
            if seen_in_group.insert(canonical.clone()) {
                normalized_group.push(canonical);
            }
        }

        if normalized_group.len() < 2 {
            return Err(MechError::new(
        RuntimeResourceInvalidUri {
          uri: normalized_group
            .first()
            .cloned()
            .unwrap_or_else(|| format!("{scheme}://")),
          reason: "resource provider equivalent base URI group must contain at least two distinct members".to_string(),
        },
        None,
      ));
        }
        for member in &normalized_group {
            if !grouped_bases.insert(member.clone()) {
                return Err(MechError::new(
                    RuntimeResourceInvalidUri {
                        uri: member.clone(),
                        reason:
                            "resource provider base URI may belong to only one equivalence group"
                                .to_string(),
                    },
                    None,
                ));
            }
        }
        normalized_groups.push(normalized_group);
    }
    Ok(normalized_groups)
}

pub fn resource_base_matches(base: &str, candidate: &str) -> bool {
    candidate == base
        || candidate
            .strip_prefix(base)
            .is_some_and(|suffix| suffix.starts_with('/'))
}

pub(crate) fn canonicalize_resource_base_uri(uri: &str) -> MResult<String> {
    let canonical = uri.trim_end_matches('/');
    resource_uri_origin(canonical)?;
    Ok(canonical.to_string())
}

fn resource_uri_origin(uri: &str) -> MResult<&str> {
    let scheme = resource_uri_scheme(uri)?;
    let rest = &uri[scheme.len() + 3..];
    let authority_end = rest.find('/').unwrap_or(rest.len());
    if authority_end == 0 {
        return Err(MechError::new(
            RuntimeResourceInvalidUri {
                uri: uri.to_string(),
                reason: "resource URI authority cannot be empty".to_string(),
            },
            None,
        ));
    }
    Ok(&uri[..scheme.len() + 3 + authority_end])
}

fn resource_uri_scheme(uri: &str) -> MResult<&str> {
    let Some((scheme, _rest)) = uri.split_once("://") else {
        return Err(MechError::new(
            RuntimeResourceInvalidUri {
                uri: uri.to_string(),
                reason: "resource URI must contain `://`".to_string(),
            },
            None,
        ));
    };
    if scheme.is_empty() {
        return Err(MechError::new(
            RuntimeResourceInvalidUri {
                uri: uri.to_string(),
                reason: "resource URI scheme cannot be empty".to_string(),
            },
            None,
        ));
    }
    Ok(scheme)
}

#[derive(Debug, Clone)]
pub struct RuntimeResourceInvalidUri {
    pub uri: String,
    pub reason: String,
}

impl MechErrorKind for RuntimeResourceInvalidUri {
    fn name(&self) -> &str {
        "RuntimeResourceInvalidUri"
    }

    fn message(&self) -> String {
        format!("invalid resource URI `{}`: {}", self.uri, self.reason)
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeResourceProviderNotFound {
    pub scheme: String,
    pub uri: String,
}

impl MechErrorKind for RuntimeResourceProviderNotFound {
    fn name(&self) -> &str {
        "RuntimeResourceProviderNotFound"
    }

    fn message(&self) -> String {
        format!(
            "no runtime resource provider registered for scheme `{}` while reading `{}`",
            self.scheme, self.uri,
        )
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeResourceWriteUnsupported {
    pub scheme: String,
    pub base_uri: String,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct RuntimeResourceReadNotPlannable {
    pub scheme: String,
    pub base_uri: String,
    pub path: String,
}

impl MechErrorKind for RuntimeResourceReadNotPlannable {
    fn name(&self) -> &str {
        "RuntimeResourceReadNotPlannable"
    }

    fn message(&self) -> String {
        format!(
            "runtime resource provider for scheme `{}` cannot plan a read of `{}` under `{}`",
            self.scheme, self.path, self.base_uri,
        )
    }
}

impl MechErrorKind for RuntimeResourceWriteUnsupported {
    fn name(&self) -> &str {
        "RuntimeResourceWriteUnsupported"
    }

    fn message(&self) -> String {
        format!(
            "runtime resource provider for scheme `{}` does not support writes to `{}` under `{}`",
            self.scheme, self.path, self.base_uri,
        )
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeResourceProviderConflict {
    pub scheme: String,
}

impl MechErrorKind for RuntimeResourceProviderConflict {
    fn name(&self) -> &str {
        "RuntimeResourceProviderConflict"
    }

    fn message(&self) -> String {
        format!(
            "runtime resource provider for scheme `{}` is already registered",
            self.scheme
        )
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeResourcePathNotFound {
    pub base_uri: String,
    pub path: String,
}

impl MechErrorKind for RuntimeResourcePathNotFound {
    fn name(&self) -> &str {
        "RuntimeResourcePathNotFound"
    }

    fn message(&self) -> String {
        format!(
            "resource path `{}` was not found under `{}`",
            self.path, self.base_uri
        )
    }
}

#[derive(Debug, Clone)]
pub struct RuntimeResourceCapabilityDenied {
    pub context_name: String,
    pub operation: String,
    pub path: String,
}

impl MechErrorKind for RuntimeResourceCapabilityDenied {
    fn name(&self) -> &str {
        "RuntimeResourceCapabilityDenied"
    }

    fn message(&self) -> String {
        format!(
            "context `{}` does not allow `{}` on `{}`",
            self.context_name, self.operation, self.path,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mech_core::ValueCell;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    fn assert_same_value(left: &Value, right: &Value) {
        let left_schemas = left.schemas().unwrap();
        let right_schemas = right.schemas().unwrap();
        assert!(
            left.snapshot_eq(&left_schemas, right, &right_schemas)
                .unwrap()
        );
    }

    #[derive(Debug)]
    struct DefaultPlanningProvider {
        reads: Arc<AtomicUsize>,
    }

    impl RuntimeResourceProvider for DefaultPlanningProvider {
        fn scheme(&self) -> &str {
            "default-plan"
        }

        fn read(&self, _request: RuntimeResourceReadRequest) -> MResult<Value> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            ValueCell::from_exact(1.0_f64)?.snapshot()
        }
    }

    #[test]
    fn default_plan_read_is_structured_and_never_calls_read() {
        let reads = Arc::new(AtomicUsize::new(0));
        let provider = DefaultPlanningProvider {
            reads: Arc::clone(&reads),
        };

        let error = provider
            .plan_read(RuntimeResourceReadRequest {
                base_uri: "default-plan://clock".to_string(),
                path: "value".to_string(),
                context_name: "clock".to_string(),
            })
            .unwrap_err();

        assert_eq!(error.kind_name(), "RuntimeResourceReadNotPlannable");
        assert_eq!(reads.load(Ordering::SeqCst), 0);
    }

    #[cfg(feature = "resident-routing-source")]
    #[derive(Debug)]
    struct LegacySchemaProvider {
        bases: Vec<String>,
        preflights: Arc<AtomicUsize>,
        observations_or_preparations: Arc<AtomicUsize>,
    }

    #[cfg(feature = "resident-routing-source")]
    impl RuntimeResourceProvider for LegacySchemaProvider {
        fn scheme(&self) -> &str {
            "schema-test"
        }

        fn base_uris(&self) -> Vec<String> {
            self.bases.clone()
        }

        fn equivalent_base_uri_groups(&self) -> Vec<Vec<String>> {
            if self.bases.len() > 1 {
                vec![self.bases.clone()]
            } else {
                Vec::new()
            }
        }

        fn read(&self, _request: RuntimeResourceReadRequest) -> MResult<Value> {
            self.observations_or_preparations
                .fetch_add(1, Ordering::SeqCst);
            ValueCell::unit().snapshot()
        }

        fn preflight_write(&self, request: RuntimeResourceWritePreflightRequest) -> MResult<()> {
            self.preflights.fetch_add(1, Ordering::SeqCst);
            if self.bases.contains(&request.base_uri)
                && request.path == "text"
                && request.operation == RuntimeCapabilityOperation::Write
                && request.intent == RuntimeResourceWriteIntent::Send
            {
                Ok(())
            } else {
                Err(MechError::new(
                    RuntimeResourceWriteUnsupported {
                        scheme: self.scheme().to_owned(),
                        base_uri: request.base_uri,
                        path: request.path,
                    },
                    None,
                ))
            }
        }

        fn plan_write(&self, request: RuntimeResourceWriteCommand) -> MResult<()> {
            self.observations_or_preparations
                .fetch_add(1, Ordering::SeqCst);
            Err(MechError::new(
                RuntimeResourceWriteUnsupported {
                    scheme: self.scheme().to_owned(),
                    base_uri: request.base_uri,
                    path: request.path,
                },
                None,
            ))
        }

        fn prepare_write(
            &self,
            request: RuntimeResourceWriteRequest,
        ) -> MResult<PreparedRuntimeEffect> {
            self.observations_or_preparations
                .fetch_add(1, Ordering::SeqCst);
            Err(MechError::new(
                RuntimeResourceWriteUnsupported {
                    scheme: self.scheme().to_owned(),
                    base_uri: request.base_uri,
                    path: request.path,
                },
                None,
            ))
        }
    }

    #[cfg(feature = "resident-routing-source")]
    #[test]
    fn default_schema_preflight_defers_payload_and_preserves_provider_ownership() {
        let preflights = Arc::new(AtomicUsize::new(0));
        let other_preflights = Arc::new(AtomicUsize::new(0));
        let observations_or_preparations = Arc::new(AtomicUsize::new(0));
        let mut registry = RuntimeResourceRegistry::new();
        for (bases, calls) in [
            (
                vec!["schema-test://owner", "schema-test://alias"],
                &preflights,
            ),
            (vec!["schema-test://other"], &other_preflights),
        ] {
            registry
                .register_provider(Box::new(LegacySchemaProvider {
                    bases: bases.into_iter().map(str::to_owned).collect(),
                    preflights: Arc::clone(calls),
                    observations_or_preparations: Arc::clone(&observations_or_preparations),
                }))
                .unwrap();
        }
        let schema = mech_core::SchemaDraft {
            dimension_parameters: Box::new([]),
            body: mech_core::SchemaBody::Bool,
        }
        .finalize()
        .unwrap();
        let request = |base_uri: &str, path: &str| RuntimeResourceWritePreflightRequest {
            base_uri: base_uri.to_owned(),
            path: path.to_owned(),
            context_name: "owner".to_owned(),
            operation: RuntimeCapabilityOperation::Write,
            intent: RuntimeResourceWriteIntent::Send,
        };
        for base in ["schema-test://owner", "schema-test://alias"] {
            assert_eq!(
                registry
                    .preflight_write_schema(request(base, "text"), &schema)
                    .unwrap(),
                ResourceSchemaPreflight::DeferredToRuntime
            );
        }
        assert_eq!(preflights.load(Ordering::SeqCst), 2);
        let error = registry
            .preflight_write_schema(request("schema-test://owner", "invalid"), &schema)
            .unwrap_err();
        assert_eq!(error.kind_name(), "RuntimeResourceWriteUnsupported");
        assert_eq!(preflights.load(Ordering::SeqCst), 3);
        for base in ["schema-test://owner-other", "unowned://owner"] {
            let error = registry
                .preflight_write_schema(request(base, "text"), &schema)
                .unwrap_err();
            assert_eq!(error.kind_name(), "RuntimeResourceProviderNotFound");
        }
        assert_eq!(preflights.load(Ordering::SeqCst), 3);
        assert_eq!(
            registry
                .preflight_write_schema(request("schema-test://other", "text"), &schema)
                .unwrap(),
            ResourceSchemaPreflight::DeferredToRuntime
        );
        assert_eq!(other_preflights.load(Ordering::SeqCst), 1);
        assert_eq!(preflights.load(Ordering::SeqCst), 3);
        assert_eq!(observations_or_preparations.load(Ordering::SeqCst), 0);
    }

    #[derive(Debug)]
    struct EquivalentBaseProvider {
        scheme: &'static str,
        bases: Vec<String>,
        groups: Vec<Vec<String>>,
    }

    impl RuntimeResourceProvider for EquivalentBaseProvider {
        fn scheme(&self) -> &str {
            self.scheme
        }

        fn base_uris(&self) -> Vec<String> {
            self.bases.clone()
        }

        fn equivalent_base_uri_groups(&self) -> Vec<Vec<String>> {
            self.groups.clone()
        }

        fn read(&self, _request: RuntimeResourceReadRequest) -> MResult<Value> {
            ValueCell::unit().snapshot()
        }
    }

    #[test]
    fn provider_equivalence_groups_are_normalized_and_captured() {
        let mut registry = RuntimeResourceRegistry::new();
        registry
            .register_provider(Box::new(EquivalentBaseProvider {
                scheme: "browser",
                bases: vec![
                    "browser://browser/dom/".to_string(),
                    "browser://dom".to_string(),
                    "browser://dom/".to_string(),
                ],
                groups: vec![vec![
                    "browser://browser/dom/".to_string(),
                    "browser://dom".to_string(),
                    "browser://dom/".to_string(),
                ]],
            }))
            .unwrap();

        assert_eq!(
            registry.equivalent_base_uris_for("browser://dom/").unwrap(),
            vec![
                "browser://browser/dom".to_string(),
                "browser://dom".to_string(),
            ],
        );
        assert_eq!(
            registry
                .equivalent_base_uris_for("browser://browser/dom")
                .unwrap(),
            vec![
                "browser://browser/dom".to_string(),
                "browser://dom".to_string(),
            ],
        );
        assert_eq!(
            registry
                .staged_resource_identity_for("browser://dom/")
                .unwrap(),
            "browser://browser/dom",
        );
        assert_eq!(
            registry
                .staged_resource_identity_for("browser://browser/dom")
                .unwrap(),
            "browser://browser/dom",
        );
    }

    #[test]
    fn provider_equivalence_rejects_unadvertised_base() {
        let mut registry = RuntimeResourceRegistry::new();
        let error = registry
            .register_provider(Box::new(EquivalentBaseProvider {
                scheme: "test",
                bases: vec!["test://canonical".to_string()],
                groups: vec![vec![
                    "test://canonical".to_string(),
                    "test://undeclared".to_string(),
                ]],
            }))
            .unwrap_err();

        assert_eq!(error.kind_name(), "RuntimeResourceInvalidUri");
        assert!(
            error
                .full_chain_message()
                .contains("must be advertised by the same provider")
        );
    }

    #[test]
    fn provider_equivalence_rejects_duplicate_group_membership() {
        let mut registry = RuntimeResourceRegistry::new();
        let error = registry
            .register_provider(Box::new(EquivalentBaseProvider {
                scheme: "test",
                bases: vec![
                    "test://canonical".to_string(),
                    "test://legacy".to_string(),
                    "test://other".to_string(),
                ],
                groups: vec![
                    vec!["test://canonical".to_string(), "test://legacy".to_string()],
                    vec!["test://canonical/".to_string(), "test://other".to_string()],
                ],
            }))
            .unwrap_err();

        assert_eq!(error.kind_name(), "RuntimeResourceInvalidUri");
        assert!(
            error
                .full_chain_message()
                .contains("may belong to only one equivalence group")
        );
    }

    fn bool_value(value: bool) -> Value {
        ValueCell::from_exact(value).unwrap().snapshot().unwrap()
    }

    fn write_request(path: &str, value: bool) -> RuntimeResourceWriteCommand {
        RuntimeResourceWriteCommand {
            base_uri: "docs://manual".to_string(),
            path: path.to_string(),
            context_name: "manual".to_string(),
            operation: RuntimeCapabilityOperation::Write,
            value: bool_value(value),
            intent: RuntimeResourceWriteIntent::Assign,
        }
    }

    fn read_request(path: &str) -> RuntimeResourceReadRequest {
        RuntimeResourceReadRequest {
            base_uri: "docs://manual".to_string(),
            path: path.to_string(),
            context_name: "manual".to_string(),
        }
    }

    fn grant_docs_write(runtime: &mut crate::MechRuntime) {
        let subject = runtime.runtime_context().unwrap().subject().to_string();
        let capability = crate::ResourcePathCapability::wildcard(
            runtime.next_capability_id(),
            subject,
            "docs://manual",
            ["write"],
        )
        .unwrap();
        runtime.grant_capability(Arc::new(capability)).unwrap();
    }

    #[derive(Debug)]
    struct PanickingProvider;

    impl RuntimeResourceProvider for PanickingProvider {
        fn scheme(&self) -> &str {
            "panic"
        }

        fn base_uris(&self) -> Vec<String> {
            vec!["panic://provider".to_string()]
        }

        fn read(&self, _request: RuntimeResourceReadRequest) -> MResult<Value> {
            panic!("deliberate provider read panic");
        }

        fn preflight_write(&self, _request: RuntimeResourceWritePreflightRequest) -> MResult<()> {
            Ok(())
        }

        fn prepare_write(
            &self,
            _request: RuntimeResourceWriteRequest,
        ) -> MResult<PreparedRuntimeEffect> {
            panic!("deliberate provider prepare panic");
        }
    }

    fn grant_panic_resource(runtime: &mut crate::MechRuntime, operation: &str) {
        let subject = runtime.runtime_context().unwrap().subject().to_string();
        let capability = crate::ResourcePathCapability::wildcard(
            runtime.next_capability_id(),
            subject,
            "panic://provider",
            [operation],
        )
        .unwrap();
        runtime.grant_capability(Arc::new(capability)).unwrap();
    }

    #[test]
    fn docs_write_is_invisible_until_explicit_commit() {
        let provider = InMemoryDocsProvider::new();
        let observed = provider.clone();
        let mut runtime = crate::MechRuntime::builder()
            .resource_provider(Box::new(provider))
            .build()
            .unwrap();
        grant_docs_write(&mut runtime);
        let mut context = runtime.runtime_context().unwrap();
        runtime.begin_transaction(&mut context).unwrap();

        let effect_id = runtime
            .write_resource_with_context(&mut context, write_request("intro/enabled", true))
            .unwrap();

        assert_eq!(effect_id.sequence, 0);
        assert!(observed.read(read_request("intro/enabled")).is_err());

        runtime.commit_runtime_transaction(&mut context).unwrap();
        assert_same_value(
            &observed.read(read_request("intro/enabled")).unwrap(),
            &bool_value(true),
        );
    }

    #[test]
    fn docs_write_is_discarded_by_explicit_abort() {
        let mut provider = InMemoryDocsProvider::new();
        provider
            .insert("docs://manual", "intro/enabled", bool_value(false))
            .unwrap();
        let observed = provider.clone();
        let mut runtime = crate::MechRuntime::builder()
            .resource_provider(Box::new(provider))
            .build()
            .unwrap();
        grant_docs_write(&mut runtime);
        let mut context = runtime.runtime_context().unwrap();
        runtime.begin_transaction(&mut context).unwrap();
        runtime
            .write_resource_with_context(&mut context, write_request("intro/enabled", true))
            .unwrap();

        runtime
            .abort_runtime_transaction(&mut context, "discard docs write")
            .unwrap();

        assert_same_value(
            &observed.read(read_request("intro/enabled")).unwrap(),
            &bool_value(false),
        );
    }

    #[test]
    fn store_failure_compensates_docs_overwrite_and_creation() {
        let mut provider = InMemoryDocsProvider::new();
        provider
            .insert("docs://manual", "intro/enabled", bool_value(false))
            .unwrap();
        let observed = provider.clone();
        let mut runtime = crate::MechRuntime::builder()
            .resource_provider(Box::new(provider))
            .build()
            .unwrap();
        grant_docs_write(&mut runtime);
        let mut context = runtime.runtime_context().unwrap();
        runtime.begin_transaction(&mut context).unwrap();
        runtime
            .write_resource_with_context(&mut context, write_request("intro/enabled", true))
            .unwrap();
        runtime
            .write_resource_with_context(&mut context, write_request("intro/created", true))
            .unwrap();
        runtime
            .update_object_with_context(
                &mut context,
                crate::ObjectRecord::text(crate::ObjectId(990), "missing", "update"),
            )
            .unwrap();

        assert!(runtime.commit_runtime_transaction(&mut context).is_err());

        assert_same_value(
            &observed.read(read_request("intro/enabled")).unwrap(),
            &bool_value(false),
        );
        assert!(observed.read(read_request("intro/created")).is_err());

        runtime
            .abort_runtime_transaction(&mut context, "store failure cleanup")
            .unwrap();
    }

    #[test]
    fn administrative_docs_write_executes_immediately() {
        let provider = InMemoryDocsProvider::new();
        let observed = provider.clone();
        let mut runtime = crate::MechRuntime::builder()
            .resource_provider(Box::new(provider))
            .build()
            .unwrap();
        grant_docs_write(&mut runtime);

        runtime
            .write_resource(write_request("intro/enabled", true))
            .unwrap();

        assert_same_value(
            &observed.read(read_request("intro/enabled")).unwrap(),
            &bool_value(true),
        );
    }

    #[test]
    fn provider_panics_are_converted_before_external_effects_exist() {
        let mut runtime = crate::MechRuntime::builder()
            .resource_provider(Box::new(PanickingProvider))
            .build()
            .unwrap();
        grant_panic_resource(&mut runtime, "read");
        grant_panic_resource(&mut runtime, "write");

        let read_error = runtime
            .read_resource(RuntimeResourceReadRequest {
                base_uri: "panic://provider".to_string(),
                path: "value".to_string(),
                context_name: "panic".to_string(),
            })
            .unwrap_err();
        assert_eq!(read_error.kind_name(), "RuntimeExtensionPanicked");
        assert!(format!("{read_error:?}").contains("deliberate provider read panic"));

        let write_error = runtime
            .write_resource(RuntimeResourceWriteCommand {
                base_uri: "panic://provider".to_string(),
                path: "value".to_string(),
                context_name: "panic".to_string(),
                operation: RuntimeCapabilityOperation::Write,
                value: bool_value(true),
                intent: RuntimeResourceWriteIntent::Assign,
            })
            .unwrap_err();
        assert_eq!(write_error.kind_name(), "RuntimeExtensionPanicked");
        assert!(format!("{write_error:?}").contains("deliberate provider prepare panic"));
        assert!(!runtime.is_poisoned());
        runtime.list_events(None).unwrap();
    }
}
