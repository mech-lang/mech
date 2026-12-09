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

#[test]
fn production_work_binds_through_the_same_capacity_aware_module_record() {
    use crate::native_artifact::{
        compact_runtime::invocation_abi,
        identity::host_target_tag,
        program::compact_invocation::production_work::{Op, WorkDag},
    };
    let mut graph = WorkDag::default();
    let length = graph
        .row_length(0, super::super::CompactPortKind::U8)
        .unwrap();
    let bytes = graph.constant(5);
    let work = graph.binary(Op::Multiply, length, bytes).unwrap();
    let (fixed, dag) = graph.encode(work, 37, 2, true).unwrap();
    let input = [5, 0, 1, 1, 0, u64::MAX, 0];
    let prefix = [5, 6, 1, 1, 0, u64::MAX, 0];
    let mut bytes = encoding(&[input, prefix], input, 1);
    bytes[..8].copy_from_slice(contract::MAGIC_V9);
    bytes[8..16].copy_from_slice(&9_u64.to_le_bytes());
    bytes[24..56].copy_from_slice(&invocation_abi::linked_fingerprint(
        host_target_tag().unwrap(),
        9,
        2,
    ));
    bytes[64..72].copy_from_slice(&9_u64.to_le_bytes());
    bytes[112..120].copy_from_slice(&fixed.to_le_bytes());
    bytes.splice(contract::HEADER..contract::HEADER, dag);
    let digest = contract::digest(&bytes, 9);
    let invalid_digest = contract::digest(&bytes, 8);
    let mut module = NativeCompactModule {
        magic: *b"MECHCOMPACTMODV2",
        version: 2,
        pointer_bits: 64,
        contract: bytes.as_ptr(),
        contract_len: bytes.len() as u64,
        binding: &digest,
        entry: unused,
    };
    // SAFETY: All referenced data outlive the inspection. Neither record
    // authorizes execution of the test's unusable adapter.
    let validated = unsafe { module.inspect() }.unwrap();
    assert!(validated.byte_pair());
    assert_eq!(validated.work_policy_version(), 9);
    module.binding = &invalid_digest;
    assert_eq!(
        unsafe { module.inspect() }.err(),
        Some(CompactLinkError::Binding)
    );
}
