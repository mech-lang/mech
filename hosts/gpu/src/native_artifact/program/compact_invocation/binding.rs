use super::{CompactContract, CompactInput, CompactLinkError, contract};
use crate::native_artifact::compact_runtime::NativeStatus;
use core::ffi::c_void;

pub(crate) const MODULE_MAGIC: &[u8; 16] = b"MECHCOMPACTMODV1";
pub(super) type AdapterEntry =
    unsafe extern "C" fn(*mut c_void, *const CompactInput<'static>, *mut u64) -> NativeStatus;

#[repr(C)]
pub struct NativeCompactModule {
    magic: [u8; 16],
    version: u64,
    pointer_bits: u64,
    contract: *const u8,
    contract_len: u64,
    binding: *const [u8; 32],
    entry: AdapterEntry,
}
#[cfg(target_pointer_width = "64")]
const _: () = {
    use core::mem::{align_of, offset_of, size_of};
    assert!(size_of::<NativeCompactModule>() == 64 && align_of::<NativeCompactModule>() == 8);
    assert!(
        offset_of!(NativeCompactModule, magic) == 0
            && offset_of!(NativeCompactModule, version) == 16
    );
    assert!(
        offset_of!(NativeCompactModule, pointer_bits) == 24
            && offset_of!(NativeCompactModule, contract) == 32
    );
    assert!(
        offset_of!(NativeCompactModule, contract_len) == 40
            && offset_of!(NativeCompactModule, binding) == 48
    );
    assert!(offset_of!(NativeCompactModule, entry) == 56);
};
pub(super) type ByteWork = extern "C" fn(u64, u64) -> u64;

// Extended bindings keep the existing digest prefix and packet ABI.
// The distinct magic prevents a reader from expecting a relocation
// after the digest of an ordinary version-two module.
const WORK_MAGIC: &[u8; 16] = b"MECHCOMPACTWRKV2";
#[repr(C)]
struct WorkBinding {
    digest: [u8; 32],
    evaluator: Option<ByteWork>,
}
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<WorkBinding>() == 40);
    assert!(core::mem::offset_of!(WorkBinding, evaluator) == 32);
};

const APPEND_MAGIC: &[u8; 16] = b"MECHCOMPACTAPPV2";
#[repr(C)]
struct AppendBinding {
    work: WorkBinding,
    projection: Option<super::terminal::Projection>,
    prefix: u64,
}
#[cfg(target_pointer_width = "64")]
const _: () = {
    assert!(size_of::<AppendBinding>() == 56);
    assert!(core::mem::offset_of!(AppendBinding, projection) == 40);
    assert!(core::mem::offset_of!(AppendBinding, prefix) == 48);
};

pub struct LinkedCompactProgram {
    pub(super) terminal: Option<super::terminal::Admission>,
    pub(super) byte_work: Option<ByteWork>,
    pub(super) capacity_aware: bool,
    pub(super) contract: CompactContract<'static>,
    pub(super) entry: AdapterEntry,
    pub(super) last_byte_work: std::sync::Mutex<Option<([u64; 2], u64)>>,
}
impl LinkedCompactProgram {
    /// Bind one compiler-emitted module and verify its contract and runtime layout.
    ///
    /// # Safety
    /// The record, immutable data and executable adapter must be genuine, unchanged parts of the
    /// same checked compiler object, linked to the matching runtime and live for the process.
    /// For a work binding this includes the complete aligned WorkBinding allocation
    /// and its pure, total function of two initialized lengths. An append
    /// binding also supplies the complete checked scalar projection, its
    /// length/space argument order and the bound prefix port.
    /// The caller establishes pointer provenance, valid extents and executable identity.
    pub unsafe fn from_compiled_module(
        module: &'static NativeCompactModule,
    ) -> Result<Self, CompactLinkError> {
        // SAFETY: the binding precondition covers these process-lifetime data relocations.
        let contract = unsafe { module.inspect() }?;
        let capacity_aware = module.version == 2;
        if capacity_aware && !contract.byte_pair() {
            return Err(CompactLinkError::Contract);
        }
        let append = &module.magic == APPEND_MAGIC;
        let byte_work = if append || &module.magic == WORK_MAGIC {
            if contract.work_policy_version() != 9
                || !module.binding.cast::<WorkBinding>().is_aligned()
            {
                return Err(CompactLinkError::Binding);
            }
            // SAFETY: the caller attests the complete work binding and the
            // relocated evaluator from the same checked object.
            let binding = unsafe { &*module.binding.cast::<WorkBinding>() };
            Some(binding.evaluator.ok_or(CompactLinkError::Binding)?)
        } else {
            None
        };
        let terminal = if append {
            // SAFETY: the magic and layout were checked above. The caller
            // guarantees the full aligned allocation in the linked object.
            let binding = unsafe { &*module.binding.cast::<AppendBinding>() };
            if binding.prefix >= 2 {
                return Err(CompactLinkError::Binding);
            }
            let projection = binding.projection.ok_or(CompactLinkError::Binding)?;
            super::terminal::Admission::new(contract, projection, binding.prefix as usize)
        } else {
            None
        };
        Ok(Self {
            terminal,
            byte_work,
            capacity_aware,
            contract,
            entry: module.entry,
            last_byte_work: Default::default(),
        })
    }

    /// Instantiate a previously checked, process-lifetime module with a
    /// private work cache. No input, output or meter crosses this boundary.
    pub fn fresh_instance(&self) -> Self {
        Self {
            terminal: self.terminal,
            byte_work: self.byte_work,
            capacity_aware: self.capacity_aware,
            contract: self.contract,
            entry: self.entry,
            last_byte_work: Default::default(),
        }
    }

    pub fn contract(&self) -> CompactContract<'_> {
        self.contract
    }
}

impl NativeCompactModule {
    /// # Safety
    /// The data relocations must refer to initialized immutable memory of the indicated extent
    /// for this borrow. Inspecting them alone grants no authority to call the adapter.
    unsafe fn inspect(&self) -> Result<CompactContract<'_>, CompactLinkError> {
        if !matches!(
            (&self.magic, self.version),
            (MODULE_MAGIC, 1) | (b"MECHCOMPACTMODV2", 2) | (WORK_MAGIC, 2) | (APPEND_MAGIC, 2)
        ) || self.pointer_bits != 64
        {
            return Err(CompactLinkError::Header);
        }
        let len = usize::try_from(self.contract_len)
            .ok()
            .filter(|n| *n <= isize::MAX as usize && *n >= contract::HEADER + contract::PORT)
            .ok_or(CompactLinkError::Contract)?;
        if self.contract.is_null() || self.binding.is_null() {
            return Err(CompactLinkError::Binding);
        }
        // SAFETY: the caller established lifetime, provenance and extent for both immutable relocations.
        let bytes = unsafe { core::slice::from_raw_parts(self.contract, len) };
        let contract = CompactContract::parse_linked(bytes, self.version)?;
        if contract::digest(bytes, contract.format_version()) != unsafe { *self.binding } {
            return Err(CompactLinkError::Binding);
        }
        Ok(contract)
    }
}
#[cfg(test)]
#[path = "binding_tests.rs"]
mod tests;
