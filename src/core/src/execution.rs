//! Explicit services supplied while Mech functions execute.

use crate::{MResult, MechError, MechErrorKind, Value, ValueCell};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum ComputePlacement {
    /// Compile the region as a numeric unit and let the executor select a backend.
    Compute,
    /// Require execution on the CPU.
    Cpu,
    /// Require execution on a GPU provider.
    Gpu,
}

impl ComputePlacement {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compute => "compute",
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
        }
    }
}

#[cfg(feature = "no_std")]
use alloc::{borrow::ToOwned, boxed::Box, format, string::String, vec::Vec};
#[cfg(not(feature = "no_std"))]
use std::{string::String, vec::Vec};

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ResourceIntent {
    Read = 1,
    Assign = 2,
    Send = 3,
    /// A value returned by an isolated prepare. The participant consumes
    /// the item only under the coordinator's acceptance decision.
    Consume = 4,
}

impl ResourceIntent {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Read),
            2 => Some(Self::Assign),
            3 => Some(Self::Send),
            4 => Some(Self::Consume),
            _ => None,
        }
    }
}

#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ResourceDelivery {
    Snapshot = 0,
    Live = 1,
}

impl ResourceDelivery {
    pub const fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Snapshot),
            1 => Some(Self::Live),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExecutionHostFunctionRequest {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ExecutionResourceRequest {
    pub base_uri: String,
    pub path: String,
    pub context_name: String,
    pub operation: String,
    pub intent: ResourceIntent,
    pub delivery: ResourceDelivery,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ApplicationRequirement {
    HostFunction(ExecutionHostFunctionRequest),
    Resource(ExecutionResourceRequest),
}

/// A live-resource registration whose fallible validation and capacity
/// reservation have completed. Dropping the token abandons the registration;
/// `commit` performs only the prevalidated, nonallocating installation.
pub struct PreparedLiveResourceBinding<'a> {
    commit: Option<Box<dyn FnOnce() + 'a>>,
}

impl core::fmt::Debug for PreparedLiveResourceBinding<'_> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("PreparedLiveResourceBinding")
            .field("prepared", &self.commit.is_some())
            .finish()
    }
}

impl<'a> PreparedLiveResourceBinding<'a> {
    #[doc(hidden)]
    pub fn try_new(commit: impl FnOnce() + 'a) -> MResult<Self> {
        let requested = core::mem::size_of_val(&commit) as u64;
        let alignment = u32::try_from(core::mem::align_of_val(&commit)).unwrap_or(u32::MAX);
        let commit: Box<dyn FnOnce() + 'a> =
            Box::try_new(commit).map_err(|_| crate::MemoryRuntimeError::AllocationFailed {
                object: None,
                requested,
                alignment,
                space: crate::MemorySpace::Host,
            })?;
        Ok(Self {
            commit: Some(commit),
        })
    }

    #[doc(hidden)]
    pub fn no_op() -> Self {
        Self { commit: None }
    }

    #[doc(hidden)]
    pub fn commit(mut self) {
        if let Some(commit) = self.commit.take() {
            commit();
        }
    }
}

pub trait MechExecutionServices {
    fn invoke_host_function(
        &mut self,
        request: &ExecutionHostFunctionRequest,
        arguments: &[Value],
    ) -> MResult<Value>;

    /// Supplies a detached representative of the first resource-read output
    /// representation for bytecode contract planning.
    ///
    /// This operation must not consume a resource value, advance a cursor,
    /// dequeue an event, read a sensor sample, increment an observation
    /// sequence, perform the actual resource read, or bind a live target. It
    /// may inspect or cache non-consuming provider metadata. The returned
    /// payload is semantically irrelevant, need not equal the first runtime
    /// value, and is used only to establish shape and representation. The
    /// provider promises that the actual runtime value is stable-update
    /// compatible with this representative.
    fn plan_resource_read_output(&mut self, request: &ExecutionResourceRequest) -> MResult<Value> {
        Err(MechError::new(
            ResourceReadPlanningUnsupported {
                request: request.clone(),
            },
            None,
        ))
    }

    fn read_resource(&mut self, request: &ExecutionResourceRequest) -> MResult<Value>;

    fn write_resource(&mut self, request: &ExecutionResourceRequest, value: &Value) -> MResult<()>;

    /// Prepares a live delivery target without making it observable. Repeating
    /// the same interpreter, request, and target binding must be idempotent.
    /// Implementations reserve every fallible container slot here and return
    /// an installation token whose commit cannot fail or allocate.
    fn prepare_live_resource_binding<'a>(
        &'a mut self,
        interpreter_id: u64,
        request: &ExecutionResourceRequest,
        target: ValueCell,
    ) -> MResult<PreparedLiveResourceBinding<'a>>;
}

#[derive(Debug, Default)]
pub struct NoMechExecutionServices;

impl MechExecutionServices for NoMechExecutionServices {
    fn invoke_host_function(
        &mut self,
        request: &ExecutionHostFunctionRequest,
        _arguments: &[Value],
    ) -> MResult<Value> {
        Err(MechError::new(
            HostFunctionExecutionUnsupported {
                request: request.clone(),
            },
            None,
        ))
    }

    fn read_resource(&mut self, request: &ExecutionResourceRequest) -> MResult<Value> {
        Err(MechError::new(
            ResourceReadExecutionUnsupported {
                request: request.clone(),
            },
            None,
        ))
    }

    fn write_resource(
        &mut self,
        request: &ExecutionResourceRequest,
        _value: &Value,
    ) -> MResult<()> {
        Err(MechError::new(
            ResourceWriteExecutionUnsupported {
                request: request.clone(),
            },
            None,
        ))
    }

    fn prepare_live_resource_binding<'a>(
        &'a mut self,
        interpreter_id: u64,
        request: &ExecutionResourceRequest,
        _target: ValueCell,
    ) -> MResult<PreparedLiveResourceBinding<'a>> {
        Err(MechError::new(
            LiveResourceBindingUnsupported {
                interpreter_id,
                request: request.clone(),
            },
            None,
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostFunctionExecutionUnsupported {
    pub request: ExecutionHostFunctionRequest,
}

impl MechErrorKind for HostFunctionExecutionUnsupported {
    fn name(&self) -> &str {
        "HostFunctionExecutionUnsupported"
    }

    fn message(&self) -> String {
        format!(
            "host-function request {:?} requires execution services",
            self.request,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceReadExecutionUnsupported {
    pub request: ExecutionResourceRequest,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceReadPlanningUnsupported {
    pub request: ExecutionResourceRequest,
}

impl MechErrorKind for ResourceReadPlanningUnsupported {
    fn name(&self) -> &str {
        "ResourceReadPlanningUnsupported"
    }

    fn message(&self) -> String {
        format!(
            "resource-read request {:?} requires non-consuming output-representation planning",
            self.request,
        )
    }
}

impl MechErrorKind for ResourceReadExecutionUnsupported {
    fn name(&self) -> &str {
        "ResourceReadExecutionUnsupported"
    }

    fn message(&self) -> String {
        format!(
            "resource-read request {:?} requires execution services",
            self.request,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourceWriteExecutionUnsupported {
    pub request: ExecutionResourceRequest,
}

impl MechErrorKind for ResourceWriteExecutionUnsupported {
    fn name(&self) -> &str {
        "ResourceWriteExecutionUnsupported"
    }

    fn message(&self) -> String {
        format!(
            "resource-write request {:?} requires execution services",
            self.request,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveResourceBindingUnsupported {
    pub interpreter_id: u64,
    pub request: ExecutionResourceRequest,
}

impl MechErrorKind for LiveResourceBindingUnsupported {
    fn name(&self) -> &str {
        "LiveResourceBindingUnsupported"
    }

    fn message(&self) -> String {
        format!(
            "live-resource binding request {:?} for interpreter {} requires execution services",
            self.request, self.interpreter_id,
        )
    }
}

/// Encodes the stable identity-bearing fields of an application requirement.
///
/// This representation is shared by artifact revisions, hidden executable
/// operation identities, and resident effect idempotency keys. Provider state
/// and observed values are deliberately outside this encoding.
pub fn canonical_application_requirement_bytes(
    requirement: &ApplicationRequirement,
) -> MResult<Vec<u8>> {
    fn string(bytes: &mut Vec<u8>, value: &str) -> MResult<()> {
        let length = u32::try_from(value.len()).map_err(|_| {
            MechError::new(
                ApplicationRequirementEncodingError {
                    reason: "application requirement string exceeds u32".to_owned(),
                },
                None,
            )
        })?;
        bytes.extend_from_slice(&length.to_le_bytes());
        bytes.extend_from_slice(value.as_bytes());
        Ok(())
    }

    let mut bytes = Vec::new();
    bytes.push(1);
    match requirement {
        ApplicationRequirement::HostFunction(request) => {
            bytes.push(1);
            string(&mut bytes, &request.name)?;
        }
        ApplicationRequirement::Resource(request) => {
            bytes.push(2);
            bytes.push(request.intent as u8);
            bytes.push(request.delivery as u8);
            string(&mut bytes, &request.operation)?;
            string(&mut bytes, &request.context_name)?;
            string(&mut bytes, &request.base_uri)?;
            string(&mut bytes, &request.path)?;
        }
    }
    Ok(bytes)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationRequirementEncodingError {
    pub reason: String,
}

impl MechErrorKind for ApplicationRequirementEncodingError {
    fn name(&self) -> &str {
        "ApplicationRequirementEncoding"
    }

    fn message(&self) -> String {
        self.reason.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resource_request() -> ExecutionResourceRequest {
        ExecutionResourceRequest {
            base_uri: "test://resource".into(),
            path: "items/0".into(),
            context_name: "input".into(),
            operation: "read".into(),
            intent: ResourceIntent::Read,
            delivery: ResourceDelivery::Live,
        }
    }

    #[test]
    fn no_services_reports_structured_errors_with_complete_requests() {
        let mut services = NoMechExecutionServices;
        let host_request = ExecutionHostFunctionRequest {
            name: "test/host".into(),
        };
        let resource_request = resource_request();

        let host_error = services
            .invoke_host_function(&host_request, &[])
            .unwrap_err();
        assert_eq!(host_error.kind_name(), "HostFunctionExecutionUnsupported");
        assert_eq!(
            host_error
                .kind_as::<HostFunctionExecutionUnsupported>()
                .unwrap()
                .request,
            host_request,
        );

        let read_error = services.read_resource(&resource_request).unwrap_err();
        assert_eq!(read_error.kind_name(), "ResourceReadExecutionUnsupported");
        assert_eq!(
            read_error
                .kind_as::<ResourceReadExecutionUnsupported>()
                .unwrap()
                .request,
            resource_request,
        );

        let planning_error = services
            .plan_resource_read_output(&resource_request)
            .unwrap_err();
        assert_eq!(
            planning_error.kind_name(),
            "ResourceReadPlanningUnsupported"
        );
        assert_eq!(
            planning_error
                .kind_as::<ResourceReadPlanningUnsupported>()
                .unwrap()
                .request,
            resource_request,
        );

        let unit = ValueCell::unit().snapshot().unwrap();
        let write_error = services
            .write_resource(&resource_request, &unit)
            .unwrap_err();
        assert_eq!(write_error.kind_name(), "ResourceWriteExecutionUnsupported");
        assert_eq!(
            write_error
                .kind_as::<ResourceWriteExecutionUnsupported>()
                .unwrap()
                .request,
            resource_request,
        );

        let bind_error = services
            .prepare_live_resource_binding(17, &resource_request, ValueCell::unit())
            .unwrap_err();
        assert_eq!(bind_error.kind_name(), "LiveResourceBindingUnsupported");
        let binding = bind_error
            .kind_as::<LiveResourceBindingUnsupported>()
            .unwrap();
        assert_eq!(binding.interpreter_id, 17);
        assert_eq!(binding.request, resource_request);
    }

    #[test]
    fn canonical_application_requirement_bytes_are_versioned_and_field_ordered() {
        let host = canonical_application_requirement_bytes(&ApplicationRequirement::HostFunction(
            ExecutionHostFunctionRequest {
                name: "host/fn".to_owned(),
            },
        ))
        .unwrap();
        assert_eq!(&host[..2], &[1, 1]);
        assert_eq!(u32::from_le_bytes(host[2..6].try_into().unwrap()), 7);
        assert_eq!(&host[6..], b"host/fn");

        let resource = canonical_application_requirement_bytes(&ApplicationRequirement::Resource(
            resource_request(),
        ))
        .unwrap();
        assert_eq!(
            &resource[..4],
            &[
                1,
                2,
                ResourceIntent::Read as u8,
                ResourceDelivery::Live as u8
            ]
        );
        let mut cursor = 4;
        for expected in ["read", "input", "test://resource", "items/0"] {
            let length =
                u32::from_le_bytes(resource[cursor..cursor + 4].try_into().unwrap()) as usize;
            cursor += 4;
            assert_eq!(&resource[cursor..cursor + length], expected.as_bytes());
            cursor += length;
        }
        assert_eq!(cursor, resource.len());
    }
}
