//! Host-supplied implementations join the same checked selector as linked
//! source functions. A native kernel computes a value from ordinary inputs.
//! Only the graph owns provider handles, ordering, grants and publication.
use super::*;
use mech_core::{
    FunctionCatalogBuilder, ImplementationMemoryClass, ResidentKernelFactory,
    ResidentKernelFactoryEntry, ResidentOperationKey,
};
use sha2::{Digest, Sha256};

/// The value to send on successful kernel return. Arguments use the
/// zero-based declaration order, including context positions.
#[derive(Clone, Copy, Debug, Serialize)]
pub enum HostPayload {
    Argument(usize),
    Result,
}

/// One deferred operation, in order. Multiple operations can use the
/// same requirement. Its index is into `Callable::summary.requires`.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct HostSend {
    pub requirement: usize,
    pub payload: HostPayload,
}

/// An immutable catalog attachment. Replacing a factory, operation key or
/// memory policy invalidates the attachment in ResidentKernelFactoryEntry.
#[derive(Debug)]
pub(crate) struct HostCallback {
    pub slot: String,
    pub callable: Callable,
    pub sends: Box<[HostSend]>,
    pub operation: String,
}

impl Callable {
    /// Bind a trusted, deterministic resident kernel to an exported contract.
    /// The kernel receives all non-context arguments in declaration order.
    /// It must be free of external actions and uphold its result contract.
    /// The compiler emits the listed sends against the actual context inputs.
    /// A fixed list of sends is a property of this implementation. It does
    /// not narrow an open public contract or confer a provider capability.
    /// Register the entry in the catalog used for compilation and activation,
    /// then use the ordinary callback selector to install it between turns.
    pub fn register_host_callback(
        self,
        catalog: &mut FunctionCatalogBuilder,
        slot: &str,
        sends: impl Into<Box<[HostSend]>>,
        memory: ImplementationMemoryClass,
        factory: ResidentKernelFactory,
    ) -> Result<()> {
        identifier(slot)?;
        let (module, export) = self
            .origin
            .rsplit_once('/')
            .ok_or("missing host function origin")?;
        identifier(module)?;
        identifier(export)?;
        self.validate(export)?;
        self.summary.check_slot_protocol()?;
        let sends = sends.into();
        let sig = &self.signature;
        // Resolve context operations and payloads under the very same
        // rules as an unknown source target, including dormant views.
        Summary::open(sig)?;
        if sig
            .inputs
            .iter()
            .any(|p| p.consume || !matches!(p.kind, Kind::Context(_)) && !kernel_value(&p.kind))
            || !kernel_value(&sig.result)
        {
            return Err(
                "host kernel needs concrete, copyable value ports and exact transfer modes".into(),
            );
        }
        let requirements = &self.summary.requires;
        for req in requirements {
            if req.recovery != Recovery::Deferred
                || req.access.operation != ":write"
                || req.access.path.is_empty()
                || req.access.path.contains('*')
            {
                return Err("host kernel requires a concrete deferred send protocol".into());
            }
        }
        let count = u64::try_from(sends.len()).map_err(|_| "host send count overflow")?;
        if Bound::Finite(count) > self.summary.writes {
            return Err(format!(
                "host implementation has {count} sends, contract permits {}",
                self.summary.writes
            ));
        }
        for send in &sends {
            let req = requirements
                .get(send.requirement)
                .ok_or("host send has no declared requirement")?;
            let payload = match send.payload {
                HostPayload::Argument(i) => {
                    &sig.inputs
                        .get(i)
                        .ok_or("missing host payload argument")?
                        .kind
                }
                HostPayload::Result => sig.result.as_ref(),
            };
            if !kernel_value(payload) || Some(payload) != req.access.payload.as_ref() {
                return Err(format!("incompatible host payload for {}", req.access.path));
            }
        }

        // The operation identity binds the implementation's semantic ABI,
        // including ordered writes and units that share physical storage.
        let bytes = serde_json::to_vec(&(slot, &self, &sends)).map_err(|e| e.to_string())?;
        let name = format!("v1-{:x}", Sha256::digest(bytes));
        let operation = format!("{}/{name}", crate::artifact::HOST_CALLBACK_MODULE);
        let key = ResidentOperationKey::new(
            Box::new([crate::artifact::HOST_CALLBACK_MODULE.to_owned()]),
            name,
        )
        .ok_or("invalid host callback operation")?;
        let definition = HostCallback {
            slot: slot.into(),
            callable: self,
            sends,
            operation,
        };
        catalog
            .insert_resident_factory_entry(
                ResidentKernelFactoryEntry::new(key, memory, factory)
                    .with_lowering_witness(Arc::new(definition)),
            )
            .map_err(|e| e.display_message())
    }
}

fn kernel_value(kind: &Kind) -> bool {
    match kind {
        Kind::Bool | Kind::String => true,
        Kind::Numeric(n) => n.interval.is_none(),
        Kind::Matrix(element, axes) => {
            matches!(
                element.as_ref(),
                Kind::Bool | Kind::String | Kind::Numeric(_)
            ) && kernel_value(element)
                && axes.len() == 2
                && axes.iter().all(|s| matches!(s, Size::Fixed(_)))
        }
        _ => false,
    }
}
