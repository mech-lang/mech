use super::*;
use crate::native_artifact::program::compact_invocation::tests::encoding;
unsafe extern "C" fn unused(
    _: *mut c_void,
    _: *const CompactInput<'static>,
    _: *mut u64,
) -> NativeStatus {
    unreachable!()
}
#[test]
fn incompatible_module_header_or_binding_never_creates_a_handle() {
    for bytes in [
        encoding(&[], [2, 0, 0, 0, 0, 0, 0], 0),
        crate::native_artifact::program::compact_invocation::iteration_tests::v2(),
        crate::native_artifact::program::compact_invocation::iteration_tests::v3(),
    ] {
        let digest = contract::digest(
            &bytes,
            CompactContract::parse(&bytes).unwrap().format_version(),
        );
        let mut record = NativeCompactModule {
            magic: *MODULE_MAGIC,
            version: 1,
            pointer_bits: 64,
            contract: bytes.as_ptr(),
            contract_len: bytes.len() as u64,
            binding: &digest,
            entry: unused,
        };
        // SAFETY: these tests inspect only live bounded data and never authorize or call the stub.
        let inspect = |m: &NativeCompactModule| unsafe { m.inspect().map(|_| ()) };
        assert_eq!(inspect(&record), Ok(()));
        record.magic[0] = 0;
        assert_eq!(inspect(&record), Err(CompactLinkError::Header));
        record.magic = *MODULE_MAGIC;
        record.version = 2;
        assert_eq!(inspect(&record), Err(CompactLinkError::Header));
        record.magic = *b"MECHCOMPACTMODV2";
        assert_eq!(inspect(&record), Err(CompactLinkError::RuntimeAbi));
        record.magic = *MODULE_MAGIC;
        record.version = 1;
        record.pointer_bits = 32;
        assert_eq!(inspect(&record), Err(CompactLinkError::Header));
        record.pointer_bits = 64;
        record.contract_len -= 1;
        assert_eq!(inspect(&record), Err(CompactLinkError::Contract));
        record.contract_len += 1;
        let wrong = [0; 32];
        record.binding = &wrong;
        assert_eq!(inspect(&record), Err(CompactLinkError::Binding));
    }
}
